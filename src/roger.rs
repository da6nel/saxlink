// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Der Rogerpiep in CW: selbst gewählte Zeichen vor dem Durchgang der Gegenstation und nach dem eigenen.

use crate::audio::RATE;
use serde::{Deserialize, Serialize};

pub const MAX_ZEICHEN: usize = 5;
pub const WPM: (f32, f32) = (12.0, 50.0);
pub const HZ: (f32, f32) = (400.0, 1200.0);

/// Wer den Piep nach dem eigenen Durchgang hört.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Hoerer {
    Niemand,
    #[default]
    Ich,
    /// Der Ton wird mitgesendet.
    Beide,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct RogerCfg {
    /// Piep, bevor die Gegenstation zu hören ist (nur hier zu hören).
    pub eingang: bool,
    pub eingang_text: String,
    pub ausgang: Hoerer,
    pub ausgang_text: String,
    pub wpm: f32,
    pub hz: f32,
    /// Prozent.
    pub lautstaerke: f32,
}

impl Default for RogerCfg {
    fn default() -> Self {
        RogerCfg {
            eingang: true,
            eingang_text: "E".into(),
            ausgang: Hoerer::Ich,
            ausgang_text: "EE".into(),
            wpm: 30.0,
            hz: 800.0,
            lautstaerke: 40.0,
        }
    }
}

impl RogerCfg {
    pub fn piep(&self, text: &str) -> Vec<i16> {
        cw(text, self.wpm, self.hz, self.lautstaerke / 100.0)
    }
}

pub fn morse(c: char) -> Option<&'static str> {
    Some(match c.to_ascii_uppercase() {
        'A' => ".-", 'B' => "-...", 'C' => "-.-.", 'D' => "-..", 'E' => ".", 'F' => "..-.", 'G' => "--.", 'H' => "....",
        'I' => "..", 'J' => ".---", 'K' => "-.-", 'L' => ".-..", 'M' => "--", 'N' => "-.", 'O' => "---", 'P' => ".--.",
        'Q' => "--.-", 'R' => ".-.", 'S' => "...", 'T' => "-", 'U' => "..-", 'V' => "...-", 'W' => ".--", 'X' => "-..-",
        'Y' => "-.--", 'Z' => "--..", '1' => ".----", '2' => "..---", '3' => "...--", '4' => "....-", '5' => ".....",
        '6' => "-....", '7' => "--...", '8' => "---..", '9' => "----.", '0' => "-----", '?' => "..--..", '/' => "-..-.",
        '+' => ".-.-.", '=' => "-...-",
        _ => return None,
    })
}

/// Nur gültige Zeichen, groß, höchstens fünf.
pub fn gueltig(text: &str) -> String {
    text.to_uppercase().chars().filter(|c| morse(*c).is_some()).take(MAX_ZEICHEN).collect()
}

/// Das Morsebild zum Anzeigen, z. B. "• •".
pub fn bild(text: &str) -> String {
    let v: Vec<String> = gueltig(text).chars().filter_map(morse).map(|m| m.replace('.', "•").replace('-', "–")).collect();
    v.join("  ")
}

fn folge(text: &str, dit: usize) -> Vec<(bool, usize)> {
    let mut v = Vec::new();
    for (i, m) in gueltig(text).chars().filter_map(morse).enumerate() {
        if i > 0 {
            v.push((false, 3 * dit));
        }
        for (k, e) in m.chars().enumerate() {
            if k > 0 {
                v.push((false, dit));
            }
            v.push((true, if e == '.' { dit } else { 3 * dit }));
        }
    }
    v
}

fn dit(wpm: f32) -> usize {
    let wpm = if wpm.is_finite() { wpm.clamp(WPM.0, WPM.1) } else { 30.0 };
    (1.2 / wpm * RATE as f32) as usize
}

pub fn dauer_ms(text: &str, wpm: f32) -> usize {
    folge(text, dit(wpm)).iter().map(|x| x.1).sum::<usize>() * 1000 / RATE as usize
}

/// Der Text als CW bei 8 kHz, mit weichen Flanken (5 ms), damit nichts knackt.
pub fn cw(text: &str, wpm: f32, hz: f32, laut: f32) -> Vec<i16> {
    let hz = if hz.is_finite() { hz.clamp(HZ.0, HZ.1) } else { 800.0 };
    let laut = if laut.is_finite() { laut.clamp(0.0, 1.0) * 0.6 } else { 0.0 };
    let mut v = Vec::new();
    for (ton, n) in folge(text, dit(wpm)) {
        for i in 0..n {
            let flanke = (i.min(n - i) as f32 / 40.0).min(1.0);
            let s = if ton { (std::f32::consts::TAU * hz * i as f32 / RATE as f32).sin() * laut * flanke } else { 0.0 };
            v.push((s * 32767.0) as i16);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeichen_und_dauer() {
        assert_eq!(gueltig("é e#e"), "EE");
        assert_eq!(gueltig("cqcqcq"), "CQCQC");
        assert_eq!(bild("ee"), "•  •");
        assert_eq!(bild("K"), "–•–");
        assert_eq!((dauer_ms("E", 30.0), dauer_ms("EE", 30.0), dauer_ms("K", 30.0), dauer_ms("73", 30.0)), (40, 200, 360, 1160));
        assert_eq!(cw("EE", 30.0, 800.0, 0.4).len(), 1600);
        assert!(cw("", 30.0, 800.0, 0.4).is_empty());
    }
}
