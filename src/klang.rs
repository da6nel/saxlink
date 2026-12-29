// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Klang von Mikrofon und Empfang: Equalizer mit zehn Bändern, Boost mit Begrenzer und Echo.

use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// Mittenfrequenzen des Equalizers in Hz. EchoLink überträgt nur bis 4 kHz.
pub const BAENDER: [f32; 10] = [125.0, 200.0, 300.0, 450.0, 650.0, 900.0, 1300.0, 1800.0, 2500.0, 3400.0];
pub const EQ_MAX_DB: f32 = 15.0;
pub const BOOST_MAX_DB: f32 = 24.0;
pub const ECHO_ANTEIL_MAX: f32 = 60.0;
pub const ECHO_MS: (f32, f32) = (40.0, 600.0);
pub const ECHO_NACHKLANG_MAX: f32 = 75.0;
/// Schwelle des Begrenzers: -3 dB unter Vollaussteuerung.
const SCHWELLE: f32 = 0.708;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct KlangCfg {
    /// dB je Band.
    pub eq: [f32; 10],
    pub boost_db: f32,
    /// Lautstärke des Echos in Prozent, 0 = aus.
    pub echo_anteil: f32,
    pub echo_ms: f32,
    /// Wie viel jede Wiederholung an die nächste weitergibt, in Prozent.
    pub echo_nachklang: f32,
    /// Dämpfung der Höhen im Echo, in Prozent.
    pub echo_weichheit: f32,
}

impl Default for KlangCfg {
    fn default() -> Self {
        KlangCfg { eq: [0.0; 10], boost_db: 0.0, echo_anteil: 0.0, echo_ms: 160.0, echo_nachklang: 25.0, echo_weichheit: 50.0 }
    }
}

impl KlangCfg {
    /// Werte aus der Datei können von Hand geändert sein: alles in den erlaubten Bereich bringen.
    pub fn begrenzt(&self) -> KlangCfg {
        let g = |v: f32, a: f32, b: f32| if v.is_finite() { v.clamp(a, b) } else { a.max(0.0) };
        KlangCfg {
            eq: self.eq.map(|v| if v.is_finite() { v.clamp(-EQ_MAX_DB, EQ_MAX_DB) } else { 0.0 }),
            boost_db: g(self.boost_db, 0.0, BOOST_MAX_DB),
            echo_anteil: g(self.echo_anteil, 0.0, ECHO_ANTEIL_MAX),
            echo_ms: g(self.echo_ms, ECHO_MS.0, ECHO_MS.1),
            echo_nachklang: g(self.echo_nachklang, 0.0, ECHO_NACHKLANG_MAX),
            echo_weichheit: g(self.echo_weichheit, 0.0, 100.0),
        }
    }

    pub fn aktiv(&self) -> bool {
        self.eq.iter().any(|v| *v != 0.0) || self.boost_db > 0.0 || self.echo_anteil > 0.0
    }
}

/// Glockenfilter (Audio EQ Cookbook, R. Bristow-Johnson).
#[derive(Clone, Default)]
struct Glocke {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
    an: bool,
}

impl Glocke {
    /// Etwa eine halbe Oktave breit, passend zum Abstand der Bänder.
    const Q: f32 = 2.0;

    /// Setzt nur die Koeffizienten; der Zustand bleibt, damit beim Ziehen am Regler nichts knackt.
    fn setze(&mut self, rate: f32, f: f32, db: f32) {
        self.an = db != 0.0 && f < rate * 0.49;
        if !self.an {
            return;
        }
        let a = 10f32.powf(db / 40.0);
        let w = TAU * f / rate;
        let al = w.sin() / (2.0 * Self::Q);
        let a0 = 1.0 + al / a;
        self.b = [(1.0 + al * a) / a0, -2.0 * w.cos() / a0, (1.0 - al * a) / a0];
        self.a = [-2.0 * w.cos() / a0, (1.0 - al / a) / a0];
    }

    fn push(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// Allpass: verwischt die Wiederholungen wie viele kleine Reflexionen.
struct Allpass {
    puffer: Vec<f32>,
    i: usize,
}

impl Allpass {
    fn push(&mut self, x: f32) -> f32 {
        const G: f32 = 0.55;
        let alt = self.puffer[self.i];
        let neu = x + alt * G;
        self.puffer[self.i] = neu;
        self.i = (self.i + 1) % self.puffer.len();
        alt - neu * G
    }
}

/// Jede Wiederholung verliert Höhen und tiefes Grummeln, die Laufzeit schwankt kaum hörbar: wie in einem Raum.
struct Echo {
    rate: f32,
    puffer: Vec<f32>,
    w: usize,
    laufzeit: f32,
    anteil: f32,
    phase: f32,
    tief: f32,
    hoch: f32,
    diffus: Vec<Allpass>,
    leer: bool,
}

impl Echo {
    fn new(rate: f32) -> Echo {
        let ms = |v: f32| ((v * rate / 1000.0) as usize).max(1);
        Echo {
            rate,
            puffer: vec![0.0; ms(ECHO_MS.1 + 20.0)],
            w: 0,
            laufzeit: 160.0 * rate / 1000.0,
            anteil: 0.0,
            phase: 0.0,
            tief: 0.0,
            hoch: 0.0,
            diffus: [3.1, 5.3, 8.9, 13.7].iter().map(|v| Allpass { puffer: vec![0.0; ms(*v)], i: 0 }).collect(),
            leer: true,
        }
    }

    fn loesche(&mut self) {
        self.puffer.fill(0.0);
        self.diffus.iter_mut().for_each(|a| a.puffer.fill(0.0));
        (self.tief, self.hoch, self.anteil) = (0.0, 0.0, 0.0);
        self.leer = true;
    }

    fn processiere(&mut self, pcm: &mut [f32], c: &KlangCfg) {
        let ziel = c.echo_anteil / 55.0;
        if ziel == 0.0 && self.anteil < 1e-3 {
            if !self.leer {
                self.loesche();
            }
            return;
        }
        let n = self.puffer.len() as f32;
        let soll = c.echo_ms * self.rate / 1000.0;
        if self.leer {
            self.laufzeit = soll;
            self.leer = false;
        }
        let kt = 1.0 - (-TAU * (3600.0 - 26.0 * c.echo_weichheit).max(500.0) / self.rate).exp();
        let kh = 1.0 - (-TAU * 180.0 / self.rate).exp();
        let gleit = 1.0 - (-1.0 / (0.12 * self.rate)).exp();
        let rueck = c.echo_nachklang / 100.0;
        for s in pcm.iter_mut() {
            self.laufzeit += (soll - self.laufzeit) * gleit;
            self.anteil += (ziel - self.anteil) * gleit;
            self.phase = (self.phase + 0.35 / self.rate).fract();
            let d = self.laufzeit + 0.00015 * self.rate * (TAU * self.phase).sin();
            let pos = (self.w as f32 - d).rem_euclid(n);
            let (i, t) = (pos as usize % self.puffer.len(), pos.fract());
            let r = self.puffer[i] * (1.0 - t) + self.puffer[(i + 1) % self.puffer.len()] * t;
            self.tief += (r - self.tief) * kt;
            self.hoch += (self.tief - self.hoch) * kh;
            let e = self.tief - self.hoch;
            self.puffer[self.w] = *s + e * rueck;
            self.w = (self.w + 1) % self.puffer.len();
            let weich = self.diffus.iter_mut().fold(e, |x, a| a.push(x));
            *s += (0.45 * e + 0.65 * weich) * self.anteil;
        }
    }
}

/// Die ganze Kette für eine Richtung: Equalizer, Boost, Echo, Begrenzer.
pub struct Klang {
    rate: f32,
    cfg: KlangCfg,
    eq: Vec<Glocke>,
    echo: Echo,
    boost: f32,
    huelle: f32,
}

impl Klang {
    pub fn new(rate: u32) -> Klang {
        let rate = rate as f32;
        Klang { rate, cfg: KlangCfg::default(), eq: vec![Glocke::default(); 10], echo: Echo::new(rate), boost: 1.0, huelle: 0.0 }
    }

    pub fn setze(&mut self, cfg: &KlangCfg) {
        let cfg = cfg.begrenzt();
        if cfg == self.cfg {
            return;
        }
        for (i, g) in self.eq.iter_mut().enumerate() {
            if cfg.eq[i] != self.cfg.eq[i] {
                g.setze(self.rate, BAENDER[i], cfg.eq[i]);
            }
        }
        self.cfg = cfg;
    }

    /// Echo und Filter leeren, zum Beispiel zu Beginn einer Sendung.
    pub fn neu(&mut self) {
        self.echo.loesche();
        self.eq.iter_mut().for_each(|g| g.z = [0.0; 2]);
        self.huelle = 0.0;
    }

    pub fn verarbeite(&mut self, pcm: &mut [f32]) {
        let boost = 10f32.powf(self.cfg.boost_db / 20.0);
        if !self.cfg.aktiv() && (self.boost - 1.0).abs() < 1e-3 && self.echo.leer {
            return; // alles neutral: der Ton bleibt unverändert
        }
        let k = 1.0 - (-1.0 / (0.02 * self.rate)).exp();
        for s in pcm.iter_mut() {
            for g in self.eq.iter_mut().filter(|g| g.an) {
                *s = g.push(*s);
            }
            self.boost += (boost - self.boost) * k;
            *s *= self.boost;
        }
        // vor dem Echo begrenzen, damit die Wiederholungen nicht übersteuern, und danach noch einmal
        self.begrenze(pcm);
        self.echo.processiere(pcm, &self.cfg);
        for s in pcm.iter_mut() {
            *s = s.clamp(-1.0, 1.0);
            if s.abs() > SCHWELLE {
                // weiches Knie zwischen -3 dB und Vollaussteuerung für die Summe aus Stimme und Echo
                let u = (s.abs() - SCHWELLE) / (1.0 - SCHWELLE);
                *s = s.signum() * (SCHWELLE + (1.0 - SCHWELLE) * u / (1.0 + u) * 0.9);
            }
        }
    }

    fn begrenze(&mut self, pcm: &mut [f32]) {
        let ab = (-1.0 / (0.15 * self.rate)).exp();
        for s in pcm.iter_mut() {
            self.huelle = s.abs().max(self.huelle * ab);
            if self.huelle > SCHWELLE {
                *s *= SCHWELLE / self.huelle;
            }
        }
    }

    /// Was vom Echo nach dem Loslassen noch ausklingt, höchstens `max` Werte und mit weichem Ende.
    pub fn ausklang(&mut self, max: usize) -> Vec<f32> {
        if self.cfg.echo_anteil <= 0.0 {
            return Vec::new();
        }
        let mut v = vec![0.0; max];
        self.verarbeite(&mut v);
        let ende = v.iter().rposition(|s| s.abs() > 0.004).map_or(0, |i| i + 1);
        v.truncate(ende);
        let blende = (max / 4).min(v.len());
        let n = v.len();
        for (i, s) in v[n - blende..].iter_mut().enumerate() {
            *s *= 1.0 - (i + 1) as f32 / blende as f32;
        }
        v
    }

    /// Verstärkung des Equalizers bei einer Frequenz, in dB (für Tests und Anzeige).
    #[cfg(test)]
    fn messe_db(cfg: &KlangCfg, rate: u32, f: f32) -> f32 {
        let mut k = Klang::new(rate);
        k.setze(cfg);
        let n = rate as usize;
        let mut v: Vec<f32> = (0..n).map(|i| 0.02 * (TAU * f * i as f32 / rate as f32).sin()).collect();
        k.verarbeite(&mut v);
        let rms = (v[n / 2..].iter().map(|s| s * s).sum::<f32>() / (n / 2) as f32).sqrt();
        20.0 * (rms / (0.02 / 2f32.sqrt())).log10()
    }
}

/// Eine kurze künstliche Stimme (drei Silben) bei 8 kHz, um das Echo ohne Verbindung anzuhören.
pub fn probe(cfg: &KlangCfg) -> Vec<i16> {
    const R: f32 = 8000.0;
    let mut v = vec![0.0f32; 20_000];
    for (start, dauer, ton, formanten) in
        [(0.0, 0.16, 128.0, [700.0, 1150.0, 2500.0]), (0.24, 0.13, 142.0, [420.0, 1950.0, 2600.0]), (0.44, 0.24, 116.0, [520.0, 950.0, 2450.0])]
    {
        let (a, n) = ((start * R) as usize, (dauer * R) as usize);
        for i in 0..n {
            let t = i as f32 / R;
            let f0 = ton * (1.06 - 0.14 * i as f32 / n as f32);
            // Obertöne, nach ihrer Nähe zu den Formanten gewichtet
            let s: f32 = (1..28)
                .map(|h| {
                    let f = f0 * h as f32;
                    let g: f32 = formanten.iter().zip([1.0, 0.5, 0.22]).map(|(c, g)| g * (-((f - c) / 130.0).powi(2)).exp()).sum();
                    (g + 0.03) * (TAU * f * t).sin()
                })
                .sum();
            let huelle = (i as f32 / 200.0).min((n - i) as f32 / 500.0).min(1.0);
            v[a + i] += s * huelle * 0.22;
        }
    }
    let mut k = Klang::new(8000);
    k.setze(cfg);
    k.verarbeite(&mut v);
    let ende = v.iter().rposition(|s| s.abs() > 0.002).map_or(0, |i| i + 1);
    v[..ende].iter().map(|s| (s * 32767.0) as i16).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_bleibt_unveraendert() {
        let mut k = Klang::new(8000);
        let v: Vec<f32> = (0..800).map(|i| (i as f32 * 0.1).sin() * 0.9).collect();
        let mut w = v.clone();
        k.verarbeite(&mut w);
        assert_eq!(v, w);
        assert!(k.ausklang(4000).is_empty());
    }

    #[test]
    fn jedes_band_wirkt_an_seiner_stelle() {
        for rate in [8000, 48000] {
            for (i, f) in BAENDER.iter().enumerate() {
                let mut c = KlangCfg::default();
                c.eq[i] = 12.0;
                let mitte = Klang::messe_db(&c, rate, *f);
                assert!((mitte - 12.0).abs() < 0.6, "{rate} {f}: {mitte}");
                c.eq[i] = -12.0;
                let mitte = Klang::messe_db(&c, rate, *f);
                assert!((mitte + 12.0).abs() < 0.6, "{rate} {f}: {mitte}");
            }
            let mut c = KlangCfg::default();
            c.eq[0] = 15.0;
            assert!(Klang::messe_db(&c, rate, 1300.0).abs() < 0.5);
        }
    }

    #[test]
    fn boost_hebt_an_und_uebersteuert_nie() {
        let c = KlangCfg { boost_db: 12.0, ..Default::default() };
        assert!((Klang::messe_db(&c, 8000, 1000.0) - 12.0).abs() < 0.3);
        let mut k = Klang::new(8000);
        k.setze(&KlangCfg { boost_db: 24.0, eq: [15.0; 10], echo_anteil: 60.0, echo_nachklang: 75.0, ..Default::default() });
        let mut v: Vec<f32> = (0..24000).map(|i| (TAU * 500.0 * i as f32 / 8000.0).sin()).collect();
        k.verarbeite(&mut v);
        assert!(v.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        let laut = v.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        assert!(laut < 0.98, "{laut}");
    }

    #[test]
    fn echo_kommt_zur_rechten_zeit_und_klingt_aus() {
        let mut k = Klang::new(8000);
        k.setze(&KlangCfg { echo_anteil: 40.0, echo_ms: 250.0, echo_nachklang: 50.0, echo_weichheit: 20.0, ..Default::default() });
        // der Anteil gleitet ein: erst etwas Stille verarbeiten
        k.verarbeite(&mut [0.0; 8000]);
        let mut v = vec![0.0f32; 8000];
        for (i, s) in v[..80].iter_mut().enumerate() {
            *s = 0.6 * (TAU * 1000.0 * i as f32 / 8000.0).sin();
        }
        k.verarbeite(&mut v);
        let e = |a: usize, b: usize| v[a..b].iter().map(|s| s * s).sum::<f32>();
        assert!(e(200, 1900) < 1e-4, "zwischen Stimme und Echo ist Ruhe");
        let (eins, zwei, drei) = (e(1950, 3800), e(3950, 5800), e(5950, 7800));
        assert!(eins > 0.1 && zwei > 1e-3 && zwei < eins * 0.6 && drei < zwei * 0.6, "{eins} {zwei} {drei}");
        let rest = k.ausklang(4000);
        assert!(rest.len() <= 4000);
        assert!(rest.last().is_none_or(|s| s.abs() < 0.01));
    }

    #[test]
    fn kaputte_werte_werden_begrenzt() {
        let c = KlangCfg { eq: [f32::NAN; 10], boost_db: 900.0, echo_ms: -5.0, echo_nachklang: 200.0, ..Default::default() }.begrenzt();
        assert_eq!((c.eq, c.boost_db, c.echo_ms, c.echo_nachklang), ([0.0; 10], 24.0, 40.0, 75.0));
        assert!(!probe(&KlangCfg { echo_anteil: 30.0, ..Default::default() }).is_empty());
    }
}
