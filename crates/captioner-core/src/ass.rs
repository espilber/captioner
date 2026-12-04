//! Generación del ASS que FFmpeg quema en el vídeo.

use std::collections::HashSet;

use crate::format::{CaptionerFont, VideoFormat};
use crate::subtitles::{SubtitleBuilder, SubtitleDraft, SubtitleTiming, SubtitleWord};

/// Aspecto de los subtítulos quemados, medido sobre una referencia de 896.
#[derive(Debug, Clone, PartialEq)]
pub struct SubtitleStyle {
    pub font_name: String,
    pub preview_font_name: String,
    pub reference_height: f64,
    pub reference_size: f64,
    pub margin_percent: f64,
    pub text_color: String,
    pub accent_color: String,
    pub outline: f64,
    pub shadow: f64,
}

impl Default for SubtitleStyle {
    fn default() -> Self {
        Self::for_font(CaptionerFont::Anton)
    }
}

impl SubtitleStyle {
    pub fn for_font(font: CaptionerFont) -> Self {
        Self {
            font_name: font.ass_family().to_string(),
            preview_font_name: font.postscript_name().to_string(),
            reference_height: 896.0,
            reference_size: 38.0,
            margin_percent: 16.0,
            text_color: "#FFFFFF".to_string(),
            accent_color: "#FFC857".to_string(),
            outline: 5.0,
            shadow: 2.0,
        }
    }

    pub fn font_size(&self, height: f64) -> f64 {
        ((self.reference_size * height / self.reference_height).round()).max(8.0)
    }

    pub fn margin(&self, height: f64) -> f64 {
        (height * self.margin_percent / 100.0).round()
    }
}

/// Escribe el ASS: un evento por palabra con la palabra activa en ámbar.
pub struct AssBuilder;

impl AssBuilder {
    /// Documento completo. El tamaño se calcula siempre sobre 1080 y libass lo
    /// escala a la resolución de salida.
    pub fn document(
        cues: &[SubtitleDraft],
        format: VideoFormat,
        style: &SubtitleStyle,
        breaks: &[Vec<usize>],
        font_scale: f64,
    ) -> String {
        let (width, height) = format.pixel_size(1080);
        let width = f64::from(width);
        let height = f64::from(height);
        let font_size = (style.font_size(height) * font_scale).round() as i64;
        let margin_v = style.margin(height).round() as i64;
        let margin_h = (width * 0.06).round() as i64;
        let text = Self::color(&style.text_color);
        let accent = Self::color(&style.accent_color);
        let outline = style.outline.round() as i64;
        let shadow = style.shadow.round() as i64;

        let mut lines: Vec<String> = vec![
            "[Script Info]".to_string(),
            "ScriptType: v4.00+".to_string(),
            format!("PlayResX: {}", width as i64),
            format!("PlayResY: {}", height as i64),
            "WrapStyle: 2".to_string(),
            "ScaledBorderAndShadow: yes".to_string(),
            "YCbCr Matrix: TV.709".to_string(),
            String::new(),
            "[V4+ Styles]".to_string(),
            "Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding".to_string(),
            format!(
                "Style: Default,{},{},&H00{},&H00{},&H00000000,&H64000000,0,0,0,0,100,100,0,0,1,{},{},2,{},{},{},1",
                style.font_name, font_size, text, accent, outline, shadow, margin_h, margin_h, margin_v
            ),
            String::new(),
            "[Events]".to_string(),
            "Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text".to_string(),
        ];

        let mut ordered: Vec<usize> = (0..cues.len()).collect();
        ordered.sort_by(|left, right| {
            cues[*left]
                .start
                .total_cmp(&cues[*right].start)
                .then_with(|| left.cmp(right))
        });

        for (position, cue_index) in ordered.iter().copied().enumerate() {
            let cue = &cues[cue_index];
            let next_start = ordered
                .get(position + 1)
                .map(|next| cues[*next].start)
                .unwrap_or(f64::INFINITY);
            let cue_end = cue.end.min(next_start);
            if cue_end <= cue.start {
                continue;
            }
            let words = if cue.words.is_empty() {
                SubtitleTiming::redistribute(&cue.text, cue.start, cue_end)
            } else {
                cue.words.clone()
            };
            if words.is_empty() {
                continue;
            }
            let line_breaks: HashSet<usize> = breaks
                .get(cue_index)
                .map(|value| value.iter().copied().collect())
                .unwrap_or_default();

            for (index, word) in words.iter().enumerate() {
                let start = cue.start.max(word.start);
                let next = words.get(index + 1).map(|w| w.start).unwrap_or(cue_end);
                let end = cue_end.min(next);
                if end <= start {
                    continue;
                }
                let line = Self::render_line(&words, index, &text, &accent, &line_breaks);
                lines.push(format!(
                    "Dialogue: 0,{},{},Default,,0,0,0,,{}",
                    Self::ass_time(start),
                    Self::ass_time(end),
                    line
                ));
            }
        }

        let mut document = lines.join("\n");
        document.push('\n');
        document
    }

    pub fn render_line(
        words: &[SubtitleWord],
        active: usize,
        text_color: &str,
        accent_color: &str,
        breaks: &HashSet<usize>,
    ) -> String {
        let mut line = String::new();
        for (index, word) in words.iter().enumerate() {
            let visible = Self::escape(&word.text);
            let rendered = if index == active {
                format!("{{\\1c&H{accent_color}&}}{visible}{{\\1c&H{text_color}&}}")
            } else {
                visible
            };
            if line.is_empty() {
                line = rendered;
            } else if breaks.contains(&index) {
                line.push_str("\\N");
                line.push_str(&rendered);
            } else if SubtitleBuilder::is_punctuation(&word.text) {
                line.push_str(&rendered);
            } else {
                line.push(' ');
                line.push_str(&rendered);
            }
        }
        line
    }

    /// `#RRGGBB` a `&HBBGGRR` de ASS.
    pub fn color(hex: &str) -> String {
        let value = hex.trim_matches('#').to_uppercase();
        if value.len() != 6 {
            return "FFFFFF".to_string();
        }
        let red = &value[0..2];
        let green = &value[2..4];
        let blue = &value[4..6];
        format!("{blue}{green}{red}")
    }

    pub fn ass_time(seconds: f64) -> String {
        let centiseconds = (seconds * 100.0).round().max(0.0) as i64;
        let hours = centiseconds / 360_000;
        let minutes = (centiseconds % 360_000) / 6_000;
        let secs = (centiseconds % 6_000) / 100;
        let cs = centiseconds % 100;
        format!("{hours}:{minutes:02}:{secs:02}.{cs:02}")
    }

    pub fn escape(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('{', "\\{")
            .replace('}', "\\}")
            .replace('\n', "\\N")
    }
}
