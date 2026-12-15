//! Observe directories so atomic file replacement keeps working after a save.
use crate::{
    Editor,
    document::{Document, Selection},
    layout::Page,
    markdown::Kind,
    workspace::{self, is_markdown, name},
};
use gpui::{AppContext, Context, Task, Window};
use notify::{PathOp, Watcher};
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Disk {
    #[default]
    Current,
    Changed,
    Missing,
    Unreadable,
}

impl Disk {
    pub fn label(self) -> Option<&'static str> {
        match self {
            Self::Current => None,
            Self::Changed => Some("外部已修改 · 另存为…"),
            Self::Missing => Some("文件已移走 · 另存为…"),
            Self::Unreadable => Some("无法读取 · 另存为…"),
        }
    }
}

impl Document {
    // Project through the displayed text so a newly added heading marker
    // or a different amount of table padding stays outside the caret.
    fn position_after_reload(&self, pos: usize, new: &Self) -> usize {
        let old_row = self.text.byte_to_line(pos);
        let offset = pos - self.base(old_row);
        let cells = self.cells(old_row);
        let col = Self::cell_at(&cells, offset);
        let graphemes = cells.get(col).map_or(0, |cell| {
            cell.text[..cell.visible(offset)].graphemes(true).count()
        });
        let len = new.index.rows.len();
        let target = old_row.min(len - 1);
        let row = (target..len)
            .chain((0..target).rev())
            .find(|&i| new.kind(i) != &Kind::Hidden)
            .unwrap_or(0);
        let cells = new.cells(row);
        let cell = &cells[col.min(cells.len() - 1)];
        let visible = cell
            .text
            .grapheme_indices(true)
            .nth(graphemes)
            .map_or(cell.text.len(), |(i, _)| i);
        new.base(row) + cell.source(visible)
    }

    fn disk_update(&mut self, result: io::Result<Option<Document>>) -> bool {
        let state = match result {
            Ok(None) => Disk::Current,
            Ok(Some(_)) if self.version != self.saved || self.marked.is_some() => Disk::Changed,
            Ok(Some(mut new)) => {
                new.source_mode = self.source_mode;
                let head = self.position_after_reload(self.selection.head, &new);
                new.selection = if self.selection.anchor == self.selection.head {
                    Selection::at(head)
                } else {
                    Selection {
                        anchor: self.position_after_reload(self.selection.anchor, &new),
                        head,
                    }
                };
                new.id = self.id;
                new.outline_revision = self.outline_revision + 1;
                new.drafted = self.drafted;
                new.scroll = self.scroll;
                new.scroll_anchor = self
                    .scroll_anchor
                    .map(|(row, y)| (row.min(new.text.len_lines() - 1), y));
                *self = new;
                return true;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Disk::Missing,
            Err(_) => Disk::Unreadable,
        };
        self.disk = state;
        false
    }
}

fn read_change(path: &Path, revision: Option<blake3::Hash>) -> io::Result<Option<Document>> {
    let raw = fs::read_to_string(path)?;
    if Some(blake3::hash(raw.as_bytes())) == revision {
        return Ok(None);
    }
    Ok(Some(Document::new(name(path), Some(path.to_owned()), &raw)))
}

#[derive(Default)]
pub struct Monitor {
    root: Option<PathBuf>,
    parents: HashSet<PathBuf>,
    task: Option<Task<()>>,
}

impl Editor {
    pub fn watch_files(&mut self, w: &Window, cx: &mut Context<Self>) {
        let root = self.workspace.folder.clone();
        let parents: HashSet<_> = self
            .docs
            .iter()
            .filter_map(|d| d.path.as_deref()?.parent())
            .filter(|p| !root.as_ref().is_some_and(|dir| p.starts_with(dir)))
            .map(Path::to_owned)
            .collect();
        if self.monitor.root == root && self.monitor.parents == parents {
            return;
        }
        let mut watches: Vec<_> = parents.iter().map(PathOp::watch_non_recursive).collect();
        if let Some(dir) = &root {
            watches.push(PathOp::watch_recursive(dir));
        }
        self.monitor = Monitor {
            root,
            parents,
            task: None,
        };
        if watches.is_empty() {
            return;
        }
        let (tx, rx) = async_channel::unbounded();
        let restored: Vec<_> = self
            .docs
            .iter()
            .filter(|d| d.drafted.is_some())
            .filter_map(|d| d.path.clone())
            .collect();
        if !restored.is_empty() {
            let _ = tx.try_send(restored);
        }
        let start = cx.background_spawn(async move {
            let mut watcher = notify::recommended_watcher(
                move |event: notify::Result<notify::Event>| match event {
                    Ok(event) if !event.kind.is_access() => {
                        let _ = tx.try_send(event.paths);
                    }
                    Err(error) => eprintln!("File monitor: {error}"),
                    _ => {}
                },
            )?;
            if let Err(error) = watcher.update_paths(watches) {
                eprintln!("Cannot monitor all paths: {error}");
            }
            Ok::<_, notify::Error>(watcher)
        });
        self.monitor.task = Some(cx.spawn_in(w, async move |view, cx| {
            let _watcher = match start.await {
                Ok(watcher) => watcher,
                Err(error) => {
                    eprintln!("Cannot start file monitor: {error}");
                    return;
                }
            };
            while let Ok(batch) = rx.recv().await {
                // Editors often write a temporary file, then rename it in place.
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let mut paths: HashSet<_> = batch.into_iter().collect();
                while let Ok(batch) = rx.try_recv() {
                    paths.extend(batch);
                }
                let Ok((files, tree)) = view.update(cx, |editor, _| {
                    let files = editor
                        .docs
                        .iter()
                        .filter_map(|doc| {
                            let path = doc.path.as_ref()?;
                            path.ancestors()
                                .any(|p| paths.contains(p))
                                .then(|| (doc.id, path.clone(), doc.revision))
                        })
                        .collect::<Vec<_>>();
                    let ws = &editor.workspace;
                    let tree = ws.folder.as_ref().map(|root| {
                        let items = paths
                            .into_iter()
                            .filter(|p| workspace::listed(root, p))
                            .map(|p| {
                                let known = ws.paths.binary_search(&p).is_ok()
                                    || ws.directories.binary_search(&p).is_ok();
                                (p, known)
                            })
                            .collect::<Vec<_>>();
                        (root.clone(), items)
                    });
                    (files, tree)
                }) else {
                    break;
                };
                let (updates, tree) = cx
                    .background_spawn(async move {
                        let updates = files
                            .into_iter()
                            .map(|(id, path, revision)| {
                                let result = read_change(&path, revision);
                                (id, path, revision, result)
                            })
                            .collect::<Vec<_>>();
                        let tree = tree.and_then(|(root, items)| {
                            items
                                .iter()
                                .any(|(p, known)| {
                                    *known != (p.is_dir() || (is_markdown(p) && p.is_file()))
                                })
                                .then(|| workspace::scan(&root))
                        });
                        (updates, tree)
                    })
                    .await;
                let _ = view.update_in(cx, |editor, w, cx| {
                    let mut changed = false;
                    for (id, path, revision, result) in updates {
                        let Some(doc) = editor.docs.iter_mut().find(|d| d.id == id) else {
                            continue;
                        };
                        if doc.saving
                            || doc.path.as_ref() != Some(&path)
                            || doc.revision != revision
                        {
                            continue;
                        }
                        let before = doc.disk;
                        let reload = doc.disk_update(result);
                        changed |= reload || doc.disk != before;
                        if reload && editor.doc().id == id {
                            editor.page = Page::default();
                            w.notify_text_input_changed(&editor.focus);
                        }
                    }
                    if let Some((files, dirs)) = tree {
                        let ws = &mut editor.workspace;
                        ws.expanded.retain(|dir| dirs.binary_search(dir).is_ok());
                        ws.paths = Arc::new(files);
                        ws.directories = dirs;
                        ws.refresh();
                        changed = true;
                    }
                    if changed {
                        if editor.finder.is_some() {
                            editor.refresh_hits(w, cx);
                        }
                        editor.schedule_drafts(w, cx);
                        cx.notify();
                    }
                });
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::FileSnapshot;

    #[test]
    fn clean_reload_keeps_id_source_mode_and_selection_at_character_boundaries() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("中文.md");
        let mut d = Document::new(name(&path), Some(path.clone()), "首段\r\nabcd\r\n后文");
        let id = d.id;
        d.source_mode = true;
        d.scroll_anchor = Some((2, 0.));
        d.selection = Selection {
            anchor: d.base(1) + 4,
            head: d.base(1) + 1,
        };
        fs::write(&path, "\u{feff}改\n🌱文").unwrap();
        assert!(d.disk_update(read_change(&path, d.revision)));
        assert!(d.source_mode && d.bom && !d.dirty());
        assert_eq!(d.id, id);
        assert_eq!(d.scroll_anchor, Some((1, 0.)));
        assert_eq!(d.selection.anchor, d.text.len_bytes());
        assert_eq!(d.copy(), "文");
        assert!(!d.disk_update(read_change(&path, d.revision)));
        assert_eq!(d.disk, Disk::Current);
    }

    #[test]
    fn reload_keeps_visible_column_across_markup_changes() {
        let mut d = Document::new(String::new(), None, "甲乙");
        d.navigate("甲".len(), false);
        let mut next = Document::new(String::new(), None, "## **👩‍💻乙**");
        assert_eq!(
            d.position_after_reload(d.selection.head, &next),
            "## **👩‍💻".len()
        );
        next = Document::new(String::new(), None, "```ts\nxyz\n```");
        assert_eq!(
            d.position_after_reload(d.selection.head, &next),
            next.base(1) + 1
        );
        let d = Document::new(String::new(), None, "|左|右|\n|---|---|");
        next = Document::new(String::new(), None, "|长标题  |  **右**|\n|---|---|");
        assert_eq!(
            d.position_after_reload("|左|".len(), &next),
            "|长标题  |  **".len()
        );
    }

    #[test]
    fn conflicting_write_and_removal_preserve_draft_and_undo() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("draft.md");
        let mut d = Document::new(name(&path), Some(path.clone()), "正文");
        d.replace(0..0, "本机");
        fs::write(&path, "其他应用").unwrap();
        assert!(!d.disk_update(read_change(&path, d.revision)));
        assert_eq!(d.disk, Disk::Changed);
        assert_eq!(d.text, "本机正文");
        assert!(FileSnapshot::from(&d).save(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "其他应用");
        d.history(false);
        assert_eq!(d.text, "正文");
        fs::remove_file(&path).unwrap();
        assert!(!d.disk_update(read_change(&path, d.revision)));
        assert_eq!(d.disk, Disk::Missing);
        assert!(d.dirty());
        fs::write(&path, "正文").unwrap();
        assert!(!d.disk_update(read_change(&path, d.revision)));
        assert!(!d.dirty());
        fs::write(&path, [0xff]).unwrap();
        assert!(!d.disk_update(read_change(&path, d.revision)));
        assert_eq!(d.disk, Disk::Unreadable);
        assert_eq!(d.text, "正文");
    }

    #[test]
    fn listing_uses_the_same_exclusions_as_the_initial_scan() {
        let root = Path::new("notes");
        for p in [
            "notes/.git/index.md",
            "notes/target/x.md",
            "notes/src/dist/y.md",
            "notes/.cache/z.md",
            "other/foo.md",
        ] {
            assert!(!workspace::listed(root, Path::new(p)));
        }
        assert!(workspace::listed(root, Path::new("notes/docs/说明.md")));
    }
}
