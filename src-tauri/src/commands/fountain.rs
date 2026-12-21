use serde::Serialize;

use crate::engine::{fountain, paginator};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageStart {
    /// 1-based page number
    pub page: usize,
    /// 0-based document line where the page begins
    pub line: usize,
    /// wrapped-row index inside that line (0 = the page begins at the line itself)
    pub offset: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pagination {
    pub page_count: usize,
    /// One entry per page after the first
    pub starts: Vec<PageStart>,
}

#[tauri::command]
pub fn paginate_script(contents: String) -> Pagination {
    let pages = paginator::paginate(&fountain::parse(&contents));

    let starts = pages
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(i, page)| {
            // First row that maps back to a real document line
            page.rows
                .iter()
                .find_map(|r| r.src)
                .map(|(line, offset)| PageStart {
                    page: i + 1,
                    line,
                    offset,
                })
        })
        .collect();

    Pagination {
        page_count: pages.len(),
        starts,
    }
}