// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Gibt es eine neue Vollversion? Gefragt wird die Veröffentlichungsseite bei GitHub; Testversionen (dort als
//! Vorabversion gekennzeichnet) zählen nicht. Übertragen wird dabei nur Name und Nummer des Programms.

use std::time::Duration;

/// Die Adresse der neuesten Vollversion.
pub const QUELLE: &str = "https://api.github.com/repos/da6nel/saxlink/releases/latest";

/// So endet der Name der Datei für diesen Rechner. Unter Linux gibt es mehrere Pakete, dort öffnet sich die Seite.
const DATEI: &str = if cfg!(windows) {
    ".exe"
} else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    "-mac-apple-chip.dmg"
} else if cfg!(target_os = "macos") {
    "-mac-intel.dmg"
} else {
    ""
};

#[derive(Clone, Debug, PartialEq)]
pub struct Neu {
    pub version: String,
    /// Die Datei für diesen Rechner oder die Seite mit allen Dateien.
    pub adresse: String,
}

fn zahlen(v: &str) -> Option<[u32; 3]> {
    let mut t = v.trim().trim_start_matches(['v', 'V']).split('.').map(|x| x.parse::<u32>().ok());
    let r = [t.next()??, t.next()??, t.next().unwrap_or(Some(0))?];
    t.next().is_none().then_some(r)
}

/// Liest die Antwort von GitHub; Some nur, wenn die Version neuer ist als `eigene` und einen Installer hat.
pub fn lies(antwort: &str, eigene: &str, datei: &str) -> Option<Neu> {
    let j: serde_json::Value = serde_json::from_str(antwort).ok()?;
    if j["draft"].as_bool() == Some(true) || j["prerelease"].as_bool() == Some(true) {
        return None;
    }
    let version = j["tag_name"].as_str()?.trim_start_matches(['v', 'V']).to_string();
    // eine Testversion (1.1.0-test1) ist etwas älter als ihre Vollversion (1.1.0)
    let (nummer, test) = eigene.split_once(['-', '~']).map_or((eigene, false), |(n, _)| (n, true));
    let (neu, alt) = (zahlen(&version)?, zahlen(nummer)?);
    if neu < alt || neu == alt && !test {
        return None;
    }
    let gut = |u: &&str| u.starts_with("https://github.com/");
    let adresse = if datei.is_empty() {
        j["html_url"].as_str().filter(gut)?
    } else {
        j["assets"].as_array()?.iter().filter_map(|a| a["browser_download_url"].as_str()).filter(gut).find(|u| u.to_ascii_lowercase().ends_with(datei))?
    };
    Some(Neu { version, adresse: adresse.to_string() })
}

pub fn suche() -> Option<Neu> {
    match crate::http::get(QUELLE, Duration::from_secs(15)) {
        Ok((200, t)) => lies(&t, &crate::versao(), DATEI),
        Ok((s, _)) => {
            crate::log!("version check: HTTP {s}");
            None
        }
        Err(e) => {
            crate::log!("version check: {e:#}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn antwort(tag: &str, vorab: bool, url: &str) -> String {
        format!(r#"{{"tag_name":"{tag}","draft":false,"html_url":"https://github.com/x/y/releases/tag/{tag}","prerelease":{vorab},"assets":[{{"browser_download_url":"https://github.com/x/y/releases/download/{tag}/quellen.tar"}},{{"browser_download_url":"{url}"}}]}}"#)
    }

    #[test]
    fn nur_neuere_vollversionen_mit_installer() {
        let u = "https://github.com/x/y/releases/download/v1.0.0/SaxLink-Setup-1.0.0.exe";
        assert_eq!(lies(&antwort("v1.0.0", false, u), "0.2.2", ".exe"), Some(Neu { version: "1.0.0".into(), adresse: u.into() }));
        assert_eq!(lies(&antwort("v0.10.0", false, u), "0.9.3", ".exe").map(|n| n.version), Some("0.10.0".into()));
        assert_eq!(lies(&antwort("v1.0.0", false, u), "1.0.0", ".exe"), None);
        assert_eq!(lies(&antwort("v1.0.0", true, u), "0.2.2", ".exe"), None);
        assert_eq!(lies(&antwort("v1.0.0", false, "https://example.org/SaxLink.exe"), "0.2.2", ".exe"), None);
        assert_eq!(lies(&antwort("neu", false, u), "0.2.2", ".exe"), None);
        assert_eq!(lies("kein JSON", "0.2.2", ".exe"), None);
        // die Testversion meldet ihre Vollversion, aber nicht die davor
        assert_eq!(lies(&antwort("v1.0.0", false, u), "1.0.0-test1", ".exe").map(|n| n.version), Some("1.0.0".into()));
        assert_eq!(lies(&antwort("v1.0.0", false, u), "1.1.0-test1", ".exe"), None);
    }

    #[test]
    fn jeder_rechner_bekommt_seine_datei() {
        let u = "https://github.com/x/y/releases/download/v1.1.0/SAXLINK-1.1.0-Mac-Apple-Chip.dmg";
        let a = antwort("v1.1.0", false, u);
        assert_eq!(lies(&a, "1.0.0", "-mac-apple-chip.dmg").map(|n| n.adresse), Some(u.into()));
        assert_eq!(lies(&a, "1.0.0", "-mac-intel.dmg"), None);
        assert_eq!(lies(&a, "1.0.0", "").map(|n| n.adresse), Some("https://github.com/x/y/releases/tag/v1.1.0".into()));
    }
}
