mod caj;
mod document;
mod ofd;
mod recent;

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

#[derive(Default)]
struct RuntimeState {
    pdf: Option<Vec<u8>>,
    source_stem: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DocumentInfo {
    name: String,
    path: String,
    format: String,
    variant: String,
    pages: usize,
    title: String,
    author: String,
    size: u64,
    note: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    name: &'static str,
    version: &'static str,
}

#[tauri::command]
async fn open_document(
    path: String,
    app: AppHandle,
    state: State<'_, Mutex<RuntimeState>>,
) -> Result<DocumentInfo, String> {
    let source = path.clone();
    let opened = tauri::async_runtime::spawn_blocking(move || document::open(&source))
        .await
        .map_err(|error| format!("打开文档失败：{error}"))??;

    let _ = recent::record(&app, &opened);
    let mut guard = state
        .lock()
        .map_err(|_| "应用状态异常，请重新打开应用".to_string())?;
    guard.pdf = Some(opened.pdf);
    guard.source_stem = opened
        .name
        .rsplit_once('.')
        .map(|(stem, _)| stem.to_string())
        .unwrap_or_else(|| opened.name.clone());
    drop(guard);

    Ok(DocumentInfo {
        name: opened.name,
        path: opened.path,
        format: opened.format,
        variant: opened.variant,
        pages: opened.pages,
        title: opened.title,
        author: opened.author,
        size: opened.size,
        note: opened.note,
    })
}

#[tauri::command]
fn pdf_data(state: State<'_, Mutex<RuntimeState>>) -> Result<String, String> {
    let guard = state
        .lock()
        .map_err(|_| "应用状态异常，请重新打开应用".to_string())?;
    let pdf = guard
        .pdf
        .as_ref()
        .ok_or_else(|| "当前没有打开的文档".to_string())?;
    Ok(base64::engine::general_purpose::STANDARD.encode(pdf))
}

#[tauri::command]
fn startup_path() -> Option<String> {
    std::env::args().skip(1).find(|argument| {
        if argument.starts_with('-') {
            return false;
        }
        let path = Path::new(argument);
        path.is_file()
            && path
                .extension()
                .and_then(|value| value.to_str())
                .map(|value| {
                    matches!(
                        value.to_ascii_lowercase().as_str(),
                        "ofd" | "caj" | "kdh" | "nh" | "teb" | "pdf"
                    )
                })
                .unwrap_or(false)
    })
}

#[tauri::command]
fn recent_files(app: AppHandle) -> Vec<recent::RecentFile> {
    recent::load(&app)
}

#[tauri::command]
fn clear_recent(app: AppHandle) {
    recent::clear(&app);
}

#[tauri::command]
fn export_pdf(path: String, state: State<'_, Mutex<RuntimeState>>) -> Result<String, String> {
    let guard = state
        .lock()
        .map_err(|_| "应用状态异常，请重新打开应用".to_string())?;
    let pdf = guard
        .pdf
        .as_ref()
        .ok_or_else(|| "当前没有打开的文档".to_string())?;
    let mut target = std::path::PathBuf::from(&path);
    if !target
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false)
    {
        target.set_extension("pdf");
    }
    fs::write(&target, pdf).map_err(|error| format!("保存 PDF 失败：{error}"))?;
    Ok(target.to_string_lossy().into_owned())
}

#[tauri::command]
fn print_document(app: AppHandle, state: State<'_, Mutex<RuntimeState>>) -> Result<String, String> {
    let guard = state
        .lock()
        .map_err(|_| "应用状态异常，请重新打开应用".to_string())?;
    let pdf = guard
        .pdf
        .as_ref()
        .ok_or_else(|| "当前没有打开的文档".to_string())?
        .clone();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let name = if guard.source_stem.is_empty() {
        "oread".to_string()
    } else {
        guard.source_stem.clone()
    };
    let temp_dir = app
        .path()
        .temp_dir()
        .map_err(|error| format!("无法定位临时目录：{error}"))?;
    let target = temp_dir.join(format!("{name}-{stamp}.pdf"));
    fs::write(&target, pdf).map_err(|error| format!("准备打印文件失败：{error}"))?;
    drop(guard);

    #[cfg(target_os = "windows")]
    {
        let escaped = target.to_string_lossy().replace('\'', "''");
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!("Start-Process -LiteralPath '{escaped}' -Verb Print"),
            ])
            .output();
        match output {
            Ok(result) if result.status.success() => Ok("已发送到系统打印队列".into()),
            _ => {
                Command::new("cmd")
                    .args(["/C", "start", "", &target.to_string_lossy()])
                    .spawn()
                    .map_err(|error| format!("无法调用系统 PDF 阅读器打印：{error}"))?;
                Ok("已用系统默认 PDF 阅读器打开，请在阅读器中打印".into())
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&target)
            .spawn()
            .map_err(|error| format!("无法打开 PDF：{error}"))?;
        Ok("已用系统默认 PDF 阅读器打开，请在阅读器中打印".into())
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(&target)
            .spawn()
            .map_err(|error| format!("无法打开 PDF：{error}"))?;
        Ok("已用系统默认 PDF 阅读器打开，请在阅读器中打印".into())
    }
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "开阅",
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Mutex::new(RuntimeState::default()))
        .invoke_handler(tauri::generate_handler![
            open_document,
            pdf_data,
            startup_path,
            recent_files,
            clear_recent,
            export_pdf,
            print_document,
            app_info
        ])
        .run(tauri::generate_context!())
        .expect("failed to run oread");
}
