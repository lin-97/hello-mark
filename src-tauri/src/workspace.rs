use crate::{check, files};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::AppHandle;

#[tauri::command]
pub fn open_url(url: tauri::Url) -> Result<(), String> {
    if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
        return Err("仅支持打开 HTTP 或 HTTPS 链接".into());
    }
    open::that_detached(url.as_str()).map_err(|e| e.to_string())
}

#[derive(serde::Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    NewFile,
    NewFolder,
    Rename,
    Move,
    Trash,
}

#[tauri::command]
pub async fn workspace_edit(
    app: AppHandle,
    root: PathBuf,
    path: PathBuf,
    action: Action,
    name: Option<String>,
    destination: Option<PathBuf>,
) -> Result<Option<PathBuf>, String> {
    check(&app, &root)?;
    check(&app, &path)?;
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let resolved = path.canonicalize().map_err(|e| e.to_string())?;
    if !resolved.starts_with(&root)
        || (resolved == root && !matches!(action, Action::NewFile | Action::NewFolder))
    {
        return Err("请选择工作区中的文件或子目录".into());
    }
    if path.is_file() && !files::is_markdown(&path) {
        return Err("仅支持 Markdown 文件".into());
    }
    if action == Action::Trash {
        return trash::delete(path).map(|_| None).map_err(|e| e.to_string());
    }
    let target = match action {
        Action::Move => {
            let dir = destination.ok_or("请选择目标目录")?;
            check(&app, &dir)?;
            dir.join(path.file_name().ok_or("文件名无效")?)
        }
        Action::Rename => child(
            path.parent().ok_or("目录无效")?,
            name.as_deref().unwrap_or_default(),
            path.is_file(),
        )?,
        _ => child(
            &path,
            name.as_deref().unwrap_or_default(),
            action == Action::NewFile,
        )?,
    };
    check(&app, &target)?;
    apply(&action, &path, &target)?;
    Ok(Some(target))
}

fn child(parent: &Path, name: &str, markdown: bool) -> Result<PathBuf, String> {
    let name = name.trim();
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\', ':']) {
        return Err("请输入不含路径分隔符的名称".into());
    }
    let path = parent.join(name);
    Ok(if markdown && !files::is_markdown(&path) {
        parent.join(format!("{name}.md"))
    } else {
        path
    })
}
fn apply(action: &Action, path: &Path, target: &Path) -> Result<(), String> {
    if target.symlink_metadata().is_ok() {
        return Err("目标已存在，请更换名称".into());
    }
    match action {
        Action::NewFolder => fs::create_dir(target),
        Action::NewFile => fs::File::create_new(target).map(|_| ()),
        Action::Rename | Action::Move => fs::rename(path, target),
        Action::Trash => unreachable!(),
    }
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manage_notes_without_overwriting_existing_files() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert!(child(root, "../bad", true).is_err());
        let dir = child(root, "小组", false).unwrap();
        apply(&Action::NewFolder, root, &dir).unwrap();
        let file = child(root, "摘要", true).unwrap();
        apply(&Action::NewFile, root, &file).unwrap();
        fs::write(&file, "原文").unwrap();
        let new = child(root, "修改.md", true).unwrap();
        apply(&Action::Rename, &file, &new).unwrap();
        let dest = dir.join("修改.md");
        fs::write(&dest, "已有").unwrap();
        assert!(apply(&Action::Move, &new, &dest).is_err());
        let moved = dir.join("另一篇.md");
        apply(&Action::Move, &new, &moved).unwrap();
        assert_eq!(fs::read_to_string(dest).unwrap(), "已有");
        assert_eq!(fs::read_to_string(moved).unwrap(), "原文");
    }
}
