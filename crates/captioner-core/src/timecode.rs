//! Tiempos visibles y editables de la interfaz.

/// Tiempo en pantalla, como `0:42` o `1:02:03`.
pub struct Timecode;

impl Timecode {
    pub fn short(seconds: f64) -> String {
        if !seconds.is_finite() || seconds < 0.0 {
            return "0:00".to_string();
        }
        let total = seconds.floor() as i64;
        let hours = total / 3_600;
        let minutes = (total % 3_600) / 60;
        let rest = total % 60;
        if hours > 0 {
            format!("{hours}:{minutes:02}:{rest:02}")
        } else {
            format!("{minutes}:{rest:02}")
        }
    }

    /// Tiempo con décimas para la línea de subtítulos.
    pub fn precise(seconds: f64) -> String {
        if !seconds.is_finite() || seconds < 0.0 {
            return "0:00.0".to_string();
        }
        let tenths = (seconds * 10.0).round() as i64;
        let total = tenths / 10;
        let hours = total / 3_600;
        let minutes = (total % 3_600) / 60;
        let rest = total % 60;
        if hours > 0 {
            format!("{hours}:{minutes:02}:{rest:02}.{}", tenths % 10)
        } else {
            format!("{minutes}:{rest:02}.{}", tenths % 10)
        }
    }

    /// Tiempo con centésimas para los campos de inicio y fin.
    pub fn editable(seconds: f64) -> String {
        if !seconds.is_finite() || seconds < 0.0 {
            return "0:00.00".to_string();
        }
        let hundredths = (seconds * 100.0).round() as i64;
        let total = hundredths / 100;
        let fraction = hundredths % 100;
        let hours = total / 3_600;
        let minutes = (total % 3_600) / 60;
        let rest = total % 60;
        if hours > 0 {
            format!("{hours}:{minutes:02}:{rest:02}.{fraction:02}")
        } else {
            format!("{minutes}:{rest:02}.{fraction:02}")
        }
    }

    /// Acepta `2.5`, `0:02.5`, `1:02:03.45` o `2,5`.
    pub fn parse(text: &str) -> Option<f64> {
        let normalized = text.trim().replace(',', ".");
        if normalized.is_empty() {
            return None;
        }
        let parts: Vec<&str> = normalized.split(':').collect();
        if parts.is_empty() || parts.len() > 3 {
            return None;
        }
        let mut seconds = 0.0;
        for part in parts {
            let value: f64 = part.parse().ok()?;
            if !value.is_finite() || value < 0.0 {
                return None;
            }
            seconds = seconds * 60.0 + value;
        }
        if !seconds.is_finite() || seconds < 0.0 {
            return None;
        }
        Some(seconds)
    }
}
