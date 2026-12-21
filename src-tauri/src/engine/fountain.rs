#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LineKind {
    SceneHeading,
    Action,
    Character,
    Dialogue,
    Parenthetical,
    Transition,
    Centered,
    Blank,
}

#[derive(Clone, Debug)]
pub struct Part {
    pub kind: LineKind,
    pub text: String,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum Block {
    SceneHeading { line: usize, text: String },
    Action(Vec<(usize, String)>),
    Dialogue {
        line: usize,
        character: String,
        parts: Vec<Part>,
    },
    Transition { line: usize, text: String },
    Centered { line: usize, text: String },
}

fn is_upper(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_uppercase()) && s == s.to_uppercase()
}

fn is_scene_heading(line: &str) -> bool {
    let up = line.to_uppercase();
    ["INT", "EXT", "EST", "INT./EXT", "INT/EXT", "I/E"]
        .iter()
        .any(|p| match up.strip_prefix(p) {
            Some(rest) => matches!(rest.chars().next(), Some(c) if c == '.' || c.is_whitespace()),
            None => false,
        })
}

/// One kind per input line. Mirrors classifyLines() in the frontend.
pub fn classify(lines: &[&str]) -> Vec<LineKind> {
    use LineKind::*;
    let mut out: Vec<LineKind> = Vec::with_capacity(lines.len());

    for i in 0..lines.len() {
        let line = lines[i].trim();
        let prev = if i > 0 { out[i - 1] } else { Blank };
        let next = lines.get(i + 1).map(|l| l.trim()).unwrap_or("");
        let after_blank = prev == Blank;

        let kind = if line.is_empty() {
            Blank
        } else if matches!(prev, Character | Dialogue | Parenthetical) {
            if line.starts_with('(') && line.ends_with(')') {
                Parenthetical
            } else {
                Dialogue
            }
        } else if after_blank
            && (is_scene_heading(line) || (line.starts_with('.') && !line.starts_with("..")))
        {
            SceneHeading
        } else if line.len() >= 2 && line.starts_with('>') && line.ends_with('<') {
            Centered
        } else if after_blank
            && (line.starts_with('>') || (is_upper(line) && line.ends_with("TO:")))
        {
            Transition
        } else if after_blank
            && (line.starts_with('@') || (!next.is_empty() && is_upper(line)))
        {
            Character
        } else {
            Action
        };
        out.push(kind);
    }
    out
}

/// The text as printed, without Fountain's forcing markers.
fn display_text(line: &str, kind: LineKind) -> String {
    let t = line.trim().replace('\t', "    ");
    match kind {
        LineKind::SceneHeading if t.starts_with('.') && !t.starts_with("..") => {
            t[1..].trim().to_string()
        }
        LineKind::Character if t.starts_with('@') => t[1..].trim().to_string(),
        LineKind::Transition if t.starts_with('>') => t[1..].trim().to_string(),
        LineKind::Centered => t[1..t.len() - 1].trim().to_string(),
        _ => t,
    }
}

/// Group classified lines into screenplay blocks, remembering source lines.
pub fn parse(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let kinds = classify(&lines);
    let mut blocks = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        match kinds[i] {
            LineKind::SceneHeading => {
                blocks.push(Block::SceneHeading {
                    line: i,
                    text: display_text(lines[i], kinds[i]),
                });
                i += 1;
            }
            LineKind::Transition => {
                blocks.push(Block::Transition {
                    line: i,
                    text: display_text(lines[i], kinds[i]),
                });
                i += 1;
            }
            LineKind::Centered => {
                blocks.push(Block::Centered {
                    line: i,
                    text: display_text(lines[i], kinds[i]),
                });
                i += 1;
            }
            LineKind::Action => {
                let mut para = Vec::new();
                while i < lines.len() && kinds[i] == LineKind::Action {
                    para.push((i, display_text(lines[i], LineKind::Action)));
                    i += 1;
                }
                blocks.push(Block::Action(para));
            }
            LineKind::Character => {
                let line = i;
                let character = display_text(lines[i], kinds[i]);
                i += 1;
                let mut parts = Vec::new();
                while i < lines.len()
                    && matches!(kinds[i], LineKind::Dialogue | LineKind::Parenthetical)
                {
                    parts.push(Part {
                        kind: kinds[i],
                        text: display_text(lines[i], kinds[i]),
                        line: i,
                    });
                    i += 1;
                }
                blocks.push(Block::Dialogue {
                    line,
                    character,
                    parts,
                });
            }
            // Blank lines separate blocks; stray dialogue can't occur
            // (a character line always consumes its dialogue).
            _ => i += 1,
        }
    }
    blocks
}