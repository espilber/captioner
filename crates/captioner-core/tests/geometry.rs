use captioner_core::{CropGeometry, Point, Size, VideoFormat};

fn close(left: f64, right: f64) {
    assert!(
        (left - right).abs() < 1e-9,
        "se esperaba {right}, llegó {left}"
    );
}

fn crop(source: Size, canvas: Size, zoom: f64, center: Point) -> CropGeometry {
    CropGeometry::new(source, canvas, zoom, center)
}

#[test]
fn un_origen_horizontal_llena_un_lienzo_tres_cuartos() {
    let geometry = crop(
        Size::new(1920.0, 1080.0),
        Size::new(1080.0, 1440.0),
        1.0,
        Point::new(0.5, 0.5),
    );
    let rect = geometry.crop_rect();
    close(rect.width, 810.0);
    close(rect.height, 1080.0);
    close(rect.mid_x(), 960.0);
    close(rect.mid_y(), 540.0);
}

#[test]
fn el_formato_cuadrado_recorta_el_centro() {
    let geometry = crop(
        Size::new(1920.0, 1080.0),
        Size::new(1080.0, 1080.0),
        1.0,
        Point::new(0.5, 0.5),
    );
    let rect = geometry.crop_rect();
    close(rect.width, 1080.0);
    close(rect.height, 1080.0);
}

#[test]
fn un_origen_vertical_no_se_agranda() {
    let geometry = crop(
        Size::new(1080.0, 1920.0),
        Size::new(1080.0, 1440.0),
        1.0,
        Point::new(0.5, 0.5),
    );
    let rect = geometry.crop_rect();
    close(rect.width, 1080.0);
    close(rect.height, 1440.0);
}

#[test]
fn el_zoom_reduce_a_la_mitad_el_area_visible() {
    let base = crop(
        Size::new(1920.0, 1080.0),
        Size::new(1080.0, 1440.0),
        1.0,
        Point::new(0.5, 0.5),
    );
    let zoomed = base.with_zoom(2.0);
    close(zoomed.crop_rect().width, base.crop_rect().width / 2.0);
    close(zoomed.crop_rect().height, base.crop_rect().height / 2.0);
}

#[test]
fn el_zoom_respeta_sus_limites() {
    let size = Size::new(1920.0, 1080.0);
    let canvas = Size::new(1080.0, 1080.0);
    assert_eq!(crop(size, canvas, 0.1, Point::new(0.5, 0.5)).zoom, 1.0);
    assert_eq!(crop(size, canvas, 9.0, Point::new(0.5, 0.5)).zoom, 4.0);
}

#[test]
fn el_centro_no_deja_bordes_vacios() {
    let geometry = crop(
        Size::new(1920.0, 1080.0),
        Size::new(1080.0, 1440.0),
        1.5,
        Point::new(0.0, 1.0),
    );
    let rect = geometry.crop_rect();
    assert!(rect.min_x() >= 0.0);
    assert!(rect.min_y() >= 0.0);
    assert!(rect.max_x() <= 1920.0);
    assert!(rect.max_y() <= 1080.0);
    close(rect.width, 540.0);
    close(rect.height, 720.0);
}

#[test]
fn arrastrar_mueve_el_recorte_y_limita_en_el_borde() {
    let geometry = crop(
        Size::new(1920.0, 1080.0),
        Size::new(1080.0, 1440.0),
        1.0,
        Point::new(0.5, 0.5),
    );
    let moved = geometry.dragging(Size::new(100.0, 0.0));
    assert!(moved.crop_rect().mid_x() < geometry.crop_rect().mid_x());

    let clamped = geometry.dragging(Size::new(-10_000.0, -10_000.0));
    close(clamped.crop_rect().max_x(), 1920.0);
    close(clamped.crop_rect().max_y(), 1080.0);
}

#[test]
fn el_desplazamiento_es_cero_en_el_centro() {
    let geometry = crop(
        Size::new(1920.0, 1080.0),
        Size::new(1080.0, 1080.0),
        2.0,
        Point::new(0.5, 0.5),
    );
    let offset = geometry.video_offset();
    close(offset.width, 0.0);
    close(offset.height, 0.0);
}

#[test]
fn el_recorte_de_exportacion_es_par_y_cabe_en_el_origen() {
    let geometry = crop(
        Size::new(1919.0, 1079.0),
        Size::new(1080.0, 1440.0),
        1.3,
        Point::new(0.7, 0.4),
    );
    let rect = geometry.export_rect();
    assert_eq!(rect.width % 2, 0);
    assert_eq!(rect.height % 2, 0);
    assert!(u64::from(rect.x) + u64::from(rect.width) <= 1919);
    assert!(u64::from(rect.y) + u64::from(rect.height) <= 1079);
}

#[test]
fn los_formatos_dan_los_tamanos_esperados() {
    assert_eq!(VideoFormat::ThreeFour.pixel_size(1080), (1080, 1440));
    assert_eq!(VideoFormat::FourFive.pixel_size(1080), (1080, 1350));
    assert_eq!(VideoFormat::NineSixteen.pixel_size(1080), (1080, 1920));
    assert_eq!(VideoFormat::Square.pixel_size(1080), (1080, 1080));
    assert_eq!(VideoFormat::FourThree.pixel_size(1080), (1080, 810));
    assert_eq!(VideoFormat::SixteenNine.pixel_size(1080), (1080, 608));
    close(VideoFormat::ThreeFour.aspect(), 0.75);
    close(VideoFormat::FourFive.aspect(), 0.8);
    close(VideoFormat::NineSixteen.aspect(), 9.0 / 16.0);
    close(VideoFormat::FourThree.aspect(), 4.0 / 3.0);
    close(VideoFormat::SixteenNine.aspect(), 16.0 / 9.0);
}
