use serde::Serialize;
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
};
use tempfile::NamedTempFile;

pub fn is_markdown(path: &Path) -> bool {
    let ext = path.extension().unwrap_or_default().to_string_lossy();
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "markdown" | "mdown"
    )
}

#[derive(Serialize)]
pub struct Document {
    pub text: String,
    pub revision: String,
}

pub fn read(path: &Path, known: Option<&str>) -> Result<Option<Document>, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let revision = fingerprint(text.as_bytes());
    Ok((known != Some(&revision)).then_some(Document { text, revision }))
}

fn fingerprint(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

pub fn save(path: &Path, text: &str, expected: Option<&str>) -> Result<String, String> {
    if let Some(revision) = expected {
        let current = fs::read(path).map_err(|e| e.to_string())?;
        if fingerprint(&current) != revision {
            return Err("EXTERNAL_CHANGE".into());
        }
    }
    let parent = path.parent().ok_or("文件路径无效")?;
    let mut tmp = NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    if path.exists() {
        let permissions = path.metadata().map_err(|e| e.to_string())?.permissions();
        if permissions.readonly() {
            return Err("文件为只读，请另存为副本".into());
        }
        tmp.as_file()
            .set_permissions(permissions)
            .map_err(|e| e.to_string())?;
    }
    tmp.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    tmp.as_file().sync_all().map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(fingerprint(text.as_bytes()))
}

#[derive(Serialize)]
pub struct Entry {
    id: String,
    name: String,
    directory: bool,
}

pub fn list(dir: &Path) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let item = item.map_err(|e| e.to_string())?;
        let name = item.file_name().to_string_lossy().into_owned();
        let kind = item.file_type().map_err(|e| e.to_string())?;
        if name.starts_with('.') || name == "node_modules" || name == "target" {
            continue;
        }
        if kind.is_dir() || (kind.is_file() && is_markdown(&item.path())) {
            entries.push(Entry {
                id: item.path().to_string_lossy().into_owned(),
                name,
                directory: kind.is_dir(),
            });
        }
    }
    entries.sort_by(|a, b| {
        b.directory
            .cmp(&a.directory)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(entries)
}

#[derive(Serialize)]
pub struct Match {
    id: String,
    line: usize,
    excerpt: String,
}

pub fn search(
    dir: &Path,
    query: &str,
    allowed: impl Fn(&Path) -> bool,
) -> Result<Vec<Match>, String> {
    let mut hits = Vec::new();
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Ok(hits);
    }
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        for entry in list(&folder)? {
            let path = Path::new(&entry.id);
            if !allowed(path) {
                continue;
            }
            if entry.directory {
                pending.push(path.to_owned());
                continue;
            }
            let Ok(file) = fs::File::open(path) else {
                continue;
            };
            for (index, line) in BufReader::new(file).lines().enumerate() {
                let Ok(line) = line else { break };
                let lower = line.to_lowercase();
                if let Some(pos) = lower.find(&needle) {
                    let start = lower[..pos].chars().count().saturating_sub(32);
                    hits.push(Match {
                        id: entry.id.clone(),
                        line: index + 1,
                        excerpt: line.chars().skip(start).take(140).collect(),
                    });
                    if hits.len() == 100 {
                        return Ok(hits);
                    }
                }
            }
        }
    }
    Ok(hits)
}

pub fn html(text: &str) -> String {
    let mut opts = comrak::Options::default();
    opts.extension.strikethrough = true;
    opts.extension.table = true;
    opts.extension.tasklist = true;
    opts.extension.autolink = true;
    opts.extension.footnotes = true;
    opts.render.escape = true;
    let body = comrak::markdown_to_html(text, &opts);
    format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>HelloMark</title>
<style>body{{max-width:760px;margin:48px auto;padding:0 24px;font:17px/1.75 system-ui;color:#202020}}img{{max-width:100%}}pre,code,th{{background:#f6f6f6}}pre{{padding:16px;overflow:auto}}table{{width:100%;border-collapse:collapse}}td,th{{text-align:left;padding:6px 12px;border:1px solid #ddd}}a{{color:inherit}}</style></head><body>{body}</body></html>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_utf8_and_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("文稿.md");
        let initial = "\u{feff}# 标题\r\n\r\n🙂\r\n";
        let revision = save(&path, initial, None).unwrap();
        assert_eq!(read(&path, None).unwrap().unwrap().text, initial);
        assert!(read(&path, Some(&revision)).unwrap().is_none());
        let new = save(&path, "edited", Some(&revision)).unwrap();
        assert_ne!(new, revision);
        assert_eq!(
            save(&path, "stale", Some(&revision)).unwrap_err(),
            "EXTERNAL_CHANGE"
        );
        assert_eq!(
            read(&path, Some(&revision)).unwrap().unwrap().text,
            "edited"
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn lists_only_markdown_and_directories() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("docs")).unwrap();
        for name in ["notes.MD", "empty.markdown", ".hidden.md", "raw.txt"] {
            fs::write(dir.path().join(name), "").unwrap();
        }
        let items = list(dir.path()).unwrap();
        assert_eq!(items.len(), 3);
        assert!(items[0].directory);
    }

    #[test]
    fn searches_nested_markdown_with_line_numbers_and_scope() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir(root.join("docs")).unwrap();
        fs::write(root.join("docs/笔记.MD"), "标题\r\n🙂 Hello 编辑器\r\n").unwrap();
        for name in ["ignored.txt", ".hidden.md", "private.md"] {
            fs::write(root.join(name), "Hello 编辑器").unwrap();
        }
        let hits = search(root, "HELLO 编辑", |p| !p.ends_with("private.md")).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 2);
        assert_eq!(hits[0].excerpt, "🙂 Hello 编辑器");
        fs::write(root.join("many.md"), "hello\n".repeat(150)).unwrap();
        assert_eq!(search(root, "hello", |_| true).unwrap().len(), 100);
    }

    #[test]
    fn exports_gfm_without_executing_html() {
        let page = html("|a|b|\n|-|-|\n|1|2|\n\n<script>alert(1)</script>");
        assert!(page.contains("<title>HelloMark</title>"));
        assert!(page.contains("<table>"));
        assert!(!page.contains("<script>"));
    }
}
