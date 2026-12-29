// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Die Klangleiste: Equalizer, Boost und Echo, getrennt für das eigene Mikrofon und den Empfang.

use crate::stil::{Wahl, klasse, label, mit_vorzeichen, schieber, senkrecht, waagrecht};
use echolink::klang::{BOOST_MAX_DB, ECHO_ANTEIL_MAX, ECHO_MS, ECHO_NACHKLANG_MAX, EQ_MAX_DB, KlangCfg};
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const NAMEN: [&str; 10] = ["125", "200", "300", "450", "650", "900", "1,3k", "1,8k", "2,5k", "3,4k"];
const KLANG: [(&str, [f32; 10]); 4] = [
    ("TIEFER", [6.0, 6.0, 6.0, 3.0, 0.0, 0.0, -3.0, -6.0, -6.0, -9.0]),
    ("NEUTRAL", [0.0; 10]),
    ("HELLER", [-9.0, -6.0, -6.0, -3.0, 0.0, 0.0, 3.0, 6.0, 6.0, 6.0]),
    ("SPRACHE", [-9.0, -6.0, -3.0, 0.0, 0.0, 3.0, 3.0, 6.0, 3.0, 0.0]),
];
/// Anteil, Verzögerung, Nachklang, Weichheit.
const ECHO: [(&str, [f32; 4]); 4] = [
    ("AUS", [0.0, 160.0, 25.0, 50.0]),
    ("RAUM", [18.0, 70.0, 30.0, 65.0]),
    ("HALLE", [26.0, 130.0, 52.0, 55.0]),
    ("STOLLEN", [32.0, 240.0, 48.0, 60.0]),
];

fn echo_werte(c: &KlangCfg) -> [f32; 4] {
    [c.echo_anteil, c.echo_ms, c.echo_nachklang, c.echo_weichheit]
}

fn setze_echo(c: &mut KlangCfg, w: [f32; 4]) {
    [c.echo_anteil, c.echo_ms, c.echo_nachklang, c.echo_weichheit] = w;
}

struct Leiste {
    /// Mikrofon, Empfang.
    cfg: RefCell<[KlangCfg; 2]>,
    ziel: Cell<usize>,
    /// Die Anzeige wird gerade gefüllt: Änderungen nicht zurückmelden.
    still: Cell<bool>,
    band: Cell<usize>,
    eq: Vec<gtk::Scale>,
    auswahl: gtk::Label,
    klang: RefCell<Option<Wahl>>,
    boost: gtk::Scale,
    boost_text: gtk::Label,
    echo: RefCell<Option<Wahl>>,
    echo_raster: gtk::Grid,
    echo_regler: Vec<(gtk::Scale, gtk::Label, &'static str)>,
    geaendert: Box<dyn Fn(&KlangCfg, &KlangCfg)>,
}

impl Leiste {
    fn aendere(&self, f: impl FnOnce(&mut KlangCfg)) {
        if self.still.get() {
            return;
        }
        f(&mut self.cfg.borrow_mut()[self.ziel.get()]);
        self.texte();
        let c = self.cfg.borrow().clone();
        (self.geaendert)(&c[0], &c[1]);
    }

    fn texte(&self) {
        let c = self.cfg.borrow()[self.ziel.get()].clone();
        let b = self.band.get();
        let f = match NAMEN[b].strip_suffix('k') {
            Some(n) => format!("{n} kHz"),
            None => format!("{} Hz", NAMEN[b]),
        };
        self.auswahl.set_text(&format!("{f}   {} dB", mit_vorzeichen(c.eq[b])));
        self.boost_text.set_text(&format!("{} dB", mit_vorzeichen(c.boost_db)));
        if let Some(w) = self.klang.borrow().as_ref() {
            w.zeige(KLANG.iter().position(|k| k.1 == c.eq));
        }
        let e = echo_werte(&c);
        if let Some(w) = self.echo.borrow().as_ref() {
            w.zeige(if e[0] == 0.0 { Some(0) } else { ECHO.iter().position(|k| k.1 == e) });
        }
        self.echo_raster.set_visible(e[0] > 0.0);
        for ((_, l, einheit), v) in self.echo_regler.iter().zip(e) {
            l.set_text(&format!("{} {einheit}", v.round()));
        }
    }

    fn zeige(&self) {
        self.still.set(true);
        let c = self.cfg.borrow()[self.ziel.get()].clone();
        self.eq.iter().zip(c.eq).for_each(|(s, v)| s.set_value(v as f64));
        self.boost.set_value(c.boost_db as f64);
        self.echo_regler.iter().zip(echo_werte(&c)).for_each(|(r, v)| r.0.set_value(v as f64));
        self.still.set(false);
        self.texte();
    }
}

fn kopf(titel: &str, rechts: &impl IsA<gtk::Widget>) -> gtk::Box {
    let k = waagrecht(8);
    let t = label(titel, &["ueberschrift"]);
    t.set_hexpand(true);
    k.append(&t);
    k.append(rechts);
    k
}

pub fn baue(
    mikrofon: &KlangCfg,
    empfang: &KlangCfg,
    geaendert: impl Fn(&KlangCfg, &KlangCfg) + 'static,
    hoerprobe: impl Fn(&KlangCfg) + 'static,
) -> gtk::Box {
    let v = gtk::Orientation::Vertical;
    let h = gtk::Orientation::Horizontal;
    let echo_raster = gtk::Grid::builder().column_spacing(18).row_spacing(4).column_homogeneous(true).build();
    let echo_regler: Vec<(gtk::Scale, gtk::Label, &'static str)> = [
        ("ANTEIL", (0.0, ECHO_ANTEIL_MAX), 1.0, "%"),
        ("VERZÖGERUNG", ECHO_MS, 5.0, "ms"),
        ("NACHKLANG", (0.0, ECHO_NACHKLANG_MAX), 1.0, "%"),
        ("WEICHHEIT", (0.0, 100.0), 1.0, "%"),
    ]
    .iter()
    .enumerate()
    .map(|(i, (name, bereich, schritt, einheit))| {
        let k = senkrecht(0);
        let wert = label("", &["ueberschrift"]);
        let s = schieber(h, *bereich, *schritt, bereich.0, None);
        s.update_property(&[gtk::accessible::Property::Label(name)]);
        k.append(&kopf(name, &wert));
        k.append(&s);
        echo_raster.attach(&k, i as i32 % 2, i as i32 / 2, 1, 1);
        (s, wert, *einheit)
    })
    .collect();
    let l = Rc::new(Leiste {
        cfg: RefCell::new([mikrofon.begrenzt(), empfang.begrenzt()]),
        ziel: Cell::new(0),
        still: Cell::new(false),
        band: Cell::new(7),
        eq: (0..10).map(|_| schieber(v, (-EQ_MAX_DB, EQ_MAX_DB), 0.5, 0.0, Some(0.0))).collect(),
        auswahl: label("", &["klein", "leise"]),
        klang: RefCell::new(None),
        boost: schieber(h, (0.0, BOOST_MAX_DB), 0.5, 0.0, Some(0.0)),
        boost_text: label("", &["klein", "leise"]),
        echo: RefCell::new(None),
        echo_raster,
        echo_regler,
        geaendert: Box::new(geaendert),
    });
    klasse(&l.boost, "voll", true);

    let raiz = senkrecht(14);
    let ziel = {
        let l = l.clone();
        Wahl::neu("reiter", &["MEIN MIKROFON", "EMPFANG"], Some(0), move |i| {
            l.ziel.set(i);
            l.zeige();
        })
    };
    ziel.kasten.set_halign(gtk::Align::Center);
    raiz.append(&ziel.kasten);

    // Equalizer
    let karte = senkrecht(10);
    karte.add_css_class("karte");
    karte.append(&kopf("EQUALIZER", &l.auswahl));
    let baender = waagrecht(0);
    baender.set_homogeneous(true);
    for (i, s) in l.eq.iter().enumerate() {
        let k = senkrecht(2);
        s.set_size_request(24, 118);
        s.set_halign(gtk::Align::Center);
        s.update_property(&[gtk::accessible::Property::Label(&format!("Equalizer {}", NAMEN[i]))]);
        let l2 = l.clone();
        s.connect_value_changed(move |s| {
            if !l2.still.get() {
                l2.band.set(i);
            }
            l2.aendere(|c| c.eq[i] = s.value() as f32);
        });
        k.append(s);
        let n = gtk::Label::new(None);
        n.set_markup(&format!("<span size='7800' foreground='#6e6e73'>{}</span>", NAMEN[i]));
        k.append(&n);
        baender.append(&k);
    }
    karte.append(&baender);
    let namen: Vec<&str> = KLANG.iter().map(|k| k.0).collect();
    let l2 = l.clone();
    let w = Wahl::neu("segmente eng", &namen, None, move |i| {
        l2.aendere(|c| c.eq = KLANG[i].1);
        l2.zeige();
    });
    karte.append(&w.kasten);
    *l.klang.borrow_mut() = Some(w);
    raiz.append(&karte);

    // Boost
    let karte = senkrecht(2);
    karte.add_css_class("karte");
    karte.append(&kopf("BOOST", &l.boost_text));
    let l2 = l.clone();
    l.boost.connect_value_changed(move |s| l2.aendere(|c| c.boost_db = s.value() as f32));
    karte.append(&l.boost);
    raiz.append(&karte);

    // Echo
    let karte = senkrecht(10);
    karte.add_css_class("karte");
    let probe = gtk::Button::with_label("ANHÖREN");
    probe.set_focus_on_click(false);
    let l2 = l.clone();
    probe.connect_clicked(move |_| hoerprobe(&l2.cfg.borrow()[l2.ziel.get()]));
    karte.append(&kopf("ECHO", &probe));
    let namen: Vec<&str> = ECHO.iter().map(|k| k.0).collect();
    let l2 = l.clone();
    let w = Wahl::neu("segmente eng", &namen, None, move |i| {
        l2.aendere(|c| setze_echo(c, ECHO[i].1));
        l2.zeige();
    });
    karte.append(&w.kasten);
    *l.echo.borrow_mut() = Some(w);
    for (i, (s, _, _)) in l.echo_regler.iter().enumerate() {
        let l2 = l.clone();
        s.connect_value_changed(move |s| {
            l2.aendere(|c| {
                let mut w = echo_werte(c);
                w[i] = s.value() as f32;
                setze_echo(c, w);
            })
        });
    }
    karte.append(&l.echo_raster);
    raiz.append(&karte);
    l.zeige();
    raiz
}
