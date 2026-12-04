//! Núcleo de dominio de Captioner.
//!
//! Este crate no depende de Tauri, Wry ni WebKit. Aquí viven la geometría de
//! recorte, los subtítulos, los proyectos y los planes de exportación.

pub mod ass;
pub mod error;
pub mod export;
pub mod font_metrics;
pub mod format;
pub mod geometry;
pub mod legacy;
pub mod model;
pub mod subtitles;
pub mod timecode;

pub use ass::{AssBuilder, SubtitleStyle};
pub use error::ProjectError;
pub use export::{ExportPlan, PosterPlan, SubtitleBurn};
pub use font_metrics::FontMetrics;
pub use format::{
    CaptionerFont, ExportEstimate, ExportQuality, ExportWidth, SocialPreset, VideoFormat,
    WorkflowStep,
};
pub use geometry::{CropGeometry, PixelRect, Point, Rect, Size};
pub use legacy::{ImportOutcome, import_folder, import_legacy_json};
pub use model::{
    Cue, ExportSettings, FILE_NAME, Frame, ImportedFrom, LEGACY_FILE_NAME, ProjectDocument, SCHEMA,
    SCHEMA_VERSION, Subtitles, VideoRef, Word,
};
pub use subtitles::{
    SubtitleBuilder, SubtitleDraft, SubtitleTiming, SubtitleWord, TranscribedSegment,
};
pub use timecode::Timecode;

/// Nombre visible del producto.
pub const PRODUCT_NAME: &str = "Captioner";

/// Comprueba que el crate está enlazado y operativo.
pub fn is_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_nucleo_esta_listo() {
        assert!(is_ready());
        assert_eq!(PRODUCT_NAME, "Captioner");
    }
}
