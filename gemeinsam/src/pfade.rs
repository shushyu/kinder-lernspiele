//! Speicherorte. Fehlt ein Systemordner, wird ausgewichen statt abgebrochen.

use std::path::PathBuf;

/// Ordner für Spielstände und Ergebnisse, z. B. `~/.local/share/<app>`.
pub fn daten(app: &str) -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join(app)
}

/// Ordner für gespeicherte Bilder, z. B. `~/Bilder/<ordner>`.
pub fn bilder(ordner: &str) -> PathBuf {
    dirs::picture_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(ordner)
}

/// Ordner für erzeugte Klänge, z. B. `~/.cache/<app>`.
pub fn cache(app: &str) -> PathBuf {
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join(app)
}
