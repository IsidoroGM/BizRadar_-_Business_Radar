#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod domain;
mod providers;
mod storage;

use domain::{Execution, Query};
use std::io::Write;
use storage::{Billing, Storage};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
fn history(store: State<'_, Storage>) -> Result<Vec<Execution>, String> {
    store.history()
}

#[tauri::command]
fn save_demo(store: State<'_, Storage>, run: Execution) -> Result<(), String> {
    if run.query.mode != "demo" {
        return Err("Solo se admite una ejecución ficticia.".into());
    }
    run.query.validate()?;
    store.save(&run)
}

#[tauri::command]
fn billing_status(store: State<'_, Storage>) -> Result<Billing, String> {
    store.billing_status()
}

#[tauri::command]
fn configure_brave(
    store: State<'_, Storage>,
    key: String,
    available: u32,
    confirmed: bool,
) -> Result<Billing, String> {
    let _guard = store
        .active
        .try_lock()
        .map_err(|_| "Hay una búsqueda en curso.")?;
    store.configure(&key, available, confirmed)
}

#[tauri::command]
async fn real_search(
    app: tauri::AppHandle,
    store: State<'_, Storage>,
    query: Query,
) -> Result<Execution, String> {
    query.validate()?;
    if query.mode != "real" {
        return Err("Selecciona el modo Brave y Ollama.".into());
    }
    let _guard = store
        .active
        .try_lock()
        .map_err(|_| "Ya hay una búsqueda en curso.")?;
    let run = providers::run(&app, &store, query).await;
    store.save(&run)?;
    Ok(run)
}

#[tauri::command]
async fn save_export(
    app: tauri::AppHandle,
    id: String,
    format: String,
    bytes: Vec<u8>,
) -> Result<bool, String> {
    if !matches!(format.as_str(), "xlsx" | "csv" | "json")
        || uuid::Uuid::parse_str(&id).is_err()
        || bytes.is_empty()
        || bytes.len() > 16 * 1024 * 1024
    {
        return Err("La selección de exportación no es válida.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut picker = app
            .dialog()
            .file()
            .set_title("Guardar empresas verificadas")
            .set_file_name(format!("empresas-{id}.{format}"))
            .add_filter(format.to_ascii_uppercase(), &[format.as_str()]);
        if let Some(window) = app.get_webview_window("main") {
            picker = picker.set_parent(&window);
        }
        let Some(choice) = picker.blocking_save_file() else {
            return Ok(false);
        };
        let path = choice
            .into_path()
            .map_err(|_| "Ruta de exportación inválida.")?;
        let parent = path.parent().ok_or("Carpeta de exportación inválida.")?;
        let failure = |error: std::io::Error| format!("No se pudo guardar el archivo ({error}).");
        let mut file = tempfile::NamedTempFile::new_in(parent).map_err(failure)?;
        file.write_all(&bytes).map_err(failure)?;
        file.persist(&path).map_err(|error| failure(error.error))?;
        Ok(true)
    })
    .await
    .map_err(|error| error.to_string())?
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            app.manage(Storage::open(dir.join("historial.sqlite3"))?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            history,
            save_demo,
            billing_status,
            configure_brave,
            real_search,
            save_export
        ])
        .run(tauri::generate_context!())
        .expect("No se pudo iniciar BizRadar - Business Radar");
}
