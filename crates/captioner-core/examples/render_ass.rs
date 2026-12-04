//! Escribe el ASS de un proyecto en la salida estándar.
//!
//! Uso: `cargo run -p captioner-core --example render_ass -- <carpeta>`

use std::path::{Path, PathBuf};

use captioner_core::{
    AssBuilder, CaptionerFont, FontMetrics, ProjectDocument, SubtitleDraft, SubtitleStyle,
    SubtitleWord,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("falta la carpeta del proyecto")?;
    let document = ProjectDocument::read(&folder)?;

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

    let style = SubtitleStyle::for_font(document.subtitles.font);
    let font_scale = font_scale(document.subtitles.font);
    let ass = AssBuilder::document(&cues, document.frame.format, &style, &[], font_scale);
    print!("{ass}");
    Ok(())
}

fn font_scale(font: CaptionerFont) -> f64 {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fonts")
        .join(font.file_name());
    std::fs::read(path)
        .ok()
        .and_then(|data| FontMetrics::parse(&data))
        .map(|metrics| metrics.typo_scale())
        .unwrap_or(1.0)
}
