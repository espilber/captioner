//! Importa un `project.json` v1 y resume el resultado.
//!
//! Uso: `cargo run -p captioner-core --example import_legacy -- <carpeta>`

use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("falta la carpeta del proyecto")?;
    let outcome = captioner_core::import_folder(&folder, false)?;
    let document = &outcome.document;
    let words: usize = document
        .subtitles
        .cues
        .iter()
        .map(|cue| cue.words.len())
        .sum();

    println!(
        "{}: {} tramos, {} palabras, {}x{} de {:.4}s",
        document.name,
        document.subtitles.cues.len(),
        words,
        document
            .frame
            .format
            .pixel_size(document.export.width.get())
            .0,
        document
            .frame
            .format
            .pixel_size(document.export.width.get())
            .1,
        document
            .subtitles
            .cues
            .last()
            .map(|cue| cue.end)
            .unwrap_or(0.0),
    );
    if outcome.warnings.is_empty() {
        println!("sin avisos");
    } else {
        for warning in &outcome.warnings {
            println!("aviso: {warning}");
        }
    }
    Ok(())
}
