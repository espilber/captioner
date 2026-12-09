//! Comandos de proyectos y metadatos de vídeo para la shell Tauri.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use captioner_core::{
    CaptionerFont, ExportQuality, ExportSettings, ExportWidth, Frame, ProjectDocument, SCHEMA,
    SCHEMA_VERSION, Subtitles, VideoFormat, VideoRef, WorkflowStep,
};

/// Metadatos que la interfaz necesita para importar y encuadrar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct VideoInfo {
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    pub fps: f64,
    pub has_audio: bool,
    pub codec: String,
}

/// Proyecto listo para mostrar en la interfaz.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub folder: String,
    pub document: ProjectDocument,
    pub video_path: String,
    pub info: Option<VideoInfo>,
}

/// Entrada de la biblioteca de recientes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentProject {
    pub folder: String,
    pub name: String,
    pub opened_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
struct ProbeOutput {
    #[serde(default)]
    streams: Vec<ProbeStream>,
    format: Option<ProbeFormat>,
}

#[derive(Debug, Deserialize)]
struct ProbeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    avg_frame_rate: Option<String>,
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ProbeFormat {
    duration: Option<String>,
}

/// Lee resolución, duración, fps, códec y audio con ffprobe.
pub fn probe_video_path(path: &Path) -> Result<VideoInfo, String> {
    if !path.exists() {
        return Err(format!("no se encuentra el vídeo: {}", path.display()));
    }
    let output = Command::new(ffprobe_binary())
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_streams",
            "-show_format",
        ])
        .arg(path)
        .output()
        .map_err(|error| format!("no se pudo ejecutar ffprobe: {error}"))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if message.is_empty() {
            "ffprobe no pudo leer el vídeo".to_string()
        } else {
            message
        });
    }

    let probe: ProbeOutput = serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("respuesta de ffprobe inválida: {error}"))?;
    let video = probe
        .streams
        .iter()
        .find(|stream| stream.codec_type.as_deref() == Some("video"))
        .ok_or_else(|| "el archivo no tiene pista de vídeo".to_string())?;
    let width = video.width.unwrap_or(0);
    let height = video.height.unwrap_or(0);
    if width == 0 || height == 0 {
        return Err("ffprobe no devolvió la resolución".to_string());
    }
    let fps = video
        .avg_frame_rate
        .as_deref()
        .and_then(parse_rational)
        .unwrap_or(0.0);
    let duration = probe
        .format
        .as_ref()
        .and_then(|format| format.duration.as_deref())
        .and_then(|value| value.parse::<f64>().ok())
        .or_else(|| {
            video
                .duration
                .as_deref()
                .and_then(|value| value.parse::<f64>().ok())
        })
        .unwrap_or(0.0);
    let has_audio = probe
        .streams
        .iter()
        .any(|stream| stream.codec_type.as_deref() == Some("audio"));

    Ok(VideoInfo {
        width,
        height,
        duration,
        fps,
        has_audio,
        codec: video.codec_name.clone().unwrap_or_default(),
    })
}

fn parse_rational(value: &str) -> Option<f64> {
    let (numerator, denominator) = value.split_once('/')?;
    let numerator = numerator.parse::<f64>().ok()?;
    let denominator = denominator.parse::<f64>().ok()?;
    if denominator == 0.0 {
        return None;
    }
    Some(numerator / denominator)
}

fn ffprobe_binary() -> PathBuf {
    if let Ok(path) = std::env::var("CAPTIONER_FFPROBE") {
        return PathBuf::from(path);
    }
    let name = if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    };
    let mut candidates = vec![PathBuf::from(name)];
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(Path::new(&home).join(".local/bin").join(name));
    }
    candidates.push(PathBuf::from("/opt/homebrew/bin").join(name));
    candidates.push(PathBuf::from("/usr/local/bin").join(name));
    candidates
        .into_iter()
        .find(|candidate| !candidate.is_absolute() || candidate.exists())
        .unwrap_or_else(|| PathBuf::from(name))
}

#[tauri::command]
pub fn probe_video(path: String) -> Result<VideoInfo, String> {
    probe_video_path(Path::new(&path))
}

/// Crea un proyecto, copia el vídeo y lo guarda.
#[tauri::command]
pub async fn create_project(app: AppHandle, video_path: String) -> Result<ProjectView, String> {
    tauri::async_runtime::spawn_blocking(move || create_project_sync(&app, Path::new(&video_path)))
        .await
        .map_err(|error| error.to_string())?
}

fn create_project_sync(app: &AppHandle, source: &Path) -> Result<ProjectView, String> {
    let info = probe_video_path(source)?;
    let parent = app
        .path()
        .home_dir()
        .map_err(|error| error.to_string())?
        .join("Videos")
        .join("Captioner");
    fs::create_dir_all(&parent).map_err(|error| error.to_string())?;

    let stem = source
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("Proyecto");
    let name = sanitize_name(stem);
    let folder = unique_folder(&parent, &name);
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;

    let file_name = source
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "el vídeo no tiene nombre de archivo".to_string())?;
    fs::copy(source, folder.join(file_name)).map_err(|error| error.to_string())?;

    let now = Utc::now();
    let document = ProjectDocument {
        schema: SCHEMA.to_string(),
        schema_version: SCHEMA_VERSION,
        name,
        created_at: now,
        updated_at: now,
        video: Some(VideoRef {
            file_name: file_name.to_string(),
        }),
        frame: Frame {
            format: VideoFormat::ThreeFour,
            zoom: 1.0,
            center_x: 0.5,
            center_y: 0.5,
        },
        subtitles: Subtitles {
            included: true,
            font: CaptionerFont::Anton,
            size: 38.0,
            margin_percent: 16.0,
            cues: Vec::new(),
        },
        export: ExportSettings {
            width: ExportWidth::FULL,
            quality: ExportQuality::High,
            poster: false,
        },
        last_step: Some(WorkflowStep::Frame),
        imported_from: None,
    };
    document.write(&folder).map_err(|error| error.to_string())?;
    add_recent_sync(app, &folder, &document.name).map_err(|error| error.to_string())?;

    Ok(ProjectView {
        folder: folder.display().to_string(),
        document,
        video_path: folder.join(file_name).display().to_string(),
        info: Some(info),
    })
}

/// Abre un proyecto existente y refresca sus metadatos.
#[tauri::command]
pub async fn open_project(app: AppHandle, folder: String) -> Result<ProjectView, String> {
    tauri::async_runtime::spawn_blocking(move || open_project_sync(&app, Path::new(&folder)))
        .await
        .map_err(|error| error.to_string())?
}

fn open_project_sync(app: &AppHandle, folder: &Path) -> Result<ProjectView, String> {
    let document = ProjectDocument::read(folder).map_err(|error| error.to_string())?;
    let video_path = document
        .video
        .as_ref()
        .map(|video| folder.join(&video.file_name))
        .unwrap_or_else(|| folder.to_path_buf());
    let info = probe_video_path(&video_path).ok();
    add_recent_sync(app, folder, &document.name).map_err(|error| error.to_string())?;
    Ok(ProjectView {
        folder: folder.display().to_string(),
        video_path: video_path.display().to_string(),
        document,
        info,
    })
}

/// Guarda el documento y actualiza la fecha de modificación.
#[tauri::command]
pub fn save_project(
    folder: String,
    mut document: ProjectDocument,
) -> Result<ProjectDocument, String> {
    document.updated_at = Utc::now();
    let path = Path::new(&folder);
    document.write(path).map_err(|error| error.to_string())?;
    Ok(document)
}

#[tauri::command]
pub fn list_recent(app: AppHandle) -> Vec<RecentProject> {
    load_recent(&app).unwrap_or_default()
}

#[tauri::command]
pub fn remove_recent(app: AppHandle, folder: String) -> Result<(), String> {
    let mut recent = load_recent(&app).unwrap_or_default();
    recent.retain(|entry| entry.folder != folder);
    save_recent(&app, &recent).map_err(|error| error.to_string())
}

fn recent_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|error| error.to_string())?;
    Ok(dir.join("recent-projects.json"))
}

fn load_recent(app: &AppHandle) -> Result<Vec<RecentProject>, String> {
    let path = recent_path(app)?;
    let data = match fs::read_to_string(&path) {
        Ok(data) => data,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.to_string()),
    };
    serde_json::from_str(&data).map_err(|error| error.to_string())
}

fn save_recent(app: &AppHandle, recent: &[RecentProject]) -> Result<(), String> {
    let path = recent_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let data = serde_json::to_string_pretty(recent).map_err(|error| error.to_string())?;
    fs::write(path, data).map_err(|error| error.to_string())
}

fn add_recent_sync(app: &AppHandle, folder: &Path, name: &str) -> Result<(), String> {
    let mut recent = load_recent(app).unwrap_or_default();
    let folder = folder.display().to_string();
    recent.retain(|entry| entry.folder != folder);
    recent.insert(
        0,
        RecentProject {
            folder,
            name: name.to_string(),
            opened_at: Utc::now(),
        },
    );
    recent.truncate(10);
    save_recent(app, &recent)
}

fn sanitize_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|character| {
            if "/\\:*?\"<>|".contains(character) {
                '-'
            } else {
                character
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_matches('.').trim();
    if cleaned.is_empty() {
        "Proyecto".to_string()
    } else {
        cleaned.chars().take(80).collect()
    }
}

fn unique_folder(parent: &Path, name: &str) -> PathBuf {
    let mut candidate = parent.join(name);
    let mut suffix = 2;
    while candidate.exists() {
        candidate = parent.join(format!("{name} {suffix}"));
        suffix += 1;
    }
    candidate
}

/// Devuelve la ruta del TTF incluido para una fuente de subtítulos.
#[tauri::command]
pub fn font_path(app: AppHandle, font: String) -> Result<String, String> {
    let file = match font.as_str() {
        "carter-one" => "CarterOne.ttf",
        "anton" => "Anton-Regular.ttf",
        "bebas-neue" => "BebasNeue-Regular.ttf",
        "barlow-condensed" => "BarlowCondensed-SemiBold.ttf",
        "montserrat" => "Montserrat-Bold.ttf",
        "lora" => "Lora-Bold.ttf",
        other => return Err(format!("fuente desconocida: {other}")),
    };
    if let Ok(resources) = app.path().resource_dir() {
        let candidate = resources.join("fonts").join(file);
        if candidate.exists() {
            return Ok(candidate.display().to_string());
        }
    }
    let development = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fonts")
        .join(file);
    if development.exists() {
        Ok(development.display().to_string())
    } else {
        Err(format!("no se encuentra la fuente {file}"))
    }
}

/// Comprueba que la carpeta contiene un proyecto legible.
#[tauri::command]
pub fn project_is_readable(folder: String) -> bool {
    ProjectDocument::is_readable(Path::new(&folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limpia_nombres_peligrosos() {
        assert_eq!(sanitize_name("a/b:c*d"), "a-b-c-d");
        assert_eq!(sanitize_name("  ...  "), "Proyecto");
        assert_eq!(sanitize_name("Losantos 3x4"), "Losantos 3x4");
    }

    #[test]
    fn crea_carpetas_unicas() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("Clip")).unwrap();
        assert_eq!(unique_folder(dir.path(), "Clip"), dir.path().join("Clip 2"));
    }

    #[test]
    fn interpreta_fps_racionales() {
        assert!((parse_rational("30000/1001").unwrap() - 29.970).abs() < 0.01);
        assert_eq!(parse_rational("30/1"), Some(30.0));
        assert_eq!(parse_rational("0/0"), None);
    }
}
