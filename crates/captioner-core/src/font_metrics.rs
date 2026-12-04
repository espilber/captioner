//! Métricas OpenType que libass usa para dimensionar una fuente.

/// Métricas de línea de una fuente, leídas de las tablas `head` y `OS/2`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontMetrics {
    pub units_per_em: u16,
    pub typo_ascender: i16,
    pub typo_descender: i16,
    pub win_ascent: u16,
    pub win_descent: u16,
    table_offset: usize,
}

impl FontMetrics {
    /// Lee las métricas de los datos de un TTF u OTF.
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 12 {
            return None;
        }
        let version = read_u32(data, 0)?;
        let accepted = [0x0001_0000, 0x4F54_544F, 0x7472_7565, 0x7479_7031];
        if !accepted.contains(&version) {
            return None;
        }

        let count = usize::from(read_u16(data, 4)?);
        let mut head = None;
        let mut os2 = None;
        for index in 0..count {
            let record = 12 + index * 16;
            let tag = data.get(record..record + 4)?;
            let offset = usize::try_from(read_u32(data, record + 8)?).ok()?;
            if tag == b"head" {
                head = Some(offset);
            } else if tag == b"OS/2" {
                os2 = Some(offset);
            }
        }
        let head = head?;
        let os2 = os2?;
        if head + 20 > data.len() || os2 + 78 > data.len() {
            return None;
        }

        let units_per_em = read_u16(data, head + 18)?;
        let typo_ascender = read_i16(data, os2 + 68)?;
        let typo_descender = read_i16(data, os2 + 70)?;
        let win_ascent = read_u16(data, os2 + 74)?;
        let win_descent = read_u16(data, os2 + 76)?;
        if units_per_em == 0 || u32::from(win_ascent) + u32::from(win_descent) == 0 {
            return None;
        }

        Some(Self {
            units_per_em,
            typo_ascender,
            typo_descender,
            win_ascent,
            win_descent,
            table_offset: os2,
        })
    }

    /// True si la fuente trae métricas tipográficas utilizables.
    pub fn has_typo_metrics(&self) -> bool {
        self.typo_ascender > 0 && self.typo_descender < 0
    }

    /// Altura de línea entre tamaño de em, con las métricas tipográficas.
    pub fn typo_scale(&self) -> f64 {
        if !self.has_typo_metrics() {
            return self.win_scale();
        }
        f64::from(self.typo_ascender - self.typo_descender) / f64::from(self.units_per_em)
    }

    /// Altura de línea entre tamaño de em, con las métricas que usa libass.
    pub fn win_scale(&self) -> f64 {
        f64::from(self.win_ascent + self.win_descent) / f64::from(self.units_per_em)
    }

    /// Copia de la fuente con las métricas `win` igualadas a las tipográficas.
    pub fn patched_for_libass(&self, data: &[u8]) -> Option<Vec<u8>> {
        if !self.has_typo_metrics() {
            return None;
        }
        let ascent = u16::try_from(self.typo_ascender).ok()?;
        let descent = u16::try_from(-self.typo_descender).ok()?;
        let mut bytes = data.to_vec();
        if self.table_offset + 78 > bytes.len() {
            return None;
        }
        write_u16(&mut bytes, self.table_offset + 74, ascent);
        write_u16(&mut bytes, self.table_offset + 76, descent);
        Some(bytes)
    }
}

fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn read_i16(data: &[u8], offset: usize) -> Option<i16> {
    Some(read_u16(data, offset)? as i16)
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn write_u16(data: &mut [u8], offset: usize, value: u16) {
    let bytes = value.to_be_bytes();
    data[offset] = bytes[0];
    data[offset + 1] = bytes[1];
}
