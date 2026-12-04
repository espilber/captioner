//! Geometría de recorte compartida por la previsualización y la exportación.

/// Tamaño en píxeles o puntos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

/// Punto normalizado o en puntos de lienzo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// Rectángulo con origen arriba a la izquierda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn min_x(self) -> f64 {
        self.x
    }

    pub fn min_y(self) -> f64 {
        self.y
    }

    pub fn max_x(self) -> f64 {
        self.x + self.width
    }

    pub fn max_y(self) -> f64 {
        self.y + self.height
    }

    pub fn mid_x(self) -> f64 {
        self.x + self.width / 2.0
    }

    pub fn mid_y(self) -> f64 {
        self.y + self.height / 2.0
    }
}

/// Rectángulo de recorte en píxeles enteros y pares, listo para FFmpeg.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Parte visible del vídeo original, calculada con un zoom y un centro.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropGeometry {
    pub source_size: Size,
    pub canvas_size: Size,
    pub zoom: f64,
    /// Centro normalizado del recorte dentro del original, 0..1.
    pub center: Point,
}

impl CropGeometry {
    pub const MIN_ZOOM: f64 = 1.0;
    pub const MAX_ZOOM: f64 = 4.0;

    pub fn new(source_size: Size, canvas_size: Size, zoom: f64, center: Point) -> Self {
        let source = Size::new(source_size.width.max(1.0), source_size.height.max(1.0));
        let canvas = Size::new(canvas_size.width.max(1.0), canvas_size.height.max(1.0));
        let zoom = zoom.clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let scale = Self::fill_scale(source, canvas) * zoom;
        let crop_width = source.width.min(canvas.width / scale);
        let crop_height = source.height.min(canvas.height / scale);
        let half_x = crop_width / source.width / 2.0;
        let half_y = crop_height / source.height / 2.0;

        Self {
            source_size: source,
            canvas_size: canvas,
            zoom,
            center: Point::new(
                center.x.clamp(half_x, 1.0 - half_x),
                center.y.clamp(half_y, 1.0 - half_y),
            ),
        }
    }

    /// Escala que cubre el lienzo sin zoom.
    pub fn fill_scale(source: Size, canvas: Size) -> f64 {
        (canvas.width / source.width).max(canvas.height / source.height)
    }

    pub fn fill_scale_current(&self) -> f64 {
        Self::fill_scale(self.source_size, self.canvas_size)
    }

    /// Puntos del original por punto del lienzo.
    pub fn scale(&self) -> f64 {
        self.fill_scale_current() * self.zoom
    }

    /// Tamaño del área visible, en píxeles del original.
    pub fn crop_size(&self) -> Size {
        Size::new(
            self.canvas_size.width / self.scale(),
            self.canvas_size.height / self.scale(),
        )
    }

    /// Área visible en el original, con origen arriba a la izquierda.
    pub fn crop_rect(&self) -> Rect {
        let size = self.crop_size();
        let x = self.center.x * self.source_size.width - size.width / 2.0;
        let y = self.center.y * self.source_size.height - size.height / 2.0;
        Rect {
            x: x.clamp(0.0, self.source_size.width - size.width),
            y: y.clamp(0.0, self.source_size.height - size.height),
            width: size.width,
            height: size.height,
        }
    }

    /// Tamaño con el que se dibuja todo el original sobre el lienzo.
    pub fn display_size(&self) -> Size {
        Size::new(
            self.source_size.width * self.scale(),
            self.source_size.height * self.scale(),
        )
    }

    /// Desplazamiento del dibujo respecto al centro del lienzo.
    pub fn video_offset(&self) -> Size {
        let rect = self.crop_rect();
        Size::new(
            (self.source_size.width / 2.0 - rect.mid_x()) * self.scale(),
            (self.source_size.height / 2.0 - rect.mid_y()) * self.scale(),
        )
    }

    /// Mueve el recorte como si se arrastrara el vídeo `delta` puntos.
    pub fn dragging(&self, delta: Size) -> Self {
        let rect = self.crop_rect();
        let moved = Point::new(
            (rect.mid_x() - delta.width / self.scale()) / self.source_size.width,
            (rect.mid_y() - delta.height / self.scale()) / self.source_size.height,
        );
        Self::new(self.source_size, self.canvas_size, self.zoom, moved)
    }

    pub fn with_zoom(&self, zoom: f64) -> Self {
        Self::new(self.source_size, self.canvas_size, zoom, self.center)
    }

    pub fn centered(&self) -> Self {
        Self::new(
            self.source_size,
            self.canvas_size,
            self.zoom,
            Point::new(0.5, 0.5),
        )
    }

    /// Recorte para FFmpeg: píxeles enteros, lados pares y dentro del original.
    pub fn export_rect(&self) -> PixelRect {
        let rect = self.crop_rect();
        let width = even(rect.width.round().min(self.source_size.width));
        let height = even(rect.height.round().min(self.source_size.height));
        let x = rect
            .min_x()
            .round()
            .clamp(0.0, (self.source_size.width - f64::from(width)).max(0.0));
        let y = rect
            .min_y()
            .round()
            .clamp(0.0, (self.source_size.height - f64::from(height)).max(0.0));
        PixelRect {
            x: x as u32,
            y: y as u32,
            width,
            height,
        }
    }
}

fn even(value: f64) -> u32 {
    let rounded = value.round() as i64;
    (rounded - rounded.rem_euclid(2)).max(2) as u32
}
