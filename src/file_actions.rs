use crate::{
    Editor,
    document::Document,
    layout::Palette,
    ui::entry,
    workspace::{Workspace, is_markdown, name},
};
use gpui::{prelude::*, *};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq)]
enum FileAction {
    Open,
    Expand,
    Star,
    NewFile,
    NewFolder,
    Rename,
    Move,
    Reveal,
    CopyName,
    CopyPath,
    Trash,
}
use FileAction::*;

fn target(mut path: PathBuf, markdown: bool) -> PathBuf {
    if markdown && !is_markdown(&path) {
        path.as_mut_os_string().push(".md");
    }
    path
}

fn perform(action: FileAction, path: &Path, destination: &Path) -> io::Result<()> {
    if action == Trash {
        let trash = trash::TrashContext::new();
        #[cfg(target_os = "macos")]
        let trash = {
            use trash::macos::{DeleteMethod, TrashContextExtMacos};
            let mut trash = trash;
            trash.set_delete_method(DeleteMethod::NsFileManager);
            trash
        };
        return trash.delete(path).map_err(io::Error::other);
    }
    if destination.symlink_metadata().is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "目标已存在，请换一个名称。",
        ));
    }
    match action {
        NewFolder => fs::create_dir(destination),
        NewFile => fs::File::create_new(destination).map(drop),
        Move | Rename => fs::rename(path, destination),
        _ => unreachable!(),
    }
}

fn remap(paths: &mut Vec<PathBuf>, from: &Path, to: Option<&Path>) {
    paths.retain_mut(|path| {
        let Ok(rest) = path.strip_prefix(from) else {
            return true;
        };
        let Some(dest) = to else { return false };
        *path = if rest.as_os_str().is_empty() {
            dest.to_owned()
        } else {
            dest.join(rest)
        };
        true
    });
}

impl Workspace {
    fn update_tree(&mut self, old: Option<&Path>, new: Option<&Path>, dir: bool) {
        let Some(root) = &self.folder else { return };
        let inside = new.filter(|path| path.starts_with(root));
        let paths = Arc::make_mut(&mut self.paths);
        if let Some(old) = old.filter(|p| p.starts_with(root)) {
            remap(paths, old, inside);
            remap(&mut self.directories, old, inside);
            let mut expanded = self.expanded.drain().collect();
            remap(&mut expanded, old, inside);
            self.expanded.extend(expanded);
        } else if let Some(new) = inside {
            if dir {
                self.directories.push(new.to_owned())
            } else {
                paths.push(new.to_owned())
            }
        }
        if let Some(new) = inside {
            for parent in new.ancestors().skip(1).take_while(|p| *p != root) {
                self.expanded.insert(parent.to_owned());
            }
        }
        paths.sort_unstable();
        self.directories.sort_unstable();
        self.refresh();
    }
}

impl Editor {
    pub fn file_menu(
        &self,
        menu: Div,
        at: Point<Pixels>,
        (path, dir): (PathBuf, bool),
        p: Palette,
        w: &Window,
        cx: &Context<Self>,
    ) -> Div {
        let mut actions = vec![];
        if dir {
            if self.workspace.folder.as_ref() != Some(&path) {
                actions.push((
                    Expand,
                    if self.workspace.expanded.contains(&path) {
                        "折叠"
                    } else {
                        "展开"
                    },
                ));
            }
            actions.extend([(NewFile, "新建文件…"), (NewFolder, "新建文件夹…")]);
        } else {
            actions.extend([
                (Open, "打开"),
                (
                    Star,
                    if self.prefs.favorites.contains(&path) {
                        "取消收藏"
                    } else {
                        "添加收藏"
                    },
                ),
            ]);
        }
        let root = self.workspace.folder.as_ref() == Some(&path);
        if !root {
            actions.extend([(Rename, "重命名…"), (Move, "移动到…")]);
        }
        let reveal = if cfg!(target_os = "macos") {
            "在访达中显示"
        } else {
            "在文件管理器中显示"
        };
        actions.extend([
            (Reveal, reveal),
            (CopyName, "复制名称"),
            (CopyPath, "复制完整路径"),
        ]);
        if !root {
            actions.push((
                Trash,
                if cfg!(target_os = "windows") {
                    "移到回收站…"
                } else {
                    "移到废纸篓…"
                },
            ))
        }
        menu.w(px(174.))
            .left(at.x.min(w.viewport_size().width - px(182.)))
            .top(at.y.min(
                w.viewport_size().height
                    - px(actions.len() as f32 * 30. + if root { 27. } else { 41. }),
            ))
            .children(actions.into_iter().enumerate().map(|(i, (action, label))| {
                let path = path.clone();
                div()
                    .when(matches!(action, Rename | Reveal | Trash), |s| {
                        s.child(div().h(px(1.)).mx(px(6.)).my(px(3.)).bg(p.border()))
                    })
                    .child(entry(i, label, false, p).on_click(cx.listener(
                        move |editor, _, w, cx| {
                            editor.file_action(action, path.clone(), dir, w, cx)
                        },
                    )))
            }))
    }

    fn file_action(
        &mut self,
        action: FileAction,
        path: PathBuf,
        dir: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.popup = None;
        cx.notify();
        match action {
            Open => self.open_file(path, w, cx),
            Expand => self.workspace.toggle(&path),
            Star => self.prefs.toggle_star(path),
            Reveal => cx.reveal_path(&path),
            CopyName => cx.write_to_clipboard(ClipboardItem::new_string(name(&path))),
            CopyPath => cx.write_to_clipboard(ClipboardItem::new_string(
                path.to_string_lossy().into_owned(),
            )),
            NewFile | NewFolder | Rename => {
                let (parent, suggested) = match action {
                    NewFile => (path.as_path(), "未命名.md".to_owned()),
                    NewFolder => (path.as_path(), "新建文件夹".to_owned()),
                    _ => (path.parent().unwrap(), name(&path)),
                };
                let result = cx.prompt_for_new_path(parent, Some(&suggested));
                cx.spawn_in(w, async move |view, cx| {
                    if let Ok(Ok(Some(new))) = result.await {
                        let new_dir = action == NewFolder || action == Rename && dir;
                        let dest = target(new, !new_dir);
                        let _ = view.update_in(cx, |editor, w, cx| {
                            editor.edit_path(action, path, dest, new_dir, w, cx)
                        });
                    }
                })
                .detach();
            }
            Move => {
                let result = cx.prompt_for_paths(PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: Some("移动到此处".into()),
                });
                cx.spawn_in(w, async move |view, cx| {
                    if let Ok(Ok(Some(mut paths))) = result.await
                        && let Some(folder) = paths.pop()
                    {
                        let dest = folder.join(path.file_name().unwrap());
                        let _ = view.update_in(cx, |editor, w, cx| {
                            editor.edit_path(action, path, dest, dir, w, cx)
                        });
                    }
                })
                .detach();
            }
            Trash => {
                let label = if cfg!(target_os = "windows") {
                    "移到回收站"
                } else {
                    "移到废纸篓"
                };
                let detail = if dir {
                    format!(
                        "将同时移走文件夹里的所有内容，包括侧栏未显示的文件。\n{}",
                        path.display()
                    )
                } else {
                    path.display().to_string()
                };
                let result = w.prompt(
                    PromptLevel::Warning,
                    &format!("将「{}」{label}？", name(&path)),
                    Some(&detail),
                    &[PromptButton::cancel("取消"), PromptButton::new(label)],
                    cx,
                );
                cx.spawn_in(w, async move |view, cx| {
                    if matches!(result.await, Ok(1)) {
                        let _ = view.update_in(cx, |editor, w, cx| {
                            editor.edit_path(Trash, path, PathBuf::new(), dir, w, cx)
                        });
                    }
                })
                .detach();
            }
        }
    }

    fn edit_path(
        &mut self,
        action: FileAction,
        path: PathBuf,
        dest: PathBuf,
        dir: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if path == dest {
            return;
        }
        let changing = matches!(action, Move | Rename | Trash);
        if changing
            && self.docs.iter().any(|d| {
                d.path.as_ref().is_some_and(|p| p.starts_with(&path)) && (d.dirty() || d.saving)
            })
        {
            drop(w.prompt(
                PromptLevel::Warning,
                "请先保存相关文档",
                Some("该项包含未保存或正在保存的文档。"),
                &["好"],
                cx,
            ));
            return;
        }
        let task = cx.background_spawn(async move {
            let result = perform(action, &path, &dest);
            (path, dest, result)
        });
        cx.spawn_in(w, async move |view, cx| {
            let (path, dest, result) = task.await;
            let _ = view.update_in(cx, |editor, w, cx| {
                if let Err(e) = result {
                    drop(w.prompt(
                        PromptLevel::Warning,
                        "文件操作失败",
                        Some(&e.to_string()),
                        &["好"],
                        cx,
                    ));
                    return;
                }
                let new = (action != Trash).then_some(dest.as_path());
                if changing {
                    editor.relocate(&path, new);
                    editor.watch_files(w, cx);
                }
                editor
                    .workspace
                    .update_tree(changing.then_some(path.as_path()), new, dir);
                if action == NewFile {
                    editor.open_file(dest, w, cx)
                }
                editor.changed(w, cx);
            });
        })
        .detach();
    }

    fn relocate(&mut self, from: &Path, to: Option<&Path>) {
        remap(&mut self.prefs.recent, from, to);
        remap(&mut self.prefs.favorites, from, to);
        self.prefs.save();
        let active_id = self.doc().id;
        let affected = self
            .doc()
            .path
            .as_ref()
            .is_some_and(|path| path.starts_with(from));
        let mut next = self.active;
        for i in (0..self.docs.len()).rev() {
            let doc = &mut self.docs[i];
            let Some(path) = &doc.path else { continue };
            let Ok(rest) = path.strip_prefix(from) else {
                continue;
            };
            if let Some(dest) = to {
                let path = if rest.as_os_str().is_empty() {
                    dest.to_owned()
                } else {
                    dest.join(rest)
                };
                doc.name = name(&path);
                doc.path = Some(path);
            } else {
                self.docs.remove(i);
                next = self.workspace.remove_tab(i, self.docs.len());
            }
        }
        if self.docs.is_empty() {
            self.docs.push(Document::new("未命名".into(), None, ""));
        }
        let index = self
            .docs
            .iter()
            .position(|d| d.id == active_id)
            .unwrap_or(next);
        if self.docs[index].id == active_id {
            self.active = index;
            if affected {
                self.page.invalidate(None);
            }
        } else {
            self.switch(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FileAction::*, Workspace, perform, remap, target};
    use std::{
        fs,
        path::{Path, PathBuf},
    };

    #[test]
    fn nested_empty_folders_and_moves_update_the_visible_tree_and_search() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let a = root.join("资料");
        let b = root.join("项目");
        let file = target(a.join("多语言.版本1"), true);
        let mut ws = Workspace::default();
        ws.folder(root.to_owned(), vec![], vec![]);
        perform(NewFolder, root, &a).unwrap();
        ws.update_tree(None, Some(&a), true);
        assert_eq!(ws.tree, vec![(a.clone(), true, 0)]);
        perform(NewFile, &a, &file).unwrap();
        ws.update_tree(None, Some(&file), false);
        assert_eq!(file.file_name().unwrap(), "多语言.版本1.md");
        assert_eq!(ws.tree[1], (file.clone(), false, 1));
        perform(Rename, &a, &b).unwrap();
        ws.update_tree(Some(&a), Some(&b), true);
        let nested = b.join("多语言.版本1.md");
        assert_eq!(ws.tree[1].0, nested);
        assert!(ws.expanded.contains(&b));
        let moved = root.join("笔记.md");
        perform(Move, &nested, &moved).unwrap();
        ws.update_tree(Some(&nested), Some(&moved), false);
        assert_eq!(ws.paths.as_slice(), std::slice::from_ref(&moved));
        assert!(ws.tree.contains(&(b.clone(), true, 0)));
        ws.update_tree(Some(&b), None, true);
        assert_eq!(ws.tree, vec![(moved, false, 0)]);
    }

    #[test]
    fn refuse_existing_target_and_preserve_both_files() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("A.md");
        let b = dir.path().join("B.md");
        fs::write(&a, "first").unwrap();
        fs::write(&b, "second").unwrap();
        for action in [NewFile, Rename, Move] {
            assert!(perform(action, &a, &b).is_err());
        }
        assert_eq!(fs::read_to_string(a).unwrap(), "first");
        assert_eq!(fs::read_to_string(b).unwrap(), "second");
    }

    #[test]
    fn remapping_folder_preserves_siblings_and_recent_order() {
        let mut list = vec![
            PathBuf::from("notes/one.md"),
            "notes-extra/one.md".into(),
            "notes/sub/two.md".into(),
        ];
        remap(&mut list, Path::new("notes"), Some(Path::new("done")));
        assert_eq!(list[0], Path::new("done/one.md"));
        assert_eq!(list[2], Path::new("done/sub/two.md"));
        remap(&mut list, Path::new("done"), None);
        assert_eq!(list, vec![PathBuf::from("notes-extra/one.md")]);
    }
}
