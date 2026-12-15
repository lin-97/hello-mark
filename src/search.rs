//! Search immutable document snapshots and saved Markdown files.
//! Match offsets are UTF-8 bytes within a source line, like Document::base.
use crate::workspace::{Hit, Target, name};
use memchr::memmem::Finder;
use ropey::Rope;
use std::{
    borrow::Cow,
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::Arc,
};

const LIMIT: usize = 100;

fn match_line(
    line: &str,
    row: usize,
    query: &Finder<'_>,
    path: Option<&Path>,
    hits: &mut Vec<Hit>,
) {
    for column in query.find_iter(line.as_bytes()) {
        let left = &line[..column];
        let start = left.char_indices().rev().nth(17).map_or(0, |(i, _)| i);
        let mut title = if start == 0 {
            String::new()
        } else {
            "…".into()
        };
        title.push_str(left[start..].trim_start());
        let from = title.len();
        title.extend(
            line[column..]
                .trim_end_matches(['\r', '\n'])
                .chars()
                .take(90),
        );
        let highlight = from..(from + query.needle().len()).min(title.len());
        hits.push(Hit {
            title,
            detail: format!("{}  L{}", path.map_or_else(String::new, name), row + 1),
            target: Target::Match {
                path: path.map(Path::to_owned),
                row,
                column,
                highlight,
            },
        });
        if hits.len() == LIMIT {
            break;
        }
    }
}

pub fn in_document(text: &Rope, query: &str, path: Option<&Path>, hits: &mut Vec<Hit>) {
    let query = Finder::new(query);
    for (row, line) in text.lines().enumerate() {
        let line: Cow<str> = line.into();
        match_line(&line, row, &query, path, hits);
        if hits.len() == LIMIT {
            break;
        }
    }
}

fn on_disk(path: &Path, query: &str, hits: &mut Vec<Hit>) {
    let Ok(file) = File::open(path) else { return };
    let query = Finder::new(query);
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut row = 0;
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let body = if row == 0 {
            line.strip_prefix('\u{feff}').unwrap_or(&line)
        } else {
            &line
        };
        match_line(body, row, &query, Some(path), hits);
        if hits.len() == LIMIT {
            break;
        }
        row += 1;
    }
}

pub struct FolderSearch {
    pub paths: Arc<Vec<PathBuf>>,
    pub open: HashMap<PathBuf, Rope>,
}

impl FolderSearch {
    // Yield between batches so changing the query or closing the finder
    // cancels the remaining disk reads by dropping the GPUI task.
    pub async fn run(self, query: String, executor: &gpui::BackgroundExecutor) -> Vec<Hit> {
        let mut hits = Vec::new();
        let shared = Arc::new((self, query));
        for start in (0..shared.0.paths.len()).step_by(32) {
            let batch = shared.clone();
            hits = executor
                .spawn(async move {
                    let (search, q) = batch.as_ref();
                    for path in search.paths[start..].iter().take(32) {
                        if let Some(text) = search.open.get(path) {
                            in_document(text, q, Some(path), &mut hits);
                        } else {
                            on_disk(path, q, &mut hits);
                        }
                        if hits.len() == LIMIT {
                            break;
                        }
                    }
                    hits
                })
                .await;
            if hits.len() == LIMIT {
                break;
            }
        }
        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_matches_have_distinct_byte_offsets_and_survive_rope_boundaries() {
        let prefix = "很长的一段内容".repeat(400);
        let text = Rope::from_str(&format!("首行\r\n{prefix}关键词🎉关键词\n"));
        let mut hits = vec![];
        in_document(&text, "关键词", None, &mut hits);
        assert_eq!(hits.len(), 2);
        for (hit, expected) in hits
            .iter()
            .zip([prefix.len(), prefix.len() + "关键词🎉".len()])
        {
            assert!(matches!(hit.target, Target::Match {row: 1, column, ..} if column == expected));
            let Target::Match { ref highlight, .. } = hit.target else {
                unreachable!()
            };
            assert_eq!(&hit.title[highlight.clone()], "关键词");
        }
    }

    #[test]
    fn disk_offsets_exclude_the_bom_and_search_stops_at_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("示例.md");
        std::fs::write(
            &path,
            format!("\u{feff}开头匹配\r\n{}", "匹配\r\n".repeat(120)),
        )
        .unwrap();
        let mut hits = vec![];
        on_disk(&path, "匹配", &mut hits);
        assert_eq!(hits.len(), LIMIT);
        assert!(matches!(
            hits[0].target,
            Target::Match {
                row: 0,
                column: 6,
                ..
            }
        ));
        assert!(matches!(
            hits[99].target,
            Target::Match {
                row: 99,
                column: 0,
                ..
            }
        ));
    }
}
