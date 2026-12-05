//! Ejecución real de FFmpeg: progreso, cancelación, ASS y póster.

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use captioner_core::{
    AssBuilder, CaptionerFont, CropGeometry, ExportPlan, ExportWidth, FontMetrics, Point,
    PosterPlan, ProjectDocument, Size, SubtitleBurn, SubtitleDraft, SubtitleStyle, SubtitleWord,
};

use crate::project::probe_video_path;

/// Estado compartido de la exportación en curso.
#[derive(Default)]
pub struct ExportState {
    child: Arc<Mutex<Option<Child>>>,
    cancelled: Arc<AtomicBool>,
}

/// Progreso enviado a la interfaz.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProgress {
    pub stage: String,
    pub percent: f64,
    pub seconds: f64,
    pub speed: Option<String>,
}

/// Resultado de una exportación completada.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub video_path: String,
    pub poster_path: Option<String>,
    pub warning: Option<String>,
}

#[tauri::command]
pub async fn export_project(
    app: AppHandle,
    state: State<'_, ExportState>,
    folder: String,
    document: ProjectDocument,
) -> Result<ExportResult, String> {
    let child = state.child.clone();
    let cancelled = state.cancelled.clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_export(Some(&app), child, cancelled, &folder, &document)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn cancel_export(state: State<'_, ExportState>) -> bool {
    state.cancelled.store(true, Ordering::SeqCst);
    if let Some(child) = state.child.lock().unwrap().as_mut() {
        let _ = child.kill();
        true
    } else {
        false
    }
}

/// Abre la carpeta del archivo en el gestor del sistema.
#[tauri::command]
pub fn reveal_export(path: String) -> Result<(), String> {
    let target = PathBuf::from(&path);
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(&target)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(windows)]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", target.display()))
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let folder = target.parent().unwrap_or(&target);
        Command::new("xdg-open")
            .arg(folder)
            .spawn()
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn run_export(
    app: Option<&AppHandle>,
    slot: Arc<Mutex<Option<Child>>>,
    cancelled: Arc<AtomicBool>,
    folder: &str,
    document: &ProjectDocument,
) -> Result<ExportResult, String> {
    if slot.lock().unwrap().is_some() {
        return Err("ya hay una exportación en curso".to_string());
    }
    cancelled.store(false, Ordering::SeqCst);

    let folder = PathBuf::from(folder);
    let video_path = document
        .video
        .as_ref()
        .map(|video| folder.join(&video.file_name))
        .ok_or_else(|| "el proyecto no tiene vídeo".to_string())?;
    let info = probe_video_path(&video_path)?;
    let export_dir = folder.join("export");
    fs::create_dir_all(&export_dir).map_err(|error| error.to_string())?;

    let width = document.export.width;
    let (canvas_width, canvas_height) = document.frame.format.pixel_size(width.get());
    let crop = CropGeometry::new(
        Size::new(f64::from(info.width), f64::from(info.height)),
        Size::new(f64::from(canvas_width), f64::from(canvas_height)),
        document.frame.zoom,
        Point::new(document.frame.center_x, document.frame.center_y),
    );

    let subtitles = if document.subtitles.included && !document.subtitles.cues.is_empty() {
        Some(write_subtitles(app, &export_dir, document)?)
    } else {
        None
    };

    let encoder = platform_encoder()?;
    let stem = output_stem(&document.name, document, width);
    let temporary_name = format!(".{stem}.part.mp4");
    let final_name = format!("{stem}.mp4");
    let plan = ExportPlan::new_with_encoder(
        &video_path,
        Path::new(&temporary_name),
        document.frame.format,
        &crop,
        info.has_audio,
        width,
        document.export.quality,
        subtitles,
        encoder,
    );

    emit(
        app,
        ExportProgress {
            stage: "video".to_string(),
            percent: 0.0,
            seconds: 0.0,
            speed: None,
        },
    );
    let status = spawn_and_track(
        app,
        &slot,
        &cancelled,
        &export_dir,
        &plan.arguments,
        info.duration,
    )?;
    if cancelled.load(Ordering::SeqCst) {
        let _ = fs::remove_file(export_dir.join(&temporary_name));
        return Err("exportación cancelada".to_string());
    }
    if !status {
        let _ = fs::remove_file(export_dir.join(&temporary_name));
        return Err("FFmpeg no pudo completar la exportación".to_string());
    }
    let final_path = export_dir.join(&final_name);
    fs::rename(export_dir.join(&temporary_name), &final_path).map_err(|error| error.to_string())?;
    emit(
        app,
        ExportProgress {
            stage: "done".to_string(),
            percent: 100.0,
            seconds: info.duration,
            speed: None,
        },
    );

    let mut poster_path = None;
    let mut warning = None;
    if document.export.poster {
        emit(
            app,
            ExportProgress {
                stage: "poster".to_string(),
                percent: 100.0,
                seconds: info.duration,
                speed: None,
            },
        );
        let poster_name = format!("{stem}.jpg");
        let poster_plan = PosterPlan::new(
            &video_path,
            Path::new(&poster_name),
            document.frame.format,
            &crop,
            width,
        );
        match spawn_and_track(
            app,
            &slot,
            &cancelled,
            &export_dir,
            &poster_plan.arguments,
            0.0,
        ) {
            Ok(true) => poster_path = Some(export_dir.join(poster_name).display().to_string()),
            Ok(false) => warning = Some("el MP4 se guardó, pero el póster falló".to_string()),
            Err(error) => {
                warning = Some(format!("el MP4 se guardó, pero el póster falló: {error}"))
            }
        }
    }

    Ok(ExportResult {
        video_path: final_path.display().to_string(),
        poster_path,
        warning,
    })
}

fn spawn_and_track(
    app: Option<&AppHandle>,
    slot: &Arc<Mutex<Option<Child>>>,
    cancelled: &Arc<AtomicBool>,
    export_dir: &Path,
    arguments: &[String],
    duration: f64,
) -> Result<bool, String> {
    let mut child = Command::new(ffmpeg_binary())
        .args(arguments)
        .current_dir(export_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("no se pudo ejecutar ffmpeg: {error}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "ffmpeg no tiene salida de progreso".to_string())?;
    let stderr = child.stderr.take();
    let stderr_thread = std::thread::spawn(move || {
        let mut buffer = String::new();
        if let Some(mut stderr) = stderr {
            let _ = stderr.read_to_string(&mut buffer);
        }
        buffer
    });
    *slot.lock().unwrap() = Some(child);

    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if let Some(seconds) = progress_seconds(&line) {
            let percent = if duration > 0.0 {
                (seconds / duration * 100.0).min(99.9)
            } else {
                0.0
            };
            emit(
                app,
                ExportProgress {
                    stage: "video".to_string(),
                    percent,
                    seconds,
                    speed: None,
                },
            );
        }
    }

    let status = slot
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| "la exportación perdió su proceso".to_string())?
        .wait()
        .map_err(|error| error.to_string())?;
    let stderr = stderr_thread.join().unwrap_or_default();
    if !status.success() && !cancelled.load(Ordering::SeqCst) && !stderr.trim().is_empty() {
        return Err(stderr.trim().to_string());
    }
    Ok(status.success())
}

fn emit(app: Option<&AppHandle>, progress: ExportProgress) {
    if let Some(app) = app {
        let _ = app.emit("export-progress", progress);
    }
}

fn progress_seconds(line: &str) -> Option<f64> {
    let value = line
        .strip_prefix("out_time_us=")
        .or_else(|| line.strip_prefix("out_time_ms="))?;
    let microseconds: u64 = value.trim().parse().ok()?;
    Some(microseconds as f64 / 1_000_000.0)
}

fn write_subtitles(
    app: Option<&AppHandle>,
    export_dir: &Path,
    document: &ProjectDocument,
) -> Result<SubtitleBurn, String> {
    let cues: Vec<SubtitleDraft> = document
        .subtitles
        .cues
        .iter()
        .map(|cue| SubtitleDraft {
            start: cue.start,
            end: cue.end,
            text: cue.text.clone(),
            words: cue
                .words
                .iter()
                .map(|word| SubtitleWord {
                    text: word.text.clone(),
                    start: word.start,
                    end: word.end,
                })
                .collect(),
        })
        .collect();

    let font = document.subtitles.font;
    let mut style = SubtitleStyle::for_font(font);
    style.reference_size = document.subtitles.size;
    style.margin_percent = document.subtitles.margin_percent;

    let font_path = font_path(app, font);
    let font_scale = font_path
        .as_ref()
        .and_then(|path| fs::read(path).ok())
        .and_then(|data| FontMetrics::parse(&data))
        .map(|metrics| metrics.typo_scale())
        .unwrap_or(1.0);

    let ass = AssBuilder::document(&cues, document.frame.format, &style, &[], font_scale);
    fs::write(export_dir.join("subs.ass"), ass).map_err(|error| error.to_string())?;

    if let Some(path) = font_path {
        let fonts_dir = export_dir.join("fonts");
        fs::create_dir_all(&fonts_dir).map_err(|error| error.to_string())?;
        if let Some(name) = path.file_name() {
            fs::copy(&path, fonts_dir.join(name)).map_err(|error| error.to_string())?;
        }
    }

    Ok(SubtitleBurn {
        file_name: "subs.ass".to_string(),
        fonts_folder: Some("fonts".to_string()),
    })
}

fn font_path(app: Option<&AppHandle>, font: CaptionerFont) -> Option<PathBuf> {
    if let Some(app) = app {
        if let Ok(resources) = app.path().resource_dir() {
            let candidate = resources.join("fonts").join(font.file_name());
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    let dev = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fonts")
        .join(font.file_name());
    dev.exists().then_some(dev)
}

fn output_stem(name: &str, document: &ProjectDocument, width: ExportWidth) -> String {
    let name = slug(name);
    let format = document.frame.format.title().replace(':', "x");
    format!("{name} {format} {}p", width.get())
}

fn slug(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || matches!(character, ' ' | '-' | '_') {
                character
            } else {
                '-'
            }
        })
        .collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() {
        "Captioner".to_string()
    } else {
        cleaned.chars().take(80).collect()
    }
}

pub(crate) fn ffmpeg_binary() -> PathBuf {
    if let Ok(path) = std::env::var("CAPTIONER_FFMPEG") {
        return PathBuf::from(path);
    }
    let name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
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

fn platform_encoder() -> Result<&'static str, String> {
    let candidates: &[&str] = if cfg!(target_os = "macos") {
        &["h264_videotoolbox"]
    } else if cfg!(windows) {
        &["libopenh264", "h264_mf"]
    } else {
        &["libopenh264"]
    };
    for candidate in candidates {
        if encoder_available(candidate) {
            return Ok(candidate);
        }
    }
    Err(format!(
        "no hay codificador H.264 disponible; se esperaba {}",
        candidates.join(" o ")
    ))
}

fn encoder_available(name: &str) -> bool {
    Command::new(ffmpeg_binary())
        .args(["-hide_banner", "-encoders"])
        .output()
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .any(|line| line.split_whitespace().nth(1) == Some(name))
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpreta_el_tiempo_de_progreso() {
        assert_eq!(progress_seconds("out_time_us=2500000"), Some(2.5));
        assert_eq!(progress_seconds("out_time_ms=500000"), Some(0.5));
        assert_eq!(progress_seconds("speed=1.2x"), None);
    }

    #[test]
    fn limpia_el_nombre_de_salida() {
        assert_eq!(slug("Losantos: clip/1"), "Losantos- clip-1");
        assert_eq!(slug("   "), "Captioner");
    }

    #[test]
    #[ignore = "requiere ffmpeg y ffprobe"]
    fn exporta_un_proyecto_real_desde_la_shell() {
        use captioner_core::{
            ExportQuality, ExportSettings, Frame, SCHEMA, SCHEMA_VERSION, Subtitles, VideoFormat,
            VideoRef, WorkflowStep,
        };

        let ok = Command::new(ffmpeg_binary())
            .arg("-version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);
        if !ok {
            eprintln!("ffmpeg no disponible; prueba omitida");
            return;
        }

        let dir = tempfile::tempdir().expect("temporal");
        let folder = dir.path().join("Proyecto");
        fs::create_dir_all(&folder).expect("carpeta");
        let input = folder.join("clip.mp4");
        let generated = Command::new(ffmpeg_binary())
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=1280x720:rate=30:duration=2",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=2",
                "-c:v",
                "mpeg4",
                "-q:v",
                "3",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&input)
            .output()
            .expect("generar vídeo");
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );

        let now = chrono::Utc::now();
        let document = ProjectDocument {
            schema: SCHEMA.to_string(),
            schema_version: SCHEMA_VERSION,
            name: "Proyecto".to_string(),
            created_at: now,
            updated_at: now,
            video: Some(VideoRef {
                file_name: "clip.mp4".to_string(),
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
                width: ExportWidth::SMALL,
                quality: ExportQuality::High,
                poster: true,
            },
            last_step: Some(WorkflowStep::Export),
            imported_from: None,
        };
        document.write(&folder).expect("guardar proyecto");

        let state = ExportState::default();
        let result = run_export(
            None,
            state.child.clone(),
            state.cancelled.clone(),
            folder.to_str().expect("ruta"),
            &document,
        )
        .expect("exportar");

        let info = probe_video_path(Path::new(&result.video_path)).expect("ffprobe de salida");
        assert_eq!((info.width, info.height), (640, 854));
        assert!(info.has_audio);
        assert!(Path::new(&result.video_path).exists());
        let poster = result.poster_path.expect("póster");
        assert!(Path::new(&poster).exists());

        let leftovers: Vec<String> = fs::read_dir(folder.join("export"))
            .expect("export")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".part.mp4"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }
}
