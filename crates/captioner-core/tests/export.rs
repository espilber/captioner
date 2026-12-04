use std::path::Path;

use captioner_core::{
    CropGeometry, ExportEstimate, ExportPlan, ExportQuality, ExportWidth, Point, PosterPlan, Size,
    SocialPreset, SubtitleBurn, VideoFormat,
};

fn crop(source: Size, canvas: Size, zoom: f64) -> CropGeometry {
    CropGeometry::new(source, canvas, zoom, Point::new(0.5, 0.5))
}

fn has(arguments: &[String], value: &str) -> bool {
    arguments.iter().any(|argument| argument == value)
}

fn filter(arguments: &[String]) -> &str {
    let index = arguments
        .iter()
        .position(|argument| argument == "-vf")
        .unwrap();
    &arguments[index + 1]
}

#[test]
fn los_presets_coinciden_con_sus_controles() {
    assert_eq!(
        SocialPreset::matching(
            VideoFormat::NineSixteen,
            ExportWidth::FULL,
            ExportQuality::High
        ),
        Some(SocialPreset::Reel)
    );
    assert_eq!(
        SocialPreset::matching(VideoFormat::Square, ExportWidth::FULL, ExportQuality::High),
        Some(SocialPreset::InstagramSquare)
    );
    assert_eq!(
        SocialPreset::matching(
            VideoFormat::ThreeFour,
            ExportWidth::SMALL,
            ExportQuality::High
        ),
        Some(SocialPreset::Whatsapp)
    );
    assert_eq!(
        SocialPreset::matching(
            VideoFormat::ThreeFour,
            ExportWidth::FULL,
            ExportQuality::High
        ),
        None
    );
    assert_eq!(SocialPreset::ALL.len(), 7);
}

#[test]
fn las_calidades_dan_los_bitrates_aprobados() {
    assert_eq!(ExportQuality::High.video_bitrate_kbps(1080), 2_500);
    assert_eq!(ExportQuality::Low.video_bitrate_kbps(1080), 1_750);
    assert_eq!(ExportQuality::High.video_bitrate_kbps(720), 1_250);
    assert_eq!(ExportQuality::Low.video_bitrate_kbps(720), 900);
    assert_eq!(ExportQuality::High.video_bitrate_kbps(640), 900);
    assert_eq!(ExportQuality::Low.video_bitrate_kbps(640), 600);
    assert_eq!(ExportQuality::High.maxrate_kbps(1080), 3_500);
    assert_eq!(ExportQuality::Low.maxrate_kbps(1080), 2_500);
    assert_eq!(ExportQuality::High.audio_bitrate_kbps(1080), 192);
    assert_eq!(ExportQuality::Low.audio_bitrate_kbps(640), 96);

    let high = ExportEstimate::bytes(60.0, 1080, ExportQuality::High);
    let low = ExportEstimate::bytes(60.0, 1080, ExportQuality::Low);
    assert!(high > low);
    assert_eq!(ExportEstimate::bytes(0.0, 1080, ExportQuality::High), 0);
}

#[test]
fn el_plan_recorta_escala_y_conserva_el_audio() {
    let geometry = crop(Size::new(1920.0, 1080.0), Size::new(1080.0, 1080.0), 1.0);
    let plan = ExportPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.mp4"),
        VideoFormat::Square,
        &geometry,
        true,
        ExportWidth::FULL,
        ExportQuality::High,
        None,
    );
    assert_eq!(
        filter(&plan.arguments),
        "crop=1080:1080:420:0,scale=1080:1080:flags=lanczos,setsar=1"
    );
    assert!(has(&plan.arguments, "aac"));
    assert_eq!(
        plan.arguments.last().map(String::as_str),
        Some("/tmp/out.mp4")
    );
    assert_eq!(plan.output_size, (1080, 1080));
}

#[test]
fn el_plan_omite_el_audio_si_no_hay() {
    let geometry = crop(Size::new(1920.0, 1080.0), Size::new(1080.0, 1440.0), 1.0);
    let plan = ExportPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.mp4"),
        VideoFormat::ThreeFour,
        &geometry,
        false,
        ExportWidth::FULL,
        ExportQuality::High,
        None,
    );
    assert!(has(&plan.arguments, "-an"));
    assert!(!has(&plan.arguments, "aac"));
}

#[test]
fn el_plan_puede_quemar_subtitulos() {
    let geometry = crop(Size::new(1920.0, 1080.0), Size::new(1080.0, 1080.0), 1.0);
    let plan = ExportPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.mp4"),
        VideoFormat::Square,
        &geometry,
        true,
        ExportWidth::FULL,
        ExportQuality::High,
        Some(SubtitleBurn {
            file_name: "subs.ass".to_string(),
            fonts_folder: Some(".".to_string()),
        }),
    );
    assert_eq!(
        filter(&plan.arguments),
        "crop=1080:1080:420:0,scale=1080:1080:flags=lanczos,setsar=1,ass=subs.ass:fontsdir=."
    );
}

#[test]
fn la_resolucion_720_cambia_las_dimensiones() {
    let geometry = crop(Size::new(1920.0, 1080.0), Size::new(720.0, 960.0), 1.0);
    let plan = ExportPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.mp4"),
        VideoFormat::ThreeFour,
        &geometry,
        false,
        ExportWidth::HD,
        ExportQuality::High,
        None,
    );
    assert!(filter(&plan.arguments).contains("scale=720:960:flags=lanczos"));
    assert_eq!(plan.output_size, (720, 960));
}

#[test]
fn el_perfil_pequeno_usa_main_31_y_30_fps() {
    let geometry = crop(Size::new(1920.0, 1080.0), Size::new(640.0, 854.0), 1.0);
    let plan = ExportPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.mp4"),
        VideoFormat::ThreeFour,
        &geometry,
        true,
        ExportWidth::SMALL,
        ExportQuality::High,
        None,
    );
    assert_eq!(plan.output_size, (640, 854));
    assert!(filter(&plan.arguments).contains("scale=640:854:flags=lanczos"));
    assert!(has(&plan.arguments, "h264_videotoolbox"));
    assert!(has(&plan.arguments, "main"));
    assert!(has(&plan.arguments, "3.1"));
    assert!(has(&plan.arguments, "900k"));
    assert!(has(&plan.arguments, "1250k"));
    assert!(has(&plan.arguments, "2500k"));
    assert!(has(&plan.arguments, "30"));
    assert!(has(&plan.arguments, "44100"));
    assert!(has(&plan.arguments, "128k"));
    assert!(!has(&plan.arguments, "-crf"));
    assert!(!has(&plan.arguments, "libx264"));
}

#[test]
fn la_calidad_llega_al_comando() {
    let geometry = crop(Size::new(1920.0, 1080.0), Size::new(720.0, 720.0), 1.0);
    let high = ExportPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.mp4"),
        VideoFormat::Square,
        &geometry,
        true,
        ExportWidth::HD,
        ExportQuality::High,
        None,
    );
    assert!(has(&high.arguments, "1250k"));
    assert!(has(&high.arguments, "1750k"));
    assert!(has(&high.arguments, "3500k"));
    assert!(has(&high.arguments, "160k"));

    let low = ExportPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.mp4"),
        VideoFormat::Square,
        &geometry,
        true,
        ExportWidth::HD,
        ExportQuality::Low,
        None,
    );
    assert!(has(&low.arguments, "900k"));
    assert!(has(&low.arguments, "1250k"));
    assert!(has(&low.arguments, "2500k"));
    assert!(has(&low.arguments, "128k"));
}

#[test]
fn el_poster_usa_el_tamano_y_la_calidad_jpeg() {
    let geometry = crop(Size::new(1920.0, 1080.0), Size::new(640.0, 854.0), 1.0);
    let plan = PosterPlan::new(
        Path::new("/tmp/in.mp4"),
        Path::new("/tmp/out.jpg"),
        VideoFormat::ThreeFour,
        &geometry,
        ExportWidth::SMALL,
    );
    assert!(filter(&plan.arguments).contains("scale=640:854:flags=lanczos"));
    assert!(has(&plan.arguments, "-q:v"));
    assert!(has(&plan.arguments, "3"));
    assert!(has(&plan.arguments, "1"));
    assert!(has(&plan.arguments, "yuvj420p"));
    assert_eq!(plan.output_size, (640, 854));
    assert_eq!(
        plan.arguments.last().map(String::as_str),
        Some("/tmp/out.jpg")
    );
}
