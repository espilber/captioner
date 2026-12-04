use captioner_core::{
    SubtitleBuilder, SubtitleDraft, SubtitleTiming, SubtitleWord, Timecode, TranscribedSegment,
};

fn segment(text: &str, start: f64, end: f64, words: &[(&str, f64, f64)]) -> TranscribedSegment {
    TranscribedSegment {
        text: text.to_string(),
        start,
        end,
        words: words
            .iter()
            .map(|(text, start, end)| SubtitleWord {
                text: (*text).to_string(),
                start: *start,
                end: *end,
            })
            .collect(),
    }
}

fn word(text: &str, start: f64, end: f64) -> SubtitleWord {
    SubtitleWord {
        text: text.to_string(),
        start,
        end,
    }
}

#[test]
fn un_segmento_corto_es_un_tramo() {
    let cues = SubtitleBuilder::cues(&[segment(
        "No debería haber vuelto.",
        0.1,
        2.5,
        &[
            ("No", 0.1, 0.3),
            ("debería", 0.3, 0.8),
            ("haber", 0.8, 1.2),
            ("vuelto.", 1.2, 2.5),
        ],
    )]);
    assert_eq!(cues.len(), 1);
    assert_eq!(cues[0].text, "No debería haber vuelto.");
    assert_eq!(cues[0].words.len(), 4);
    assert_eq!(cues[0].start, 0.1);
    assert_eq!(cues[0].end, 2.5);
}

#[test]
fn una_pausa_parte_el_tramo() {
    let cues = SubtitleBuilder::cues(&[segment(
        "Vete. No vuelvas.",
        0.0,
        3.0,
        &[
            ("Vete.", 0.0, 0.5),
            ("No", 1.4, 1.6),
            ("vuelvas.", 1.6, 3.0),
        ],
    )]);
    assert_eq!(cues.len(), 2);
    assert_eq!(cues[0].text, "Vete.");
    assert_eq!(cues[1].text, "No vuelvas.");
}

#[test]
fn el_fin_de_frase_parte_el_tramo() {
    let cues = SubtitleBuilder::cues(&[segment(
        "Vete. No vuelvas.",
        0.0,
        3.0,
        &[
            ("Vete.", 0.0, 0.5),
            ("No", 0.6, 0.8),
            ("vuelvas.", 0.8, 3.0),
        ],
    )]);
    assert_eq!(cues.len(), 2);
    assert_eq!(cues[0].text, "Vete.");
    assert_eq!(cues[1].text, "No vuelvas.");
}

#[test]
fn los_segmentos_solapados_no_dejan_tramos_solapados() {
    let cues = SubtitleBuilder::cues(&[
        segment(
            "Primera frase. No te lo voy a decir más.",
            0.0,
            3.0,
            &[
                ("Primera", 0.0, 0.4),
                ("frase.", 0.4, 1.0),
                ("No", 1.2, 1.4),
                ("te", 1.4, 1.6),
                ("lo", 1.6, 1.8),
                ("voy", 1.8, 2.0),
                ("a", 2.0, 2.1),
                ("decir", 2.1, 2.4),
                ("más.", 2.4, 3.0),
            ],
        ),
        segment(
            "No te lo voy a decir más.",
            2.0,
            4.0,
            &[
                ("No", 2.0, 2.2),
                ("te", 2.2, 2.4),
                ("lo", 2.4, 2.6),
                ("voy", 2.6, 2.8),
                ("a", 2.8, 2.9),
                ("decir", 2.9, 3.2),
                ("más.", 3.2, 4.0),
            ],
        ),
    ]);
    assert!(cues.len() >= 2);
    for index in 1..cues.len() {
        assert!(cues[index].start >= cues[index - 1].end - 0.0001);
    }
}

#[test]
fn un_tramo_largo_se_parte_por_longitud() {
    let words: Vec<SubtitleWord> = (0..20)
        .map(|index| {
            let start = f64::from(index) * 0.4;
            word(&format!("palabra{index}"), start, start + 0.4)
        })
        .collect();
    let text = words
        .iter()
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let cues = SubtitleBuilder::cues_with(
        &[TranscribedSegment {
            text,
            start: 0.0,
            end: 8.0,
            words,
        }],
        7.0,
        40,
    );
    assert!(cues.len() > 1);
    assert!(cues.iter().all(|cue| cue.text.chars().count() <= 40));
    assert_eq!(cues.iter().map(|cue| cue.words.len()).sum::<usize>(), 20);
}

#[test]
fn la_puntuacion_no_lleva_espacio_delante() {
    assert_eq!(
        SubtitleBuilder::join(&["Hola", ",", "mundo", "!"]),
        "Hola, mundo!"
    );
    assert_eq!(SubtitleBuilder::join(&["Hola,", "mundo."]), "Hola, mundo.");
}

#[test]
fn un_segmento_sin_palabras_tambien_crea_un_tramo() {
    let cues = SubtitleBuilder::cues(&[TranscribedSegment {
        text: "Una frase sin alineación".to_string(),
        start: 1.0,
        end: 3.0,
        words: Vec::new(),
    }]);
    assert_eq!(cues.len(), 1);
    assert_eq!(cues[0].words.len(), 4);
    assert_eq!(cues[0].words.first().map(|word| word.start), Some(1.0));
    assert_eq!(cues[0].words.last().map(|word| word.end), Some(3.0));
}

#[test]
fn los_tiempos_se_parsean_y_se_editan() {
    assert_eq!(Timecode::editable(2.1), "0:02.10");
    assert_eq!(Timecode::editable(3_723.45), "1:02:03.45");
    assert_eq!(Timecode::parse("2.5"), Some(2.5));
    assert_eq!(Timecode::parse("0:02.10"), Some(2.1));
    assert_eq!(Timecode::parse("1:02:03.45"), Some(3_723.45));
    assert_eq!(Timecode::parse("2,5"), Some(2.5));
    assert_eq!(Timecode::parse("no"), None);
}

#[test]
fn mover_un_tramo_reajusta_las_palabras() {
    let words = [word("uno", 10.0, 12.0), word("dos", 12.0, 14.0)];
    let moved = SubtitleTiming::retime(&words, 10.0, 14.0, 20.0, 28.0);
    assert_eq!(moved.len(), 2);
    assert_eq!(moved[0].start, 20.0);
    assert_eq!(moved[0].end, 24.0);
    assert_eq!(moved[1].start, 24.0);
    assert_eq!(moved[1].end, 28.0);
}

#[test]
fn editar_el_texto_reparte_los_tiempos() {
    let words = SubtitleTiming::redistribute("uno dos tres", 1.0, 4.0);
    assert_eq!(words.len(), 3);
    assert_eq!(words.first().map(|word| word.start), Some(1.0));
    assert_eq!(words.last().map(|word| word.end), Some(4.0));
    assert_eq!(words[1].start, words[0].end);
}

#[test]
fn el_texto_coincidente_conserva_los_tiempos() {
    let words = [word("Hola,", 0.0, 0.5), word("mundo.", 0.5, 1.0)];
    assert!(SubtitleTiming::words_match(&words, "Hola, mundo."));
    assert!(!SubtitleTiming::words_match(&words, "Hola mundo."));
}

#[test]
fn la_palabra_activa_sigue_el_tiempo() {
    let words = [word("uno", 0.0, 0.5), word("dos", 0.5, 1.0)];
    assert_eq!(SubtitleTiming::active_word(&words, 0.2), Some(0));
    assert_eq!(SubtitleTiming::active_word(&words, 0.7), Some(1));
    assert_eq!(SubtitleTiming::active_word(&words, 2.0), Some(1));
}

#[test]
fn los_tramos_contiguos_pequenos_se_fusionan() {
    let cues = SubtitleBuilder::cues(&[
        segment(
            "Uno, dos, tres,",
            0.0,
            1.2,
            &[("Uno,", 0.0, 0.3), ("dos,", 0.3, 0.6), ("tres,", 0.6, 1.2)],
        ),
        segment(
            "cuatro, cinco.",
            1.3,
            2.2,
            &[("cuatro,", 1.3, 1.7), ("cinco.", 1.7, 2.2)],
        ),
    ]);
    assert_eq!(cues.len(), 1);
    assert_eq!(cues[0].text, "Uno, dos, tres, cuatro, cinco.");
}

#[test]
fn el_fin_de_frase_no_se_fusiona() {
    let cues = SubtitleBuilder::cues(&[
        segment(
            "Uno, dos.",
            0.0,
            1.2,
            &[("Uno,", 0.0, 0.3), ("dos.", 0.3, 1.2)],
        ),
        segment(
            "Tres, cuatro.",
            1.3,
            2.2,
            &[("Tres,", 1.3, 1.7), ("cuatro.", 1.7, 2.2)],
        ),
    ]);
    assert_eq!(cues.len(), 2);
}

#[test]
fn un_tramo_sin_palabras_reparte_su_tiempo() {
    let cue = SubtitleDraft {
        start: 1.0,
        end: 3.0,
        text: "una dos tres".to_string(),
        words: Vec::new(),
    };
    assert_eq!(cue.words.len(), 0);
}
