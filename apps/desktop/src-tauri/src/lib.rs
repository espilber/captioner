//! Shell de escritorio de Captioner.

/// Devuelve el nombre del producto desde el núcleo de dominio.
#[tauri::command]
fn product_name() -> &'static str {
    captioner_core::PRODUCT_NAME
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![product_name])
        .run(tauri::generate_context!())
        .expect("error al ejecutar Captioner");
}
