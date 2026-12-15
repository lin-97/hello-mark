#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{io::Write, path::PathBuf};
use tauri_plugin_fs::FsExt;

#[tauri::command]
async fn export_backup(app: tauri::AppHandle, path: PathBuf, text: String) -> Result<(), String> {
    if !app.fs_scope().is_allowed(&path) || path.extension().is_none_or(|s| s != "json") {
        return Err("请选择新的 .json 备份文件".into());
    }
    let dir = path.parent().ok_or("无效路径")?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    file.persist_noclobber(path).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![export_backup])
        .run(tauri::generate_context!())
        .expect("Cannot start HelloMark Export");
}
