//! Enumeraciones estables del formato de proyecto.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

/// Proporciones de salida admitidas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoFormat {
    #[serde(rename = "3:4")]
    ThreeFour,
    #[serde(rename = "4:5")]
    FourFive,
    #[serde(rename = "9:16")]
    NineSixteen,
    #[serde(rename = "1:1")]
    Square,
    #[serde(rename = "4:3")]
    FourThree,
    #[serde(rename = "16:9")]
    SixteenNine,
}

impl VideoFormat {
    /// Etiqueta corta del formato.
    pub fn title(self) -> &'static str {
        match self {
            Self::ThreeFour => "3:4",
            Self::FourFive => "4:5",
            Self::NineSixteen => "9:16",
            Self::Square => "1:1",
            Self::FourThree => "4:3",
            Self::SixteenNine => "16:9",
        }
    }

    /// Anchura dividida por altura.
    pub fn aspect(self) -> f64 {
        match self {
            Self::ThreeFour => 3.0 / 4.0,
            Self::FourFive => 4.0 / 5.0,
            Self::NineSixteen => 9.0 / 16.0,
            Self::Square => 1.0,
            Self::FourThree => 4.0 / 3.0,
            Self::SixteenNine => 16.0 / 9.0,
        }
    }

    /// Alto en píxeles para un ancho dado, redondeado a un número par.
    pub fn pixel_height(self, width: u32) -> u32 {
        let value = (f64::from(width) / self.aspect()).round() as u32;
        value.max(2) - (value % 2)
    }

    /// Tamaño de salida. A 3:4 y 640 se mantiene el alto histórico de 854.
    pub fn pixel_size(self, width: u32) -> (u32, u32) {
        if width == 640 && self == Self::ThreeFour {
            return (640, 854);
        }
        let width = width.max(2) - (width % 2);
        (width, self.pixel_height(width))
    }
}

/// Ancho de exportación admitido: 1080, 720 o 640.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportWidth(u32);

impl ExportWidth {
    pub const FULL: Self = Self(1080);
    pub const HD: Self = Self(720);
    pub const SMALL: Self = Self(640);

    pub fn get(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for ExportWidth {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            1080 | 720 | 640 => Ok(Self(value)),
            other => Err(format!("ancho de exportación no admitido: {other}")),
        }
    }
}

impl Serialize for ExportWidth {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_u32(self.0)
    }
}

impl<'de> Deserialize<'de> for ExportWidth {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = u32::deserialize(deserializer)?;
        Self::try_from(value).map_err(de::Error::custom)
    }
}

/// Calidades cerradas de exportación.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportQuality {
    High,
    Low,
}

impl ExportQuality {
    /// Bitrate medio de vídeo en kb/s para el ancho indicado.
    pub fn video_bitrate_kbps(self, width: u32) -> u32 {
        match (self, Self::level(width)) {
            (Self::High, 0) => 2_500,
            (Self::High, 1) => 1_250,
            (Self::High, _) => 900,
            (Self::Low, 0) => 1_750,
            (Self::Low, 1) => 900,
            (Self::Low, _) => 600,
        }
    }

    /// Techo VBV en kb/s. `bufsize` es el doble.
    pub fn maxrate_kbps(self, width: u32) -> u32 {
        match (self, Self::level(width)) {
            (Self::High, 0) => 3_500,
            (Self::High, 1) => 1_750,
            (Self::High, _) => 1_250,
            (Self::Low, 0) => 2_500,
            (Self::Low, 1) => 1_250,
            (Self::Low, _) => 900,
        }
    }

    pub fn audio_bitrate_kbps(self, width: u32) -> u32 {
        match (self, Self::level(width)) {
            (Self::High, 0) => 192,
            (Self::High, 1) => 160,
            (Self::High, _) => 128,
            (Self::Low, 0) => 128,
            (Self::Low, 1) => 128,
            (Self::Low, _) => 96,
        }
    }

    /// 0 = 1080, 1 = 720, 2 = 640.
    fn level(width: u32) -> u8 {
        if width >= 1080 {
            0
        } else if width >= 720 {
            1
        } else {
            2
        }
    }
}

/// Estimación aproximada del tamaño de salida antes de exportar.
pub struct ExportEstimate;

impl ExportEstimate {
    pub fn bytes(duration: f64, width: u32, quality: ExportQuality) -> i64 {
        if duration <= 0.0 {
            return 0;
        }
        let kbps = f64::from(quality.video_bitrate_kbps(width) + quality.audio_bitrate_kbps(width));
        let bytes = kbps * 1_000.0 / 8.0 * duration * 1.03;
        bytes.max(0.0) as i64
    }
}

/// Atajos que rellenan formato, resolución y calidad a la vez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocialPreset {
    Reel,
    InstagramFeed,
    InstagramSquare,
    Youtube,
    YoutubeFourThree,
    Linkedin,
    Whatsapp,
}

impl SocialPreset {
    pub const ALL: [Self; 7] = [
        Self::Reel,
        Self::InstagramFeed,
        Self::InstagramSquare,
        Self::Youtube,
        Self::YoutubeFourThree,
        Self::Linkedin,
        Self::Whatsapp,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Reel => "Instagram Reel / TikTok / Shorts",
            Self::InstagramFeed => "Instagram Feed",
            Self::InstagramSquare => "Instagram cuadrado",
            Self::Youtube => "YouTube",
            Self::YoutubeFourThree => "YouTube 4:3",
            Self::Linkedin => "LinkedIn",
            Self::Whatsapp => "WhatsApp / correo",
        }
    }

    pub fn format(self) -> VideoFormat {
        match self {
            Self::Reel => VideoFormat::NineSixteen,
            Self::InstagramFeed | Self::Linkedin => VideoFormat::FourFive,
            Self::InstagramSquare => VideoFormat::Square,
            Self::Youtube => VideoFormat::SixteenNine,
            Self::YoutubeFourThree => VideoFormat::FourThree,
            Self::Whatsapp => VideoFormat::ThreeFour,
        }
    }

    pub fn width(self) -> ExportWidth {
        match self {
            Self::Whatsapp => ExportWidth::SMALL,
            _ => ExportWidth::FULL,
        }
    }

    pub fn quality(self) -> ExportQuality {
        ExportQuality::High
    }

    /// El preset que coincide exactamente con los controles, o `None`.
    pub fn matching(
        format: VideoFormat,
        width: ExportWidth,
        quality: ExportQuality,
    ) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| {
            preset.format() == format && preset.width() == width && preset.quality() == quality
        })
    }
}

/// Galería cerrada de fuentes de subtítulos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CaptionerFont {
    CarterOne,
    Anton,
    BebasNeue,
    BarlowCondensed,
    Montserrat,
    Lora,
}

impl CaptionerFont {
    /// Nombre visible en la interfaz.
    pub fn title(self) -> &'static str {
        match self {
            Self::CarterOne => "Carter One",
            Self::Anton => "Anton",
            Self::BebasNeue => "Bebas Neue",
            Self::BarlowCondensed => "Barlow Condensed Semibold",
            Self::Montserrat => "Montserrat Bold",
            Self::Lora => "Lora Bold",
        }
    }

    /// Archivo incluido con la app.
    pub fn file_name(self) -> &'static str {
        match self {
            Self::CarterOne => "CarterOne.ttf",
            Self::Anton => "Anton-Regular.ttf",
            Self::BebasNeue => "BebasNeue-Regular.ttf",
            Self::BarlowCondensed => "BarlowCondensed-SemiBold.ttf",
            Self::Montserrat => "Montserrat-Bold.ttf",
            Self::Lora => "Lora-Bold.ttf",
        }
    }

    /// Nombre PostScript de la fuente incluida.
    pub fn postscript_name(self) -> &'static str {
        match self {
            Self::CarterOne => "CarterOne",
            Self::Anton => "Anton-Regular",
            Self::BebasNeue => "BebasNeue-Regular",
            Self::BarlowCondensed => "BarlowCondensed-SemiBold",
            Self::Montserrat => "Montserrat-Bold",
            Self::Lora => "Lora-Bold",
        }
    }

    /// Familia que se escribe en el ASS.
    pub fn ass_family(self) -> &'static str {
        match self {
            Self::CarterOne => "Carter One",
            Self::Anton => "Anton",
            Self::BebasNeue => "Bebas Neue",
            Self::BarlowCondensed => "Barlow Condensed SemiBold",
            Self::Montserrat => "Montserrat",
            Self::Lora => "Lora",
        }
    }

    /// Convierte el valor `rawValue` de la app Swift.
    pub fn from_legacy(raw: &str) -> Option<Self> {
        match raw {
            "carterOne" => Some(Self::CarterOne),
            "anton" => Some(Self::Anton),
            "bebasNeue" => Some(Self::BebasNeue),
            "barlowCondensed" => Some(Self::BarlowCondensed),
            "montserrat" => Some(Self::Montserrat),
            "lora" => Some(Self::Lora),
            _ => None,
        }
    }
}

/// Pasos del proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkflowStep {
    Import,
    Frame,
    Subtitles,
    Export,
}

impl WorkflowStep {
    /// Convierte el valor `rawValue` de la app Swift.
    pub fn from_legacy(raw: &str) -> Option<Self> {
        match raw {
            "importVideo" => Some(Self::Import),
            "frame" => Some(Self::Frame),
            "subtitles" => Some(Self::Subtitles),
            "export" => Some(Self::Export),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tamanos_de_salida() {
        assert_eq!(VideoFormat::ThreeFour.pixel_size(1080), (1080, 1440));
        assert_eq!(VideoFormat::ThreeFour.pixel_size(640), (640, 854));
        assert_eq!(VideoFormat::FourFive.pixel_size(640), (640, 800));
        assert_eq!(VideoFormat::NineSixteen.pixel_size(640), (640, 1138));
        assert_eq!(VideoFormat::Square.pixel_size(640), (640, 640));
        assert_eq!(VideoFormat::FourThree.pixel_size(640), (640, 480));
        assert_eq!(VideoFormat::SixteenNine.pixel_size(720), (720, 404));
        assert_eq!(VideoFormat::SixteenNine.pixel_size(1080), (1080, 608));
    }

    #[test]
    fn anchos_admitidos() {
        assert_eq!(ExportWidth::try_from(1080), Ok(ExportWidth::FULL));
        assert_eq!(ExportWidth::try_from(720), Ok(ExportWidth::HD));
        assert_eq!(ExportWidth::try_from(640), Ok(ExportWidth::SMALL));
        assert!(ExportWidth::try_from(900).is_err());
    }

    #[test]
    fn correspondencia_con_la_app_swift() {
        assert_eq!(
            CaptionerFont::from_legacy("carterOne"),
            Some(CaptionerFont::CarterOne)
        );
        assert_eq!(
            CaptionerFont::from_legacy("barlowCondensed"),
            Some(CaptionerFont::BarlowCondensed)
        );
        assert_eq!(
            WorkflowStep::from_legacy("importVideo"),
            Some(WorkflowStep::Import)
        );
        assert_eq!(
            WorkflowStep::from_legacy("frame"),
            Some(WorkflowStep::Frame)
        );
        assert_eq!(WorkflowStep::from_legacy("otro"), None);
    }
}
