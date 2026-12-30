// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Auf dem Mac liegt GTK im Programm selbst (SAXLINK.app). Hier erfährt es, wo seine Dateien sind.

use std::path::Path;

/// Vor dem Start von GTK und bevor es einen zweiten Thread gibt.
pub fn vorbereiten() {
    let Some(inhalt) = std::env::current_exe().ok().and_then(|e| e.canonicalize().ok()).and_then(|e| Some(e.parent()?.parent()?.to_path_buf())) else { return };
    let daten = inhalt.join("Resources/share");
    if !daten.is_dir() {
        return; // nicht aus dem Programmpaket gestartet
    }
    let setze = |n: &str, w: &Path| unsafe { std::env::set_var(n, w) };
    setze("XDG_DATA_DIRS", &daten);
    setze("GSETTINGS_SCHEMA_DIR", &daten.join("glib-2.0/schemas"));
    // Zeichnen ohne Grafikkarte: überall gleich, auch dort, wo OpenGL am Mac nichts mehr zeigt
    if std::env::var_os("GSK_RENDERER").is_none() {
        unsafe { std::env::set_var("GSK_RENDERER", "cairo") };
    }
    // Die Liste der Bildlader braucht feste Pfade, das Programm kann aber überall liegen
    let lader = inhalt.join("Resources/loaders");
    let (Ok(vorlage), Some(ablage)) = (std::fs::read_to_string(lader.join("loaders.cache")), dirs::cache_dir()) else { return };
    let ziel = ablage.join("SaxLink/loaders.cache");
    let _ = std::fs::create_dir_all(ablage.join("SaxLink"));
    if std::fs::write(&ziel, vorlage.replace("@LADER@", &lader.to_string_lossy())).is_ok() {
        setze("GDK_PIXBUF_MODULE_FILE", &ziel);
    }
}
