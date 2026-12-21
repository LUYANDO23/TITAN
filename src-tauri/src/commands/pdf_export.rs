use pdf_writer::{Content, Name, Pdf, Rect, Ref, Str};

use crate::engine::fountain;
use crate::engine::paginator::{self, Page, Row, RowKind};

const PAGE_W: f32 = 612.0; // US Letter, in points
const PAGE_H: f32 = 792.0;
const LEFT: f32 = 108.0; // 1.5in
const CHAR_W: f32 = 7.2; // Courier 12pt = 10 characters per inch
const RIGHT: f32 = LEFT + 60.0 * CHAR_W; // 7.5in
const LINE_H: f32 = 12.0;
const TOP: f32 = 720.0; // 1in from the top

/// Courier's built-in encoding is WinAnsi, so map the common non-ASCII characters.
fn to_winansi(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| match c {
            ' '..='~' => c as u8,
            '\u{a0}'..='\u{ff}' => c as u8,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '–' => 0x96,
            '—' => 0x97,
            '…' => 0x85,
            '•' => 0x95,
            _ => b'?',
        })
        .collect()
}

fn x_for(row: &Row) -> f32 {
    let len = row.text.chars().count() as f32;
    match row.kind {
        RowKind::Transition => RIGHT - len * CHAR_W,
        RowKind::Centered => LEFT + (60.0 - len).max(0.0) / 2.0 * CHAR_W,
        RowKind::Character | RowKind::More => LEFT + 22.0 * CHAR_W,
        RowKind::Dialogue => LEFT + 10.0 * CHAR_W,
        RowKind::Parenthetical => LEFT + 16.0 * CHAR_W,
        RowKind::SceneHeading | RowKind::Action | RowKind::Blank => LEFT,
    }
}

fn render(pages: &[Page]) -> Vec<u8> {
    let mut pdf = Pdf::new();

    let catalog_id = Ref::new(1);
    let tree_id = Ref::new(2);
    let regular_id = Ref::new(3);
    let bold_id = Ref::new(4);
    let regular = Name(b"F1");
    let bold = Name(b"F2");

    // Page i gets object ids 5 + 2i (page) and 6 + 2i (content stream)
    let page_ids: Vec<Ref> = (0..pages.len()).map(|i| Ref::new(5 + 2 * i as i32)).collect();

    pdf.catalog(catalog_id).pages(tree_id);
    pdf.pages(tree_id)
        .kids(page_ids.iter().copied())
        .count(pages.len() as i32);
    pdf.type1_font(regular_id)
        .base_font(Name(b"Courier"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(bold_id)
        .base_font(Name(b"Courier-Bold"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));

    for (i, page) in pages.iter().enumerate() {
        let content_id = Ref::new(6 + 2 * i as i32);

        {
            let mut p = pdf.page(page_ids[i]);
            p.media_box(Rect::new(0.0, 0.0, PAGE_W, PAGE_H));
            p.parent(tree_id);
            p.contents(content_id);
            p.resources()
                .fonts()
                .pair(regular, regular_id)
                .pair(bold, bold_id);
        }

        let mut c = Content::new();
        c.begin_text();

        // Page number, top right, from page 2 onwards
        if i > 0 {
            let label = format!("{}.", i + 1);
            c.set_font(regular, 12.0);
            c.set_text_matrix([
                1.0,
                0.0,
                0.0,
                1.0,
                RIGHT - label.len() as f32 * CHAR_W,
                PAGE_H - 48.0,
            ]);
            c.show(Str(label.as_bytes()));
        }

        for (r, row) in page.rows.iter().enumerate() {
            if row.text.is_empty() {
                continue;
            }
            let font = if row.kind == RowKind::SceneHeading {
                bold
            } else {
                regular
            };
            c.set_font(font, 12.0);
            c.set_text_matrix([
                1.0,
                0.0,
                0.0,
                1.0,
                x_for(row),
                TOP - 10.0 - LINE_H * r as f32,
            ]);
            c.show(Str(&to_winansi(&row.text)));
        }

        c.end_text();
        pdf.stream(content_id, &c.finish());
    }

    pdf.finish().to_vec()
}

#[tauri::command]
pub fn export_pdf(contents: String, path: String) -> Result<(), String> {
    let pages = paginator::paginate(&fountain::parse(&contents));
    let bytes = render(&pages);
    std::fs::write(&path, bytes).map_err(|e| format!("Could not write {path}: {e}"))
}