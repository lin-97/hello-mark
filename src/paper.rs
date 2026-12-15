//! Build a self-contained document from a snapshot, never the visible rows.
use crate::{
    highlight::{Syntax, TOKENS},
    pictures,
};
use base64::prelude::*;
use image::ImageFormat;
use pulldown_cmark::{CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd, html};
use pulldown_cmark_escape::escape_html;
use std::{
    collections::HashSet,
    fmt::Write,
    fs,
    io::{self, Cursor},
    path::Path,
};

fn escape(out: &mut String, text: &str) {
    escape_html(out, text).unwrap();
}

fn image_data(url: &str, root: Option<&Path>) -> io::Result<Option<String>> {
    let mut bytes = if let Some((kind, data)) = url
        .strip_prefix("data:image/")
        .and_then(|s| s.split_once(";base64,"))
    {
        if !matches!(kind, "png" | "jpeg" | "gif" | "webp" | "bmp" | "tiff") {
            return Ok(None);
        }
        BASE64_STANDARD.decode(data).map_err(io::Error::other)?
    } else {
        let Some(relative) = pictures::local_path(url) else {
            return Ok(None);
        };
        if relative.is_absolute() {
            return Ok(None);
        }
        let root = root.ok_or_else(|| io::Error::other("请先保存文档以定位图片。"))?;
        // Export only files within the note's attachment scope.
        let path = root
            .join(relative)
            .canonicalize()
            .map_err(|e| io::Error::new(e.kind(), format!("无法读取图片 {url}，{e}")))?;
        if !path.starts_with(root) {
            return Ok(None);
        }
        fs::read(path)?
    };
    let mut format = image::guess_format(&bytes).map_err(io::Error::other)?;
    match format {
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::Gif | ImageFormat::WebP => {}
        ImageFormat::Tiff | ImageFormat::Bmp => {
            let image =
                image::load_from_memory_with_format(&bytes, format).map_err(io::Error::other)?;
            bytes.clear();
            format = ImageFormat::Png;
            image
                .write_to(&mut Cursor::new(&mut bytes), format)
                .map_err(io::Error::other)?;
        }
        _ => return Ok(None),
    }
    let mut data = format!("data:{};base64,", format.to_mime_type());
    BASE64_STANDARD.encode_string(bytes, &mut data);
    Ok(Some(data))
}

fn code_block(syntax: &mut Syntax, kind: CodeBlockKind<'_>, text: &str) -> String {
    let mut block = String::from("<pre><code>");
    let spans = match kind {
        CodeBlockKind::Fenced(info) => info
            .split_whitespace()
            .next()
            .and_then(|lang| syntax.spans(lang, text)),
        CodeBlockKind::Indented => None,
    };
    if let Some(spans) = spans {
        let mut offset = 0;
        for (len, token) in spans {
            let part = &text[offset..offset + len];
            if let Some(i) = token {
                write!(block, "<span class=\"syntax-{}\">", TOKENS[i]).unwrap();
                escape(&mut block, part);
                block.push_str("</span>");
            } else {
                escape(&mut block, part);
            }
            offset += len;
        }
    } else {
        escape(&mut block, text);
    }
    block.push_str("</code></pre>\n");
    block
}

fn heading_id(title: &str, used: &mut HashSet<String>) -> String {
    let filtered: String = title
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || matches!(c, '-' | '_'))
        .collect();
    let mut base = filtered.split_whitespace().collect::<Vec<_>>().join("-");
    if base.is_empty() {
        base.push_str("section");
    }
    let mut id = base.clone();
    let mut n = 0;
    while !used.insert(id.clone()) {
        n += 1;
        id = format!("{base}-{n}");
    }
    id
}

pub fn render(title: &str, raw: &str, root: Option<&Path>) -> io::Result<String> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_FOOTNOTES;
    let mut input = Parser::new_ext(raw, options).into_offset_iter();
    let mut output = Vec::new();
    let mut syntax = Syntax::default();
    let mut used = HashSet::new();
    let mut toc = String::from("<nav>");
    let mut placeholders = vec![];
    let mut heading = 0;
    let mut images = vec![];
    // A new, untitled document may not have a draft directory yet.
    let root = root
        .filter(|r| r.exists())
        .map(Path::canonicalize)
        .transpose()?;

    while let Some((mut event, range)) = input.next() {
        match &mut event {
            Event::Start(Tag::Paragraph) if raw[range].trim().eq_ignore_ascii_case("[toc]") => {
                input
                    .by_ref()
                    .find(|(e, _)| matches!(e, Event::End(TagEnd::Paragraph)));
                placeholders.push(output.len());
                event = Event::Html("".into());
            }
            Event::Start(Tag::Heading { .. }) => heading = output.len(),
            Event::End(TagEnd::Heading(level)) => {
                let mut title = String::new();
                for item in &output[heading + 1..] {
                    if let Event::Text(t) | Event::Code(t) = item {
                        title.push_str(t);
                    }
                }
                let anchor = heading_id(&title, &mut used);
                write!(toc, "<a href=\"#{}\" class=\"{}\">", anchor, level).unwrap();
                escape(&mut toc, &title);
                toc.push_str("</a>");
                if let Event::Start(Tag::Heading { id, .. }) = &mut output[heading] {
                    *id = Some(anchor.into());
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let mut code = String::new();
                for (e, _) in input.by_ref() {
                    match e {
                        Event::Text(t) => code.push_str(&t),
                        Event::End(TagEnd::CodeBlock) => break,
                        _ => {}
                    }
                }
                event = Event::Html(code_block(&mut syntax, kind.clone(), &code).into());
            }
            Event::Start(Tag::Image { dest_url, .. }) => {
                let data = image_data(dest_url, root.as_deref())?;
                images.push(data.is_some());
                if let Some(data) = data {
                    *dest_url = data.into();
                } else {
                    // Leave the alt text visible without requesting a remote resource.
                    event = Event::Text("[".into());
                }
            }
            Event::End(TagEnd::Image) if images.pop() == Some(false) => {
                event = Event::Text("]".into())
            }
            Event::Start(Tag::Link {
                dest_url,
                link_type,
                ..
            }) => {
                let lower = dest_url.to_ascii_lowercase();
                if *link_type != LinkType::Email
                    && !["http://", "https://", "mailto:", "#"]
                        .iter()
                        .any(|prefix| lower.starts_with(prefix))
                {
                    *dest_url = "#".into();
                }
            }
            Event::TaskListMarker(done) => {
                let mark = if *done { "☑" } else { "☐" };
                event = Event::Html(format!("<span class=\"task\">{mark}</span> ").into());
            }
            Event::Html(t) | Event::InlineHtml(t) => event = Event::Text(t.clone()),
            _ => {}
        }
        output.push(event);
    }
    toc.push_str("</nav>");
    for at in placeholders {
        output[at] = Event::Html(toc.clone().into());
    }
    let mut result = String::from(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'"><title>"#,
    );
    escape(&mut result, title);
    result.push_str("</title><style>");
    result.push_str(include_str!("paper.css"));
    result.push_str("</style></head><body><article>");
    html::push_html(&mut result, output.into_iter());
    result.push_str("</article></body></html>");
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    const PNG: &[u8] = include_bytes!("../assets/mark.png");

    #[test]
    fn outline_tables_code_and_tasks_survive_export() {
        let raw = "# 记录\n\n[TOC]\n\n## **节** 选\n\n## 节 选\n\n|a|b|\n|-|-|\n|内容|2|\n\n- [x] 完成\n\n```js\nconst a = '<b>';\n```\n\n文末";
        let html = render("记录", raw, None).unwrap();
        assert!(html.contains("href=\"#节-选\""));
        assert!(html.contains("<h2 id=\"节-选-1\">"));
        assert!(html.contains("href=\"#节-选-1\""));
        assert!(html.contains("<td>内容</td>"));
        assert!(html.contains("☑</span> 完成"));
        assert!(html.contains("class=\"syntax-keyword\">const</span>"));
        assert!(html.contains("&lt;b&gt;"));
        assert!(html.contains("文末"));
    }

    #[test]
    fn html_and_links_cannot_execute_code_or_download_remote_images() {
        let text = "<script>alert(1)</script>\n\n[链接](javascript:bad)\n\n![图示](https://example.org/a.png)\n\n[官网](https://example.com)\n\n<iframe src=\"file:///test\"></iframe>";
        let html = render("</title><script>", text, None).unwrap();
        for bad in ["<script>", "<iframe", "javascript:", "example.org"] {
            assert!(!html.contains(bad), "{bad}");
        }
        assert!(html.contains("https://example.com"));
        assert!(html.contains("[图示]"));
        assert!(html.contains("&lt;script&gt;"));
    }

    #[test]
    fn embeds_only_local_attachments_and_raster_data_and_preserves_tail() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("notes");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("图 片.png"), PNG).unwrap();
        fs::write(dir.path().join("outside.png"), PNG).unwrap();
        let inline = format!("data:image/png;base64,{}", BASE64_STANDARD.encode(PNG));
        let markdown = format!(
            "![第一幅](图%20片.png) ![第二幅]({inline}) ![不导出](../outside.png)\n\n最后一段"
        );
        let html = render("测试", &markdown, Some(&root)).unwrap();
        assert_eq!(html.matches("<img ").count(), 2);
        assert_eq!(html.matches(&inline).count(), 2);
        assert!(html.contains("alt=\"第一幅\""));
        assert!(html.contains("[不导出]"));
        assert!(html.contains("最后一段"));
        assert!(render("例", "![错误](missing.png)", Some(&root)).is_err());
    }
}
