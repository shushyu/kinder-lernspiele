//! Schrift Andika Bold (SIL, OFL 1.1 → `assets/OFL.txt`), für Leseanfänger entworfen.

pub static ANDIKA: &[u8] = include_bytes!("../assets/Andika-Bold.ttf");

/// Für die eigene Rasterung (`seite`).
#[cfg(feature = "seite")]
pub fn ab_glyph() -> ab_glyph::FontRef<'static> {
    ab_glyph::FontRef::try_from_slice(ANDIKA).expect("Schrift defekt")
}

/// Andika als Standardschrift, helles Design.
#[cfg(feature = "egui")]
pub fn einrichten(ctx: &eframe::egui::Context) {
    use eframe::egui;
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert("andika".into(), std::sync::Arc::new(egui::FontData::from_static(ANDIKA)));
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "andika".into());
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Light);
}

/// Fenster-/Dock-Icon aus einer PNG. Ohne eigenes Icon zeigt eframe sein Standard-Logo.
#[cfg(feature = "egui")]
pub fn fenster_icon(png: &[u8]) -> eframe::egui::IconData {
    eframe::icon_data::from_png_bytes(png).unwrap_or_default()
}
