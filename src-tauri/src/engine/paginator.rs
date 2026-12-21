use super::fountain::{Block, LineKind, Part};

pub const LINES_PER_PAGE: usize = 55;

// Characters per line at 10 cpi, matching the CSS indents in the editor
const W_FULL: usize = 60;
const W_CHARACTER: usize = 38;
const W_DIALOGUE: usize = 35;
const W_PAREN: usize = 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RowKind {
    SceneHeading,
    Action,
    Character,
    Dialogue,
    Parenthetical,
    Transition,
    Centered,
    More,
    Blank,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub kind: RowKind,
    pub text: String,
    /// (document line, wrapped-row index within that line).
    /// None for spacing rows and synthetic rows like (MORE).
    pub src: Option<(usize, usize)>,
}

pub struct Page {
    pub rows: Vec<Row>,
}

/// Greedy word wrap by character count (Courier is monospaced).
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut len = 0usize;

    for word in text.split_whitespace() {
        let mut chars: Vec<char> = word.chars().collect();

        // A single word longer than the line gets broken
        while chars.len() > width {
            if len > 0 {
                out.push(std::mem::take(&mut cur));
                len = 0;
            }
            out.push(chars.drain(..width).collect());
        }

        let wlen = chars.len();
        if wlen == 0 {
            continue;
        }
        if len == 0 {
            cur = chars.into_iter().collect();
            len = wlen;
        } else if len + 1 + wlen <= width {
            cur.push(' ');
            cur.extend(chars);
            len += 1 + wlen;
        } else {
            out.push(std::mem::take(&mut cur));
            cur = chars.into_iter().collect();
            len = wlen;
        }
    }
    if len > 0 || out.is_empty() {
        out.push(cur);
    }
    out
}

fn rows_for(kind: RowKind, text: &str, width: usize, line: Option<usize>) -> Vec<Row> {
    wrap(text, width)
        .into_iter()
        .enumerate()
        .map(|(i, text)| Row {
            kind,
            text,
            src: line.map(|l| (l, i)),
        })
        .collect()
}

fn blank() -> Row {
    Row {
        kind: RowKind::Blank,
        text: String::new(),
        src: None,
    }
}

fn action_rows(lines: &[(usize, String)]) -> Vec<Row> {
    lines
        .iter()
        .flat_map(|(line, text)| rows_for(RowKind::Action, text, W_FULL, Some(*line)))
        .collect()
}

fn dialogue_rows(line: usize, character: &str, parts: &[Part]) -> Vec<Row> {
    let mut rows = rows_for(
        RowKind::Character,
        &character.to_uppercase(),
        W_CHARACTER,
        Some(line),
    );
    for part in parts {
        if part.kind == LineKind::Parenthetical {
            rows.extend(rows_for(
                RowKind::Parenthetical,
                &part.text,
                W_PAREN,
                Some(part.line),
            ));
        } else {
            rows.extend(rows_for(
                RowKind::Dialogue,
                &part.text,
                W_DIALOGUE,
                Some(part.line),
            ));
        }
    }
    rows
}

/// Rows of the smallest chunk of this block that may legally start a page.
fn min_lead(block: &Block) -> usize {
    match block {
        Block::Action(lines) => action_rows(lines).len().min(2),
        Block::Dialogue {
            line,
            character,
            parts,
        } => {
            let rows = dialogue_rows(*line, character, parts);
            let head = rows
                .iter()
                .take_while(|r| r.kind == RowKind::Character)
                .count();
            head + (rows.len() - head).min(2)
        }
        Block::SceneHeading { text, .. }
        | Block::Transition { text, .. }
        | Block::Centered { text, .. } => wrap(text, W_FULL).len(),
    }
}

/// Largest split point s such that rows[..s] stays on this page (plus a
/// (MORE) row) and rows[s..] continues on the next page.
fn best_split(rows: &[Row], budget: usize) -> Option<usize> {
    let head = rows
        .iter()
        .take_while(|r| r.kind == RowKind::Character)
        .count();
    let total = rows.iter().filter(|r| r.kind == RowKind::Dialogue).count();
    let upper = budget.min(rows.len().saturating_sub(1));

    (head + 1..=upper).rev().find(|&s| {
        let before = rows[..s]
            .iter()
            .filter(|r| r.kind == RowKind::Dialogue)
            .count();
        rows[s - 1].kind == RowKind::Dialogue
            && rows[s].kind == RowKind::Dialogue
            && before >= 2
            && total - before >= 2
    })
}

fn continuation(character: &str, rest: Vec<Row>) -> Vec<Row> {
    let name = character.to_uppercase();
    let name = if name.ends_with("(CONT'D)") {
        name
    } else {
        format!("{name} (CONT'D)")
    };
    let mut rows = rows_for(RowKind::Character, &name, W_CHARACTER, None);
    rows.extend(rest);
    rows
}

struct Builder {
    pages: Vec<Page>,
    cur: Vec<Row>,
}

impl Builder {
    fn new() -> Self {
        Self {
            pages: Vec::new(),
            cur: Vec::new(),
        }
    }

    fn used(&self) -> usize {
        self.cur.len()
    }

    /// One blank row separates blocks, but never at the top of a page
    fn gap(&self) -> usize {
        usize::from(!self.cur.is_empty())
    }

    fn free(&self) -> usize {
        LINES_PER_PAGE.saturating_sub(self.cur.len())
    }

    fn flush(&mut self) {
        let rows = std::mem::take(&mut self.cur);
        self.pages.push(Page { rows });
    }

    fn place(&mut self, rows: Vec<Row>) {
        if !self.cur.is_empty() {
            self.cur.push(blank());
        }
        self.cur.extend(rows);
    }

    fn place_atomic(&mut self, rows: Vec<Row>) {
        if self.used() > 0 && self.gap() + rows.len() > self.free() {
            self.flush();
        }
        self.place(rows);
    }

    fn place_action(&mut self, mut rows: Vec<Row>) {
        loop {
            let gap = self.gap();
            let free = self.free();
            if gap + rows.len() <= free {
                self.place(rows);
                return;
            }

            // Split with at least 2 lines on each side, or move the lot
            let total = rows.len();
            let fit = free.saturating_sub(gap);
            if total >= 4 && fit >= 2 {
                let k = fit.min(total - 2);
                if k >= 2 {
                    let rest = rows.split_off(k);
                    self.place(rows);
                    self.flush();
                    rows = rest;
                    continue;
                }
            }
            if self.cur.is_empty() {
                // Defensive: can't make progress, so overflow rather than loop
                self.place(rows);
                return;
            }
            self.flush();
        }
    }

    fn place_dialogue(&mut self, character: &str, mut rows: Vec<Row>) {
        loop {
            let gap = self.gap();
            let free = self.free();
            if gap + rows.len() <= free {
                self.place(rows);
                return;
            }

            // Leave room for the (MORE) row
            let budget = free.saturating_sub(gap + 1);
            if let Some(s) = best_split(&rows, budget) {
                let rest = rows.split_off(s);
                rows.push(Row {
                    kind: RowKind::More,
                    text: "(MORE)".to_string(),
                    src: None,
                });
                self.place(rows);
                self.flush();
                rows = continuation(character, rest);
                continue;
            }
            if self.cur.is_empty() {
                self.place(rows);
                return;
            }
            self.flush();
        }
    }
}

pub fn paginate(blocks: &[Block]) -> Vec<Page> {
    let mut b = Builder::new();

    for (i, block) in blocks.iter().enumerate() {
        match block {
            Block::SceneHeading { line, text } => {
                let rows = rows_for(
                    RowKind::SceneHeading,
                    &text.to_uppercase(),
                    W_FULL,
                    Some(*line),
                );
                // The heading must fit together with the start of what follows
                let follow = blocks.get(i + 1).map(min_lead).unwrap_or(0);
                let need = b.gap() + rows.len() + if follow > 0 { 1 + follow } else { 0 };
                if b.used() > 0 && b.used() + need > LINES_PER_PAGE {
                    b.flush();
                }
                b.place(rows);
            }
            Block::Action(lines) => b.place_action(action_rows(lines)),
            Block::Dialogue {
                line,
                character,
                parts,
            } => b.place_dialogue(character, dialogue_rows(*line, character, parts)),
            Block::Transition { line, text } => b.place_atomic(rows_for(
                RowKind::Transition,
                &text.to_uppercase(),
                W_FULL,
                Some(*line),
            )),
            Block::Centered { line, text } => b.place_atomic(rows_for(
                RowKind::Centered,
                text,
                W_FULL,
                Some(*line),
            )),
        }
    }

    if !b.cur.is_empty() || b.pages.is_empty() {
        b.flush();
    }
    b.pages
}