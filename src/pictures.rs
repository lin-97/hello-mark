use crate::{Editor, document::Document, storage};
use gpui::{App, AppContext, ClipboardEntry, ClipboardItem, Context, PromptLevel, Window};
use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, Options, Parser, Tag};
use ropey::Rope;
use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

pub fn base(path: Option<&Path>, id: Uuid, drafts: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = path {
        Some(path.parent()?.to_owned())
    } else {
        Some(drafts?.join(id.to_string()))
    }
}

pub(crate) fn local_path(url: &str) -> Option<PathBuf> {
    let path = url.split(['?', '#']).next()?;
    if path.is_empty()
        || path.starts_with("//")
        || path.contains("://")
        || path.starts_with("data:")
    {
        return None;
    }
    let local = PathBuf::from(percent_decode_str(path).decode_utf8().ok()?.as_ref());
    supported(&local).then_some(local)
}
fn supported(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "tiff" | "tif"
        )
    })
}

pub fn resolve(doc: &Document, src: &str) -> Option<PathBuf> {
    let path = local_path(src)?;
    if path.is_absolute() {
        return Some(path);
    }
    let root = base(doc.path.as_deref(), doc.id, storage::draft_dir().as_deref())?;
    Some(root.join(path))
}

fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.try_exists()? {
        if fs::read(path)? == bytes {
            return Ok(());
        }
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("已有不同内容的同名图片，未覆盖 {}", path.display()),
        ));
    }
    let folder = path.parent().unwrap();
    fs::create_dir_all(folder)?;
    let mut tmp = NamedTempFile::new_in(folder)?;
    tmp.write_all(bytes)?;
    tmp.persist_noclobber(path)?;
    Ok(())
}

fn extension(bytes: &[u8]) -> io::Result<&'static str> {
    use image::ImageFormat::*;
    match image::guess_format(bytes) {
        Ok(Png) => Ok("png"),
        Ok(Jpeg) => Ok("jpg"),
        Ok(Gif) => Ok("gif"),
        Ok(WebP) => Ok("webp"),
        Ok(Bmp) => Ok("bmp"),
        Ok(Tiff) => Ok("tiff"),
        _ => Err(io::Error::other("不支持的图片格式")),
    }
}

pub fn store(folder: &Path, bytes: &[u8]) -> io::Result<String> {
    let ext = extension(bytes)?;
    let hash = blake3::hash(bytes).to_hex();
    let link = format!("assets/hellomark-{}.{ext}", &hash[..24]);
    put(&folder.join(&link), bytes)?;
    Ok(format!("![图片]({link})"))
}

/// Parse Markdown only when moving a document. Preserve link spelling,
/// escapes and titles, and never copy examples inside code fences.
pub fn copy_references(text: &Rope, from: &Path, to: &Path, untitled: bool) -> io::Result<()> {
    let raw = text.to_string();
    if !raw.contains("![") {
        return Ok(());
    }
    let mut copied = HashSet::new();
    for event in Parser::new_ext(&raw, Options::ENABLE_TABLES) {
        let Event::Start(Tag::Image { dest_url, .. }) = event else {
            continue;
        };
        let Some(path) = local_path(&dest_url) else {
            continue;
        };
        if path.is_absolute()
            || (untitled && !dest_url.starts_with("assets/hellomark-"))
            || !copied.insert(path.clone())
        {
            continue;
        }
        let src = from.join(&path);
        let dst = to.join(&path);
        if dst.exists() && dst.canonicalize()? == src.canonicalize()? {
            continue;
        }
        if path
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err(io::Error::other(format!(
                "图片位于文档目录之外，请调整链接后再另存为：{dest_url}"
            )));
        }
        let bytes = fs::read(&src).map_err(|e| {
            io::Error::new(e.kind(), format!("无法读取图片 {}，{e}", src.display()))
        })?;
        extension(&bytes)?;
        put(&dst, &bytes)?;
    }
    Ok(())
}

fn error(w: &mut Window, cx: &mut App, detail: &str) {
    drop(w.prompt(
        PromptLevel::Warning,
        "无法粘贴图片",
        Some(detail),
        &["好"],
        cx,
    ));
}

impl Editor {
    pub fn paste_item(
        &mut self,
        item: ClipboardItem,
        plain: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let d = &mut self.docs[self.active];
        let has_image = !plain
            && item.entries().iter().any(|entry| match entry {
                ClipboardEntry::Image(_) => true,
                ClipboardEntry::ExternalPaths(paths) => paths.0.iter().any(|p| supported(p)),
                _ => false,
            });
        if !has_image {
            if let Some(text) = item.text() {
                self.page.invalidate(d.paste_text(&text, plain));
                self.changed(w, cx);
            }
            return;
        }
        let id = d.id;
        let Some(folder) = base(d.path.as_deref(), id, self.drafts.as_deref()) else {
            error(w, cx, "没有可用的附件目录");
            return;
        };
        let range = d.selection.range();
        let version = d.version;
        let separator = if d.kind(d.row()).table() {
            " "
        } else {
            d.eol(d.row())
        };
        let task = cx.background_spawn(async move {
            let mut links = vec![];
            for entry in item.into_entries() {
                match entry {
                    ClipboardEntry::Image(image) => links.push(store(&folder, image.bytes())?),
                    ClipboardEntry::ExternalPaths(paths) => {
                        for path in paths.0.iter().filter(|p| supported(p)) {
                            links.push(store(&folder, &fs::read(path)?)?);
                        }
                    }
                    _ => {}
                }
            }
            Ok::<_, io::Error>((folder, links.join(separator)))
        });
        cx.spawn_in(w, async move |view, cx| {
            let result = task.await;
            let _ = view.update_in(cx, |editor, w, cx| {
                let Some(d) = editor.docs.iter_mut().find(|d| d.id == id) else {
                    return;
                };
                let (folder, links) = match result {
                    Ok(data) => data,
                    Err(e) => {
                        error(w, cx, &e.to_string());
                        return;
                    }
                };
                if base(d.path.as_deref(), id, editor.drafts.as_deref()) != Some(folder) {
                    error(w, cx, "文档保存位置已更改，请重新粘贴。");
                    return;
                }
                let at = if d.version == version {
                    range
                } else {
                    d.selection.head..d.selection.head
                };
                let local = d.replace(at, &links);
                if editor.doc().id == id {
                    editor.page.invalidate(local);
                }
                editor.changed(w, cx);
            });
        })
        .detach();
    }
}
