//! A user-selected export from the 1.x WebView. No access to the live IndexedDB.
use crate::{
    Editor, Preferences, Theme, document::Document, pictures, storage::FileSnapshot,
    workspace::Typography,
};
use gpui::{AppContext, Context, PromptButton, PromptLevel, Window};
use serde::Deserialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
pub struct Backup {
    schema: String,
    draft: Option<Draft>,
    prefs: LegacyPrefs,
    recent: Vec<PathBuf>,
    stars: Vec<PathBuf>,
    automatic: bool,
}

#[derive(Deserialize)]
struct Draft {
    id: String,
    raw: String,
}

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct LegacyPrefs {
    theme: Theme,
    size: f32,
    leading: f32,
    width: f32,
    save_images: bool,
}

impl Default for LegacyPrefs {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            size: 15.,
            leading: 1.75,
            width: 760.,
            save_images: true,
        }
    }
}

pub struct Imported {
    prefs: LegacyPrefs,
    recent: Vec<PathBuf>,
    stars: Vec<PathBuf>,
    automatic: bool,
    draft: Option<(Document, String)>,
    image_warning: Option<String>,
}

impl Backup {
    pub fn read(path: &Path) -> io::Result<Self> {
        let data: Backup = serde_json::from_slice(&fs::read(path)?)?;
        let p = &data.prefs;
        if data.schema != "hellomark/1"
            || !(14.0..=24.).contains(&p.size)
            || !(560.0..=960.).contains(&p.width)
            || !(1.4..=2.2).contains(&p.leading)
        {
            return Err(io::Error::other(
                "请使用 HelloMark 1.x 导出助手生成的 JSON 文件。",
            ));
        }
        Ok(data)
    }

    fn summary(&self) -> String {
        let note = match &self.draft {
            Some(d) if Path::new(&d.id).is_absolute() => format!(
                "将草稿作为副本恢复，并从原文档目录复制引用的图片。原文件保持不变。\n{}",
                d.id
            ),
            Some(_) => "将恢复一份独立的未命名草稿。".into(),
            None => "备份里没有草稿。".into(),
        };
        format!("{note}\n全部导入会合并最近文件和收藏，采用备份中的主题、排版、图片和更新设置。")
    }

    // Runs on the background executor after the user confirms the import.
    pub fn prepare(self, dir: Option<&Path>, previous: Option<&str>) -> io::Result<Imported> {
        let mut out = Imported {
            prefs: self.prefs,
            recent: self.recent,
            stars: self.stars,
            automatic: self.automatic,
            draft: None,
            image_warning: None,
        };
        let Some(draft) = self.draft else {
            return Ok(out);
        };
        let mut hash = blake3::Hasher::new();
        hash.update(draft.id.as_bytes())
            .update(&[0])
            .update(draft.raw.as_bytes());
        let fingerprint = hash.finalize().to_hex().to_string();
        if Some(fingerprint.as_str()) == previous {
            return Ok(out);
        }
        let dir = dir.ok_or_else(|| io::Error::other("没有可用的草稿目录。"))?;
        let origin = Path::new(&draft.id);
        let title = if origin.is_absolute() {
            format!(
                "{} · 1.x 副本",
                origin.file_stem().unwrap_or_default().to_string_lossy()
            )
        } else {
            "未命名 · 1.x".into()
        };
        // A migrated document must take the Save As path even after a restart.
        let mut doc = Document::new(title, None, &draft.raw);
        doc.saved = u64::MAX;
        let stage = FileSnapshot::from(&doc).stage(dir)?;
        if origin.is_absolute()
            && let Some(folder) = origin.parent()
            && let Err(error) =
                pictures::copy_references(&doc.text, folder, &dir.join(doc.id.to_string()), false)
        {
            out.image_warning = Some(error.to_string());
        }
        stage.commit()?;
        doc.drafted = Some(doc.version);
        out.draft = Some((doc, fingerprint));
        Ok(out)
    }
}

fn merge_paths(target: &mut Vec<PathBuf>, incoming: Vec<PathBuf>) {
    for path in incoming {
        if path.is_absolute() && !target.contains(&path) {
            target.push(path);
        }
    }
}

impl Imported {
    pub(crate) fn apply(self, prefs: &mut Preferences, include_settings: bool) -> Option<Document> {
        if include_settings {
            prefs.theme = self.prefs.theme;
            prefs.typography = Typography {
                size: self.prefs.size,
                width: self.prefs.width,
                leading: self.prefs.leading,
                ..prefs.typography
            };
            prefs.save_images = self.prefs.save_images;
            prefs.automatic = self.automatic;
            merge_paths(&mut prefs.recent, self.recent);
            merge_paths(&mut prefs.favorites, self.stars);
        }
        self.draft.map(|(doc, hash)| {
            prefs.imported_draft = Some(hash);
            doc
        })
    }
}

fn warn(w: &mut Window, cx: &mut Context<Editor>, title: &str, detail: &str) {
    drop(w.prompt(PromptLevel::Warning, title, Some(detail), &["好"], cx));
}

impl Editor {
    fn accept_import(
        &mut self,
        mut data: Imported,
        include_settings: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let warning = data.image_warning.take();
        if let Some(doc) = data.apply(&mut self.prefs, include_settings) {
            self.open_document(doc);
        }
        self.changed(w, cx);
        if let Err(error) = self.prefs.persist() {
            warn(w, cx, "设置未能写入磁盘", &error.to_string());
        } else if let Some(message) = warning {
            warn(w, cx, "草稿已恢复，部分图片未能复制", &message);
        } else {
            drop(w.prompt(
                PromptLevel::Info,
                "已导入 1.x 数据",
                Some(if include_settings {
                    "已有的同一份草稿不会重复打开。"
                } else {
                    "已恢复独立草稿副本，保留当前设置、最近文件和收藏。"
                }),
                &["好"],
                cx,
            ));
        }
    }

    pub fn import_backup(&mut self, w: &Window, cx: &mut Context<Self>) {
        self.popup = None;
        cx.notify();
        let pick = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择 1.x 备份".into()),
        });
        cx.spawn_in(w, async move |view, cx| {
            let Ok(Ok(Some(paths))) = pick.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let result = cx
                .background_executor()
                .spawn(async move { Backup::read(&path) })
                .await;
            let backup = match result {
                Ok(data) => data,
                Err(e) => {
                    let _ = view.update_in(cx, |_, w, cx| {
                        warn(w, cx, "无法读取 1.x 备份", &e.to_string())
                    });
                    return;
                }
            };
            let has_draft = backup.draft.is_some();
            let Ok(answer) = view.update_in(cx, |_, w, cx| {
                let mut buttons = vec![PromptButton::new("全部导入")];
                if has_draft {
                    buttons.push(PromptButton::new("仅恢复草稿副本"));
                }
                buttons.push(PromptButton::cancel("取消"));
                w.prompt(
                    PromptLevel::Info,
                    "导入 1.x 数据？",
                    Some(&backup.summary()),
                    &buttons,
                    cx,
                )
            }) else {
                return;
            };
            let include_settings = match answer.await {
                Ok(0) => true,
                Ok(1) if has_draft => false,
                _ => return,
            };
            let Ok(task) = view.update_in(cx, |editor, _, cx| {
                let dir = editor.drafts.clone();
                // An explicit copy also lets the user recover a draft they discarded.
                let previous = if include_settings {
                    editor.prefs.imported_draft.clone()
                } else {
                    None
                };
                cx.background_spawn(
                    async move { backup.prepare(dir.as_deref(), previous.as_deref()) },
                )
            }) else {
                return;
            };
            let result = task.await;
            let _ = view.update_in(cx, |editor, w, cx| match result {
                Ok(data) => editor.accept_import(data, include_settings, w, cx),
                Err(e) => warn(w, cx, "未能导入 1.x 数据", &e.to_string()),
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage;

    #[test]
    fn named_draft_is_an_independent_copy_with_attachments() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path();
        let origin = folder.join("旧文件.md");
        let backup = folder.join("backup.json");
        let drafts = folder.join("drafts");
        let png = include_bytes!("../assets/mark.png");
        fs::create_dir(folder.join("assets")).unwrap();
        fs::write(folder.join("assets/image-one.png"), png).unwrap();
        fs::write(&origin, "磁盘已有新内容").unwrap();
        let raw = "\u{feff}原文🎉\r\n![图片](assets/image-one.png)\n编辑中\r";
        let bytes = serde_json::to_vec(&serde_json::json!({
            "schema":"hellomark/1", "draft":{"id":origin,"raw":raw},
            "prefs":{"theme":"dark","leading":1.8,"size":18,"width":640,"saveImages":false},
            "recent":[origin,origin,"guide:readme"], "stars":[origin], "automatic":true,
        }))
        .unwrap();
        fs::write(&backup, &bytes).unwrap();
        let mut prefs = Preferences::default();
        prefs.recent.push(folder.join("当前.md"));
        let load = |prev: Option<&str>| {
            Backup::read(&backup)
                .unwrap()
                .prepare(Some(&drafts), prev)
                .unwrap()
        };
        let data = load(None);
        assert!(data.image_warning.is_none());
        let doc = data.apply(&mut prefs, true).unwrap();
        assert!(doc.dirty() && doc.path.is_none() && doc.bom);
        assert_eq!(prefs.recent.len(), 2);
        assert_eq!(prefs.favorites, vec![origin.clone()]);
        assert!(prefs.automatic && prefs.theme == Theme::Dark && !prefs.save_images);
        assert_eq!(prefs.typography.leading, 1.8);
        assert!(load(prefs.imported_draft.as_deref()).draft.is_none());
        let mut restored = storage::restore(&drafts);
        assert_eq!(restored.len(), 1);
        let restored = restored.pop().unwrap();
        assert!(restored.path.is_none() && restored.dirty());
        assert!(restored.write_copy(&origin).is_err());
        assert_eq!(fs::read_to_string(&origin).unwrap(), "磁盘已有新内容");
        assert_eq!(fs::read(&backup).unwrap(), bytes);
        assert_eq!(
            fs::read(drafts.join(doc.id.to_string()).join("assets/image-one.png")).unwrap(),
            png
        );
        assert_eq!(restored.text.to_string(), &raw[3..]);
    }

    #[test]
    fn draft_only_import_keeps_preview_settings_and_lists() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("old.json");
        fs::write(&file,r#"{"schema":"hellomark/1","draft":{"id":"new:test","raw":"草稿 🌏"},"prefs":{"theme":"dark","size":23,"saveImages":false},"recent":[],"stars":[],"automatic":true}"#).unwrap();
        let mut prefs = Preferences::default();
        prefs.recent.push(temp.path().join("当前.md"));
        let old = prefs.clone();
        let import = || {
            Backup::read(&file)
                .unwrap()
                .prepare(Some(temp.path()), None)
                .unwrap()
        };
        let doc = import().apply(&mut prefs, false).unwrap();
        assert_eq!(doc.text, "草稿 🌏");
        assert!(doc.dirty() && doc.path.is_none());
        assert!(prefs.typography == old.typography && prefs.theme == old.theme);
        assert!(prefs.save_images && !prefs.automatic);
        assert_eq!(prefs.recent, old.recent);
        assert_eq!(prefs.favorites, old.favorites);
        storage::discard(temp.path(), doc.id).unwrap();
        let restored = import().apply(&mut prefs, false).unwrap();
        assert_eq!(restored.text, doc.text);
    }

    #[test]
    fn previous_preview_preferences_and_settings_only_export() {
        let mut prefs: Preferences =
            serde_json::from_str(r#"{"theme":"Dark","favorites":[],"recent":[]}"#).unwrap();
        assert!(prefs.theme == Theme::Dark && prefs.save_images && !prefs.automatic);
        assert!(prefs.sidebar && prefs.show_outline);
        prefs.sidebar = false;
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("settings.json");
        fs::write(&path,r#"{"schema":"hellomark/1","draft":null,"prefs":{"theme":"light"},"recent":[],"stars":[],"automatic":false}"#).unwrap();
        assert!(
            Backup::read(&path)
                .unwrap()
                .prepare(None, None)
                .unwrap()
                .apply(&mut prefs, true)
                .is_none()
        );
        assert!(prefs.theme == Theme::Light && prefs.save_images && !prefs.automatic);
        assert!(!prefs.sidebar && prefs.show_outline);
        assert_eq!(prefs.typography.size, 15.);
        fs::write(
            &path,
            r#"{"schema":"other","prefs":{},"recent":[],"stars":[],"automatic":false}"#,
        )
        .unwrap();
        assert!(Backup::read(&path).is_err());
    }
}
