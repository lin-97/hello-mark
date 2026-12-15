use crate::{
    Editor,
    document::Document,
    storage::{self, FileSnapshot},
};
use gpui::*;
use std::{path::PathBuf, time::Duration};
use uuid::Uuid;

fn warn(w: &mut Window, cx: &mut App, title: &str, detail: &str) {
    drop(w.prompt(PromptLevel::Warning, title, Some(detail), &["好"], cx));
}

impl Editor {
    pub fn save_file(
        &mut self,
        id: Uuid,
        save_as: bool,
        close: Option<bool>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(doc) = self.docs.iter().find(|d| d.id == id) else {
            return;
        };
        if doc.saving {
            return;
        }
        if !save_as
            && doc.disk == crate::watch::Disk::Current
            && let Some(path) = doc.path.clone()
        {
            if doc.dirty() {
                self.write_file(id, path, close, w, cx);
            }
            return;
        }
        let stem = doc.path.as_deref().and_then(|p| p.file_stem()).map_or_else(
            || doc.name.clone(),
            |p| format!("{} 副本", p.to_string_lossy()),
        );
        let home = std::env::home_dir().unwrap_or_default();
        let dir = doc
            .path
            .as_deref()
            .and_then(|p| p.parent())
            .or(self.workspace.folder.as_deref())
            .unwrap_or(&home);
        let result = cx.prompt_for_new_path(dir, Some(&format!("{stem}.md")));
        cx.spawn_in(w, async move |view, cx| {
            if let Ok(Ok(Some(mut path))) = result.await {
                if path.extension().is_none() {
                    path.set_extension("md");
                }
                let _ = view.update_in(cx, |editor, w, cx| {
                    editor.write_file(id, path, close, w, cx)
                });
            }
        })
        .detach();
    }

    pub(crate) fn write_file(
        &mut self,
        id: Uuid,
        path: PathBuf,
        close: Option<bool>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(doc) = self.docs.iter_mut().find(|d| d.id == id) else {
            return;
        };
        if doc.saving {
            return;
        }
        doc.saving = true;
        let snapshot = FileSnapshot::from(&*doc);
        let version = snapshot.version;
        let task = cx.background_spawn(async move {
            let result = snapshot.save(&path);
            (path, result)
        });
        cx.spawn_in(w, async move |view, cx| {
            let (path, result) = task.await;
            let _ = view.update_in(cx, |editor, w, cx| {
                let Some(doc) = editor.docs.iter_mut().find(|d| d.id == id) else {
                    return;
                };
                doc.saving = false;
                let hash = match result {
                    Ok(hash) => hash,
                    Err(e) => {
                        let answer = w.prompt(
                            PromptLevel::Warning,
                            "未能保存文档",
                            Some(&e.to_string()),
                            &[
                                PromptButton::cancel("返回编辑"),
                                PromptButton::new("另存为…"),
                            ],
                            cx,
                        );
                        cx.spawn_in(w, async move |view, cx| {
                            if let Ok(1) = answer.await {
                                let _ = view.update_in(cx, |editor, w, cx| {
                                    editor.save_file(id, true, close, w, cx)
                                });
                            }
                        })
                        .detach();
                        return;
                    }
                };
                let moved = doc.path.as_ref() != Some(&path);
                doc.name = crate::workspace::name(&path);
                doc.path = Some(path.clone());
                doc.revision = Some(hash);
                doc.disk = crate::watch::Disk::Current;
                doc.saved = version;
                doc.drafted = None;
                if !doc.dirty()
                    && let Some(dir) = &editor.drafts
                    && let Err(e) = storage::discard(dir, id)
                {
                    warn(w, cx, "文件已保存，但旧草稿未能清除", &e.to_string());
                }
                if moved {
                    editor.watch_files(w, cx);
                    editor.prefs.visit(path.clone());
                    let ws = &mut editor.workspace;
                    if ws
                        .folder
                        .as_ref()
                        .is_some_and(|root| path.starts_with(root))
                        && !ws.paths.contains(&path)
                    {
                        let paths = std::sync::Arc::make_mut(&mut ws.paths);
                        paths.push(path);
                        paths.sort();
                        ws.refresh();
                    }
                    if editor.doc().id == id {
                        editor.page.invalidate(None);
                    }
                }
                editor.changed(w, cx);
                if let Some(all) = close
                    && (all || editor.doc().id == id)
                {
                    editor.close(all, w, cx);
                }
            });
        })
        .detach();
    }

    // One timer per editor. Continuous typing still produces a checkpoint
    // every interval. Only immutable Rope snapshots leave the UI thread.
    pub fn schedule_drafts(&mut self, w: &Window, cx: &mut Context<Self>) {
        if self.draft_pending {
            return;
        }
        let Some(dir) = self.drafts.as_ref() else {
            return;
        };
        if !self.docs.iter().any(needs_checkpoint) {
            return;
        }
        self.draft_pending = true;
        let dir = dir.clone();
        cx.spawn_in(w, async move |view, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(800))
                .await;
            let Ok(pending) = view.update(cx, |editor, _| {
                editor
                    .docs
                    .iter()
                    .filter(|doc| needs_checkpoint(doc))
                    .map(|d| {
                        (
                            d.id,
                            d.version,
                            d.path.clone(),
                            d.dirty().then(|| FileSnapshot::from(d)),
                        )
                    })
                    .collect::<Vec<_>>()
            }) else {
                return;
            };
            let done = cx
                .background_executor()
                .spawn(async move {
                    pending
                        .into_iter()
                        .map(|(id, version, path, snapshot)| {
                            let result = snapshot.map(|s| s.stage(&dir)).transpose();
                            (id, version, path, result)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = view.update_in(cx, |editor, w, cx| {
                editor.draft_pending = false;
                for (id, version, path, result) in done {
                    let Some(d) = editor
                        .docs
                        .iter_mut()
                        .find(|d| d.id == id && d.path == path)
                    else {
                        continue;
                    };
                    let result = result.and_then(|stage| {
                        match stage {
                            Some(stage) if d.dirty() => {
                                stage.commit()?;
                                d.drafted = Some(version);
                            }
                            None if !d.dirty() => {
                                storage::remove_checkpoint(editor.drafts.as_ref().unwrap(), id)?;
                                d.drafted = None;
                            }
                            _ => {}
                        }
                        Ok(())
                    });
                    if let Err(e) = result {
                        warn(w, cx, "无法保存恢复草稿，请手动保存文档", &e.to_string());
                        return;
                    }
                }
                editor.schedule_drafts(w, cx);
            });
        })
        .detach();
    }

    pub fn close(&mut self, all: bool, w: &mut Window, cx: &mut Context<Self>) {
        let id = self.doc().id;
        let mut dirty = Vec::new();
        for d in self.docs.iter().filter(|d| all || d.id == id) {
            if d.saving {
                warn(w, cx, "正在保存", "请在保存完成后关闭。");
                return;
            }
            if d.dirty() {
                dirty.push(d.id)
            }
        }
        if dirty.is_empty() {
            if let Some(dir) = &self.drafts {
                for d in self
                    .docs
                    .iter()
                    .filter(|d| (all || d.id == id) && (d.path.is_none() || d.drafted.is_some()))
                {
                    if let Err(e) = storage::discard(dir, d.id) {
                        warn(w, cx, "未能移除旧草稿", &e.to_string());
                        return;
                    }
                }
            }
            self.finish_close(all, w, cx);
            return;
        }
        let one = dirty.len() == 1;
        let mut choices = vec![
            PromptButton::ok("保留草稿"),
            PromptButton::cancel("取消"),
            PromptButton::new("放弃更改"),
        ];
        if one {
            choices.push(PromptButton::new("保存"))
        }
        let title = if all {
            "退出前如何处理未保存的文档？"
        } else {
            "关闭前如何处理这份文档？"
        };
        let answer = w.prompt(
            PromptLevel::Info,
            title,
            Some("保留的草稿会在下次启动时恢复，原文件保持不变。"),
            &choices,
            cx,
        );
        cx.spawn_in(w, async move |view, cx| {
            let Ok(choice) = answer.await else { return };
            let _ = view.update_in(cx, |editor, w, cx| {
                if choice == 1 {
                    return;
                }
                if choice == 3 {
                    editor.save_file(dirty[0], false, Some(all), w, cx);
                    return;
                }
                let Some(dir) = &editor.drafts else {
                    if choice == 2 {
                        editor.finish_close(all, w, cx)
                    } else {
                        warn(w, cx, "无法保留草稿", "请先将文档保存到文件。")
                    }
                    return;
                };
                for d in editor.docs.iter().filter(|d| all || d.id == id) {
                    let result = if choice == 0 && d.dirty() {
                        FileSnapshot::from(d).stage(dir).and_then(|s| s.commit())
                    } else {
                        storage::discard(dir, d.id)
                    };
                    if let Err(e) = result {
                        warn(w, cx, "草稿处理失败，文档仍保持打开", &e.to_string());
                        return;
                    }
                }
                editor.finish_close(all, w, cx);
            });
        })
        .detach();
    }
}

fn needs_checkpoint(doc: &Document) -> bool {
    doc.marked.is_none()
        && if doc.dirty() {
            doc.drafted != Some(doc.version)
        } else {
            doc.drafted.is_some()
        }
}
