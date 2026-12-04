use std::path::Path;

use captioner_core::{
    AssBuilder, CaptionerFont, FontMetrics, SubtitleDraft, SubtitleStyle, SubtitleWord, VideoFormat,
};

fn word(text: &str, start: f64, end: f64) -> SubtitleWord {
    SubtitleWord {
        text: text.to_string(),
        start,
        end,
    }
}

fn cue(start: f64, end: f64, text: &str, words: Vec<SubtitleWord>) -> SubtitleDraft {
    SubtitleDraft {
        start,
        end,
        text: text.to_string(),
        words,
    }
}

#[test]
fn el_ass_termina_un_tramo_donde_empieza_el_siguiente() {
    let first = cue(0.0, 3.0, "Primera", vec![word("Primera", 0.0, 3.0)]);
    let second = cue(
        1.0,
        4.0,
        "No te lo voy a decir más",
        vec![word("No te lo voy a decir más", 1.0, 4.0)],
    );
    let document = AssBuilder::document(
        &[second, first],
        VideoFormat::Square,
        &SubtitleStyle::default(),
        &[],
        1.0,
    );
    assert!(document.contains("Dialogue: 0,0:00:00.00,0:00:01.00"));
    assert!(document.contains("Dialogue: 0,0:00:01.00,0:00:04.00"));
    assert!(!document.contains("0:00:03.00"));
}

#[test]
fn el_ass_tiene_un_evento_por_palabra_y_el_acento() {
    let document = AssBuilder::document(
        &[cue(
            0.0,
            2.0,
            "Hola mundo",
            vec![word("Hola", 0.0, 0.8), word("mundo", 0.8, 2.0)],
        )],
        VideoFormat::ThreeFour,
        &SubtitleStyle::default(),
        &[],
        1.0,
    );
    assert!(document.contains("PlayResX: 1080"));
    assert!(document.contains("PlayResY: 1440"));
    assert!(document.contains("Fontname, Fontsize"));
    assert!(document.contains(",Anton,61,"));
    assert!(document.contains(",1,5,2,2,"));
    assert_eq!(document.matches("Dialogue:").count(), 2);
    assert!(document.contains("{\\1c&H57C8FF&}Hola{\\1c&HFFFFFF&} mundo"));
    assert!(document.contains("Dialogue: 0,0:00:00.00,0:00:00.80"));
    assert!(document.contains("Dialogue: 0,0:00:00.80,0:00:02.00"));
}

#[test]
fn los_eventos_de_palabra_no_se_solapan() {
    let document = AssBuilder::document(
        &[cue(
            0.0,
            1.0,
            "uno dos",
            vec![word("uno", 0.0, 0.01), word("dos", 0.01, 1.0)],
        )],
        VideoFormat::Square,
        &SubtitleStyle::default(),
        &[],
        1.0,
    );
    assert!(document.contains("Dialogue: 0,0:00:00.00,0:00:00.01"));
    assert!(document.contains("Dialogue: 0,0:00:00.01,0:00:01.00"));
    assert!(!document.contains("0:00:00.04"));
}

#[test]
fn el_ass_escapa_llaves_y_barras() {
    assert_eq!(AssBuilder::escape("a\\b{c}d"), "a\\\\b\\{c\\}d");
    assert_eq!(AssBuilder::color("#FFC857"), "57C8FF");
}

#[test]
fn el_ass_sin_palabras_reparte_el_tiempo() {
    let document = AssBuilder::document(
        &[cue(1.0, 3.0, "una dos tres", Vec::new())],
        VideoFormat::Square,
        &SubtitleStyle::default(),
        &[],
        1.0,
    );
    assert_eq!(document.matches("Dialogue:").count(), 3);
    assert!(document.contains("PlayResY: 1080"));
}

#[test]
fn el_ass_respeta_los_saltos_de_linea_explicitos() {
    let document = AssBuilder::document(
        &[cue(
            0.0,
            3.0,
            "Ayer ya empezó la banda de Ariza y hay que decir",
            vec![
                word("Ayer", 0.0, 0.3),
                word("ya", 0.3, 0.5),
                word("empezó", 0.5, 0.9),
                word("la", 0.9, 1.0),
                word("banda", 1.0, 1.4),
            ],
        )],
        VideoFormat::Square,
        &SubtitleStyle::default(),
        &[vec![3]],
        1.0,
    );
    assert!(document.contains("empezó\\Nla"));
}

#[test]
fn la_referencia_fija_mantiene_el_tamano_entre_resoluciones() {
    let document = AssBuilder::document(
        &[cue(
            0.0,
            2.0,
            "Hola mundo",
            vec![word("Hola", 0.0, 0.8), word("mundo", 0.8, 2.0)],
        )],
        VideoFormat::ThreeFour,
        &SubtitleStyle::default(),
        &[],
        1.0,
    );
    assert!(document.contains("PlayResX: 1080"));
    assert!(document.contains("PlayResY: 1440"));
    assert!(document.contains(",Anton,61,"));
}

#[test]
fn las_metricas_de_anton_calibran_el_ass() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/Anton-Regular.ttf");
    let data = std::fs::read(path).expect("falta Anton-Regular.ttf");
    let metrics = FontMetrics::parse(&data).expect("métricas ilegibles");
    assert!(metrics.has_typo_metrics());
    assert!((metrics.typo_scale() - 1.5054).abs() < 0.01);
    assert!((metrics.win_scale() - 1.7334).abs() < 0.01);

    let patched = metrics.patched_for_libass(&data).expect("parche imposible");
    let patched_metrics = FontMetrics::parse(&patched).expect("métricas del parche");
    assert_eq!(patched_metrics.win_scale(), patched_metrics.typo_scale());

    let style = SubtitleStyle::for_font(CaptionerFont::Anton);
    let document = AssBuilder::document(
        &[cue(0.0, 1.0, "Hola", Vec::new())],
        VideoFormat::ThreeFour,
        &style,
        &[],
        metrics.typo_scale(),
    );
    assert!(document.contains(",Anton,92,"));
}
