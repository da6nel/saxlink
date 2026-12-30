// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Das QSO-Logbuch des Assistenten (saxlink/qso.toml neben dem Verlauf der Verbindungen) und seine ADIF-Zeilen.

use crate::adif::data_hora;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Stand der Übertragung zu QRZ.com.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Qrz {
    #[default]
    Nein,
    Offen,
    Fertig,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Qso {
    /// Eindeutig: Zeitpunkt des Loggens in Mikrosekunden.
    pub id: i64,
    pub ruf: String,
    pub beginn: i64,
    pub ende: i64,
    pub gesendet: String,
    pub erhalten: String,
    pub name: String,
    pub qth: String,
    pub locator: String,
    pub notiz: String,
    /// Station, über die das QSO lief, und ihre Node-Nummer.
    pub ueber: String,
    pub node: u32,
    pub qrz: Qrz,
}

#[derive(Serialize, Deserialize, Default)]
struct Datei {
    #[serde(default)]
    qso: Vec<Qso>,
}

pub fn pfad() -> PathBuf {
    crate::historico::caminho().with_file_name("qso.toml")
}

/// Das neueste QSO zuerst. Ein unlesbares Logbuch ist ein Fehler und nie ein leeres, sonst würde es überschrieben.
pub fn lies(p: &Path) -> Result<Vec<Qso>> {
    match std::fs::read_to_string(p) {
        Ok(t) => Ok(toml::from_str::<Datei>(&t).with_context(|| format!("{}", p.display()))?.qso),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e).with_context(|| format!("{}", p.display())),
    }
}

pub fn schreibe(p: &Path, qsos: &[Qso]) -> Result<()> {
    if let Some(o) = p.parent() {
        std::fs::create_dir_all(o)?;
    }
    let neu = p.with_extension("toml.neu");
    std::fs::write(&neu, toml::to_string(&Datei { qso: qsos.to_vec() })?)?;
    std::fs::rename(&neu, p)?;
    Ok(())
}

fn feld(aus: &mut String, name: &str, wert: &str) {
    let wert = wert.trim().replace(['\r', '\n'], " ");
    if !wert.is_empty() {
        // QRZ.com zählt Bytes, wie auch CWKey
        aus.push_str(&format!("<{name}:{}>{wert} ", wert.len()));
    }
}

impl Qso {
    pub fn adif(&self, meins: &str, band: &str, modus: &str) -> String {
        let mut r = String::new();
        let (d1, t1) = data_hora(self.beginn);
        let (d2, t2) = data_hora(self.ende);
        feld(&mut r, "CALL", &self.ruf);
        feld(&mut r, "QSO_DATE", &d1);
        feld(&mut r, "TIME_ON", &t1);
        feld(&mut r, "QSO_DATE_OFF", &d2);
        feld(&mut r, "TIME_OFF", &t2);
        feld(&mut r, "BAND", &band.to_lowercase());
        feld(&mut r, "MODE", &modus.to_uppercase());
        feld(&mut r, "PROP_MODE", "INTERNET");
        feld(&mut r, "RST_SENT", &self.gesendet);
        feld(&mut r, "RST_RCVD", &self.erhalten);
        feld(&mut r, "NAME", &self.name);
        feld(&mut r, "QTH", &self.qth);
        feld(&mut r, "GRIDSQUARE", &self.locator);
        feld(&mut r, "STATION_CALLSIGN", &meins.to_uppercase());
        let mut k = "EchoLink".to_string();
        if !self.ueber.is_empty() {
            k += &format!(" {}", self.ueber);
        }
        if self.node > 0 {
            k += &format!(" node {}", self.node);
        }
        if !self.notiz.trim().is_empty() {
            k += &format!(", {}", self.notiz.trim());
        }
        feld(&mut r, "COMMENT", &k);
        r + "<EOR>\n"
    }
}

pub fn exportiere(ziel: &Path, qsos: &[Qso], meins: &str, band: &str, modus: &str) -> Result<usize> {
    let mut t = String::from("SaxLink ADIF-Export\n");
    feld(&mut t, "ADIF_VER", "3.1.4");
    feld(&mut t, "PROGRAMID", "SaxLink");
    t.push_str("<EOH>\n");
    qsos.iter().for_each(|q| t.push_str(&q.adif(meins, band, modus)));
    std::fs::write(ziel, t)?;
    Ok(qsos.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eins() -> Qso {
        Qso {
            id: 7, ruf: "DL2DEMO".into(), beginn: 1_798_567_200, ende: 1_798_567_500, gesendet: "59".into(), erhalten: "57".into(),
            name: "Jörg".into(), qth: "Zürich".into(), locator: "JN47".into(), notiz: "G5RV\nneu".into(), ueber: "DB0DEMO-R".into(), node: 200006, qrz: Qrz::Offen,
        }
    }

    #[test]
    fn adif_zaehlt_bytes_und_laesst_leeres_weg() {
        let a = eins().adif("da6nel", "", "");
        assert!(a.contains("<NAME:5>Jörg ") && a.contains("<QTH:7>Zürich ") && a.contains("<PROP_MODE:8>INTERNET "), "{a}");
        assert!(a.contains(">EchoLink DB0DEMO-R node 200006, G5RV neu ") && !a.contains("<BAND") && a.ends_with("<EOR>\n"));
        assert!(eins().adif("DA6NEL", "2M", "fm").contains("<BAND:2>2m <MODE:2>FM "));
    }

    #[test]
    fn datei_hin_und_zurueck() {
        let o = std::env::temp_dir().join(format!("saxlink-qso-{}", std::process::id()));
        let p = o.join("qso.toml");
        assert!(lies(&p).unwrap().is_empty());
        schreibe(&p, &[eins()]).unwrap();
        assert_eq!(lies(&p).unwrap(), vec![eins()]);
        std::fs::write(&p, "kaputt =").unwrap();
        assert!(lies(&p).is_err());
        std::fs::remove_dir_all(o).ok();
    }
}
