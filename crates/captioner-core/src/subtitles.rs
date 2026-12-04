//! Modelos de subtítulos, división en tramos y tiempos por palabra.

use unicode_segmentation::UnicodeSegmentation;

pub use crate::model::Word as SubtitleWord;

/// Lo que devuelve un motor de transcripción antes de convertirse en tramo.
#[derive(Debug, Clone, PartialEq)]
pub struct TranscribedSegment {
    pub text: String,
    pub start: f64,
    pub end: f64,
    pub words: Vec<SubtitleWord>,
}

/// Un subtítulo listo para guardar y quemar.
#[derive(Debug, Clone, PartialEq)]
pub struct SubtitleDraft {
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub words: Vec<SubtitleWord>,
}

/// Convierte segmentos de Whisper en tramos cortos de una o dos líneas.
pub struct SubtitleBuilder;

impl SubtitleBuilder {
    pub const DEFAULT_MAX_DURATION: f64 = 7.0;
    pub const DEFAULT_MAX_CHARACTERS: usize = 84;
    pub const PAUSE_TO_SPLIT: f64 = 0.65;

    pub fn cues(segments: &[TranscribedSegment]) -> Vec<SubtitleDraft> {
        Self::cues_with(
            segments,
            Self::DEFAULT_MAX_DURATION,
            Self::DEFAULT_MAX_CHARACTERS,
        )
    }

    pub fn cues_with(
        segments: &[TranscribedSegment],
        max_duration: f64,
        max_characters: usize,
    ) -> Vec<SubtitleDraft> {
        let mut result = Vec::new();
        for segment in segments
            .iter()
            .filter(|segment| segment.end > segment.start)
        {
            let mut words: Vec<SubtitleWord> = segment
                .words
                .iter()
                .filter(|word| !word.text.trim().is_empty())
                .cloned()
                .collect();
            words.sort_by(|left, right| {
                left.start
                    .partial_cmp(&right.start)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

            if words.is_empty() {
                let text = normalize(&segment.text);
                if text.is_empty() {
                    continue;
                }
                let start = segment.start.max(0.0);
                let end = (start + 0.15).max(segment.end);
                result.push(SubtitleDraft {
                    start,
                    end,
                    text: text.clone(),
                    words: SubtitleTiming::redistribute(&text, start, end),
                });
                continue;
            }

            let mut chunk: Vec<SubtitleWord> = Vec::new();
            for word in words {
                let mut candidate_words = chunk.clone();
                candidate_words.push(word.clone());
                let candidate_text = join(
                    &candidate_words
                        .iter()
                        .map(|w| w.text.as_str())
                        .collect::<Vec<_>>(),
                );
                let split = if let Some(previous) = chunk.last() {
                    let gap = word.start - previous.end;
                    let chunk_start = chunk.first().map(|w| w.start).unwrap_or(word.start);
                    gap > Self::PAUSE_TO_SPLIT
                        || ends_sentence(&previous.text)
                        || word.end - chunk_start > max_duration
                        || grapheme_count(&candidate_text) > max_characters
                } else {
                    false
                };
                if split {
                    if let Some(draft) = draft_from(&chunk) {
                        result.push(draft);
                    }
                    chunk = vec![word];
                } else {
                    chunk.push(word);
                }
            }
            if let Some(draft) = draft_from(&chunk) {
                result.push(draft);
            }
        }

        result.sort_by(|left, right| {
            left.start
                .partial_cmp(&right.start)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let merged = Self::merge(result, max_duration, max_characters);
        Self::without_overlaps(merged)
    }

    fn merge(
        cues: Vec<SubtitleDraft>,
        max_duration: f64,
        max_characters: usize,
    ) -> Vec<SubtitleDraft> {
        let mut output: Vec<SubtitleDraft> = Vec::new();
        for cue in cues {
            if output.is_empty() {
                output.push(cue);
                continue;
            }
            let index = output.len() - 1;
            let last = &output[index];
            let gap = cue.start - last.end;
            let text = join(&[last.text.as_str(), cue.text.as_str()]);
            let previous_text = last
                .words
                .last()
                .map(|word| word.text.as_str())
                .unwrap_or(last.text.as_str());
            let can_merge = gap <= 0.35
                && !ends_sentence(previous_text)
                && grapheme_count(&text) <= max_characters
                && cue.end - last.start <= max_duration;
            if can_merge {
                let last = &mut output[index];
                last.text = text;
                last.words.extend(cue.words);
                last.end = cue.end;
            } else {
                output.push(cue);
            }
        }
        output
    }

    fn without_overlaps(cues: Vec<SubtitleDraft>) -> Vec<SubtitleDraft> {
        let mut output: Vec<SubtitleDraft> = Vec::new();
        for cue in cues {
            if let Some(last) = output.last() {
                if cue.start < last.end {
                    if cue.start <= last.start + 0.05 {
                        output.pop();
                    } else {
                        let index = output.len() - 1;
                        output[index].end = cue.start;
                    }
                }
            }
            output.push(cue);
        }
        output
    }

    /// Une palabras sin poner espacio antes de la puntuación.
    pub fn join<T: AsRef<str>>(words: &[T]) -> String {
        join(words)
    }

    /// Reduce los espacios en blanco a uno y recorta los extremos.
    pub fn normalize(text: &str) -> String {
        normalize(text)
    }

    /// True si la palabra empieza por un signo que no lleva espacio delante.
    pub fn is_punctuation(word: &str) -> bool {
        is_punctuation(word)
    }
}

fn draft_from(words: &[SubtitleWord]) -> Option<SubtitleDraft> {
    let first = words.first()?;
    let last = words.last()?;
    let text = join(
        &words
            .iter()
            .map(|word| word.text.as_str())
            .collect::<Vec<_>>(),
    );
    if text.is_empty() {
        return None;
    }
    let start = first.start.max(0.0);
    let end = (start + 0.15).max(last.end.max(first.end));
    Some(SubtitleDraft {
        start,
        end,
        text,
        words: words.to_vec(),
    })
}

fn join<T: AsRef<str>>(words: &[T]) -> String {
    let mut result = String::new();
    for raw in words {
        let word = raw.as_ref().trim();
        if word.is_empty() {
            continue;
        }
        if !result.is_empty() && !is_punctuation(word) {
            result.push(' ');
        }
        result.push_str(word);
    }
    result
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_punctuation(word: &str) -> bool {
    word.chars()
        .next()
        .is_some_and(|first| ".,;:!?%)]}»”’…".contains(first))
}

fn ends_sentence(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed
        .chars()
        .last()
        .is_some_and(|last| ".?!…".contains(last))
}

fn grapheme_count(text: &str) -> usize {
    text.graphemes(true).count()
}

/// Mantiene los tiempos de las palabras coherentes con el texto.
pub struct SubtitleTiming;

impl SubtitleTiming {
    /// Reparte la duración del tramo entre las palabras por su longitud.
    pub fn redistribute(text: &str, start: f64, end: f64) -> Vec<SubtitleWord> {
        let normalized = normalize(text);
        let words: Vec<&str> = normalized
            .split(' ')
            .filter(|word| !word.is_empty())
            .collect();
        if words.is_empty() {
            return Vec::new();
        }
        let total = (end - start).max(0.1);
        let weights: Vec<usize> = words
            .iter()
            .map(|word| grapheme_count(word).max(1))
            .collect();
        let sum: usize = weights.iter().sum();
        let mut cursor = start.max(0.0);
        let mut result = Vec::with_capacity(words.len());
        for (word, weight) in words.iter().zip(weights.iter()) {
            let span = total * (*weight as f64) / (sum as f64);
            let finish = (cursor + span).clamp(0.0, end.max(0.0));
            result.push(SubtitleWord {
                text: (*word).to_string(),
                start: cursor,
                end: finish,
            });
            cursor = finish;
        }
        if let Some(last) = result.last_mut() {
            last.end = (last.start + 0.01).max(end.max(0.0));
        }
        result
    }

    /// Lleva los tiempos de un rango al otro conservando la posición relativa.
    pub fn retime(
        words: &[SubtitleWord],
        from_start: f64,
        from_end: f64,
        to_start: f64,
        to_end: f64,
    ) -> Vec<SubtitleWord> {
        if to_end <= to_start || words.is_empty() {
            return Vec::new();
        }
        let old_duration = from_end - from_start;
        if old_duration <= 0.0 {
            return Vec::new();
        }
        let scale = (to_end - to_start) / old_duration;
        words
            .iter()
            .map(|word| {
                let mapped_start = to_start + (word.start - from_start) * scale;
                let mapped_end = to_start + (word.end - from_start) * scale;
                let word_start = mapped_start.clamp(to_start, to_end);
                let word_end = mapped_end.clamp(word_start, to_end);
                SubtitleWord {
                    text: word.text.clone(),
                    start: word_start,
                    end: word_end,
                }
            })
            .collect()
    }

    /// True si las palabras ya forman el texto; editar solo puntuación conserva
    /// los tiempos originales de Whisper.
    pub fn words_match(words: &[SubtitleWord], text: &str) -> bool {
        let joined = normalize(&join(
            &words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(),
        ));
        joined == normalize(text)
    }

    /// Índice de la palabra que se pronuncia en `time`, o la más cercana.
    pub fn active_word(words: &[SubtitleWord], time: f64) -> Option<usize> {
        if words.is_empty() {
            return None;
        }
        if let Some(index) = words
            .iter()
            .position(|word| time >= word.start && time < word.end)
        {
            return Some(index);
        }
        if time < words.first().map(|word| word.start).unwrap_or(0.0) {
            return Some(0);
        }
        if time >= words.last().map(|word| word.end).unwrap_or(0.0) {
            return Some(words.len() - 1);
        }
        let mut best = 0;
        let mut best_distance = f64::INFINITY;
        for (index, word) in words.iter().enumerate() {
            let distance = (word.start - time).abs();
            if distance < best_distance {
                best = index;
                best_distance = distance;
            }
        }
        Some(best)
    }
}
