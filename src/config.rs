//! The station's settings, in ~/.config/saxlink/config.toml, readable only by the user.
//!
//! LogBeamLink (CT7BFV, 2026): own folder (the settings of echolink-tui are brought over once, if there are any),
//! the sound settings, and `load()` says when there are no settings yet, for the window to ask for them. Also: the
//! way to talk (hold, toggle, VOX), alarms, the info text, sounds, the refusal list, the band and mode of the
//! exported ADIF file, and the nets of the agenda.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AudioCfg {
    /// Microphone device name; none = the system default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// Speaker device name; none = the system default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// Receive volume, 1.0 = as received.
    #[serde(default = "one")]
    pub rx_volume: f32,
    /// Microphone gain, 1.0 = as captured.
    #[serde(default = "one")]
    pub mic_gain: f32,
    /// Noise reduction (RNNoise) on what is received and on the microphone.
    #[serde(default = "yes")]
    pub reduzir_ruido: bool,
    /// Every station received at about the same loudness.
    #[serde(default = "yes")]
    pub nivelar: bool,
    /// LogBeamLink rc7 (05/12/2026, asked by the author): bass and treble of the microphone, in dB (-12 to +12);
    /// 0 leaves the sound as it is.
    #[serde(default)]
    pub graves_db: f32,
    #[serde(default)]
    pub agudos_db: f32,
    /// SaxLink: Equalizer, Boost und Echo je Richtung, und der CW-Rogerpiep.
    #[serde(default)]
    pub klang_mikrofon: crate::klang::KlangCfg,
    #[serde(default)]
    pub klang_empfang: crate::klang::KlangCfg,
    #[serde(default)]
    pub roger: crate::roger::RogerCfg,
}

impl Default for AudioCfg {
    fn default() -> Self {
        AudioCfg {
            input: None,
            output: None,
            rx_volume: 1.0,
            mic_gain: 1.0,
            reduzir_ruido: true,
            nivelar: true,
            graves_db: 0.0,
            agudos_db: 0.0,
            klang_mikrofon: Default::default(),
            klang_empfang: Default::default(),
            roger: Default::default(),
        }
    }
}

/// How the talk button and the Space bar work.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ModoPtt {
    /// Talk while held.
    #[default]
    Manter,
    /// One press starts, the next one ends.
    Tocar,
    /// The voice starts and ends the transmission.
    Vox,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PttCfg {
    #[serde(default)]
    pub modo: ModoPtt,
    /// Microphone level (0..1) that starts transmitting in VOX.
    #[serde(default = "vox_nivel")]
    pub vox_nivel: f32,
    /// How long the transmission goes on after the voice stops (ms).
    #[serde(default = "vox_espera")]
    pub vox_espera_ms: u32,
}

impl Default for PttCfg {
    fn default() -> Self {
        PttCfg { modo: ModoPtt::Manter, vox_nivel: vox_nivel(), vox_espera_ms: vox_espera() }
    }
}

/// One net of the agenda: a meeting on the air at a fixed time.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entrada {
    pub nome: String,
    /// Node number or callsign to connect to.
    pub alvo: String,
    /// Days of the week, 0 = Monday … 6 = Sunday.
    pub dias: Vec<u8>,
    /// "HH:MM", UTC.
    pub hora: String,
    /// Minutes of notice before it starts.
    #[serde(default = "cinco")]
    pub aviso_min: u32,
}

/// Call CQ (1.3.0, cq.rs): whom the server may match us with. The defaults are the official program's: no language
/// chosen (the window then takes the program's language), every node type, any country, the last 3 contacts refused.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CqCfg {
    /// ISO 639-1 codes (and "14" Mandarin, "12" Cantonese, as the EchoLink list has them).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linguas: Vec<String>,
    /// "U", "L", "R"; none = all three.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tipos: Vec<String>,
    /// ISO 3166 codes; none = any country.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paises: Vec<String>,
    /// The stations of the last N contacts are refused (with the callsigns of the refusal list).
    #[serde(default = "tres")]
    pub recusar_ultimos: u32,
}

impl Default for CqCfg {
    fn default() -> Self {
        CqCfg { linguas: Vec::new(), tipos: Vec::new(), paises: Vec::new(), recusar_ultimos: tres() }
    }
}

impl CqCfg {
    fn padrao(&self) -> bool {
        *self == CqCfg::default()
    }
}

/// SaxLink: Wie QSOs aus dem Assistenten ins Logbuch kommen.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Loggen {
    Aus,
    #[default]
    Knopf,
    Automatisch,
}

/// SaxLink: der QSO-Assistent mit QRZ.com und Logbuch.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct AssistCfg {
    /// Die rechte Leiste ist beim Start offen.
    pub zeigen: bool,
    /// Bei Einzelstationen das Rufzeichen aus der Verbindung übernehmen.
    pub ruf_uebernehmen: bool,
    pub nachschlagen: bool,
    pub qrz_nutzer: String,
    pub qrz_passwort: String,
    pub loggen: Loggen,
    pub hochladen: bool,
    pub qrz_schluessel: String,
    /// Eigener Locator für Entfernung und Richtung; leer = über das eigene Rufzeichen bei QRZ.com.
    pub locator: String,
    /// Die Karte STANDORT ist ausgeblendet.
    pub karte_zu: bool,
}

impl Default for AssistCfg {
    fn default() -> Self {
        AssistCfg {
            zeigen: true,
            ruf_uebernehmen: false,
            nachschlagen: true,
            qrz_nutzer: String::new(),
            qrz_passwort: String::new(),
            loggen: Loggen::Knopf,
            hochladen: true,
            qrz_schluessel: String::new(),
            locator: String::new(),
            karte_zu: false,
        }
    }
}

/// Ohne Passwort und Schlüssel, damit sie nie in ein Protokoll geraten.
impl std::fmt::Debug for AssistCfg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AssistCfg").field("nachschlagen", &self.nachschlagen).field("loggen", &self.loggen).finish_non_exhaustive()
    }
}

/// SaxLink: das Menü links.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct MenueCfg {
    pub ausgeblendet: bool,
    /// Zusätzliche Länder unter REGION (ISO-Codes).
    pub laender: Vec<String>,
    /// Auch die Stationsliste daneben ist ausgeblendet.
    pub liste_zu: bool,
}

/// SaxLink: eine der vier Gruppen unter Favoriten. Die Reihenfolge der Stationen steht in `favorites`.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Gruppe {
    /// Leer = "Gruppe 1" bis "Gruppe 4".
    pub name: String,
    pub rufe: Vec<String>,
}

/// SaxLink: eine Speichertaste (M1 bis M4). Ohne Rufzeichen ist sie frei.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Speicher {
    pub ruf: String,
    /// Eigene Beschriftung; leer = der Text der Station.
    pub name: String,
    /// Der zuletzt bekannte Text der Station, für die Zeit, in der sie nicht online ist.
    pub ort: String,
}

/// So viele leere Gruppen gibt es am Anfang, und so viele höchstens.
pub const GRUPPEN: usize = 4;
pub const GRUPPEN_MAX: usize = 12;
pub const SPEICHER: usize = 4;

/// Der Testkanal von EchoLink: Er spielt zurück, was man sagt.
pub const ECHOTEST: &str = "*ECHOTEST*";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    /// Your validated EchoLink callsign, without -L/-R for a personal station.
    pub callsign: String,
    pub password: String,
    pub name: String,
    /// Shown in the directory, at most 27 characters.
    pub location: String,
    #[serde(default = "default_servers")]
    pub servers: Vec<String>,
    /// Let other stations connect to you while you're idle.
    #[serde(default = "yes")]
    pub accept_incoming: bool,
    /// EchoLink proxy for networks where UDP 5198-5199 can't reach this
    /// computer (Starlink, cellular, carrier-grade NAT): "auto" picks the fastest
    /// public proxy, or give "host" / "host:port". Leave out to connect directly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
    /// Password for a private proxy; public proxies use "PUBLIC".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_password: Option<String>,
    /// Starred stations (callsigns), shown first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub audio: AudioCfg,
    #[serde(default)]
    pub ptt: PttCfg,
    /// Stations whose coming, going and changes (free/busy) are told.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alarmes: Vec<String>,
    /// The info text other stations see when they connect (empty = name and location).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub info_texto: String,
    /// Tones when connecting and disconnecting.
    #[serde(default = "yes")]
    pub sons: bool,
    /// A short tone when the other station stops talking.
    #[serde(default)]
    pub som_fim_rx: bool,
    /// Callsigns, or countries (two-letter ISO codes), that may not connect to us.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recusa: Vec<String>,
    /// Band and mode written in the exported ADIF file (an EchoLink QSO has neither; some logging programs
    /// won't import a QSO without them). Empty = left out.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub adif_banda: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub adif_modo: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agenda: Vec<Entrada>,
    /// The desktop notifications (alarms, calls, messages, the agenda); can be turned off in Settings → System.
    #[serde(default = "yes")]
    pub notificacoes: bool,
    /// Look for a new version when the program opens (see aktuell.rs).
    #[serde(default)]
    pub procurar_versoes: bool,
    /// The newest version already told in a window; the next openings tell it only in the messages.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub versao_avisada: String,
    /// When the newest network test already applied was made (seconds since 1970; 0 = none yet): a newer one, from
    /// the installation or the settings, is applied once when the program opens (rede.rs).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rede_vista: u64,
    /// Do the network test at the next opening, before connecting (asked in Settings → System while the direct
    /// connection holds the UDP ports).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub testar_rede: bool,
    #[serde(default, skip_serializing_if = "CqCfg::padrao")]
    pub cq: CqCfg,
    /// SaxLink: Das Rufzeichen ist neu bei EchoLink und noch nicht freigeschaltet (einstieg.rs). So lange geht die
    /// E-Mail-Adresse bei der Anmeldung mit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub registrierung: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub email: String,
    #[serde(default)]
    pub assist: AssistCfg,
    #[serde(default)]
    pub menue: MenueCfg,
    /// SaxLink: ein kurzer Ton beim Drücken von SPRECHEN, nur für einen selbst.
    #[serde(default = "yes")]
    pub ton_senden: bool,
    /// SaxLink: *ECHOTEST* ist schon einmal in die Favoriten gelegt worden. Wer ihn entfernt, bekommt ihn nicht wieder.
    #[serde(default)]
    pub echotest_gemerkt: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gruppen: Vec<Gruppe>,
    /// Alle Gruppen sind gelöscht; ohne das stünden die ersten vier wieder da.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gruppen_weg: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub speicher: Vec<Speicher>,
}

impl Config {
    /// Settings for a new station, before the user fills them in.
    pub fn blank() -> Config {
        Config {
            callsign: String::new(),
            password: String::new(),
            name: String::new(),
            location: String::new(),
            servers: default_servers(),
            accept_incoming: true,
            proxy: None,
            proxy_password: None,
            favorites: vec![ECHOTEST.into()],
            audio: AudioCfg::default(),
            ptt: PttCfg::default(),
            alarmes: Vec::new(),
            info_texto: String::new(),
            sons: true,
            som_fim_rx: false,
            recusa: Vec::new(),
            adif_banda: String::new(),
            adif_modo: String::new(),
            agenda: Vec::new(),
            notificacoes: true,
            procurar_versoes: false,
            versao_avisada: String::new(),
            rede_vista: 0,
            testar_rede: false,
            cq: CqCfg::default(),
            registrierung: false,
            email: String::new(),
            assist: AssistCfg::default(),
            menue: MenueCfg::default(),
            ton_senden: true,
            echotest_gemerkt: true,
            gruppen: Vec::new(),
            gruppen_weg: false,
            speicher: Vec::new(),
        }
    }

    /// Legt *ECHOTEST* einmalig in die Favoriten; true, wenn sich etwas geändert hat.
    pub fn merke_echotest(&mut self) -> bool {
        if std::mem::replace(&mut self.echotest_gemerkt, true) {
            return false;
        }
        if !self.favorites.iter().any(|f| f.eq_ignore_ascii_case(ECHOTEST)) {
            self.favorites.push(ECHOTEST.into());
        }
        true
    }

    pub fn gruppenzahl(&self) -> usize {
        if self.gruppen.is_empty() && !self.gruppen_weg { GRUPPEN } else { self.gruppen.len() }
    }

    /// Legt die vorgegebenen Gruppen an, sobald es etwas zu speichern gibt.
    fn lege_gruppen_an(&mut self) {
        self.gruppen.resize(self.gruppenzahl(), Gruppe::default());
    }

    /// Hängt eine Gruppe mit dem ersten freien Namen an; None, wenn es schon zwölf sind.
    pub fn neue_gruppe(&mut self) -> Option<usize> {
        self.lege_gruppen_an();
        let n = self.gruppen.len();
        if n >= GRUPPEN_MAX {
            return None;
        }
        let namen: Vec<String> = (0..n).map(|i| self.gruppenname(i)).collect();
        let name = (n + 1..).map(|i| format!("Gruppe {i}")).find(|x| !namen.contains(x)).unwrap_or_default();
        self.gruppen.push(Gruppe { name, rufe: Vec::new() });
        self.gruppen_weg = false;
        Some(n)
    }

    /// Die Stationen darin bleiben Favoriten.
    pub fn loesche_gruppe(&mut self, i: usize) {
        self.lege_gruppen_an();
        if i < self.gruppen.len() {
            // ohne eigenen Namen hieße eine Gruppe sonst nach dem Nachrücken anders
            let namen: Vec<String> = (0..self.gruppen.len()).map(|i| self.gruppenname(i)).collect();
            self.gruppen.iter_mut().zip(namen).for_each(|(g, n)| g.name = n);
            self.gruppen.remove(i);
            self.gruppen_weg = self.gruppen.is_empty();
        }
    }

    pub fn gruppenname(&self, i: usize) -> String {
        self.gruppen.get(i).map(|g| g.name.trim()).filter(|n| !n.is_empty()).map_or_else(|| format!("Gruppe {}", i + 1), str::to_string)
    }

    pub fn gruppe_von(&self, ruf: &str) -> Option<usize> {
        self.gruppen.iter().position(|g| g.rufe.iter().any(|r| r.eq_ignore_ascii_case(ruf)))
    }

    pub fn benenne_gruppe(&mut self, i: usize, name: &str) {
        self.lege_gruppen_an();
        if i >= self.gruppen.len() {
            return;
        }
        let name = name.trim();
        // der vorgegebene Name wird nicht gespeichert
        self.gruppen[i].name = if name == format!("Gruppe {}", i + 1) { String::new() } else { name.chars().take(24).collect() };
    }

    /// Legt eine Station in eine Gruppe (None: ohne Gruppe) und macht sie zum Favoriten, wenn sie es noch nicht ist.
    pub fn setze_gruppe(&mut self, ruf: &str, gruppe: Option<usize>) {
        if !self.favorites.iter().any(|f| f.eq_ignore_ascii_case(ruf)) {
            self.favorites.push(ruf.to_string());
        }
        self.aus_gruppen(ruf);
        if let Some(i) = gruppe {
            self.lege_gruppen_an();
            if let Some(g) = self.gruppen.get_mut(i) {
                g.rufe.push(ruf.to_string());
            }
        }
    }

    pub fn aus_gruppen(&mut self, ruf: &str) {
        self.gruppen.iter_mut().for_each(|g| g.rufe.retain(|r| !r.eq_ignore_ascii_case(ruf)));
    }

    /// Schiebt einen Favoriten vor oder hinter einen anderen und in dessen Gruppe.
    pub fn schiebe_favorit(&mut self, ruf: &str, zu: &str, davor: bool) {
        if ruf.eq_ignore_ascii_case(zu) || !self.favorites.iter().any(|f| f.eq_ignore_ascii_case(zu)) {
            return;
        }
        self.setze_gruppe(ruf, self.gruppe_von(zu));
        self.favorites.retain(|f| !f.eq_ignore_ascii_case(ruf));
        let i = self.favorites.iter().position(|f| f.eq_ignore_ascii_case(zu)).unwrap_or(self.favorites.len());
        self.favorites.insert(if davor { i } else { i + 1 }, ruf.to_string());
    }

    pub fn setze_speicher(&mut self, i: usize, s: Speicher) {
        self.speicher.resize(SPEICHER.max(self.speicher.len()), Speicher::default());
        self.speicher[i] = s;
    }

    /// Enough to log in to the directory.
    pub fn complete(&self) -> bool {
        !self.callsign.trim().is_empty() && !self.password.is_empty()
    }
}

/// Write the settings, readable only by you. On Windows the folder (%APPDATA%) is already the user's own.
pub fn save(cfg: &Config) -> Result<()> {
    save_to(&path(), cfg)
}

/// Write the settings to a file of your choice (the demonstration writes its own, not the real one), the same way.
pub fn save_to(p: &std::path::Path, cfg: &Config) -> Result<()> {
    if let Some(pasta) = p.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let mut opcoes = std::fs::OpenOptions::new();
    opcoes.write(true).create(true).truncate(true);
    #[cfg(unix)]
    opcoes.mode(0o600);
    let mut f = opcoes.open(p)?;
    #[cfg(unix)]
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    f.write_all(toml::to_string(cfg)?.as_bytes())?;
    Ok(())
}

fn default_servers() -> Vec<String> {
    ["servers.echolink.org", "naeast.echolink.org", "nasouth.echolink.org", "backup.echolink.org"]
        .map(String::from)
        .to_vec()
}

fn yes() -> bool {
    true
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

fn one() -> f32 {
    1.0
}

fn vox_nivel() -> f32 {
    0.10
}

fn vox_espera() -> u32 {
    800
}

fn cinco() -> u32 {
    5
}

fn tres() -> u32 {
    3
}

pub fn path() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".config")).join("saxlink/config.toml")
}

/// Where echolink-tui keeps its settings (brought over once).
fn old_path() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".config")).join("echolink-tui/config.toml")
}

fn read(p: &PathBuf) -> Result<Config> {
    let text = std::fs::read_to_string(p).with_context(|| format!("reading {}", p.display()))?;
    #[cfg(unix)]
    {
        let mode = std::fs::metadata(p)?.permissions().mode();
        if mode & 0o077 != 0 {
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o600))?;
        }
    }
    let mut c: Config = toml::from_str(&text).with_context(|| format!("reading {}", p.display()))?;
    c.callsign = c.callsign.trim().to_uppercase();
    Ok(c)
}

/// The saved settings, or None when there are none yet. The first time, the settings of echolink-tui are
/// brought over (and saved here) if there are any. SAXLINK_PASSWORD, when set, replaces the password.
pub fn load() -> Result<Option<Config>> {
    let p = path();
    let mut c = if p.exists() {
        read(&p)?
    } else if old_path().exists() {
        let c = read(&old_path())?;
        save(&c)?;
        crate::log!("settings brought over from {}", old_path().display());
        c
    } else {
        return Ok(None);
    };
    if let Ok(pw) = std::env::var("SAXLINK_PASSWORD") {
        c.password = pw;
    }
    Ok(Some(c))
}

/// Changes the saved settings as they are in the file (never with SAXLINK_PASSWORD in place of the password),
/// for what the program keeps by itself (the version told, the network test). Nothing when there are none yet.
pub fn actualiza(muda: impl FnOnce(&mut Config)) -> Result<()> {
    let p = path();
    if !p.exists() {
        return Ok(());
    }
    let mut c = read(&p)?;
    muda(&mut c);
    save(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Alte Einstellungen bekommen *ECHOTEST* einmal dazu, danach zählt die Wahl des Benutzers.
    #[test]
    fn echotest_kommt_genau_einmal() {
        assert_eq!(Config::blank().favorites, [ECHOTEST]);
        let mut c: Config = toml::from_str("callsign = \"n0call\"\npassword = \"x\"\nname = \"Test\"\nlocation = \"Ort\"\nfavorites = [\"DB0FBG-R\"]\n").unwrap();
        assert!(c.ton_senden && c.merke_echotest());
        assert_eq!(c.favorites, ["DB0FBG-R", ECHOTEST]);
        c.favorites.pop();
        let mut c: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert!(!c.merke_echotest());
        assert_eq!(c.favorites, ["DB0FBG-R"]);
    }

    #[test]
    fn gruppen_und_reihenfolge() {
        let mut c = Config::blank();
        c.favorites = ["A", "B", "C"].map(String::from).to_vec();
        assert_eq!((c.gruppenname(2), c.gruppe_von("a")), ("Gruppe 3".into(), None));
        c.benenne_gruppe(0, " Sachsen ");
        c.setze_gruppe("a", Some(0));
        c.setze_gruppe("D", Some(3));
        assert_eq!((c.gruppenname(0), c.gruppe_von("A"), c.gruppe_von("d")), ("Sachsen".into(), Some(0), Some(3)));
        assert_eq!(c.favorites, ["A", "B", "C", "D"]);
        // jede Station liegt in höchstens einer Gruppe
        c.setze_gruppe("A", Some(1));
        assert_eq!(c.gruppen.iter().map(|g| g.rufe.len()).sum::<usize>(), 2);
        // vor D: kommt damit in dessen Gruppe
        c.schiebe_favorit("A", "D", true);
        assert_eq!((c.favorites.join(""), c.gruppe_von("A")), ("BCAD".into(), Some(3)));
        c.schiebe_favorit("D", "B", false);
        assert_eq!((c.favorites.join(""), c.gruppe_von("D")), ("BDCA".into(), None));
        c.schiebe_favorit("D", "X", true);
        assert_eq!(c.favorites.join(""), "BDCA");
        c.benenne_gruppe(0, "Gruppe 1");
        assert_eq!(c.gruppen[0].name, "");
        c.setze_speicher(2, Speicher { ruf: "DB0FBG-R".into(), ..Default::default() });
        let d: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!((d.gruppen, d.speicher.len()), (c.gruppen, 4));
    }

    #[test]
    fn gruppen_anlegen_und_loeschen() {
        let mut c = Config::blank();
        c.favorites = vec!["A".into()];
        assert_eq!(c.gruppenzahl(), 4);
        assert_eq!((c.neue_gruppe(), c.gruppenname(4)), (Some(4), "Gruppe 5".into()));
        c.setze_gruppe("A", Some(2));
        c.loesche_gruppe(0);
        // die anderen behalten Namen und Stationen
        assert_eq!((c.gruppenname(0), c.gruppe_von("A"), c.gruppenname(1)), ("Gruppe 2".into(), Some(1), "Gruppe 3".into()));
        assert_eq!((c.neue_gruppe(), c.gruppenname(4)), (Some(4), "Gruppe 6".into()));
        while c.neue_gruppe().is_some() {}
        assert_eq!(c.gruppenzahl(), GRUPPEN_MAX);
        let mut namen: Vec<String> = (0..GRUPPEN_MAX).map(|i| c.gruppenname(i)).collect();
        namen.sort();
        namen.dedup();
        assert_eq!(namen.len(), GRUPPEN_MAX);
        c.loesche_gruppe(1);
        assert_eq!((c.gruppe_von("A"), c.favorites.len()), (None, 1));
        (0..GRUPPEN_MAX).for_each(|_| c.loesche_gruppe(0));
        // auch nach dem Neustart keine, bis er wieder eine anlegt
        let mut d: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(d.gruppenzahl(), 0);
        d.setze_gruppe("A", Some(0));
        d.benenne_gruppe(0, "X");
        assert_eq!((d.gruppenzahl(), d.neue_gruppe(), d.gruppenzahl()), (0, Some(0), 1));
    }

    #[test]
    fn old_settings_without_sound_still_load() {
        let old = "callsign = \"n0call\"\npassword = \"x\"\nname = \"Test\"\nlocation = \"Faro\"\n";
        let c: Config = toml::from_str(old).unwrap();
        assert_eq!(c.audio, AudioCfg::default());
        assert!(c.audio.reduzir_ruido && c.audio.nivelar);
        assert_eq!(c.ptt.modo, ModoPtt::Manter);
        assert!(c.accept_incoming && c.sons);
        assert!(c.adif_banda.is_empty() && c.adif_modo.is_empty());
        assert_eq!(c.servers, default_servers());
        // settings from before the System tab: notifications and the version check on
        assert!(c.notificacoes && !c.procurar_versoes && c.versao_avisada.is_empty());
        // and before the network test: none applied, none asked for
        assert!(c.rede_vista == 0 && !c.testar_rede);
        // and before Call CQ: the official program's defaults, and nothing of it written
        assert_eq!(c.cq, CqCfg::default());
        assert_eq!(c.cq.recusar_ultimos, 3);
        assert!(!toml::to_string(&c).unwrap().contains("cq"));
    }

    #[test]
    fn round_trip_keeps_everything() {
        let mut c = Config::blank();
        c.callsign = "N0CALL".into();
        c.password = "x".into();
        c.proxy = Some("auto".into());
        c.audio.input = Some("sysdefault:CARD=CODEC".into());
        c.audio.rx_volume = 1.5;
        c.audio.graves_db = -3.0;
        c.audio.agudos_db = 8.0;
        c.favorites = vec!["*ECHOTEST*".into()];
        c.ptt.modo = ModoPtt::Vox;
        c.alarmes = vec!["CT1ABC".into()];
        c.info_texto = "QTH Faro".into();
        c.recusa = vec!["XX".into(), "N0BAD".into()];
        c.adif_banda = "2m".into();
        c.adif_modo = "FM".into();
        c.agenda = vec![Entrada { nome: "Teste".into(), alvo: "9999".into(), dias: vec![6], hora: "21:00".into(), aviso_min: 5 }];
        c.notificacoes = false;
        c.procurar_versoes = false;
        c.versao_avisada = "1.3.0".into();
        c.rede_vista = 1_765_100_000;
        c.testar_rede = true;
        c.cq = CqCfg { linguas: vec!["pt".into(), "14".into()], tipos: vec!["U".into()], paises: vec!["ES".into()], recusar_ultimos: 0 };
        let back: Config = toml::from_str(&toml::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        assert!(back.complete());
        assert!(!Config::blank().complete());
    }
}
