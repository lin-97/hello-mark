use crate::{Editor, document::Document, storage};
use base64::prelude::*;
use gpui::{App, AppContext, ClipboardEntry, ClipboardItem, Context, PromptLevel, Window};
use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, Options, Parser, Tag};
use ropey::Rope;
use std::{
    collections::HashSet,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
    sync::OnceLock,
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

// GPUI runs embedded image loads on its background executor and caches them by URL.
// The default GPUI client does not implement HTTP. Reuse our native TLS configuration.
pub struct Assets;

impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        if let Some(data) = inline_data(path) {
            return Ok(Some(BASE64_STANDARD.decode(data)?.into()));
        }
        if path.starts_with("https://") || path.starts_with("http://") {
            static CLIENT: OnceLock<ureq::Agent> = OnceLock::new();
            let bytes = CLIENT
                .get_or_init(|| crate::http_agent(12))
                .get(path)
                .header("Accept", "image/*")
                .call()?
                .body_mut()
                .with_config()
                .limit(32 * 1024 * 1024)
                .read_to_vec()?;
            extension(&bytes)?;
            return Ok(Some(bytes.into()));
        }
        crate::Icons.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        crate::Icons.list(path)
    }
}

pub fn inline_data(src: &str) -> Option<&str> {
    let (kind, data) = src.strip_prefix("data:image/")?.split_once(";base64,")?;
    matches!(kind, "png" | "jpeg" | "gif" | "webp" | "bmp" | "tiff").then_some(data)
}

pub fn resolve(doc: &Document, src: &str, network_images: bool) -> Option<gpui::Resource> {
    if src.starts_with("//") || src.contains("://") {
        if !network_images {
            return None;
        }
        let mut url = if src.starts_with("//") {
            url::Url::parse(&format!("https:{src}")).ok()?
        } else {
            url::Url::parse(src).ok()?
        };
        if !matches!(url.scheme(), "https" | "http")
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return None;
        }
        url.set_fragment(None);
        return Some(gpui::Resource::Embedded(url.as_str().to_owned().into()));
    }
    if inline_data(src).is_some() {
        return Some(gpui::Resource::Embedded(src.to_owned().into()));
    }
    let path = local_path(src)?;
    if path.is_absolute() {
        return Some(path.into());
    }
    let root = base(doc.path.as_deref(), doc.id, storage::draft_dir().as_deref())?;
    Some(root.join(path).into())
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

fn inline(bytes: &[u8]) -> io::Result<String> {
    extension(bytes)?;
    let mime = image::guess_format(bytes)
        .map_err(io::Error::other)?
        .to_mime_type();
    Ok(format!(
        "![图片](data:{mime};base64,{})",
        BASE64_STANDARD.encode(bytes)
    ))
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
            || (untitled
                && !dest_url.starts_with("assets/hellomark-")
                && !from.join(&path).is_file())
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
        let embed = d.path.is_none() && !self.prefs.save_images;
        let task = cx.background_spawn(async move {
            let link = |bytes: &[u8]| {
                if embed {
                    inline(bytes)
                } else {
                    store(&folder, bytes)
                }
            };
            let mut links = vec![];
            for entry in item.into_entries() {
                match entry {
                    ClipboardEntry::Image(image) => links.push(link(image.bytes())?),
                    ClipboardEntry::ExternalPaths(paths) => {
                        for path in paths.0.iter().filter(|p| supported(p)) {
                            links.push(link(&fs::read(path)?)?);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_images_are_opt_out_and_not_local_files() {
        let d = Document::new("test.md".into(), None, "");
        let url = "https://example.org/image?id=1&v=2#photo";
        assert!(local_path(url).is_none());
        assert!(resolve(&d, url, false).is_none());
        assert!(resolve(&d, "file:///tmp/image.png", true).is_none());
        for src in [
            url,
            "//example.org/image?id=1&v=2",
            "HTTPS://example.org/image?id=1&v=2",
        ] {
            let Some(gpui::Resource::Embedded(name)) = resolve(&d, src, true) else {
                panic!()
            };
            assert_eq!(name.as_ref(), "https://example.org/image?id=1&v=2");
        }
    }
}
