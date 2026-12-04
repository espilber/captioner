//! Planes de exportación y póster para FFmpeg.

use std::path::Path;

use crate::format::{ExportQuality, ExportWidth, VideoFormat};
use crate::geometry::CropGeometry;

/// Archivo ASS que se quema, relativo a la carpeta donde corre FFmpeg.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleBurn {
    pub file_name: String,
    /// Carpeta de fuentes relativa al directorio de trabajo; \`None\` usa las del
    /// sistema.
    pub fonts_folder: Option<String>,
}

/// Comando de FFmpeg que recorta, escala, quema subtítulos y conserva el audio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPlan {
    pub arguments: Vec<String>,
    pub output_size: (u32, u32),
}

impl ExportPlan {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        source: &Path,
        destination: &Path,
        format: VideoFormat,
        crop: &CropGeometry,
        has_audio: bool,
        width: ExportWidth,
        quality: ExportQuality,
        subtitles: Option<SubtitleBurn>,
    ) -> Self {
        Self::new_with_encoder(
            source,
            destination,
            format,
            crop,
            has_audio,
            width,
            quality,
            subtitles,
            "h264_videotoolbox",
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_with_encoder(
        source: &Path,
        destination: &Path,
        format: VideoFormat,
        crop: &CropGeometry,
        has_audio: bool,
        width: ExportWidth,
        quality: ExportQuality,
        subtitles: Option<SubtitleBurn>,
        encoder: &str,
    ) -> Self {
        let output_size = format.pixel_size(width.get());
        let rect = crop.export_rect();

        let mut filters = vec![
            format!("crop={}:{}:{}:{}", rect.width, rect.height, rect.x, rect.y),
            format!("scale={}:{}:flags=lanczos", output_size.0, output_size.1),
            "setsar=1".to_string(),
        ];
        if let Some(subtitles) = &subtitles {
            let mut ass = format!("ass={}", subtitles.file_name);
            if let Some(fonts_folder) = &subtitles.fonts_folder {
                ass.push_str(&format!(":fontsdir={fonts_folder}"));
            }
            filters.push(ass);
        }

        let mut arguments = vec![
            "-hide_banner".to_string(),
            "-loglevel".to_string(),
            "error".to_string(),
            "-y".to_string(),
            "-i".to_string(),
            source.to_string_lossy().into_owned(),
            "-vf".to_string(),
            filters.join(","),
            "-c:v".to_string(),
            encoder.to_string(),
            "-pix_fmt".to_string(),
            "yuv420p".to_string(),
            "-map".to_string(),
            "0:v:0".to_string(),
        ];

        let video_kbps = quality.video_bitrate_kbps(output_size.0);
        let max_kbps = quality.maxrate_kbps(output_size.0);
        if width == ExportWidth::SMALL {
            arguments.extend([
                "-r".to_string(),
                "30".to_string(),
                "-profile:v".to_string(),
                "main".to_string(),
                "-level".to_string(),
                "3.1".to_string(),
            ]);
        }
        arguments.extend([
            "-b:v".to_string(),
            format!("{video_kbps}k"),
            "-maxrate".to_string(),
            format!("{max_kbps}k"),
            "-bufsize".to_string(),
            format!("{}k", max_kbps * 2),
        ]);

        if has_audio {
            arguments.extend([
                "-map".to_string(),
                "0:a:0?".to_string(),
                "-c:a".to_string(),
                "aac".to_string(),
                "-b:a".to_string(),
                format!("{}k", quality.audio_bitrate_kbps(output_size.0)),
            ]);
            if width == ExportWidth::SMALL {
                arguments.extend(["-ar".to_string(), "44100".to_string()]);
            }
        } else {
            arguments.push("-an".to_string());
        }
        arguments.extend([
            "-movflags".to_string(),
            "+faststart".to_string(),
            "-progress".to_string(),
            "pipe:1".to_string(),
            "-nostats".to_string(),
            destination.to_string_lossy().into_owned(),
        ]);

        Self {
            arguments,
            output_size,
        }
    }
}

/// Comando de FFmpeg para el póster: primer fotograma recortado y escalado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PosterPlan {
    pub arguments: Vec<String>,
    pub output_size: (u32, u32),
}

impl PosterPlan {
    pub fn new(
        source: &Path,
        destination: &Path,
        format: VideoFormat,
        crop: &CropGeometry,
        width: ExportWidth,
    ) -> Self {
        let rect = crop.export_rect();
        let output_size = format.pixel_size(width.get());
        let filter = [
            format!("crop={}:{}:{}:{}", rect.width, rect.height, rect.x, rect.y),
            format!("scale={}:{}:flags=lanczos", output_size.0, output_size.1),
            "setsar=1".to_string(),
        ]
        .join(",");

        Self {
            arguments: vec![
                "-hide_banner".to_string(),
                "-loglevel".to_string(),
                "error".to_string(),
                "-y".to_string(),
                "-i".to_string(),
                source.to_string_lossy().into_owned(),
                "-vf".to_string(),
                filter,
                "-frames:v".to_string(),
                "1".to_string(),
                "-q:v".to_string(),
                "3".to_string(),
                "-pix_fmt".to_string(),
                "yuvj420p".to_string(),
                "-update".to_string(),
                "1".to_string(),
                destination.to_string_lossy().into_owned(),
            ],
            output_size,
        }
    }
}
