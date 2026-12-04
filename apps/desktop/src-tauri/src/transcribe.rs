//! Descarga del modelo y transcripción local con whisper.cpp.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use uuid::Uuid;
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
};

use captioner_core::{
    ProjectDocument, SubtitleBuilder, SubtitleTiming, SubtitleWord, TranscribedSegment,
    WorkflowStep,
};

use crate::export::ffmpeg_binary;

pub const MODEL_FILE: &str = "ggml-large-v3-turbo-q5_0.bin";
const MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin";

#[derive(Default)]
pub struct TranscribeState {
    cancelled: Arc<AtomicBool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelStatus {
    pub path: String,
    pub exists: bool,
    pub size: u64,
    pub managed: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelProgress {
    pub received: u64,
    pub total: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscribeProgress {
    pub percent: f64,
    pub stage: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionResult {
    pub document: ProjectDocument,
    pub cues: usize,
    pub words: usize,
}

#[tauri::command]
pub fn model_status(app: AppHandle) -> ModelStatus {
    let path = model_path(&app);
    let size = fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    let managed = env_model_path().is_none();
    ModelStatus {
        path: path.display().to_string(),
        exists: size > 0,
        size,
        managed,
    }
}

#[tauri::command]
pub async fn download_model(app: AppHandle) -> Result<ModelStatus, String> {
    tauri::async_runtime::spawn_blocking(move || download_model_sync(&app))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn transcribe_project(
    app: AppHandle,
    state: State<'_, TranscribeState>,
    folder: String,
    language: Option<String>,
) -> Result<TranscriptionResult, String> {
    let cancelled = state.cancelled.clone();
    state.cancelled.store(false, Ordering::SeqCst);
    let model = model_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        transcribe_sync(
            Some(&app),
            cancelled,
            Path::new(&folder),
            language.as_deref(),
            &model,
        )
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn cancel_transcription(state: State<'_, TranscribeState>) -> bool {
    state.cancelled.store(true, Ordering::SeqCst);
    true
}

fn model_path(app: &AppHandle) -> PathBuf {
    if let Some(path) = env_model_path() {
        return path;
    }
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("models")
        .join(MODEL_FILE)
}

fn env_model_path() -> Option<PathBuf> {
    let value = std::env::var("CAPTIONER_WHISPER_MODEL").ok()?;
    let path = PathBuf::from(value);
    path.exists().then_some(path)
}

fn download_model_sync(app: &AppHandle) -> Result<ModelStatus, String> {
    let target = model_path(app);
    if target.exists() {
        return Ok(model_status(app.clone()));
    }
    let folder = target.parent().ok_or("ruta de modelo inválida")?;
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let temporary = target.with_extension("download");

    let url = std::env::var("CAPTIONER_WHISPER_URL").unwrap_or_else(|_| MODEL_URL.to_string());
    let response = ureq::get(&url)
        .call()
        .map_err(|error| format!("no se pudo descargar el modelo: {error}"))?;
    let total = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = response.into_reader();
    let mut file = fs::File::create(&temporary).map_err(|error| error.to_string())?;
    let mut buffer = vec![0_u8; 256 * 1024];
    let mut received: u64 = 0;
    let mut last_emit: u64 = 0;

    loop {
        let read = reader
            .read(&mut buffer)
            .map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])
            .map_err(|error| error.to_string())?;
        received += read as u64;
        if received - last_emit > 1024 * 1024 {
            last_emit = received;
            let percent = if total > 0 {
                received as f64 / total as f64 * 100.0
            } else {
                0.0
            };
            let _ = app.emit(
                "model-progress",
                ModelProgress {
                    received,
                    total,
                    percent,
                },
            );
        }
    }
    file.flush().map_err(|error| error.to_string())?;
    drop(file);

    if total > 0 && received != total {
        let _ = fs::remove_file(&temporary);
        return Err(format!("descarga incompleta: {received} de {total} bytes"));
    }
    fs::rename(&temporary, &target).map_err(|error| error.to_string())?;
    let _ = app.emit(
        "model-progress",
        ModelProgress {
            received,
            total,
            percent: 100.0,
        },
    );
    Ok(model_status(app.clone()))
}

fn transcribe_sync(
    app: Option<&AppHandle>,
    cancelled: Arc<AtomicBool>,
    folder: &Path,
    language: Option<&str>,
    model: &Path,
) -> Result<TranscriptionResult, String> {
    let mut document = ProjectDocument::read(folder).map_err(|error| error.to_string())?;
    let video = document
        .video
        .as_ref()
        .map(|video| folder.join(&video.file_name))
        .ok_or_else(|| "el proyecto no tiene vídeo".to_string())?;
    if !model.exists() {
        return Err("el modelo de voz no está descargado".to_string());
    }

    let temporary = tempfile::tempdir().map_err(|error| error.to_string())?;
    let audio = temporary.path().join("audio.wav");
    extract_audio(&video, &audio)?;

    let samples = read_wav(&audio)?;
    if samples.len() < 1_600 {
        return Err("el audio es demasiado corto para transcribir".to_string());
    }

    emit_transcribe(app, 0.0, "loading");
    let mut context_params = WhisperContextParameters::default();
    if std::env::var("CAPTIONER_WHISPER_CPU").is_ok() {
        context_params.use_gpu(false);
    }
    let context = WhisperContext::new_with_params(model, context_params)
        .map_err(|error| format!("no se pudo cargar el modelo: {error}"))?;
    let mut whisper_state = context
        .create_state()
        .map_err(|error| format!("no se pudo preparar whisper: {error}"))?;

    let threads = std::env::var("CAPTIONER_WHISPER_THREADS")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|value| value.get())
                .unwrap_or(4)
                .min(8) as i32
        })
        .clamp(1, 32);
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_n_threads(threads);
    params.set_language(language);
    params.set_translate(false);
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);
    params.set_token_timestamps(true);
    params.set_no_context(true);

    let app_progress = app.cloned();
    params.set_progress_callback_safe(move |percent| {
        emit_transcribe(app_progress.as_ref(), f64::from(percent), "transcribing");
    });
    let abort_flag = Arc::into_raw(cancelled.clone()) as *mut std::ffi::c_void;
    unsafe {
        params.set_abort_callback(Some(abort_callback));
        params.set_abort_callback_user_data(abort_flag);
    }

    let result = whisper_state.full(params, &samples);
    unsafe {
        drop(Arc::from_raw(abort_flag as *const AtomicBool));
    }
    if cancelled.load(Ordering::SeqCst) {
        emit_transcribe(app, 100.0, "cancelled");
        return Err("transcripción cancelada".to_string());
    }
    result.map_err(|error| format!("la transcripción falló: {error}"))?;

    let segments = collect_segments(&whisper_state)?;
    let drafts = SubtitleBuilder::cues(&segments);
    let cues: Vec<_> = drafts
        .into_iter()
        .map(|draft| captioner_core::Cue {
            id: Uuid::new_v4(),
            start: draft.start,
            end: draft.end,
            text: draft.text,
            words: draft.words,
        })
        .collect();
    let words = cues.iter().map(|cue| cue.words.len()).sum();

    document.subtitles.cues = cues.clone();
    document.subtitles.included = true;
    document.last_step = Some(WorkflowStep::Subtitles);
    document.updated_at = chrono::Utc::now();
    document.write(folder).map_err(|error| error.to_string())?;
    emit_transcribe(app, 100.0, "done");

    Ok(TranscriptionResult {
        document,
        cues: cues.len(),
        words,
    })
}

fn extract_audio(video: &Path, destination: &Path) -> Result<(), String> {
    let output = std::process::Command::new(ffmpeg_binary())
        .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
        .arg(video)
        .args(["-vn", "-ac", "1", "-ar", "16000", "-f", "wav"])
        .arg(destination)
        .output()
        .map_err(|error| format!("no se pudo ejecutar ffmpeg: {error}"))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if message.is_empty() {
            "no se pudo extraer el audio".to_string()
        } else {
            message
        });
    }
    Ok(())
}

fn read_wav(path: &Path) -> Result<Vec<f32>, String> {
    let mut reader = hound::WavReader::open(path).map_err(|error| error.to_string())?;
    let spec = reader.spec();
    if spec.channels != 1 || spec.sample_rate != 16_000 {
        return Err("el audio extraído no es mono a 16 kHz".to_string());
    }
    match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string()),
        hound::SampleFormat::Int if spec.bits_per_sample <= 16 => reader
            .samples::<i16>()
            .map(|sample| {
                sample
                    .map(|value| f32::from(value) / 32_768.0)
                    .map_err(|error| error.to_string())
            })
            .collect(),
        hound::SampleFormat::Int => reader
            .samples::<i32>()
            .map(|sample| {
                sample
                    .map(|value| value as f32 / 2_147_483_648.0)
                    .map_err(|error| error.to_string())
            })
            .collect(),
    }
}

fn collect_segments(state: &WhisperState) -> Result<Vec<TranscribedSegment>, String> {
    let mut segments = Vec::new();
    for index in 0..state.full_n_segments() {
        let Some(segment) = state.get_segment(index) else {
            continue;
        };
        let start = segment.start_timestamp() as f64 / 100.0;
        let end = segment.end_timestamp() as f64 / 100.0;
        if end <= start {
            continue;
        }
        let mut words: Vec<SubtitleWord> = Vec::new();
        let mut current = String::new();
        let mut current_start = 0.0;
        let mut current_end = 0.0;
        let mut any_time = false;

        for token_index in 0..segment.n_tokens() {
            let Some(token) = segment.get_token(token_index) else {
                continue;
            };
            let Ok(text) = token.to_str_lossy() else {
                continue;
            };
            let content = text.trim_start();
            if content.is_empty() || content.starts_with("[_") || content.starts_with("<|") {
                continue;
            }
            let data = token.token_data();
            if data.t1 > 0 {
                any_time = true;
            }
            let token_start = (data.t0.max(0) as f64) / 100.0;
            let token_end = (data.t1.max(0) as f64) / 100.0;
            let leading_space = text.starts_with(' ');

            if leading_space && !current.is_empty() {
                words.push(SubtitleWord {
                    text: current.trim().to_string(),
                    start: current_start,
                    end: current_end,
                });
                current.clear();
            }
            if current.is_empty() {
                current_start = token_start;
            }
            current.push_str(content);
            current_end = token_end;
        }
        if !current.trim().is_empty() {
            words.push(SubtitleWord {
                text: current.trim().to_string(),
                start: current_start,
                end: current_end,
            });
        }
        words.retain(|word| !word.text.is_empty());

        if !any_time || words.iter().all(|word| word.end <= word.start) {
            let text = SubtitleBuilder::join(
                &words
                    .iter()
                    .map(|word| word.text.as_str())
                    .collect::<Vec<_>>(),
            );
            if text.is_empty() {
                continue;
            }
            words = SubtitleTiming::redistribute(&text, start, end);
        }

        let text = SubtitleBuilder::join(
            &words
                .iter()
                .map(|word| word.text.as_str())
                .collect::<Vec<_>>(),
        );
        if text.is_empty() {
            continue;
        }
        segments.push(TranscribedSegment {
            text,
            start,
            end,
            words,
        });
    }
    Ok(segments)
}

unsafe extern "C" fn abort_callback(data: *mut std::ffi::c_void) -> bool {
    if data.is_null() {
        return false;
    }
    let flag = unsafe { &*(data as *const AtomicBool) };
    flag.load(Ordering::Relaxed)
}

fn emit_transcribe(app: Option<&AppHandle>, percent: f64, stage: &str) {
    if let Some(app) = app {
        let _ = app.emit(
            "transcribe-progress",
            TranscribeProgress {
                percent,
                stage: stage.to_string(),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_modelo_por_defecto_es_el_turbo_cuantizado() {
        assert!(MODEL_FILE.contains("large-v3-turbo"));
    }

    #[test]
    #[ignore = "requiere ffmpeg y un modelo local"]
    fn cancela_la_transcripcion_sin_caer() {
        use captioner_core::{
            ExportQuality, ExportSettings, Frame, SCHEMA, SCHEMA_VERSION, Subtitles, VideoFormat,
            VideoRef, WorkflowStep,
        };

        let model = env_model_path().or_else(|| {
            let path = PathBuf::from("/tmp/ggml-tiny.bin");
            path.exists().then_some(path)
        });
        let Some(model) = model else {
            eprintln!("modelo no disponible; prueba omitida");
            return;
        };

        let dir = tempfile::tempdir().expect("temporal");
        let folder = dir.path().join("Proyecto");
        fs::create_dir_all(&folder).expect("carpeta");
        let video = folder.join("clip.mp4");
        let generated = std::process::Command::new(ffmpeg_binary())
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=640x360:rate=10:duration=3",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=3",
                "-c:v",
                "mpeg4",
                "-q:v",
                "4",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&video)
            .output()
            .expect("generar vídeo");
        assert!(generated.status.success());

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
                format: VideoFormat::Square,
                zoom: 1.0,
                center_x: 0.5,
                center_y: 0.5,
            },
            subtitles: Subtitles {
                included: true,
                font: captioner_core::CaptionerFont::Anton,
                size: 38.0,
                margin_percent: 16.0,
                cues: Vec::new(),
            },
            export: ExportSettings {
                width: captioner_core::ExportWidth::SMALL,
                quality: ExportQuality::High,
                poster: false,
            },
            last_step: Some(WorkflowStep::Subtitles),
            imported_from: None,
        };
        document.write(&folder).expect("guardar");

        let cancelled = Arc::new(AtomicBool::new(true));
        let result = transcribe_sync(None, cancelled, &folder, Some("es"), &model);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("cancelada"));
        let saved = ProjectDocument::read(&folder).expect("leer");
        assert!(saved.subtitles.cues.is_empty());
    }
}
