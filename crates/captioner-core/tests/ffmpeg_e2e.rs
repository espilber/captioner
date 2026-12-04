//! Prueba de extremo a extremo con FFmpeg real.
//!
//! Requiere `ffmpeg` y `ffprobe`. Está ignorada por defecto para no depender de
//! ellos en el CI:
//!
//! ```text
//! cargo test --test ffmpeg_e2e -- --ignored --nocapture
//! ```

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use captioner_core::{
    AssBuilder, CropGeometry, ExportPlan, ExportQuality, ExportWidth, Point, PosterPlan, Size,
    SubtitleBurn, SubtitleDraft, SubtitleStyle, SubtitleWord, VideoFormat,
};
use tempfile::tempdir;

fn has(tool: &str) -> bool {
    Command::new(tool)
        .arg("-version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn probe(path: &Path) -> serde_json::Value {
    let output = Command::new("ffprobe")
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
        .expect("ffprobe");
    assert!(output.status.success(), "ffprobe falló");
    serde_json::from_slice(&output.stdout).expect("json de ffprobe")
}

#[test]
#[ignore = "requiere ffmpeg y ffprobe"]
fn exporta_mp4_y_poster_reales() {
    if !has("ffmpeg") || !has("ffprobe") {
        eprintln!("ffmpeg o ffprobe no disponibles; prueba omitida");
        return;
    }

    let dir = tempdir().expect("temporal");
    let input = dir.path().join("in.mp4");
    let generated = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=1280x720:rate=30:duration=5",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=5",
            "-c:v",
            "h264_videotoolbox",
            "-b:v",
            "2M",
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

    let fonts = dir.path().join("fonts");
    fs::create_dir_all(&fonts).expect("carpeta de fuentes");
    let font =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/Anton-Regular.ttf");
    fs::copy(font, fonts.join("Anton-Regular.ttf")).expect("copiar Anton");

    let cue = SubtitleDraft {
        start: 0.2,
        end: 2.5,
        text: "Hola mundo".to_string(),
        words: vec![
            SubtitleWord {
                text: "Hola".to_string(),
                start: 0.2,
                end: 1.0,
            },
            SubtitleWord {
                text: "mundo".to_string(),
                start: 1.0,
                end: 2.5,
            },
        ],
    };
    let ass = AssBuilder::document(
        &[cue],
        VideoFormat::ThreeFour,
        &SubtitleStyle::default(),
        &[],
        1.0,
    );
    fs::write(dir.path().join("subs.ass"), ass).expect("escribir ASS");

    let crop = CropGeometry::new(
        Size::new(1280.0, 720.0),
        Size::new(640.0, 854.0),
        1.0,
        Point::new(0.5, 0.5),
    );
    let plan = ExportPlan::new(
        &input,
        Path::new("out.mp4"),
        VideoFormat::ThreeFour,
        &crop,
        true,
        ExportWidth::SMALL,
        ExportQuality::High,
        Some(SubtitleBurn {
            file_name: "subs.ass".to_string(),
            fonts_folder: Some("fonts".to_string()),
        }),
    );
    let result = Command::new("ffmpeg")
        .args(&plan.arguments)
        .current_dir(dir.path())
        .output()
        .expect("ffmpeg");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let video = dir.path().join("out.mp4");
    assert!(video.exists());
    let info = probe(&video);
    let stream = info["streams"]
        .as_array()
        .expect("streams")
        .iter()
        .find(|stream| stream["codec_type"] == "video")
        .expect("pista de vídeo");
    assert_eq!(stream["width"], 640);
    assert_eq!(stream["height"], 854);
    assert_eq!(stream["codec_name"], "h264");
    let has_audio = info["streams"]
        .as_array()
        .expect("streams")
        .iter()
        .any(|stream| stream["codec_type"] == "audio");
    assert!(has_audio);
    let duration: f64 = info["format"]["duration"]
        .as_str()
        .and_then(|value| value.parse().ok())
        .expect("duración");
    assert!((duration - 5.0).abs() < 0.2, "duración {duration}");

    let poster = PosterPlan::new(
        &input,
        Path::new("poster.jpg"),
        VideoFormat::ThreeFour,
        &crop,
        ExportWidth::SMALL,
    );
    let poster_result = Command::new("ffmpeg")
        .args(&poster.arguments)
        .current_dir(dir.path())
        .output()
        .expect("ffmpeg póster");
    assert!(
        poster_result.status.success(),
        "{}",
        String::from_utf8_lossy(&poster_result.stderr)
    );
    let poster_path = dir.path().join("poster.jpg");
    let size = fs::metadata(poster_path).expect("póster").len();
    assert!(size > 1_000, "póster demasiado pequeño: {size}");
}
