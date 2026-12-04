//! Documento de proyecto de Captioner y su almacenamiento.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ProjectError;
use crate::format::{CaptionerFont, ExportQuality, ExportWidth, VideoFormat, WorkflowStep};

/// Identificador del esquema del documento.
pub const SCHEMA: &str = "captioner.project";
/// Versión del esquema que escribe esta app.
pub const SCHEMA_VERSION: u32 = 1;
/// Nombre del archivo del proyecto nuevo.
pub const FILE_NAME: &str = "captioner.json";
/// Nombre del archivo de la app Swift.
pub const LEGACY_FILE_NAME: &str = "project.json";

/// Todo lo que un proyecto necesita en disco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDocument {
    pub schema: String,
    pub schema_version: u32,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub video: Option<VideoRef>,
    pub frame: Frame,
    pub subtitles: Subtitles,
    pub export: ExportSettings,
    pub last_step: Option<WorkflowStep>,
    pub imported_from: Option<ImportedFrom>,
}

/// Vídeo copiado dentro de la carpeta del proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoRef {
    pub file_name: String,
}

/// Encuadre del vídeo en el lienzo de salida.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    pub format: VideoFormat,
    pub zoom: f64,
    pub center_x: f64,
    pub center_y: f64,
}

/// Subtítulos y estilo del proyecto.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtitles {
    pub included: bool,
    pub font: CaptionerFont,
    pub size: f64,
    pub margin_percent: f64,
    pub cues: Vec<Cue>,
}

/// Un tramo de subtítulo con tiempos por palabra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cue {
    pub id: Uuid,
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub words: Vec<Word>,
}

/// Una palabra con su tiempo en el audio original.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Word {
    pub text: String,
    pub start: f64,
    pub end: f64,
}

/// Ajustes de exportación del proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportSettings {
    pub width: ExportWidth,
    pub quality: ExportQuality,
    pub poster: bool,
}

/// Procedencia del documento cuando nace de un `project.json` v1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedFrom {
    pub file: String,
    pub version: u32,
    pub updated_at: DateTime<Utc>,
    pub imported_at: DateTime<Utc>,
}

impl ProjectDocument {
    /// Ruta del documento dentro de la carpeta del proyecto.
    pub fn file_path(folder: &Path) -> PathBuf {
        folder.join(FILE_NAME)
    }

    /// Comprueba las invariantes del documento.
    pub fn validate(&self) -> Result<(), ProjectError> {
        if self.schema != SCHEMA {
            return Err(ProjectError::UnsupportedSchema(self.schema.clone()));
        }
        if self.schema_version > SCHEMA_VERSION {
            return Err(ProjectError::UnsupportedVersion(self.schema_version));
        }
        if self.schema_version != SCHEMA_VERSION {
            return Err(ProjectError::validation(format!(
                "versión de esquema no soportada: {}",
                self.schema_version
            )));
        }
        self.frame.validate()?;
        self.subtitles.validate()?;
        Ok(())
    }

    /// Lee y valida `captioner.json` en la carpeta indicada.
    pub fn read(folder: &Path) -> Result<Self, ProjectError> {
        let path = Self::file_path(folder);
        let data = fs::read_to_string(&path).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                ProjectError::missing(&path)
            } else {
                ProjectError::io(&path, error)
            }
        })?;
        let document: Self =
            serde_json::from_str(&data).map_err(|source| ProjectError::invalid(&path, source))?;
        document.validate()?;
        Ok(document)
    }

    /// Comprueba que la carpeta contiene un documento legible.
    pub fn is_readable(folder: &Path) -> bool {
        Self::read(folder).is_ok()
    }

    /// Escribe `captioner.json` de forma atómica.
    ///
    /// El JSON se emite con claves ordenadas y salto de línea final. Se escribe
    /// en un temporal de la misma carpeta y se renombra al terminar.
    pub fn write(&self, folder: &Path) -> Result<(), ProjectError> {
        self.validate()?;
        fs::create_dir_all(folder).map_err(|error| ProjectError::io(folder, error))?;

        let value =
            serde_json::to_value(self).map_err(|source| ProjectError::invalid(folder, source))?;
        let mut text = serde_json::to_string_pretty(&value)
            .map_err(|source| ProjectError::invalid(folder, source))?;
        text.push('\n');

        let target = Self::file_path(folder);
        let mut temporary = tempfile::NamedTempFile::new_in(folder)
            .map_err(|error| ProjectError::io(folder, error))?;
        temporary
            .write_all(text.as_bytes())
            .map_err(|error| ProjectError::io(&target, error))?;
        temporary
            .flush()
            .map_err(|error| ProjectError::io(&target, error))?;
        temporary
            .persist(&target)
            .map_err(|error| ProjectError::Io {
                path: target.display().to_string(),
                source: error.error,
            })?;
        Ok(())
    }
}

impl Frame {
    fn validate(&self) -> Result<(), ProjectError> {
        if !self.zoom.is_finite() || !(1.0..=4.0).contains(&self.zoom) {
            return Err(ProjectError::validation(format!(
                "zoom fuera del rango 1-4: {}",
                self.zoom
            )));
        }
        for (name, value) in [("centerX", self.center_x), ("centerY", self.center_y)] {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                return Err(ProjectError::validation(format!(
                    "{name} fuera del rango 0-1: {value}"
                )));
            }
        }
        Ok(())
    }
}

impl Subtitles {
    fn validate(&self) -> Result<(), ProjectError> {
        if !self.size.is_finite() || self.size <= 0.0 {
            return Err(ProjectError::validation(format!(
                "tamaño de subtítulo inválido: {}",
                self.size
            )));
        }
        if !self.margin_percent.is_finite() || !(0.0..=50.0).contains(&self.margin_percent) {
            return Err(ProjectError::validation(format!(
                "margen de subtítulo fuera del rango 0-50: {}",
                self.margin_percent
            )));
        }
        for (index, cue) in self.cues.iter().enumerate() {
            validate_span(cue.start, cue.end, &format!("tramo {index}"))?;
            for (word_index, word) in cue.words.iter().enumerate() {
                validate_span(
                    word.start,
                    word.end,
                    &format!("palabra {word_index} del tramo {index}"),
                )?;
            }
        }
        Ok(())
    }
}

fn validate_span(start: f64, end: f64, label: &str) -> Result<(), ProjectError> {
    if !start.is_finite() || !end.is_finite() {
        return Err(ProjectError::validation(format!(
            "{label}: tiempos no finitos"
        )));
    }
    if start < 0.0 {
        return Err(ProjectError::validation(format!(
            "{label}: inicio negativo ({start})"
        )));
    }
    if start > end {
        return Err(ProjectError::validation(format!(
            "{label}: inicio {start} posterior al fin {end}"
        )));
    }
    Ok(())
}
