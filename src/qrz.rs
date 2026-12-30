// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! QRZ.com: Rufzeichen nachschlagen (XML-Dienst) und QSOs ins QRZ-Logbuch übertragen (Logbook-API). Vorbild ist der
//! QSO-Assistent aus der CWKey FT-991A Edition (DA6NEL). Alles läuft in einem eigenen Thread; das Fenster schickt
//! Aufträge und holt die Antworten ab. Passwort und Schlüssel gehen nur per HTTPS im Inhalt der Anfrage hinaus.

use crate::http;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const XML: &str = "https://xmldata.qrz.com/xml/current/";
const LOGBUCH: &str = "https://logbook.qrz.com/api";
const WARTEN: Duration = Duration::from_secs(15);
/// Eine abgelehnte Anmeldung wird nicht dauernd wiederholt.
const SPERRE: Duration = Duration::from_secs(600);
const FOTO_MAX: u64 = 12 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Info {
    pub ruf: String,
    pub name: String,
    pub vorname: String,
    pub qth: String,
    pub land: String,
    pub locator: String,
    pub ort: Option<(f64, f64)>,
    pub foto: String,
}

pub enum Auftrag {
    Zugang { nutzer: String, passwort: String, schluessel: String },
    Suche(String),
    Hochladen { id: i64, adif: String },
}

pub enum Antwort {
    /// Rufzeichen und Daten (None: QRZ.com kennt es nicht).
    Info(String, Result<Option<Info>, String>),
    Foto(String, Vec<u8>),
    Hochgeladen(i64, Result<(), String>),
}

pub struct Dienst {
    auftraege: Sender<Auftrag>,
    antworten: Receiver<Antwort>,
}

impl Dienst {
    pub fn start() -> Dienst {
        let (a_tx, a_rx) = channel::<Auftrag>();
        let (r_tx, r_rx) = channel::<Antwort>();
        std::thread::spawn(move || {
            let mut q = Sitzung::default();
            let mut schluessel = String::new();
            let mut fotos: HashMap<String, Vec<u8>> = HashMap::new();
            while let Ok(a) = a_rx.recv() {
                match a {
                    Auftrag::Zugang { nutzer, passwort, schluessel: s } => {
                        schluessel = s;
                        q.zugang(&nutzer, &passwort);
                    }
                    Auftrag::Suche(ruf) => {
                        let r = q.suche(&ruf);
                        let foto = r.as_ref().ok().and_then(|i| i.as_ref()).map(|i| i.foto.clone()).unwrap_or_default();
                        if r_tx.send(Antwort::Info(ruf.clone(), r)).is_err() {
                            return;
                        }
                        if foto.is_empty() {
                            continue;
                        }
                        if !fotos.contains_key(&foto) {
                            match http::datei(&foto, FOTO_MAX, WARTEN) {
                                Ok(b) => {
                                    if fotos.len() > 20 {
                                        fotos.clear();
                                    }
                                    fotos.insert(foto.clone(), b);
                                }
                                Err(e) => crate::log!("qrz: no photo: {e:#}"),
                            }
                        }
                        if let Some(b) = fotos.get(&foto) {
                            let _ = r_tx.send(Antwort::Foto(ruf, b.clone()));
                        }
                    }
                    Auftrag::Hochladen { id, adif } => {
                        let _ = r_tx.send(Antwort::Hochgeladen(id, hochladen(&schluessel, &adif)));
                    }
                }
            }
        });
        Dienst { auftraege: a_tx, antworten: r_rx }
    }

    pub fn sende(&self, a: Auftrag) {
        let _ = self.auftraege.send(a);
    }

    pub fn antwort(&self) -> Option<Antwort> {
        self.antworten.try_recv().ok()
    }
}

#[derive(Default)]
struct Sitzung {
    nutzer: String,
    passwort: String,
    schluessel: String,
    gesperrt: Option<(Instant, String)>,
    bekannt: HashMap<String, Option<Info>>,
}

impl Sitzung {
    fn zugang(&mut self, nutzer: &str, passwort: &str) {
        if self.nutzer != nutzer.trim() || self.passwort != passwort {
            *self = Sitzung { nutzer: nutzer.trim().to_string(), passwort: passwort.to_string(), ..Default::default() };
        }
    }

    fn anmelden(&mut self) -> Result<(), String> {
        if let Some((seit, grund)) = &self.gesperrt
            && seit.elapsed() < SPERRE
        {
            return Err(grund.clone());
        }
        let agent = format!("SaxLink-{}", crate::versao());
        let x = frage(&[("username", &self.nutzer), ("password", &self.passwort), ("agent", &agent)])?;
        let s = block(&x, "Session").unwrap_or_default();
        self.schluessel = wert(s, "Key");
        if self.schluessel.is_empty() {
            let grund = deutsch(&wert(s, "Error"));
            self.gesperrt = Some((Instant::now(), grund.clone()));
            return Err(grund);
        }
        self.gesperrt = None;
        Ok(())
    }

    fn suche(&mut self, ruf: &str) -> Result<Option<Info>, String> {
        if let Some(i) = self.bekannt.get(ruf) {
            return Ok(i.clone());
        }
        for _ in 0..2 {
            if self.schluessel.is_empty() {
                self.anmelden()?;
            }
            let x = frage(&[("s", &self.schluessel), ("callsign", ruf)])?;
            let (info, fehler, gilt) = lies(&x);
            if !gilt {
                self.schluessel.clear();
                continue;
            }
            let unbekannt = fehler.to_lowercase().contains("not found");
            if info.is_none() && !unbekannt {
                return Err(deutsch(&fehler));
            }
            self.bekannt.insert(ruf.to_string(), info.clone());
            return Ok(info);
        }
        Err("QRZ.com hat die Anmeldung beendet.".into())
    }
}

fn frage(felder: &[(&str, &str)]) -> Result<String, String> {
    match http::post_formular(XML, felder, WARTEN) {
        Ok((200, t)) => Ok(t),
        Ok((n, _)) => Err(format!("QRZ.com antwortet mit Fehler {n}.")),
        Err(e) => {
            crate::log!("qrz: {e:#}");
            Err("QRZ.com ist nicht erreichbar.".into())
        }
    }
}

/// Prüft Anmeldung und Logbuch-Schlüssel für die Einstellungen (wartet auf die Antwort).
pub fn pruefe(nutzer: &str, passwort: &str, schluessel: &str) -> String {
    let mut teile = Vec::new();
    if !nutzer.trim().is_empty() && !passwort.is_empty() {
        let mut s = Sitzung::default();
        s.zugang(nutzer, passwort);
        teile.push(match s.anmelden() {
            Ok(()) => match s.suche(&nutzer.trim().to_uppercase()) {
                Ok(Some(i)) if i.locator.is_empty() && i.qth.is_empty() => "Anmeldung klappt, aber ohne volle Daten (QRZ-Abo nötig).".to_string(),
                Err(e) => format!("Anmeldung klappt. {e}"),
                _ => "Anmeldung klappt.".to_string(),
            },
            Err(e) => e,
        });
    }
    if !schluessel.trim().is_empty() {
        teile.push(match logbuch(&[("KEY", schluessel.trim()), ("ACTION", "STATUS")]) {
            Ok(_) => "Logbuch-Schlüssel gilt.".into(),
            Err(e) => format!("Logbuch: {e}"),
        });
    }
    if teile.is_empty() { "Trage zuerst Benutzername und Passwort oder den API-Schlüssel ein.".into() } else { teile.join(" ") }
}

fn hochladen(schluessel: &str, adif: &str) -> Result<(), String> {
    match logbuch(&[("KEY", schluessel.trim()), ("ACTION", "INSERT"), ("ADIF", adif)]) {
        Ok(_) => Ok(()),
        // schon dort: genau das war das Ziel
        Err(e) if e.contains("Duplikat") => Ok(()),
        Err(e) => Err(e),
    }
}

fn logbuch(felder: &[(&str, &str)]) -> Result<HashMap<String, String>, String> {
    let (n, t) = http::post_formular(LOGBUCH, felder, WARTEN).map_err(|e| {
        crate::log!("qrz logbook: {e:#}");
        "QRZ.com ist nicht erreichbar.".to_string()
    })?;
    if n != 200 {
        return Err(format!("QRZ.com antwortet mit Fehler {n}."));
    }
    let a = zerlege(&t);
    match a.get("RESULT").map(String::as_str) {
        Some("OK" | "REPLACE") => Ok(a),
        _ => {
            let grund = a.get("REASON").cloned().unwrap_or_default();
            crate::log!("qrz logbook: {grund}");
            Err(deutsch(&grund))
        }
    }
}

fn deutsch(grund: &str) -> String {
    let g = grund.to_lowercase();
    if g.contains("duplicate") {
        "Duplikat, steht schon im QRZ-Logbuch.".into()
    } else if g.contains("password") || g.contains("username") {
        "QRZ.com lehnt Benutzername oder Passwort ab.".into()
    } else if g.contains("api key") || g.contains("auth") || g.contains("access denied") {
        "Der API-Schlüssel ist ungültig.".into()
    } else if g.contains("subscription") {
        "Dafür ist ein QRZ-Abo nötig.".into()
    } else if g.contains("band") || g.contains("mode") {
        "QRZ.com verlangt Band und Betriebsart (Einstellungen, QSO-Assistent).".into()
    } else if g.is_empty() {
        "QRZ.com hat die Anfrage ohne Grund abgelehnt.".into()
    } else {
        format!("QRZ.com meldet: {}", grund.chars().take(140).collect::<String>())
    }
}

/// "A=1&B=2" mit kodierten Werten.
fn zerlege(t: &str) -> HashMap<String, String> {
    t.trim()
        .split('&')
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_uppercase(), dekodiere(v)))
        .collect()
}

fn dekodiere(v: &str) -> String {
    let b = v.as_bytes();
    let mut aus = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten().and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(x) => {
                aus.push(x);
                i += 3;
            }
            None => {
                aus.push(if b[i] == b'+' { b' ' } else { b[i] });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&aus).trim().to_string()
}

fn block<'a>(x: &'a str, name: &str) -> Option<&'a str> {
    let a = x.find(&format!("<{name}>"))? + name.len() + 2;
    let e = x[a..].find(&format!("</{name}>"))? + a;
    Some(&x[a..e])
}

fn wert(x: &str, name: &str) -> String {
    let t = block(x, name).unwrap_or("");
    let mut aus = String::new();
    let mut rest = t;
    while let Some(i) = rest.find('&') {
        aus.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(e) = rest.find(';').filter(|e| *e < 10) else {
            aus.push('&');
            rest = &rest[1..];
            continue;
        };
        let z = match &rest[1..e] {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            n => n
                .strip_prefix("#x")
                .and_then(|h| u32::from_str_radix(h, 16).ok())
                .or_else(|| n.strip_prefix('#').and_then(|d| d.parse().ok()))
                .and_then(char::from_u32),
        };
        match z {
            Some(z) => aus.push(z),
            None => aus.push_str(&rest[..=e]),
        }
        rest = &rest[e + 1..];
    }
    aus.push_str(rest);
    aus.trim().to_string()
}

/// Antwort auf eine Suche: Daten, Meldung und ob die Sitzung noch gilt.
fn lies(x: &str) -> (Option<Info>, String, bool) {
    let s = block(x, "Session").unwrap_or("");
    let fehler = Some(wert(s, "Error")).filter(|f| !f.is_empty()).unwrap_or_else(|| wert(s, "Message"));
    let f = fehler.to_lowercase();
    let gilt = !wert(s, "Key").is_empty() || !(f.contains("session timeout") || f.contains("invalid session"));
    let info = block(x, "Callsign").map(|c| {
        let voll = Some(wert(c, "name_fmt")).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("{} {}", wert(c, "fname"), wert(c, "name")).trim().to_string());
        let zahl = |n: &str| wert(c, n).parse::<f64>().ok();
        let ort = zahl("lat").zip(zahl("lon")).filter(|(a, o)| (*a, *o) != (0.0, 0.0));
        let vorname = Some(wert(c, "nickname")).filter(|n| !n.is_empty()).unwrap_or_else(|| wert(c, "fname"));
        // nur verschlüsselt und nur von QRZ.com selbst
        let foto = wert(c, "image").replacen("http://", "https://", 1);
        let host = foto.strip_prefix("https://").and_then(|r| r.split('/').next()).unwrap_or("").to_lowercase();
        let foto = if host == "qrz.com" || host.ends_with(".qrz.com") { foto } else { String::new() };
        Info {
            ruf: wert(c, "call").to_uppercase(),
            vorname: vorname.split_whitespace().next().unwrap_or("").to_string(),
            name: voll,
            qth: wert(c, "addr2"),
            land: wert(c, "country"),
            locator: wert(c, "grid"),
            ort,
            foto,
        }
    });
    (info, fehler, gilt)
}

/// Mitte eines Locators ("JO60PU") als Breite und Länge.
pub fn locator(l: &str) -> Option<(f64, f64)> {
    let b: Vec<u8> = l.trim().to_uppercase().bytes().collect();
    let (f, z) = (|c: u8| (b'A'..=b'R').contains(&c).then(|| (c - b'A') as f64), |c: u8| c.is_ascii_digit().then(|| (c - b'0') as f64));
    if b.len() < 4 {
        return None;
    }
    let mut lon = f(b[0])? * 20.0 + z(b[2])? * 2.0 - 180.0;
    let mut lat = f(b[1])? * 10.0 + z(b[3])? - 90.0;
    let u = |c: u8| (b'A'..=b'X').contains(&c).then(|| (c - b'A') as f64);
    match b.get(4).copied().and_then(u).zip(b.get(5).copied().and_then(u)) {
        Some((o, a)) => {
            lon += (o + 0.5) / 12.0;
            lat += (a + 0.5) / 24.0;
        }
        None => {
            lon += 1.0;
            lat += 0.5;
        }
    }
    Some((lat, lon))
}

/// Entfernung in km und Richtung in Grad.
pub fn weg(von: (f64, f64), nach: (f64, f64)) -> (f64, f64) {
    let (a, b, l) = (von.0.to_radians(), nach.0.to_radians(), (nach.1 - von.1).to_radians());
    let km = 6371.0 * (a.sin() * b.sin() + a.cos() * b.cos() * l.cos()).clamp(-1.0, 1.0).acos();
    let r = (l.sin() * b.cos()).atan2(a.cos() * b.sin() - a.sin() * b.cos() * l.cos()).to_degrees();
    (km, (r + 360.0) % 360.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUT: &str = r#"<?xml version="1.0"?><QRZDatabase version="1.34"><Callsign><call>dl2demo</call><fname>Peter Hans</fname><name>M&#252;ller &amp; Co</name>
<addr2>Dresden</addr2><country>Germany</country><lat>51.06</lat><lon>13.74</lon><grid>JO61ub</grid><image>http://cdn-xml.qrz.com/o/dl2demo/a.jpg</image></Callsign>
<Session><Key>abc</Key><Count>1</Count></Session></QRZDatabase>"#;

    #[test]
    fn eine_antwort_wird_gelesen() {
        let (i, f, gilt) = lies(GUT);
        let i = i.unwrap();
        assert!(gilt && f.is_empty());
        assert_eq!((i.ruf.as_str(), i.name.as_str(), i.vorname.as_str(), i.qth.as_str()), ("DL2DEMO", "Peter Hans Müller & Co", "Peter", "Dresden"));
        assert_eq!(i.foto, "https://cdn-xml.qrz.com/o/dl2demo/a.jpg");
        assert_eq!(i.ort, Some((51.06, 13.74)));
        assert!(lies(&GUT.replace("cdn-xml.qrz.com", "boese.example")).0.unwrap().foto.is_empty());
    }

    #[test]
    fn fehler_und_abgelaufene_sitzung() {
        let (i, f, gilt) = lies("<QRZDatabase><Session><Error>Session Timeout</Error></Session></QRZDatabase>");
        assert!(i.is_none() && !gilt && f == "Session Timeout");
        let (i, f, gilt) = lies("<QRZDatabase><Session><Error>Not found: XX1X</Error><Key>a</Key></Session></QRZDatabase>");
        assert!(i.is_none() && gilt && f.starts_with("Not found"));
        assert!(lies("kein xml <<").0.is_none());
        assert_eq!(deutsch("Username/password incorrect "), "QRZ.com lehnt Benutzername oder Passwort ab.");
    }

    #[test]
    fn logbuch_antworten() {
        let a = zerlege("RESULT=FAIL&REASON=Unable+to+add%20QSO%3A+duplicate&COUNT=0");
        assert_eq!(a["REASON"], "Unable to add QSO: duplicate");
        assert!(deutsch(&a["REASON"]).starts_with("Duplikat"));
        assert_eq!(dekodiere("50%"), "50%");
    }

    #[test]
    fn entfernung_und_richtung() {
        let (a, b) = (locator("JO60PU").unwrap(), locator("jn88ee").unwrap());
        assert!((a.0 - 50.854).abs() < 0.01 && (a.1 - 13.29).abs() < 0.01, "{a:?}");
        let (km, r) = weg(a, b);
        assert!((350.0..390.0).contains(&km) && (135.0..150.0).contains(&r), "{km} {r}");
        assert!(locator("X").is_none() && locator("ZZ99").is_none() && locator("ÄÖ60").is_none());
        assert!(locator("JO60").is_some());
    }
}
