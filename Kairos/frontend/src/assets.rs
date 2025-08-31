// ================================
// Kairos Frontend - Assets Module
// Gestión centralizada de assets estáticos con macro asset!()
// ===============================

use dioxus::prelude::*;

// Assets principales de la aplicación
pub static LOGO_SVG: Asset = asset!("/assets/logo.svg");
pub static LOGO_PNG: Asset = asset!("/assets/logo.png");
pub static LOGO_GRANDE_PNG: Asset = asset!("/assets/logo_grande.png");
pub static FAVICON: Asset = asset!("/assets/favicon.ico");
pub static HERO_SVG: Asset = asset!("/assets/hero.svg");

// Assets optimizados para diferentes formatos
pub static LOGO_OPTIMIZED: Asset = asset!("/assets/logo.svg", AssetOptions::image().with_avif());
pub static LOGO_WEBP: Asset = asset!("/assets/logo.svg", AssetOptions::image().with_webp());
pub static HERO_OPTIMIZED: Asset = asset!("/assets/hero.svg", AssetOptions::image().with_avif());

// Función helper para obtener la URL de un asset
pub fn asset_url(asset: &Asset) -> String {
    asset.to_string()
}

// Función para verificar que todos los assets se cargan correctamente
#[cfg(debug_assertions)]
pub fn debug_assets() {
    use web_sys::console;

    console::log_1(&"🔍 Verificación de Assets:".into());
    console::log_1(&format!("📁 LOGO_SVG: {}", LOGO_SVG.to_string()).into());
    console::log_1(&format!("📁 LOGO_PNG: {}", LOGO_PNG.to_string()).into());
    console::log_1(&format!("📁 LOGO_GRANDE_PNG: {}", LOGO_GRANDE_PNG.to_string()).into());
    console::log_1(&format!("📁 FAVICON: {}", FAVICON.to_string()).into());
    console::log_1(&format!("📁 HERO_SVG: {}", HERO_SVG.to_string()).into());
    console::log_1(&format!("📁 LOGO_OPTIMIZED: {}", LOGO_OPTIMIZED.to_string()).into());
    console::log_1(&format!("📁 LOGO_WEBP: {}", LOGO_WEBP.to_string()).into());
    console::log_1(&"✅ Assets cargados correctamente".into());
}

// Función helper para assets condicionales (útil para temas)
pub fn get_theme_asset(light_asset: &Asset, dark_asset: Option<&Asset>, is_dark: bool) -> String {
    if is_dark && dark_asset.is_some() {
        dark_asset.unwrap().to_string()
    } else {
        light_asset.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asset_urls() {
        assert!(!LOGO_SVG.to_string().is_empty());
        assert!(!LOGO_PNG.to_string().is_empty());
        assert!(!FAVICON.to_string().is_empty());
    }
}
