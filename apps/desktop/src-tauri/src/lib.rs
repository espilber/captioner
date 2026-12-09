//! Shell de escritorio de Captioner.

mod export;
mod project;
mod transcribe;

use tauri::Manager;

/// Devuelve el nombre del producto desde el núcleo de dominio.
#[tauri::command]
fn product_name() -> &'static str {
    captioner_core::PRODUCT_NAME
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if let Ok(resources) = app.path().resource_dir() {
                let binaries = resources.join("bin");
                let suffix = if cfg!(windows) { ".exe" } else { "" };
                for (variable, name) in [
                    ("CAPTIONER_FFMPEG", "ffmpeg"),
                    ("CAPTIONER_FFPROBE", "ffprobe"),
                ] {
                    let candidate = binaries.join(format!("{name}{suffix}"));
                    if candidate.exists() {
                        // SAFETY: se ejecuta una vez al arrancar, antes de lanzar
                        // procesos que lean estas variables.
                        unsafe { std::env::set_var(variable, &candidate) };
                    }
                }
            }
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .manage(export::ExportState::default())
        .manage(transcribe::TranscribeState::default())
        .invoke_handler(tauri::generate_handler![
            product_name,
            project::probe_video,
            project::create_project,
            project::open_project,
            project::save_project,
            project::list_recent,
            project::remove_recent,
            project::project_is_readable,
            project::font_path,
            export::export_project,
            export::cancel_export,
            export::reveal_export,
            transcribe::model_status,
            transcribe::download_model,
            transcribe::transcribe_project,
            transcribe::cancel_transcription,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Captioner");
}
