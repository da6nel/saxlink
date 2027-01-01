// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! STANDORT: die kleine Karte in Graustufen im QSO-ASSIST. Ein langsam pulsierender roter Punkt zeigt die
//! Gegenstation nach ihrem Locator, ein schwarzer die eigene Station. Grundlage ist Natural Earth (gemeinfrei),
//! data/standort.bin stammt aus packaging/karte/standort.py.

use crate::stil::{Wahl, klasse, label, rand, senkrecht, text, waagrecht};
use gtk::prelude::*;
use gtk::{cairo, glib};
use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;
use std::rc::Rc;
use std::sync::OnceLock;

const DATEN: &[u8] = include_bytes!("../../../data/standort.bin");
const ANSICHTEN: [&str; 3] = ["DEUTSCHLAND", "EUROPA", "WELT"];
/// Mitte (Länge, Breite) und Punkte je Grad, auf eine Fläche von 456 × 196 bezogen.
const LAGEN: [(f64, f64, f64, f64); 3] = [(10.4, 51.12, 15.0, 23.4), (13.0, 51.0, 4.1, 6.0), (0.0, 13.5, 456.0 / 360.0, 1.35)];
const FLAECHE: (f64, f64) = (456.0, 196.0);
const STAEDTE: [(&str, f64, f64); 4] = [("HAMBURG", 53.55, 9.99), ("BERLIN", 52.52, 13.4), ("KÖLN", 50.94, 6.96), ("MÜNCHEN", 48.14, 11.58)];
const PULS_S: f64 = 2.8;

type Linie = Vec<(f64, f64)>;

/// Land und Grenzen für DEUTSCHLAND, EUROPA und WELT, dann Deutschland selbst und die Bundesländer.
fn ebenen() -> &'static [Vec<Linie>] {
    static E: OnceLock<Vec<Vec<Linie>>> = OnceLock::new();
    E.get_or_init(|| {
        let mut i = 0;
        let mut zahl = || {
            let b = [DATEN[i], DATEN[i + 1]];
            i += 2;
            b
        };
        (0..8)
            .map(|_| {
                (0..u16::from_le_bytes(zahl()))
                    .map(|_| (0..u16::from_le_bytes(zahl())).map(|_| (i16::from_le_bytes(zahl()) as f64 / 100.0, i16::from_le_bytes(zahl()) as f64 / 100.0)).collect())
                    .collect()
            })
            .collect()
    })
}

/// Der kleinste Ausschnitt, in dem der Ort (Breite, Länge) gut zu sehen ist.
fn ausschnitt((la, lo): (f64, f64)) -> usize {
    if (47.2..55.1).contains(&la) && (5.8..15.1).contains(&lo) {
        0
    } else if (36.5..65.5).contains(&la) && (-25.0..45.0).contains(&lo) {
        1
    } else {
        2
    }
}

/// Rechnet Breite und Länge in Punkte der Fläche um.
fn punkt(v: usize, (w, h): (f64, f64), (la, lo): (f64, f64)) -> (f64, f64) {
    let (a, m) = (LAGEN[v], massstab(v, (w, h)));
    (w / 2.0 + (lo - a.0) * a.2 * m, h / 2.0 - (la - a.1) * a.3 * m)
}

/// Die Welt muss ganz zu sehen sein, die anderen Ausschnitte füllen die Fläche.
fn massstab(v: usize, (w, h): (f64, f64)) -> f64 {
    let (x, y) = (w / FLAECHE.0, h / FLAECHE.1);
    if v == 2 { x.min(y) } else { x.max(y) }
}

fn male(c: &cairo::Context, v: usize, g: (f64, f64)) {
    let grau = |x: f64| c.set_source_rgb(x, x, x + 0.018);
    let zug = |l: &Linie, zu: bool| {
        for (i, (lo, la)) in l.iter().enumerate() {
            let (x, y) = punkt(v, g, (*la, *lo));
            if i == 0 { c.move_to(x, y) } else { c.line_to(x, y) }
        }
        if zu {
            c.close_path();
        }
    };
    let fuelle = |e: usize, x: f64| {
        ebenen()[e].iter().for_each(|l| zug(l, true));
        c.set_fill_rule(cairo::FillRule::EvenOdd);
        grau(x);
        let _ = c.fill();
    };
    let grenze = |e: usize, breite: f64| {
        c.set_line_join(cairo::LineJoin::Round);
        c.set_line_width(breite);
        c.set_source_rgb(1.0, 1.0, 1.0);
        ebenen()[e].iter().for_each(|l| zug(l, false));
        let _ = c.stroke();
    };
    grau(0.968);
    let _ = c.paint();
    fuelle(v * 2, [0.894, 0.84, 0.812][v]);
    if v < 2 {
        fuelle(6, [0.788, 0.741][v]);
    }
    grenze(v * 2 + 1, [1.0, 0.8, 0.4][v]);
    if v == 0 {
        grenze(7, 0.8);
    }
}

#[derive(Default)]
struct Zustand {
    ruf: String,
    er: (f64, f64),
    ich: Option<(f64, f64)>,
    ansicht: usize,
}

pub struct Standort {
    pub raiz: gtk::Box,
    wahl: Wahl,
    zu: gtk::Button,
    flaeche: gtk::DrawingArea,
    ueber: gtk::Overlay,
    ruf: gtk::Label,
    staedte: Vec<gtk::Label>,
    schilder: gtk::Fixed,
    z: RefCell<Zustand>,
}

pub fn neu(geklappt: impl Fn(bool) + 'static) -> Rc<Standort> {
    let raiz = senkrecht(0);
    raiz.add_css_class("karte");
    raiz.add_css_class("flach");
    raiz.set_overflow(gtk::Overflow::Hidden);
    let kopf = waagrecht(8);
    rand(&kopf, 7, 9, 7);
    let t = label("STANDORT", &["ueberschrift"]);
    t.set_hexpand(true);
    t.set_margin_start(6);
    kopf.append(&t);
    let flaeche = gtk::DrawingArea::new();
    flaeche.set_content_height(FLAECHE.1 as i32);
    flaeche.set_hexpand(true);
    let ruf = label("", &["mono", "karten-ruf"]);
    let staedte: Vec<gtk::Label> = STAEDTE.iter().map(|s| label(s.0, &["karten-ort"])).collect();
    let schilder = gtk::Fixed::new();
    schilder.set_can_target(false);
    staedte.iter().for_each(|l| schilder.put(l, 0.0, 0.0));
    schilder.put(&ruf, 0.0, 0.0);
    let ueber = gtk::Overlay::new();
    ueber.set_child(Some(&flaeche));
    ueber.add_overlay(&schilder);
    ueber.set_overflow(gtk::Overflow::Hidden);
    let zu = crate::menue::rund(crate::menue::S_MINUS, "Karte ausblenden");

    let s = Rc::new_cyclic(|schwach: &std::rc::Weak<Standort>| {
        let w = schwach.clone();
        let wahl = Wahl::neu("segmente eng-karte", &ANSICHTEN, Some(0), move |i| {
            if let Some(s) = w.upgrade() {
                s.z.borrow_mut().ansicht = i;
                s.ordne();
            }
        });
        kopf.append(&wahl.kasten);
        kopf.append(&zu);
        Standort { raiz, wahl, zu: zu.clone(), flaeche: flaeche.clone(), ueber: ueber.clone(), ruf, staedte, schilder, z: RefCell::default() }
    });
    s.raiz.append(&kopf);
    s.raiz.append(&ueber);
    {
        let w = Rc::downgrade(&s);
        zu.connect_clicked(move |_| {
            if let Some(s) = w.upgrade() {
                let auf = !s.ueber.is_visible();
                s.klappe(auf);
                geklappt(!auf);
            }
        });
        let w = Rc::downgrade(&s);
        flaeche.connect_resize(move |_, _, _| {
            // die Schilder erst nach der laufenden Einteilung versetzen
            let w = w.clone();
            glib::idle_add_local_once(move || {
                if let Some(s) = w.upgrade() {
                    s.ordne();
                }
            });
        });
        // der Untergrund wird nur neu gemalt, wenn sich Ausschnitt oder Größe ändern
        let vorrat: RefCell<Option<((usize, i32, i32, i32), cairo::ImageSurface)>> = RefCell::default();
        let w = Rc::downgrade(&s);
        flaeche.set_draw_func(move |f, c, b, h| {
            let Some(s) = w.upgrade() else { return };
            let z = s.z.borrow();
            let g = (b as f64, h as f64);
            let k = (z.ansicht, b, h, f.scale_factor());
            let mut v = vorrat.borrow_mut();
            if v.as_ref().is_none_or(|(alt, _)| *alt != k) {
                *v = cairo::ImageSurface::create(cairo::Format::Rgb24, b * k.3, h * k.3).ok().and_then(|bild| {
                    bild.set_device_scale(k.3 as f64, k.3 as f64);
                    male(&cairo::Context::new(&bild).ok()?, k.0, g);
                    Some((k, bild))
                });
            }
            if let Some((_, bild)) = v.as_ref() {
                let _ = c.set_source_surface(bild, 0.0, 0.0);
                let _ = c.paint();
            }
            let kreis = |(x, y): (f64, f64), r: f64| c.arc(x, y, r, 0.0, TAU);
            if z.ansicht == 0 {
                c.set_source_rgb(0.43, 0.43, 0.45);
                for (l, (_, la, lo)) in s.staedte.iter().zip(STAEDTE) {
                    if l.is_visible() {
                        kreis(punkt(0, g, (la, lo)), 1.5);
                        let _ = c.fill();
                    }
                }
            }
            c.set_line_width(1.0);
            if let Some(ich) = z.ich {
                kreis(punkt(z.ansicht, g, ich), 3.2);
                c.set_source_rgb(0.114, 0.114, 0.122);
                let _ = c.fill_preserve();
                c.set_source_rgb(1.0, 1.0, 1.0);
                let _ = c.stroke();
            }
            let er = punkt(z.ansicht, g, z.er);
            // sanft auslaufender Kreis; ohne Animationen in Windows steht er still
            let bewegt = gtk::Settings::default().is_none_or(|s| s.is_gtk_enable_animations());
            let t = if bewegt { ((glib::monotonic_time() as f64 / 1e6 / PULS_S).fract() / 0.8).min(1.0) } else { 0.45 };
            let t = 1.0 - (1.0 - t).powi(2);
            kreis(er, 4.4 * (1.0 + 3.2 * t));
            c.set_source_rgba(0.84, 0.14, 0.12, 0.55 * (1.0 - t));
            let _ = c.fill();
            kreis(er, 4.6);
            c.set_source_rgb(0.84, 0.14, 0.12);
            let _ = c.fill_preserve();
            c.set_source_rgb(1.0, 1.0, 1.0);
            c.set_line_width(1.3);
            let _ = c.stroke();
        });
        let zuletzt = Cell::new(0i64);
        flaeche.add_tick_callback(move |f, uhr| {
            // 25 Bilder je Sekunde genügen; unsichtbar ruht das Ganze von selbst
            if uhr.frame_time() - zuletzt.get() >= 38_000 {
                zuletzt.set(uhr.frame_time());
                f.queue_draw();
            }
            glib::ControlFlow::Continue
        });
    }
    s
}

impl Standort {
    pub fn klappe(&self, auf: bool) {
        self.ueber.set_visible(auf);
        self.wahl.kasten.set_visible(auf);
        crate::menue::setze_zeichen(&self.zu, if auf { crate::menue::S_MINUS } else { crate::menue::S_PLUS });
        self.zu.set_tooltip_text(Some(if auf { "Karte ausblenden" } else { "Karte einblenden" }));
    }

    /// Zeigt die Gegenstation; ohne bekannten Ort verschwindet die Karte.
    pub fn zeige(&self, ruf: &str, er: Option<(f64, f64)>, ich: Option<(f64, f64)>) {
        self.raiz.set_visible(er.is_some());
        let Some(er) = er else { return };
        {
            let mut z = self.z.borrow_mut();
            // von Hand gewählt bleibt es, bis eine andere Station oder ein anderer Ort kommt
            if z.ruf != ruf || z.er != er {
                z.ansicht = ausschnitt(er);
            }
            (z.ruf, z.er, z.ich) = (ruf.to_string(), er, ich);
            text(&self.ruf, ruf);
        }
        let a = self.z.borrow().ansicht;
        self.wahl.zeige(Some(a));
        self.ordne();
    }

    fn ordne(&self) {
        let z = self.z.borrow();
        let g = (self.flaeche.width() as f64, self.flaeche.height() as f64);
        if g.0 < 1.0 {
            return;
        }
        for (l, (_, la, lo)) in self.staedte.iter().zip(STAEDTE) {
            // eine Stadt weicht dem Punkt der Gegenstation
            let nah = |o: (f64, f64)| (o.0 - la).hypot((o.1 - lo) * 0.64) < 0.8;
            l.set_visible(z.ansicht == 0 && !nah(z.er) && !z.ich.is_some_and(nah));
            let (x, y) = punkt(0, g, (la, lo));
            self.schilder.move_(l, x + 4.0, y - 7.0);
        }
        let (x, y) = punkt(z.ansicht, g, z.er);
        let breite = self.ruf.measure(gtk::Orientation::Horizontal, -1).1 as f64;
        let links = x + 10.0 + breite > g.0 - 6.0;
        self.schilder.move_(&self.ruf, if links { x - 10.0 - breite } else { x + 10.0 }, (y - 17.0).clamp(0.0, (g.1 - 20.0).max(0.0)));
        klasse(&self.ruf, "links", links);
        self.flaeche.queue_draw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn die_daten_sind_vollstaendig() {
        let e = ebenen();
        assert_eq!(e.len(), 8);
        assert!(e.iter().all(|x| !x.is_empty()));
        let bytes: usize = e.iter().map(|x| 2 + x.iter().map(|l| 2 + l.len() * 4).sum::<usize>()).sum();
        assert_eq!(bytes, DATEN.len());
        assert!(e.iter().flatten().flatten().all(|(lo, la)| lo.abs() <= 180.5 && la.abs() <= 90.0));
    }

    #[test]
    fn der_ausschnitt_passt_zum_ort() {
        let ort = |l: &str| echolink::qrz::locator(l).unwrap();
        // Freiberg, Wien, Tokio, Lissabon, New York
        let v: Vec<usize> = ["JO60PU", "JN88EE", "PM95VQ", "IM58KR", "FN20XR"].iter().map(|l| ausschnitt(ort(l))).collect();
        assert_eq!(v, [0, 1, 2, 1, 2]);
        // und dort ist der Punkt auch zu sehen, auf breiter und schmaler Fläche
        for l in ["JO43XN", "JN47", "JO31", "JN88EE", "IM58KR", "PM95VQ", "RF70", "AH38", "KP20"] {
            for g in [(462.0, 196.0), (362.0, 196.0)] {
                let (x, y) = punkt(ausschnitt(ort(l)), g, ort(l));
                assert!((4.0..g.0 - 4.0).contains(&x) && (4.0..g.1 - 4.0).contains(&y), "{l} {g:?}: {x} {y}");
            }
        }
    }
}
