use crate::{
    document::{Document, Selection},
    pictures,
};
use ropey::Rope;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use uuid::Uuid;

pub fn draft_dir() -> Option<PathBuf> {
    #[cfg(feature = "verify")]
    if std::env::var_os("HELLOMARK_FIXTURES").is_some() {
        return std::env::var_os("HELLOMARK_VERIFY_DRAFTS")
            .map(|p| PathBuf::from(p).join("drafts"));
    }
    Some(dirs::data_local_dir()?.join("app.hellomd.desktop.preview/drafts"))
}

pub fn draft_path(dir: &Path, id: Uuid) -> PathBuf {
    dir.join(format!("{id}.draft"))
}

#[derive(Serialize, Deserialize)]
struct Header {
    id: Uuid,
    name: String,
    path: Option<PathBuf>,
    revision: Option<String>,
    selection: Selection,
    scroll: f32,
    scroll_anchor: Option<(usize, f32)>,
    source_mode: bool,
}

/// A snapshot shares unchanged Rope nodes with the editor. Serialization,
/// hashing and attachment copies run on the background executor.
pub struct FileSnapshot {
    header: Header,
    pub version: u64,
    text: Rope,
    bom: bool,
}

impl From<&Document> for FileSnapshot {
    fn from(doc: &Document) -> Self {
        Self {
            header: Header {
                id: doc.id,
                name: doc.name.clone(),
                path: doc.path.clone(),
                revision: doc.revision.map(|h| h.to_hex().to_string()),
                selection: doc.selection,
                source_mode: doc.source_mode,
                scroll: doc.scroll,
                scroll_anchor: doc.scroll_anchor,
            },
            version: doc.version,
            text: doc.text.clone(),
            bom: doc.bom,
        }
    }
}

impl FileSnapshot {
    fn write_text(&self, writer: &mut impl Write) -> io::Result<()> {
        if self.bom {
            writer.write_all(b"\xef\xbb\xbf")?;
        }
        self.text.write_to(writer)
    }

    pub fn save(&self, path: &Path) -> io::Result<blake3::Hash> {
        let original = self.header.path.as_deref();
        let same_file = original == Some(path);
        let target = if same_file {
            // Replace the target of a symlink, preserving the link itself.
            path.canonicalize()?
        } else {
            if path.try_exists()? {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "目标文件已存在，请选择新文件名。",
                ));
            }
            path.to_owned()
        };
        let dir = target
            .parent()
            .ok_or_else(|| io::Error::other("文件路径无效"))?;
        let mut temp = NamedTempFile::new_in(dir)?;
        let mut output = BufWriter::new(temp.as_file_mut());
        self.write_text(&mut output)?;
        output.flush()?;
        drop(output);
        temp.as_file().sync_all()?;
        let mut digest = blake3::Hasher::new();
        if self.bom {
            digest.update(b"\xef\xbb\xbf");
        }
        for chunk in self.text.chunks() {
            digest.update(chunk.as_bytes());
        }

        if same_file {
            let file = fs::File::open(&target)?;
            let permissions = file.metadata()?.permissions();
            if permissions.readonly() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "文件只读，请另存为新文件。",
                ));
            }
            let current = blake3::Hasher::new().update_reader(file)?.finalize();
            if self.header.revision.as_deref() != Some(current.to_hex().as_str()) {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "文件已在其他应用中修改，磁盘内容已保留。",
                ));
            }
            temp.as_file().set_permissions(permissions)?;
            temp.persist(&target)?;
        } else {
            let drafts = draft_dir();
            let source = pictures::base(original, self.header.id, drafts.as_deref());
            if let Some(base) = source
                && base != dir
            {
                pictures::copy_references(&self.text, &base, dir, original.is_none())?;
            }
            temp.persist_noclobber(&target)?;
        }
        Ok(digest.finalize())
    }

    pub fn stage(&self, dir: &Path) -> io::Result<StagedDraft> {
        fs::create_dir_all(dir)?;
        let mut temp = NamedTempFile::new_in(dir)?;
        {
            let mut writer = BufWriter::new(temp.as_file_mut());
            serde_json::to_writer(&mut writer, &self.header)?;
            writer.write_all(b"\n")?;
            self.write_text(&mut writer)?;
            writer.flush()?;
        }
        temp.as_file().sync_all()?;
        Ok(StagedDraft {
            temp,
            path: draft_path(dir, self.header.id),
        })
    }
}

pub struct StagedDraft {
    temp: NamedTempFile,
    path: PathBuf,
}

impl StagedDraft {
    pub fn commit(self) -> io::Result<()> {
        self.temp.persist(self.path)?;
        Ok(())
    }
}

pub fn remove_checkpoint(dir: &Path, id: Uuid) -> io::Result<()> {
    match fs::remove_file(draft_path(dir, id)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

// Undo can return to a clean document while redo still needs the images.
// Retire its private attachments only on save or an explicit close/discard.
pub fn discard(dir: &Path, id: Uuid) -> io::Result<()> {
    remove_checkpoint(dir, id)?;
    let scratch = dir.join(id.to_string());
    if scratch.try_exists()? {
        fs::remove_dir_all(scratch)?;
    }
    Ok(())
}

fn read_draft(path: &Path) -> io::Result<Document> {
    let mut reader = BufReader::new(fs::File::open(path)?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let meta: Header = serde_json::from_str(&line)?;
    let mut raw = String::new();
    reader.read_to_string(&mut raw)?;
    let mut doc = Document::new(meta.name, meta.path, &raw);
    doc.id = meta.id;
    doc.revision = meta
        .revision
        .map(blake3::Hash::from_hex)
        .transpose()
        .map_err(io::Error::other)?;
    doc.source_mode = meta.source_mode;
    doc.scroll = meta.scroll;
    doc.scroll_anchor = meta.scroll_anchor;
    let body = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
    if body.is_char_boundary(meta.selection.head) && body.is_char_boundary(meta.selection.anchor) {
        doc.selection = meta.selection;
    }
    // No undo snapshot in this session corresponds to the last disk revision.
    doc.saved = u64::MAX;
    doc.drafted = Some(doc.version);
    Ok(doc)
}

pub fn restore(dir: &Path) -> Vec<Document> {
    let Ok(items) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut files: Vec<_> = items
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|s| s == "draft"))
        .collect();
    files.sort_by_cached_key(|entry| {
        std::cmp::Reverse(entry.metadata().and_then(|m| m.modified()).ok())
    });
    files
        .into_iter()
        .filter_map(|entry| match read_draft(&entry.path()) {
            Ok(doc) => Some(doc),
            Err(e) => {
                eprintln!("Cannot restore {}: {e}", entry.path().display());
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pictures;
    const PNG: &[u8] = include_bytes!("../assets/mark.png");
    fn existing(path: &Path, raw: &str) -> Document {
        fs::write(path, raw).unwrap();
        Document::new("测试.md".into(), Some(path.to_owned()), raw)
    }

    #[test]
    fn atomic_save_preserves_bytes_and_refuses_changed_or_missing_target() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("原文件.md");
        let raw = "\u{feff}# 标题\r\n原始\n";
        let mut doc = existing(&path, raw);
        doc.replace(doc.base(1)..doc.base(1), "修改");
        let snap = FileSnapshot::from(&doc);
        let hash = snap.save(&path).unwrap();
        let actual = fs::read(&path).unwrap();
        assert_eq!(actual, raw.replace("原始", "修改原始").as_bytes());
        assert_eq!(hash, blake3::hash(&actual));
        fs::write(&path, "外部编辑").unwrap();
        assert_eq!(
            snap.save(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "外部编辑");
        fs::remove_file(&path).unwrap();
        assert_eq!(
            snap.save(&path).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert!(!path.exists());
        snap.save(&dir.path().join("副本.md")).unwrap();
    }
    #[test]
    fn read_only_files_are_not_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("只读.md");
        let mut d = existing(&path, "原文");
        let permissions = path.metadata().unwrap().permissions();
        let mut locked = permissions.clone();
        locked.set_readonly(true);
        fs::set_permissions(&path, locked).unwrap();
        d.replace(0..0, "x");
        assert_eq!(
            FileSnapshot::from(&d).save(&path).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        fs::set_permissions(&path, permissions).unwrap();
        assert_eq!(fs::read_to_string(path).unwrap(), "原文");
    }
    #[test]
    fn simultaneous_drafts_restore_large_unicode_content_and_original_revision() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("旧稿.md");
        let mut doc = existing(&path, "\u{feff}# 笔记\r\n");
        let text = "中文😊abc\r\n".repeat(700_000);
        doc.replace(doc.base(1)..doc.base(1), &text);
        doc.scroll = 324.;
        doc.scroll_anchor = Some((10, 4.));
        doc.source_mode = true;
        FileSnapshot::from(&doc)
            .stage(dir.path())
            .unwrap()
            .commit()
            .unwrap();
        let mut other = Document::new("未命名 2".into(), None, "");
        other.replace(0..0, "另一份");
        FileSnapshot::from(&other)
            .stage(dir.path())
            .unwrap()
            .commit()
            .unwrap();
        fs::write(&path, "已在另一程序修改").unwrap();
        let recovered = restore(dir.path());
        assert_eq!(recovered.len(), 2);
        let d = recovered.iter().find(|d| d.id == doc.id).unwrap();
        assert!(d.dirty() && d.source_mode && d.bom);
        assert_eq!(d.text, doc.text);
        assert_eq!(d.scroll, 324.);
        assert_eq!(d.scroll_anchor, doc.scroll_anchor);
        assert_eq!(d.selection, doc.selection);
        assert!(FileSnapshot::from(d).save(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "已在另一程序修改");
        remove_checkpoint(dir.path(), doc.id).unwrap();
        let drafts = restore(dir.path());
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].text.to_string(), "另一份");
    }
    #[test]
    fn copy_only_real_local_images_and_leave_conflicts_intact() {
        let dir = tempfile::tempdir().unwrap();
        let to = tempfile::tempdir().unwrap();
        let raw = "![示意](<图 片.png> \"备注\")\n\n![重复](图%20片.png)\n\n![外链](https://example.org/a.png)\n\n~~~md\n![例子](missing.png)\n~~~\n";
        fs::write(dir.path().join("图 片.png"), PNG).unwrap();
        let d = existing(&dir.path().join("笔记.md"), raw);
        let snap = FileSnapshot::from(&d);
        let new_path = to.path().join("新笔记.md");
        snap.save(&new_path).unwrap();
        assert_eq!(fs::read_to_string(&new_path).unwrap(), raw);
        let image = to.path().join("图 片.png");
        assert_eq!(fs::read(&image).unwrap(), PNG);
        fs::write(&image, "另一张").unwrap();
        let copy = to.path().join("测试.md");
        assert!(snap.save(&copy).is_err());
        assert!(!copy.exists());
        assert_eq!(fs::read(image).unwrap(), "另一张".as_bytes());
    }
    #[test]
    fn undo_keeps_private_images_until_the_draft_is_discarded() {
        let drafts = tempfile::tempdir().unwrap();
        let dir = drafts.path();
        let mut doc = Document::new("未命名".into(), None, "");
        let base = pictures::base(None, doc.id, Some(dir)).unwrap();
        let link = pictures::store(&base, PNG).unwrap();
        doc.replace(0..0, &link);
        FileSnapshot::from(&doc)
            .stage(dir)
            .unwrap()
            .commit()
            .unwrap();
        doc.history(false);
        assert!(!doc.dirty());
        remove_checkpoint(dir, doc.id).unwrap();
        assert!(restore(dir).is_empty());
        doc.history(true);
        assert_eq!(doc.text.to_string(), link);
        assert_eq!(fs::read_dir(base.join("assets")).unwrap().count(), 1);
        discard(dir, doc.id).unwrap();
        assert!(!base.exists());
    }

    #[test]
    fn image_is_one_edit_and_one_backspace() {
        let dir = tempfile::tempdir().unwrap();
        let link = pictures::store(dir.path(), PNG).unwrap();
        assert_eq!(pictures::store(dir.path(), PNG).unwrap(), link);
        assert_eq!(fs::read_dir(dir.path().join("assets")).unwrap().count(), 1);
        let mut d = Document::new("未命名".into(), None, "");
        d.replace(0..0, &link);
        let cell = &d.cells(0)[0];
        assert_eq!(cell.images[0].0, 0..link.len());
        assert_eq!(d.neighbor(false), 0);
        d.erase(false);
        assert_eq!(d.text.len_bytes(), 0);
        d.history(false);
        assert_eq!(d.text.to_string(), link);
        d.history(false);
        assert_eq!(d.text.len_bytes(), 0);
    }
}
