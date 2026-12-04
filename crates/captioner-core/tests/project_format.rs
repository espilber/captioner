use chrono::{TimeZone, Utc};
use std::fs;
use tempfile::tempdir;

use captioner_core::{
    CaptionerFont, ExportQuality, ExportWidth, FILE_NAME, LEGACY_FILE_NAME, ProjectDocument,
    ProjectError, VideoFormat, WorkflowStep, import_folder, import_legacy_json,
};

const FIXTURE: &str = include_str!("fixtures/project-v1.json");

fn imported_at() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 4, 9, 0, 0).unwrap()
}

fn import_fixture() -> ProjectDocument {
    import_legacy_json(FIXTURE, imported_at()).unwrap().document
}

#[test]
fn importa_todos_los_campos_del_v1() {
    let outcome = import_legacy_json(FIXTURE, imported_at()).unwrap();
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);

    let document = outcome.document;
    assert_eq!(document.schema, "captioner.project");
    assert_eq!(document.schema_version, 1);
    assert_eq!(document.name, "Proyecto de ejemplo");
    assert_eq!(
        document.created_at,
        Utc.with_ymd_and_hms(2026, 12, 3, 16, 46, 13).unwrap()
    );
    assert_eq!(document.video.unwrap().file_name, "clip.mp4");
    assert_eq!(document.frame.format, VideoFormat::Square);
    assert_eq!(document.frame.zoom, 1.25);
    assert_eq!(document.frame.center_x, 0.5413490853658537);
    assert_eq!(document.frame.center_y, 0.5);
    assert_eq!(document.subtitles.font, CaptionerFont::CarterOne);
    assert!(document.subtitles.included);
    assert_eq!(document.subtitles.size, 38.0);
    assert_eq!(document.subtitles.margin_percent, 16.0);
    assert_eq!(document.export.width, ExportWidth::HD);
    assert_eq!(document.export.quality, ExportQuality::High);
    assert!(document.export.poster);
    assert_eq!(document.last_step, Some(WorkflowStep::Frame));

    let cues = &document.subtitles.cues;
    assert_eq!(cues.len(), 2);
    assert_eq!(cues.iter().map(|cue| cue.words.len()).sum::<usize>(), 5);
    assert_eq!(
        cues[0].id.to_string(),
        "4b49e167-8d1c-41b9-8313-08585319d66c"
    );
    assert_eq!(cues[0].start, 0.41999998688697815);
    assert_eq!(cues[0].end, 1.940000057220459);
    assert_eq!(cues[0].text, "de Ariza padre e hijo");
    assert_eq!(cues[1].text, "¿y tú? 😊");
    assert_eq!(cues[1].words[1].text, "tú?");

    let origin = document.imported_from.unwrap();
    assert_eq!(origin.file, "project.json");
    assert_eq!(origin.version, 1);
    assert_eq!(origin.imported_at, imported_at());
}

#[test]
fn ida_y_vuelta_conserva_el_documento() {
    let dir = tempdir().unwrap();
    let original = import_fixture();
    original.write(dir.path()).unwrap();

    let leido = ProjectDocument::read(dir.path()).unwrap();
    assert_eq!(leido, original);
}

#[test]
fn escribe_json_ordenado_y_con_salto_final() {
    let dir = tempdir().unwrap();
    import_fixture().write(dir.path()).unwrap();

    let text = fs::read_to_string(dir.path().join(FILE_NAME)).unwrap();
    assert!(text.ends_with("}\n"));
    let created = text.find("\"createdAt\"").unwrap();
    let schema = text.find("\"schema\"").unwrap();
    assert!(created < schema, "las claves deben ir ordenadas");

    let entradas: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entradas, vec![FILE_NAME.to_string()]);
}

#[test]
fn importar_no_modifica_el_proyecto_antiguo() {
    let dir = tempdir().unwrap();
    let legacy = dir.path().join(LEGACY_FILE_NAME);
    fs::write(&legacy, FIXTURE).unwrap();
    let antes = fs::read(&legacy).unwrap();

    import_folder(dir.path(), false).unwrap();

    assert_eq!(fs::read(&legacy).unwrap(), antes);
    assert!(!dir.path().join("clip.mp4").exists());
    assert!(dir.path().join(FILE_NAME).exists());
}

#[test]
fn no_sobrescribe_sin_permiso() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join(LEGACY_FILE_NAME), FIXTURE).unwrap();

    import_folder(dir.path(), false).unwrap();
    let error = import_folder(dir.path(), false).unwrap_err();
    assert!(matches!(error, ProjectError::AlreadyExists(_)));

    import_folder(dir.path(), true).unwrap();
}

#[test]
fn rechaza_una_version_futura_sin_escribir() {
    let dir = tempdir().unwrap();
    let json = r#"{
      "version": 2,
      "name": "Futuro",
      "createdAt": "2026-12-03T16:46:13Z",
      "updatedAt": "2026-12-03T16:46:13Z",
      "cues": []
    }"#;
    fs::write(dir.path().join(LEGACY_FILE_NAME), json).unwrap();

    let error = import_folder(dir.path(), false).unwrap_err();
    assert!(matches!(error, ProjectError::UnsupportedVersion(2)));
    assert!(!dir.path().join(FILE_NAME).exists());
}

#[test]
fn rechaza_json_corrupto_sin_escribir() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join(LEGACY_FILE_NAME), "{ esto no es json").unwrap();

    let error = import_folder(dir.path(), false).unwrap_err();
    assert!(matches!(error, ProjectError::InvalidDocument { .. }));
    assert!(!dir.path().join(FILE_NAME).exists());
}

#[test]
fn aplica_valores_por_defecto_y_avisa() {
    let json = r#"{
      "name": "Mínimo",
      "createdAt": "2026-12-03T16:46:13Z",
      "updatedAt": "2026-12-03T16:46:13Z",
      "cues": []
    }"#;
    let outcome = import_legacy_json(json, imported_at()).unwrap();
    let document = &outcome.document;

    assert_eq!(document.frame.format, VideoFormat::ThreeFour);
    assert_eq!(document.frame.zoom, 1.0);
    assert_eq!(document.frame.center_x, 0.5);
    assert_eq!(document.frame.center_y, 0.5);
    assert_eq!(document.subtitles.font, CaptionerFont::Anton);
    assert!(document.subtitles.included);
    assert_eq!(document.subtitles.size, 38.0);
    assert_eq!(document.subtitles.margin_percent, 16.0);
    assert_eq!(document.export.width, ExportWidth::FULL);
    assert_eq!(document.export.quality, ExportQuality::High);
    assert!(!document.export.poster);
    assert_eq!(document.last_step, None);
    assert_eq!(document.imported_from.as_ref().unwrap().version, 1);
    assert!(outcome.warnings.len() >= 8);
}

#[test]
fn conserva_los_solapes_entre_tramos() {
    let json = r#"{
      "version": 1,
      "name": "Solapes",
      "createdAt": "2026-12-03T16:46:13Z",
      "updatedAt": "2026-12-03T16:46:13Z",
      "cues": [
        {
          "id": "4B49E167-8D1C-41B9-8313-08585319D66C",
          "start": 0.0,
          "end": 5.0,
          "text": "uno",
          "words": []
        },
        {
          "id": "A0687758-5868-4F79-9B44-EA5BAEE60A26",
          "start": 4.0,
          "end": 9.0,
          "text": "dos",
          "words": []
        }
      ]
    }"#;
    let document = import_legacy_json(json, imported_at()).unwrap().document;
    assert!(document.subtitles.cues[1].start < document.subtitles.cues[0].end);
}

#[test]
fn valida_rangos_y_tiempos() {
    let mut document = import_fixture();

    document.frame.zoom = 0.5;
    assert!(matches!(
        document.validate(),
        Err(ProjectError::Validation(_))
    ));

    document.frame.zoom = 1.0;
    document.subtitles.cues[0].start = 10.0;
    assert!(matches!(
        document.validate(),
        Err(ProjectError::Validation(_))
    ));

    document.subtitles.cues[0].start = 0.0;
    document.subtitles.margin_percent = 80.0;
    assert!(document.validate().is_err());
}

#[test]
fn ignora_claves_desconocidas_y_rechaza_enums_desconocidos() {
    let document = import_fixture();
    let mut value = serde_json::to_value(&document).unwrap();
    value["campoFuturo"] = serde_json::json!({ "algo": true });
    let parsed: ProjectDocument = serde_json::from_value(value).unwrap();
    assert_eq!(parsed, document);

    let mut value = serde_json::to_value(&document).unwrap();
    value["export"]["quality"] = serde_json::json!("medium");
    assert!(serde_json::from_value::<ProjectDocument>(value).is_err());
}

#[test]
fn funciona_con_espacios_y_acentos_en_la_ruta() {
    let dir = tempdir().unwrap();
    let folder = dir.path().join("Proyecto ñandú 1");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(LEGACY_FILE_NAME), FIXTURE).unwrap();

    import_folder(&folder, false).unwrap();
    let document = ProjectDocument::read(&folder).unwrap();
    assert_eq!(document.name, "Proyecto de ejemplo");
}

#[test]
fn rechaza_identificadores_que_no_son_uuid() {
    let json = FIXTURE.replace("4B49E167-8D1C-41B9-8313-08585319D66C", "no-es-uuid");
    let error = import_legacy_json(&json, imported_at()).unwrap_err();
    assert!(matches!(error, ProjectError::InvalidDocument { .. }));
}

#[test]
fn falta_el_proyecto_antiguo() {
    let dir = tempdir().unwrap();
    let error = import_folder(dir.path(), false).unwrap_err();
    assert!(matches!(error, ProjectError::MissingDocument(_)));
}

#[test]
fn rechaza_un_esquema_futuro() {
    let dir = tempdir().unwrap();
    import_fixture().write(dir.path()).unwrap();

    let path = dir.path().join(FILE_NAME);
    let mut value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    value["schemaVersion"] = serde_json::json!(2);
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();

    let error = ProjectDocument::read(dir.path()).unwrap_err();
    assert!(matches!(error, ProjectError::UnsupportedVersion(2)));
}

#[test]
fn conserva_los_f64_bit_a_bit() {
    let json = r#"{
      "version": 1,
      "name": "Precisión",
      "createdAt": "2026-12-03T16:46:13Z",
      "updatedAt": "2026-12-03T16:46:13Z",
      "cues": [
        {
          "id": "4B49E167-8D1C-41B9-8313-08585319D66C",
          "start": 24.139999389648438,
          "end": 50.340003967285156,
          "text": "x",
          "words": []
        }
      ]
    }"#;
    let dir = tempdir().unwrap();
    let document = import_legacy_json(json, imported_at()).unwrap().document;
    assert_eq!(
        document.subtitles.cues[0].start.to_bits(),
        24.139999389648438f64.to_bits()
    );
    assert_eq!(
        document.subtitles.cues[0].end.to_bits(),
        50.340003967285156f64.to_bits()
    );

    document.write(dir.path()).unwrap();
    let leido = ProjectDocument::read(dir.path()).unwrap();
    assert_eq!(
        leido.subtitles.cues[0].start.to_bits(),
        document.subtitles.cues[0].start.to_bits()
    );
}
