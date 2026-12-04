//! Importador de una dirección desde el `project.json` v1 de la app Swift.

use std::fs;
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::ProjectError;
use crate::format::{CaptionerFont, ExportQuality, ExportWidth, VideoFormat, WorkflowStep};
use crate::model::{
    Cue, ExportSettings, FILE_NAME, Frame, ImportedFrom, LEGACY_FILE_NAME, ProjectDocument, SCHEMA,
    SCHEMA_VERSION, Subtitles, VideoRef, Word,
};

/// Resultado de importar un proyecto antiguo.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportOutcome {
    pub document: ProjectDocument,
    pub warnings: Vec<String>,
}

/// Importa el JSON de un `project.json` v1 sin tocar el disco.
pub fn import_legacy_json(
    json: &str,
    imported_at: DateTime<Utc>,
) -> Result<ImportOutcome, ProjectError> {
    let legacy: LegacyV1 = serde_json::from_str(json)
        .map_err(|source| ProjectError::invalid(Path::new(LEGACY_FILE_NAME), source))?;

    let mut warnings = Vec::new();
    let version = legacy.version.unwrap_or_else(|| {
        warnings.push("falta version; se asume 1".to_string());
        1
    });
    if version > SCHEMA_VERSION {
        return Err(ProjectError::UnsupportedVersion(version));
    }

    let format = match legacy.format_raw.as_deref() {
        Some("threeFour") => VideoFormat::ThreeFour,
        Some("fourFive") => VideoFormat::FourFive,
        Some("nineSixteen") => VideoFormat::NineSixteen,
        Some("square") => VideoFormat::Square,
        Some("fourThree") => VideoFormat::FourThree,
        Some("sixteenNine") => VideoFormat::SixteenNine,
        Some(other) => {
            warnings.push(format!("formatRaw no reconocido ({other}); se usa 3:4"));
            VideoFormat::ThreeFour
        }
        None => {
            warnings.push("falta formatRaw; se usa 3:4".to_string());
            VideoFormat::ThreeFour
        }
    };

    let font = match legacy.font_raw.as_deref() {
        Some(raw) => CaptionerFont::from_legacy(raw).unwrap_or_else(|| {
            warnings.push(format!("fontRaw no reconocido ({raw}); se usa Anton"));
            CaptionerFont::Anton
        }),
        None => {
            warnings.push("falta fontRaw; se usa Anton".to_string());
            CaptionerFont::Anton
        }
    };

    let step = match legacy.last_step_raw.as_deref() {
        Some(raw) => WorkflowStep::from_legacy(raw).or_else(|| {
            warnings.push(format!(
                "lastStepRaw no reconocido ({raw}); se deja sin paso"
            ));
            None
        }),
        None => None,
    };

    let width = match legacy.export_width {
        Some(value) => ExportWidth::try_from(value).unwrap_or_else(|_| {
            warnings.push(format!("exportWidth no admitido ({value}); se usa 1080"));
            ExportWidth::FULL
        }),
        None => {
            warnings.push("falta exportWidth; se usa 1080".to_string());
            ExportWidth::FULL
        }
    };

    let quality = match legacy.export_quality_raw.as_deref() {
        Some("high") => ExportQuality::High,
        Some("low") => ExportQuality::Low,
        Some(other) => {
            warnings.push(format!(
                "exportQualityRaw no reconocido ({other}); se usa Alta"
            ));
            ExportQuality::High
        }
        None => {
            warnings.push("falta exportQualityRaw; se usa Alta".to_string());
            ExportQuality::High
        }
    };

    let zoom = match legacy.zoom {
        Some(value) if value.is_finite() && (1.0..=4.0).contains(&value) => value,
        Some(value) => {
            warnings.push(format!("zoom fuera del rango 1-4 ({value}); se usa 1"));
            1.0
        }
        None => {
            warnings.push("falta zoom; se usa 1".to_string());
            1.0
        }
    };

    let center_x = match legacy.center_x {
        Some(value) if value.is_finite() && (0.0..=1.0).contains(&value) => value,
        Some(value) => {
            warnings.push(format!("centerX fuera del rango 0-1 ({value}); se usa 0.5"));
            0.5
        }
        None => {
            warnings.push("falta centerX; se usa 0.5".to_string());
            0.5
        }
    };

    let center_y = match legacy.center_y {
        Some(value) if value.is_finite() && (0.0..=1.0).contains(&value) => value,
        Some(value) => {
            warnings.push(format!("centerY fuera del rango 0-1 ({value}); se usa 0.5"));
            0.5
        }
        None => {
            warnings.push("falta centerY; se usa 0.5".to_string());
            0.5
        }
    };

    let size = match legacy.subtitle_size {
        Some(value) if value.is_finite() && value > 0.0 => value,
        Some(value) => {
            warnings.push(format!("subtitleSize inválido ({value}); se usa 38"));
            38.0
        }
        None => {
            warnings.push("falta subtitleSize; se usa 38".to_string());
            38.0
        }
    };

    let margin_percent = match legacy.subtitle_margin_percent {
        Some(value) if value.is_finite() && (0.0..=50.0).contains(&value) => value,
        Some(value) => {
            warnings.push(format!(
                "subtitleMarginPercent fuera del rango 0-50 ({value}); se usa 16"
            ));
            16.0
        }
        None => {
            warnings.push("falta subtitleMarginPercent; se usa 16".to_string());
            16.0
        }
    };

    let cues = legacy
        .cues
        .into_iter()
        .map(|cue| Cue {
            id: cue.id,
            start: cue.start,
            end: cue.end,
            text: cue.text,
            words: cue
                .words
                .into_iter()
                .map(|word| Word {
                    text: word.text,
                    start: word.start,
                    end: word.end,
                })
                .collect(),
        })
        .collect();

    let document = ProjectDocument {
        schema: SCHEMA.to_string(),
        schema_version: SCHEMA_VERSION,
        name: legacy.name,
        created_at: legacy.created_at,
        updated_at: legacy.updated_at,
        video: legacy
            .video_file_name
            .map(|file_name| VideoRef { file_name }),
        frame: Frame {
            format,
            zoom,
            center_x,
            center_y,
        },
        subtitles: Subtitles {
            included: legacy.include_subtitles.unwrap_or(true),
            font,
            size,
            margin_percent,
            cues,
        },
        export: ExportSettings {
            width,
            quality,
            poster: legacy.export_poster.unwrap_or(false),
        },
        last_step: step,
        imported_from: Some(ImportedFrom {
            file: LEGACY_FILE_NAME.to_string(),
            version,
            updated_at: legacy.updated_at,
            imported_at,
        }),
    };
    document.validate()?;
    Ok(ImportOutcome { document, warnings })
}

/// Lee `project.json` en la carpeta y escribe `captioner.json` al lado.
///
/// No modifica ni borra el proyecto antiguo ni el vídeo. Si ya existe
/// `captioner.json` y `overwrite` es falso, devuelve `AlreadyExists`.
pub fn import_folder(folder: &Path, overwrite: bool) -> Result<ImportOutcome, ProjectError> {
    let legacy_path = folder.join(LEGACY_FILE_NAME);
    let new_path = folder.join(FILE_NAME);
    if new_path.exists() && !overwrite {
        return Err(ProjectError::AlreadyExists(new_path.display().to_string()));
    }
    let json = fs::read_to_string(&legacy_path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ProjectError::missing(&legacy_path)
        } else {
            ProjectError::io(&legacy_path, error)
        }
    })?;
    let outcome = import_legacy_json(&json, Utc::now())?;
    outcome.document.write(folder)?;
    Ok(outcome)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyV1 {
    version: Option<u32>,
    name: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    video_file_name: Option<String>,
    format_raw: Option<String>,
    zoom: Option<f64>,
    center_x: Option<f64>,
    center_y: Option<f64>,
    include_subtitles: Option<bool>,
    export_poster: Option<bool>,
    export_width: Option<u32>,
    export_quality_raw: Option<String>,
    subtitle_size: Option<f64>,
    subtitle_margin_percent: Option<f64>,
    font_raw: Option<String>,
    last_step_raw: Option<String>,
    cues: Vec<LegacyCue>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyCue {
    id: Uuid,
    start: f64,
    end: f64,
    text: String,
    words: Vec<LegacyWord>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyWord {
    text: String,
    start: f64,
    end: f64,
}
