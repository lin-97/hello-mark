use crate::{Command, Editor, paper, pictures};
use gpui::{AppContext, Context, PromptLevel, Window};
use std::{
    io::{self, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub fn save_html(path: &Path, html: &str) -> io::Result<()> {
    let mut file = NamedTempFile::new_in(path.parent().unwrap())?;
    file.write_all(html.as_bytes())?;
    file.persist_noclobber(path)?;
    Ok(())
}

#[cfg(target_os = "macos")]
pub async fn save_pdf(path: &Path, html: &str) -> io::Result<()> {
    let dir = tempfile::tempdir_in(path.parent().unwrap())?;
    let temp = tempfile::TempPath::try_from_path(dir.path().join("output.pdf"))?;
    crate::print_macos::print(html, Some(&temp)).await?;
    temp.persist_noclobber(path)?;
    Ok(())
}

// The system browser handles print settings and PDF destinations on Windows
// and Linux. The preview is private to the session and is never uploaded.
#[cfg(any(not(target_os = "macos"), test))]
fn preview(html: &str, pdf: bool) -> io::Result<tempfile::TempPath> {
    let hint = if pdf {
        "选择「另存为 PDF」或 PDF 打印机"
    } else {
        "打印预览"
    };
    let nonce = uuid::Uuid::new_v4();
    let page = html
        .replacen("default-src 'none';", &format!("default-src 'none'; script-src 'nonce-{nonce}';"), 1)
        .replacen("</style>", "aside{text-align:center;padding:1em}@media print{aside{display:none}}</style>", 1)
        .replacen("<body>", &format!("<body><aside>{hint} · Ctrl+P</aside><script nonce=\"{nonce}\">window.addEventListener('load',()=>window.print())</script>"), 1);
    let mut temp = tempfile::Builder::new()
        .prefix("HelloMark-")
        .suffix(".html")
        .tempfile()?;
    temp.write_all(page.as_bytes())?;
    Ok(temp.into_temp_path())
}

impl Editor {
    pub fn output(&self, action: Command, w: &Window, cx: &mut Context<Self>) {
        let d = self.doc();
        let title = d.path.as_deref().and_then(Path::file_stem).map_or_else(
            || d.name.clone(),
            |name| name.to_string_lossy().into_owned(),
        );
        let text = d.text.clone();
        let root = pictures::base(d.path.as_deref(), d.id, self.drafts.as_deref());
        let extension = match action {
            Command::ExportHtml => Some("html"),
            #[cfg(target_os = "macos")]
            Command::ExportPdf => Some("pdf"),
            _ => None,
        };
        let chooser = extension.map(|ext| {
            let home = std::env::home_dir().unwrap_or_default();
            let dir = d
                .path
                .as_deref()
                .and_then(Path::parent)
                .or(self.workspace.folder.as_deref())
                .unwrap_or(&home);
            (
                ext,
                cx.prompt_for_new_path(dir, Some(&format!("{title}.{ext}"))),
            )
        });
        cx.spawn_in(w, async move |view, cx| {
            let path = if let Some((ext, chooser)) = chooser {
                let Ok(Ok(Some(mut path))) = chooser.await else {
                    return;
                };
                if !path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case(ext))
                {
                    path.set_extension(ext);
                }
                Some(path)
            } else {
                None
            };

            let prepared = cx
                .background_spawn(async move {
                    if let Some(target) = &path
                        && target.try_exists()?
                    {
                        return Err(io::Error::other("目标文件已存在，请选择新文件名。"));
                    }
                    let html = paper::render(&title, &text.to_string(), root.as_deref())?;
                    if action == Command::ExportHtml {
                        save_html(path.as_deref().unwrap(), &html)?;
                        return Ok(None);
                    }
                    Ok(Some((path, html)))
                })
                .await;
            let result = match prepared {
                Err(err) => Err(err),
                Ok(None) => return,
                #[cfg(target_os = "macos")]
                Ok(Some((Some(path), html))) => save_pdf(&path, &html).await,
                #[cfg(target_os = "macos")]
                Ok(Some((None, html))) => crate::print_macos::print(&html, None).await,
                #[cfg(not(target_os = "macos"))]
                Ok(Some((_, html))) => {
                    let file = cx
                        .background_spawn(
                            async move { preview(&html, action == Command::ExportPdf) },
                        )
                        .await;
                    file.map(|file| {
                        let _ = view.update(cx, |editor, cx| {
                            cx.open_with_system(&file);
                            editor.print_preview = Some(file);
                        });
                    })
                }
            };
            if let Err(err) = result {
                let _ = view.update_in(cx, |_, w, cx| {
                    drop(w.prompt(
                        PromptLevel::Warning,
                        "打印或导出失败",
                        Some(&err.to_string()),
                        &["好"],
                        cx,
                    ));
                });
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn export_does_not_replace_an_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("报告.html");
        save_html(&path, "原内容").unwrap();
        assert!(save_html(&path, "其他内容").is_err());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "原内容");
    }

    #[test]
    fn print_controls_are_only_in_the_ephemeral_preview() {
        let raw = "# 打印\n\n<script>bad()</script>";
        let html = paper::render("打印", raw, None).unwrap();
        let file = preview(&html, true).unwrap();
        let path = file.to_path_buf();
        let page = std::fs::read_to_string(&path).unwrap();
        assert_eq!(page.matches("<script").count(), 1);
        assert!(page.contains("window.print()"));
        assert!(page.contains("另存为 PDF"));
        assert!(!html.contains("<script"));
        drop(file);
        assert!(!path.exists());
    }
}
