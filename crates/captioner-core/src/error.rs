//! Errores del dominio de proyectos.

use std::path::Path;

/// Errores de lectura, escritura, importación y validación de proyectos.
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("no se encuentra el proyecto en {0}")]
    MissingDocument(String),

    #[error("el proyecto usa una versión más nueva de la soportada ({0})")]
    UnsupportedVersion(u32),

    #[error("el documento no declara el esquema esperado ({0})")]
    UnsupportedSchema(String),

    #[error("documento inválido en {path}: {source}")]
    InvalidDocument {
        path: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("error de entrada o salida en {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("dato inválido: {0}")]
    Validation(String),

    #[error("ya existe un proyecto nuevo en {0} y no se sobrescribe")]
    AlreadyExists(String),
}

impl ProjectError {
    pub(crate) fn io(path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.display().to_string(),
            source,
        }
    }

    pub(crate) fn invalid(path: &Path, source: serde_json::Error) -> Self {
        Self::InvalidDocument {
            path: path.display().to_string(),
            source,
        }
    }

    pub(crate) fn missing(path: &Path) -> Self {
        Self::MissingDocument(path.display().to_string())
    }

    pub(crate) fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }
}
