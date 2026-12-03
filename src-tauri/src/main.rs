// В релизе не показываем консольное окно на Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use poster_core::export::{self, ExportOptions};
use poster_core::image_io::{load_image, preview_jpeg};
use poster_core::project::{self, ProjectFile};
use poster_core::{build_bundle, LayoutBundle, PosterSettings, RgbImage};
use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

/// Состояние приложения: полноразмерное изображение живёт только здесь, в Rust.
/// В интерфейс уходит уменьшенное превью.
struct AppState {
    image: Mutex<Option<Arc<RgbImage>>>,
    cancel: Arc<AtomicBool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ImageInfo {
    path: String,
    name: String,
    width: u32,
    height: u32,
    /// data URL (JPEG, до 2048 px по длинной стороне).
    preview: String,
}

#[derive(Serialize, Clone)]
struct Progress {
    done: usize,
    total: usize,
}

fn current_image(state: &State<'_, AppState>) -> Result<Arc<RgbImage>, String> {
    state
        .image
        .lock()
        .map_err(|_| "Внутренняя ошибка состояния".to_string())?
        .clone()
        .ok_or_else(|| "Сначала откройте изображение".to_string())
}

#[tauri::command]
fn default_settings() -> PosterSettings {
    PosterSettings::default()
}

#[tauri::command]
async fn open_image(path: String, state: State<'_, AppState>) -> Result<ImageInfo, String> {
    let p = path.clone();
    let (img, jpeg) =
        tauri::async_runtime::spawn_blocking(move || -> Result<(RgbImage, Vec<u8>), String> {
            let img = load_image(Path::new(&p)).map_err(|e| e.to_string())?;
            let jpeg = preview_jpeg(&img, 2048, 85).map_err(|e| e.to_string())?;
            Ok((img, jpeg))
        })
        .await
        .map_err(|e| e.to_string())??;

    let info = ImageInfo {
        name: Path::new(&path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_string(),
        width: img.width(),
        height: img.height(),
        preview: format!(
            "data:image/jpeg;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(&jpeg)
        ),
        path,
    };
    *state
        .image
        .lock()
        .map_err(|_| "Внутренняя ошибка состояния".to_string())? = Some(Arc::new(img));
    Ok(info)
}

/// Раскладка + разметка всех листов. Быстрая чистая математика, поэтому синхронная команда.
#[tauri::command]
fn compute_layout(
    settings: PosterSettings,
    image_width: u32,
    image_height: u32,
) -> Result<LayoutBundle, String> {
    build_bundle(&settings, (image_width, image_height)).map_err(|e| e.to_string())
}

#[tauri::command]
async fn export_pdf(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: PosterSettings,
    path: String,
    dpi: u32,
    jpeg_quality: u8,
) -> Result<String, String> {
    let img = current_image(&state)?;
    state.cancel.store(false, Ordering::Relaxed);
    let cancel = state.cancel.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let emit = move |done: usize, total: usize| {
            let _ = app.emit("export-progress", Progress { done, total });
        };
        let opts = ExportOptions { dpi, jpeg_quality };
        export::export_pdf(&img, &settings, Path::new(&path), opts, &emit, &cancel)
            .map(|_| path)
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn export_png(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: PosterSettings,
    dir: String,
    stem: String,
    dpi: u32,
) -> Result<usize, String> {
    let img = current_image(&state)?;
    state.cancel.store(false, Ordering::Relaxed);
    let cancel = state.cancel.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let emit = move |done: usize, total: usize| {
            let _ = app.emit("export-progress", Progress { done, total });
        };
        let opts = ExportOptions {
            dpi,
            jpeg_quality: 90,
        };
        export::export_pngs(
            &img,
            &settings,
            Path::new(&dir),
            &stem,
            opts,
            &emit,
            &cancel,
        )
        .map(|files| files.len())
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cancel_export(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn save_project(
    path: String,
    image_path: Option<String>,
    settings: PosterSettings,
) -> Result<(), String> {
    project::save_project(Path::new(&path), image_path, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_project(path: String) -> Result<ProjectFile, String> {
    project::load_project(Path::new(&path)).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_preset(path: String, settings: PosterSettings) -> Result<(), String> {
    project::save_preset(Path::new(&path), &settings).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_preset(path: String) -> Result<PosterSettings, String> {
    project::load_preset(Path::new(&path)).map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            image: Mutex::new(None),
            cancel: Arc::new(AtomicBool::new(false)),
        })
        .invoke_handler(tauri::generate_handler![
            default_settings,
            open_image,
            compute_layout,
            export_pdf,
            export_png,
            cancel_export,
            save_project,
            load_project,
            save_preset,
            load_preset,
        ])
        .run(tauri::generate_context!())
        .expect("не удалось запустить PosterMaker");
}
