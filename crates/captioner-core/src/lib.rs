//! Núcleo de dominio de Captioner.
//!
//! Este crate no depende de Tauri, Wry ni WebKit. Aquí vivirán la geometría de
//! recorte, los subtítulos, los proyectos y los planes de exportación.

/// Nombre visible del producto.
pub const PRODUCT_NAME: &str = "Captioner";

/// Comprueba que el crate está enlazado y operativo.
pub fn is_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_nucleo_esta_listo() {
        assert!(is_ready());
        assert_eq!(PRODUCT_NAME, "Captioner");
    }
}
