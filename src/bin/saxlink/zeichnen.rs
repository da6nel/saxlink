// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Selbst gezeichnetes: die Tonwelle, die Sprechtaste und das Spektrum mit Wasserfall.

use crate::stil::{AKZENT, GRAU, SENDEN};
use echolink::audio::SPUR;
use gtk::cairo::Context;
use gtk::prelude::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

pub const LINIEN: usize = 64;
const ZEILEN: usize = 28;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Lage {
    #[default]
    Getrennt,
    Hoert,
    Sendet,
}

impl Lage {
    fn farbe(self) -> (f64, f64, f64) {
        match self {
            Lage::Getrennt => GRAU,
            Lage::Hoert => AKZENT,
            Lage::Sendet => SENDEN,
        }
    }
}

/// Zerlegt die letzten 64 ms in 64 Linien von 0 bis 4 kHz.
pub struct Analyse {
    tabelle: Vec<(f32, f32)>,
    pub linien: Vec<f32>,
    pub zeilen: VecDeque<Vec<f32>>,
}

impl Analyse {
    pub fn neu() -> Analyse {
        let mut tabelle = Vec::with_capacity(LINIEN * SPUR);
        for l in 0..LINIEN {
            let f = (l as f32 + 0.5) * 4000.0 / LINIEN as f32;
            for i in 0..SPUR {
                let fenster = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SPUR as f32).cos();
                let w = std::f32::consts::TAU * f * i as f32 / 8000.0;
                tabelle.push((w.cos() * fenster, w.sin() * fenster));
            }
        }
        Analyse { tabelle, linien: vec![0.0; LINIEN], zeilen: VecDeque::new() }
    }

    pub fn schritt(&mut self, spur: &[f32], stumm: bool) {
        for l in 0..LINIEN {
            let (mut a, mut b) = (0.0f32, 0.0f32);
            if !stumm {
                for (x, (c, s)) in spur.iter().zip(&self.tabelle[l * SPUR..(l + 1) * SPUR]) {
                    a += x * c;
                    b += x * s;
                }
            }
            let db = 20.0 * (a.hypot(b) * 4.0 / SPUR as f32 + 1e-6).log10();
            let ziel = ((db + 66.0) / 54.0).clamp(0.0, 1.0);
            self.linien[l] += (ziel - self.linien[l]) * if ziel > self.linien[l] { 0.6 } else { 0.22 };
        }
        self.zeilen.push_front(self.linien.clone());
        self.zeilen.truncate(ZEILEN);
    }
}

#[derive(Default)]
struct Bild {
    lage: Lage,
    linien: Vec<f32>,
    zeilen: Vec<Vec<f32>>,
    pegel: f32,
    /// Verbleibender Anteil der Sendezeit, 1 bis 0.
    rest: f64,
    spaet: bool,
}

fn farbe(c: &Context, f: (f64, f64, f64), a: f64) {
    c.set_source_rgba(f.0, f.1, f.2, a);
}

fn stab(c: &Context, x: f64, y: f64, b: f64, h: f64) {
    let r = b / 2.0;
    c.new_sub_path();
    c.arc(x + r, y + r, r, PI, TAU);
    c.arc(x + r, y + h - r, r, 0.0, PI);
    c.close_path();
}

/// Eine Fläche, die ein Bild zeichnet und nur bei Änderungen neu gemalt wird.
#[derive(Clone)]
pub struct Flaeche {
    pub widget: gtk::DrawingArea,
    bild: Rc<RefCell<Bild>>,
}

impl Flaeche {
    fn neu(breite: i32, hoehe: i32, male: fn(&Context, f64, f64, &Bild)) -> Flaeche {
        let widget = gtk::DrawingArea::new();
        widget.set_content_width(breite);
        widget.set_content_height(hoehe);
        let bild = Rc::new(RefCell::new(Bild::default()));
        let b = bild.clone();
        widget.set_draw_func(move |_, c, w, h| male(c, w as f64, h as f64, &b.borrow()));
        Flaeche { widget, bild }
    }

    pub fn welle() -> Flaeche {
        Flaeche::neu(300, 92, |c, w, h, b| {
            let (n, m) = (47usize, 23i32);
            for i in 0..n {
                let d = (i as i32 - m).unsigned_abs() as usize;
                let v = b.linien.get(((d as f32 * 2.2) as usize).min(LINIEN - 1)).copied().unwrap_or(0.0) as f64;
                let hoch = (v * (h - 4.0)).clamp(4.0, h - 4.0);
                farbe(c, b.lage.farbe(), 1.0 - d as f64 / m as f64 * 0.6);
                stab(c, w * (i as f64 + 0.5) / n as f64 - 2.0, (h - hoch) / 2.0, 4.0, hoch);
                let _ = c.fill();
            }
        })
    }

    pub fn taste() -> Flaeche {
        Flaeche::neu(196, 196, |c, w, h, b| {
            // auf niedrigen Bildschirmen ist die Taste kleiner
            let m = w.min(h) / 196.0;
            c.scale(m, m);
            let (x, y) = (w / m / 2.0, h / m / 2.0);
            c.set_line_width(4.0);
            c.set_source_rgb(0.902, 0.902, 0.922);
            c.arc(x, y, 95.0, 0.0, TAU);
            let _ = c.stroke();
            if b.lage == Lage::Sendet && b.rest > 0.0 {
                farbe(c, if b.spaet { (0.88, 0.63, 0.0) } else { SENDEN }, 1.0);
                c.set_line_cap(gtk::cairo::LineCap::Round);
                c.arc(x, y, 95.0, -PI / 2.0, -PI / 2.0 + TAU * b.rest);
                let _ = c.stroke();
            }
            farbe(c, if b.lage == Lage::Getrennt { (0.902, 0.902, 0.922) } else { b.lage.farbe() }, 1.0);
            c.arc(x, y, 84.0, 0.0, TAU);
            let _ = c.fill();
        })
    }

    pub fn spektrum() -> Flaeche {
        Flaeche::neu(270, 162, |c, w, _, b| {
            let f = b.lage.farbe();
            let x = |i: usize| w * i as f64 / (LINIEN - 1) as f64;
            if b.linien.is_empty() {
                return;
            }
            c.move_to(0.0, 90.0);
            b.linien.iter().enumerate().for_each(|(i, v)| c.line_to(x(i), 90.0 - *v as f64 * 86.0));
            c.line_to(w, 90.0);
            farbe(c, f, 0.12);
            let _ = c.fill();
            b.linien.iter().enumerate().for_each(|(i, v)| c.line_to(x(i), 90.0 - *v as f64 * 86.0));
            farbe(c, f, 1.0);
            c.set_line_width(1.5);
            let _ = c.stroke();
            for (y, zeile) in b.zeilen.iter().enumerate() {
                for (i, v) in zeile.iter().enumerate() {
                    farbe(c, f, ((*v as f64).powi(2) * 1.3).min(1.0));
                    c.rectangle(i as f64 * w / LINIEN as f64, 94.0 + y as f64 * 1.8, w / LINIEN as f64 + 0.4, 2.0);
                    let _ = c.fill();
                }
            }
            c.set_source_rgb(0.902, 0.902, 0.922);
            c.rectangle(0.0, 154.0, w, 5.0);
            let _ = c.fill();
            farbe(c, if b.pegel > -4.0 { (0.82, 0.18, 0.11) } else { f }, 1.0);
            c.rectangle(0.0, 154.0, (b.pegel as f64 + 60.0).clamp(0.0, 60.0) / 60.0 * w, 5.0);
            let _ = c.fill();
        })
    }

    pub fn ton(&self, lage: Lage, a: &Analyse, pegel: f32) {
        if !self.widget.is_mapped() {
            return;
        }
        let mut b = self.bild.borrow_mut();
        b.lage = lage;
        b.linien.clone_from(&a.linien);
        b.zeilen = a.zeilen.iter().cloned().collect();
        b.pegel = pegel;
        drop(b);
        self.widget.queue_draw();
    }

    pub fn sendezeit(&self, lage: Lage, rest: f64, spaet: bool) {
        let mut b = self.bild.borrow_mut();
        if b.lage == lage && b.spaet == spaet && (b.rest - rest).abs() < 0.001 {
            return;
        }
        (b.lage, b.rest, b.spaet) = (lage, rest, spaet);
        drop(b);
        self.widget.queue_draw();
    }
}
