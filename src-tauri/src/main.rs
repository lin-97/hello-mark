#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;
mod workspace;

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_fs::FsExt;

fn check(app: &AppHandle, path: &Path) -> Result<(), String> {
    if !app.fs_scope().is_allowed(path) {
        return Err("请通过打开文件或文件夹授予访问权限".into());
    }
    Ok(())
}

#[tauri::command]
async fn list_folder(app: AppHandle, path: PathBuf) -> Result<Vec<files::Entry>, String> {
    check(&app, &path)?;
    files::list(&path)
}

#[tauri::command]
async fn read_document(
    app: AppHandle,
    path: PathBuf,
    revision: Option<String>,
) -> Result<tauri::ipc::Response, String> {
    check(&app, &path)?;
    tauri::async_runtime::spawn_blocking(move || {
        files::read(&path, revision.as_deref()).map(tauri::ipc::Response::new)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Default)]
struct ActiveSearch(AtomicUsize);

#[tauri::command]
fn cancel_search(active: tauri::State<'_, ActiveSearch>, request_id: usize) {
    let _ = active
        .0
        .compare_exchange(request_id, 0, Ordering::Relaxed, Ordering::Relaxed);
}

#[tauri::command]
async fn search_folder(
    app: AppHandle,
    path: PathBuf,
    query: String,
    request_id: usize,
) -> Result<Vec<files::Match>, String> {
    check(&app, &path)?;
    app.state::<ActiveSearch>()
        .0
        .store(request_id, Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || {
        let scope = app.fs_scope();
        let active = app.state::<ActiveSearch>();
        files::search(
            &path,
            &query,
            |item| scope.is_allowed(item),
            || active.0.load(Ordering::Relaxed) != request_id,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn save_document(
    app: AppHandle,
    path: PathBuf,
    text: String,
    revision: Option<String>,
) -> Result<String, String> {
    check(&app, &path)?;
    if !files::is_markdown(&path) {
        return Err("请使用 .md、.markdown 或 .mdown 扩展名".into());
    }
    files::save(&path, &text, revision.as_deref())
}

#[tauri::command]
fn print_document(window: tauri::WebviewWindow) -> Result<(), String> {
    window.print().map_err(|e| e.to_string())
}

#[tauri::command]
async fn export_html(app: AppHandle, path: PathBuf, text: String) -> Result<(), String> {
    check(&app, &path)?;
    if path
        .extension()
        .is_none_or(|ext| !ext.eq_ignore_ascii_case("html"))
    {
        return Err("请选择 .html 文件".into());
    }
    files::save(&path, &text, None)?;
    Ok(())
}

#[tauri::command]
async fn save_image(app: AppHandle, request: tauri::ipc::Request<'_>) -> Result<String, String> {
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|s| s.to_str().ok())
            .ok_or("图片参数无效")
    };
    let document = PathBuf::from(
        percent_encoding::percent_decode_str(header("x-document")?)
            .decode_utf8()
            .map_err(|e| e.to_string())?
            .as_ref(),
    );
    let extension = header("x-extension")?;
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("图片数据无效".into());
    };
    check(&app, &document)?;
    if !matches!(extension, "png" | "jpg" | "gif" | "webp") {
        return Err("暂不支持这种图片格式".into());
    }
    let dir = document.parent().ok_or("文件路径无效")?.join("assets");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut image = tempfile::Builder::new()
        .prefix("image-")
        .suffix(&format!(".{extension}"))
        .tempfile_in(dir)
        .map_err(|e| e.to_string())?;
    image.write_all(bytes).map_err(|e| e.to_string())?;
    let (_, path) = image.keep().map_err(|e| e.to_string())?;
    Ok(format!(
        "assets/{}",
        path.file_name().unwrap().to_string_lossy()
    ))
}

#[tauri::command]
async fn read_image(
    app: AppHandle,
    document: PathBuf,
    source: String,
) -> Result<tauri::ipc::Response, String> {
    check(&app, &document)?;
    let base = document.parent().ok_or("文件路径无效")?;
    let path = base
        .join(source)
        .canonicalize()
        .map_err(|e| e.to_string())?;
    if !path.starts_with(base) {
        check(&app, &path)?;
    }
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp") {
        return Err("暂不支持这种图片格式".into());
    }
    fs::read(path)
        .map(tauri::ipc::Response::new)
        .map_err(|e| e.to_string())
}

#[derive(Default)]
struct OpenFile(Mutex<Option<PathBuf>>);

fn open_path(app: &AppHandle, path: PathBuf) {
    if files::is_markdown(&path) && path.is_file() && app.fs_scope().allow_file(&path).is_ok() {
        *app.state::<OpenFile>().0.lock().unwrap() = Some(path);
        let _ = app.emit("open-document", ());
    }
}

#[tauri::command]
fn take_open_file(state: tauri::State<OpenFile>) -> Option<PathBuf> {
    state.0.lock().unwrap().take()
}

#[cfg(target_os = "macos")]
fn desktop_menu(app: &AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
    let application = Submenu::with_items(
        app,
        "HelloMark",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("关于 HelloMark"), None)?,
            &MenuItem::with_id(app, "update", "检查更新…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some("隐藏 HelloMark"))?,
            &PredefinedMenuItem::quit(app, Some("退出 HelloMark"))?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        "文件",
        true,
        &[
            &MenuItem::with_id(app, "new", "新建文档", true, Some("Cmd+N"))?,
            &MenuItem::with_id(app, "open", "打开文件…", true, Some("Cmd+O"))?,
            &MenuItem::with_id(app, "folder", "打开文件夹…", true, Some("Cmd+Shift+O"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "save", "保存", true, Some("Cmd+S"))?,
            &MenuItem::with_id(app, "save-as", "另存为…", true, Some("Cmd+Shift+S"))?,
            &PredefinedMenuItem::close_window(app, Some("关闭窗口"))?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "编辑",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("撤销"))?,
            &PredefinedMenuItem::redo(app, Some("重做"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some("剪切"))?,
            &PredefinedMenuItem::copy(app, Some("复制"))?,
            &PredefinedMenuItem::paste(app, Some("粘贴"))?,
            &PredefinedMenuItem::select_all(app, Some("全选"))?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "窗口",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("最小化"))?,
            &PredefinedMenuItem::fullscreen(app, Some("切换全屏"))?,
        ],
    )?;
    Menu::with_items(app, &[&application, &file, &edit, &window])
}

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(desktop_menu).on_menu_event(|app, event| {
        let _ = app.emit("file-menu", event.id().as_ref());
    });
    let app = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_persisted_scope::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(OpenFile::default())
        .manage(ActiveSearch::default())
        .setup(|app| {
            if let Some(arg) = std::env::args_os().nth(1) {
                if let Ok(file) = PathBuf::from(arg).canonicalize() {
                    open_path(app.handle(), file);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            workspace::workspace_edit,
            workspace::open_url,
            list_folder,
            search_folder,
            cancel_search,
            read_document,
            save_document,
            export_html,
            print_document,
            save_image,
            read_image,
            take_open_file,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build HelloMark");
    app.run(|_handle, _event| {
        if let tauri::RunEvent::ExitRequested { api, code, .. } = &_event {
            if *code == Some(tauri::RESTART_EXIT_CODE) {
                return;
            }
            if let Some(window) = _handle.get_webview_window("main") {
                api.prevent_exit();
                let _ = window.close();
            }
        }
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Opened { urls } = _event {
            if let Some(path) = urls.first().and_then(|url| url.to_file_path().ok()) {
                open_path(_handle, path);
            }
        }
    });
}
