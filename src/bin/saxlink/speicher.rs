// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Die vier Speichertasten M1 bis M4 über der Lautstärke und das Fenster, in dem man sie belegt.

use crate::stil::{klasse, label, rand, senkrecht, text, waagrecht};
use crate::{App, belegung, menue};
use echolink::config::{SPEICHER, Speicher};
use echolink::directory::Station;
use echolink::qso::State;
use gtk::prelude::*;
use gtk::{gdk, glib, pango};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub const S_STIFT: &str = "M3.2 14.8l.8-3.300 8.100-8.100a1.500 1.500 0 0 1 2.100 0l.4.400a1.500 1.500 0 0 1 0 2.100L6.500 14zM10.800 4.700l2.500 2.500";
/// Volle Breite einer Taste und die schmalste.
const BREIT: i32 = 138;
const SCHMAL: i32 = 80;
const ABSTAND: i32 = 10;
/// So viele Vorschläge zeigt das Fenster höchstens.
const VORSCHLAEGE: usize = 5;

struct Taste {
    knopf: gtk::Button,
    oben: gtk::Label,
    punkt: gtk::Box,
    unten: gtk::Label,
}

pub struct Tasten {
    pub raiz: gtk::Box,
    tasten: Vec<Taste>,
    breite: Cell<i32>,
}

pub fn neu(druck: impl Fn(usize) + 'static, belegen: impl Fn(usize) + 'static) -> Tasten {
    let raiz = waagrecht(ABSTAND);
    raiz.set_halign(gtk::Align::Center);
    raiz.set_vexpand(false);
    let (druck, belegen) = (Rc::new(druck), Rc::new(belegen));
    let tasten = (0..SPEICHER)
        .map(|i| {
            let k = senkrecht(0);
            let z = waagrecht(4);
            let oben = label("", &["mono", "sp-ruf"]);
            oben.set_ellipsize(pango::EllipsizeMode::End);
            oben.set_hexpand(true);
            let punkt = waagrecht(0);
            punkt.add_css_class("sp-punkt");
            punkt.set_valign(gtk::Align::Center);
            z.append(&oben);
            z.append(&punkt);
            // die zweite Zeile steht immer unten
            z.set_valign(gtk::Align::Start);
            z.set_vexpand(true);
            k.append(&z);
            let u = waagrecht(6);
            let nr = label(&format!("M{}", i + 1), &["mono", "sp-nummer"]);
            let unten = label("", &["sp-ort"]);
            unten.set_ellipsize(pango::EllipsizeMode::End);
            unten.set_hexpand(true);
            // Platz für den Stift, der als eigener Knopf darüber liegt
            unten.set_margin_end(17);
            // zwei Schriften, eine Schriftlinie
            nr.set_valign(gtk::Align::BaselineFill);
            unten.set_valign(gtk::Align::BaselineFill);
            u.append(&nr);
            u.append(&unten);
            k.append(&u);
            let knopf = gtk::Button::new();
            knopf.set_child(Some(&k));
            knopf.add_css_class("speicher");
            knopf.set_focus_on_click(false);
            knopf.set_width_request(SCHMAL);
            let d = druck.clone();
            knopf.connect_clicked(move |_| d(i));
            let stift = gtk::Button::new();
            stift.set_child(Some(&menue::symbol_gross(S_STIFT, 11)));
            stift.add_css_class("sp-stift");
            stift.set_halign(gtk::Align::End);
            stift.set_valign(gtk::Align::End);
            stift.set_focus_on_click(false);
            stift.set_tooltip_text(Some(&format!("Taste M{} belegen", i + 1)));
            let b = belegen.clone();
            stift.connect_clicked(move |_| b(i));
            let o = gtk::Overlay::new();
            o.set_child(Some(&knopf));
            o.add_overlay(&stift);
            raiz.append(&o);
            Taste { knopf, oben, punkt, unten }
        })
        .collect();
    Tasten { raiz, tasten, breite: Cell::new(0) }
}

/// Der Text, den eine Taste unten zeigt.
fn beschriftung(s: &Speicher) -> &str {
    if s.name.is_empty() { &s.ort } else { &s.name }
}

/// Aus einer freien Eingabe wird ein Rufzeichen; None, wenn es keines sein kann.
fn rufzeichen(t: &str) -> Option<String> {
    let t = t.trim().to_uppercase();
    (t.len() >= 3 && t.len() <= 16 && t.chars().all(|c| c.is_ascii_alphanumeric() || "*-/_".contains(c)) && t.chars().any(|c| c.is_ascii_alphabetic())).then_some(t)
}

/// Bis zu fünf Stationen zur Eingabe: zuerst Favoriten, dann solche, deren Rufzeichen so beginnt.
fn vorschlaege(stationen: &[Station], eingabe: &str, favorit: impl Fn(&str) -> bool) -> Vec<Station> {
    let q = eingabe.trim().to_lowercase();
    let mut v: Vec<(u8, &Station)> = stationen
        .iter()
        .filter_map(|s| {
            let (ruf, f) = (s.callsign.to_lowercase(), favorit(&s.callsign));
            if q.is_empty() {
                return f.then_some((0, s));
            }
            let rang = if ruf.trim_start_matches('*').starts_with(q.trim_start_matches('*')) {
                0
            } else if ruf.contains(&q) || s.description.to_lowercase().contains(&q) {
                2
            } else {
                return None;
            };
            Some((if f { rang } else { rang + 1 }, s))
        })
        .collect();
    v.sort_by_key(|(r, _)| *r);
    v.into_iter().take(VORSCHLAEGE).map(|(_, s)| s.clone()).collect()
}

impl App {
    /// Rechnet die Breite der Tasten aus dem Platz, den Menü, Liste und Seitenleiste übrig lassen.
    pub fn speicher_breite(&self) {
        // eben erst eingeblendete Teile haben noch keine Breite, nur ihre Vorgabe
        let w = |x: &gtk::Widget| if x.is_visible() { x.width().max(x.width_request()) } else { 0 };
        let ganz = self.fenster.width().min(self.schirm);
        if ganz < 300 {
            return;
        }
        let frei = if self.mitte.hexpands() {
            ganz
                - w(self.menue.raiz.upcast_ref()) - w(self.menue_zu.upcast_ref()) - w(self.stapel.upcast_ref()) - w(self.liste_zu.upcast_ref())
                - w(self.leiste.upcast_ref())
        } else {
            0
        };
        // etwas Luft lassen: Bliebe die Reihe so breit wie der Platz, ließe sich das Fenster nicht mehr kleiner ziehen
        let ab = if frei < 660 { 6 } else { ABSTAND };
        let neu = ((frei - if self.schmal { 28 } else { 60 } - 3 * ab) / SPEICHER as i32).clamp(SCHMAL, BREIT);
        if self.speicher.breite.replace(neu) != neu {
            self.speicher.raiz.set_spacing(ab);
            for t in &self.speicher.tasten {
                t.knopf.set_width_request(neu);
                klasse(&t.knopf, "eng", neu < 122);
                klasse(&t.knopf, "enger", neu < 102);
                klasse(&t.knopf, "sehr-eng", neu < 90);
            }
        }
    }

    pub fn zeige_speicher(&self) {
        let z = self.z.borrow();
        let s = z.sitzung.as_ref();
        for (i, t) in self.speicher.tasten.iter().enumerate() {
            let sp = s.and_then(|s| s.cfg.speicher.get(i)).filter(|x| !x.ruf.is_empty());
            klasse(&t.knopf, "leer", sp.is_none());
            t.punkt.set_visible(sp.is_some());
            let Some(sp) = sp else {
                text(&t.oben, "BELEGEN");
                text(&t.unten, "");
                for k in ["hier", "besetzt", "fort"] {
                    klasse(&t.knopf, k, false);
                }
                t.knopf.set_tooltip_text(Some(&format!("Station auf Taste M{} legen", i + 1)));
                continue;
            };
            let s = s.unwrap();
            let st = s.find(&sp.ruf);
            let hier = matches!(&s.state, State::Connected { callsign, .. } if callsign.eq_ignore_ascii_case(&sp.ruf));
            let ort = st.map(|x| belegung(&x.description).0).filter(|o| !o.is_empty()).unwrap_or_else(|| sp.ort.clone());
            let unten = if sp.name.is_empty() { &ort } else { &sp.name };
            text(&t.oben, &sp.ruf);
            text(&t.unten, unten);
            klasse(&t.knopf, "hier", hier);
            klasse(&t.knopf, "besetzt", !hier && st.is_some_and(|x| x.busy));
            klasse(&t.knopf, "fort", !hier && st.is_none());
            let lage = if hier { "verbunden" } else { st.map_or("nicht online", |x| if x.busy { "besetzt" } else { "frei" }) };
            let tip = [sp.ruf.as_str(), unten, lage].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
            t.knopf.set_tooltip_text(Some(&format!("{tip}\nTaste F{}", i + 1)));
        }
    }

    /// Klick auf eine Speichertaste oder F1 bis F4.
    pub fn speicher_druck(self: &Rc<Self>, i: usize) {
        let (ruf, hier) = {
            let z = self.z.borrow();
            let Some(s) = z.sitzung.as_ref() else { return };
            let ruf = s.cfg.speicher.get(i).map(|x| x.ruf.clone()).unwrap_or_default();
            let hier = matches!(&s.state, State::Connected { callsign, .. } if callsign.eq_ignore_ascii_case(&ruf));
            (ruf, hier)
        };
        if ruf.is_empty() {
            return self.belege(i);
        }
        if hier {
            return self.hinweise(&format!("Du bist schon mit {ruf} verbunden."));
        }
        if !self.ist_getrennt() && let Some(st) = self.station(&ruf) {
            self.frage_verbinden(&st);
        }
    }

    /// Das Fenster TASTE M1 BELEGEN.
    pub fn belege(self: &Rc<Self>, i: usize) {
        let (alt, verbunden) = {
            let z = self.z.borrow();
            let Some(s) = z.sitzung.as_ref() else { return };
            let v = match &s.state {
                State::Connected { callsign, name, .. } => Some((callsign.clone(), belegung(s.find(callsign).map_or(name, |x| &x.description)).0)),
                _ => None,
            };
            // liegt die Station schon auf einer anderen Taste, stehen stattdessen die Favoriten da
            let v = v.filter(|(r, _)| !s.cfg.speicher.iter().any(|x| x.ruf.eq_ignore_ascii_case(r)));
            (s.cfg.speicher.get(i).cloned().unwrap_or_default(), v)
        };
        let belegt = !alt.ruf.is_empty();
        let w = gtk::Window::builder().title("Taste belegen").transient_for(&self.fenster).modal(true).resizable(false).default_width(400).build();
        w.add_css_class("frage");
        w.add_css_class("belegen");
        let leer = waagrecht(0);
        leer.set_visible(false);
        w.set_titlebar(Some(&leer));
        let k = senkrecht(0);
        rand(&k, 22, 22, 22);
        k.append(&label(&format!("TASTE M{} BELEGEN", i + 1), &["auswahl-titel"]));
        let ueber = |t: &str| {
            let l = label(t, &["klein", "leise"]);
            rand(&l, 14, 0, 5);
            l
        };
        k.append(&ueber("Station"));
        let feld = gtk::Entry::new();
        feld.add_css_class("mono");
        feld.add_css_class("gross-feld");
        feld.set_placeholder_text(Some("Rufzeichen oder Ort suchen"));
        k.append(&feld);
        let liste = senkrecht(0);
        liste.add_css_class("vorschlagsliste");
        liste.set_margin_top(8);
        k.append(&liste);
        k.append(&ueber("Beschriftung, wenn du willst"));
        let name = gtk::Entry::new();
        name.add_css_class("gross-feld");
        name.set_max_length(40);
        k.append(&name);
        let u = waagrecht(10);
        u.set_margin_top(20);
        let b_leer = gtk::Button::with_label("LEEREN");
        b_leer.set_sensitive(belegt);
        let nein = gtk::Button::with_label("ABBRECHEN");
        nein.set_hexpand(true);
        nein.set_halign(gtk::Align::End);
        let ja = gtk::Button::with_label("ÜBERNEHMEN");
        ja.add_css_class("an");
        for b in [&b_leer, &nein, &ja] {
            b.add_css_class("hoch");
            u.append(b);
        }
        k.append(&u);
        w.set_child(Some(&k));

        // Vorgabe: was schon auf der Taste liegt, sonst die Station, mit der man verbunden ist
        let (ruf, ort) = if belegt { (alt.ruf.clone(), alt.ort.clone()) } else { verbunden.unwrap_or_default() };
        feld.set_text(&ruf);
        name.set_text(if belegt { beschriftung(&alt) } else { &ort });
        // der Text der Station; steht er unverändert im Feld, folgt die Taste der Station
        let ort = Rc::new(RefCell::new(ort));

        type Zeigen = Rc<dyn Fn(bool)>;
        let zeigen: Rc<RefCell<Option<Zeigen>>> = Rc::default();
        let still = Rc::new(Cell::new(false));
        // übernimmt eine Station in die Felder; die Beschriftung nur, wenn dort nichts Eigenes steht
        let nimm: Rc<dyn Fn(&Station)> = {
            let (feld, name, ort, still, zeigen) = (feld.downgrade(), name.downgrade(), ort.clone(), still.clone(), Rc::downgrade(&zeigen));
            Rc::new(move |st: &Station| {
                let (Some(feld), Some(name)) = (feld.upgrade(), name.upgrade()) else { return };
                still.set(true);
                feld.set_text(&st.callsign);
                feld.set_position(-1);
                still.set(false);
                let neu = belegung(&st.description).0;
                let bisher = ort.replace(neu.clone());
                if name.text().is_empty() || name.text().as_str() == bisher {
                    name.set_text(&neu);
                }
                let z = zeigen.upgrade().and_then(|z| z.borrow().clone());
                if let Some(z) = z {
                    z(false);
                }
                feld.grab_focus_without_selecting();
            })
        };
        let zeige: Zeigen = {
            let (a, feld, liste, nimm, ja) = (Rc::downgrade(self), feld.downgrade(), liste.downgrade(), nimm.clone(), ja.downgrade());
            Rc::new(move |offen: bool| {
                let (Some(a), Some(feld), Some(liste), Some(ja)) = (a.upgrade(), feld.upgrade(), liste.upgrade(), ja.upgrade()) else { return };
                while let Some(x) = liste.first_child() {
                    liste.remove(&x);
                }
                let t = feld.text();
                let v = {
                    let z = a.z.borrow();
                    z.sitzung.as_ref().map(|s| vorschlaege(&s.stations, &t, |r| s.is_favorite(r))).unwrap_or_default()
                };
                let genau = v.iter().any(|s| s.callsign.eq_ignore_ascii_case(t.trim()));
                ja.set_sensitive(genau || rufzeichen(&t).is_some());
                liste.set_visible(offen && !v.is_empty());
                for st in v {
                    let (ort, _) = belegung(&st.description);
                    let zeile = waagrecht(8);
                    let l = senkrecht(0);
                    l.set_hexpand(true);
                    l.append(&label(&st.callsign, &["mono", "vs-ruf"]));
                    let o = label(&ort, &["klein", "leise"]);
                    o.set_ellipsize(pango::EllipsizeMode::End);
                    l.append(&o);
                    zeile.append(&l);
                    let lage = label(if st.busy { "besetzt" } else { "frei" }, &["klein", if st.busy { "vs-besetzt" } else { "leise" }]);
                    zeile.append(&lage);
                    let b = gtk::Button::new();
                    b.set_child(Some(&zeile));
                    b.set_focus_on_click(false);
                    klasse(&b, "gewaehlt", st.callsign.eq_ignore_ascii_case(t.trim()));
                    let nimm = nimm.clone();
                    b.connect_clicked(move |_| {
                        let (nimm, st) = (nimm.clone(), st.clone());
                        glib::idle_add_local_once(move || nimm(&st));
                    });
                    liste.append(&b);
                }
            })
        };
        *zeigen.borrow_mut() = Some(zeige.clone());
        zeige(ruf.is_empty());
        let (z2, still2) = (zeige.clone(), still.clone());
        feld.connect_changed(move |_| {
            // hält die Vorschläge am Leben, solange es das Feld gibt
            let _ = &zeigen;
            if !still2.get() {
                z2(true);
            }
        });

        let zu = {
            let w = w.downgrade();
            move || {
                if let Some(w) = w.upgrade() {
                    w.close();
                }
            }
        };
        let z = zu.clone();
        nein.connect_clicked(move |_| z());
        let (a, z) = (Rc::downgrade(self), zu.clone());
        b_leer.connect_clicked(move |_| {
            z();
            if let Some(a) = a.upgrade() {
                a.lege_speicher(i, Speicher::default());
            }
        });
        let uebernehmen: Rc<dyn Fn()> = {
            let (a, z, feld, name, ort) = (Rc::downgrade(self), zu.clone(), feld.downgrade(), name.downgrade(), ort.clone());
            Rc::new(move || {
                let (Some(a), Some(feld), Some(name)) = (a.upgrade(), feld.upgrade(), name.upgrade()) else { return };
                let t = feld.text();
                let st = a.z.borrow().sitzung.as_ref().and_then(|s| s.find(t.trim()).cloned());
                let Some(ruf) = st.as_ref().map(|s| s.callsign.clone()).or_else(|| rufzeichen(&t)) else { return };
                let neu = st.map(|s| belegung(&s.description).0).unwrap_or_else(|| if alt.ruf == ruf { alt.ort.clone() } else { String::new() });
                let name = name.text().trim().to_string();
                // der Text der Station, auch der einer vorher gewählten, ist keine eigene Beschriftung
                let name = if name == neu || name == *ort.borrow() { String::new() } else { name };
                z();
                a.lege_speicher(i, Speicher { ruf, name, ort: neu });
            })
        };
        let f = uebernehmen.clone();
        ja.connect_clicked(move |_| f());
        // Enter im ersten Feld nimmt erst den obersten Vorschlag, dann die Taste
        let (a, f, n) = (Rc::downgrade(self), uebernehmen.clone(), nimm.clone());
        feld.connect_activate(move |e| {
            let t = e.text();
            let erster = a.upgrade().and_then(|a| {
                let z = a.z.borrow();
                let s = z.sitzung.as_ref()?;
                if t.trim().is_empty() || s.find(t.trim()).is_some() { None } else { vorschlaege(&s.stations, &t, |r| s.is_favorite(r)).into_iter().next() }
            });
            match erster {
                Some(st) => n(&st),
                None => f(),
            }
        });
        let f = uebernehmen;
        name.connect_activate(move |_| f());
        let esc = gtk::EventControllerKey::new();
        esc.set_propagation_phase(gtk::PropagationPhase::Capture);
        esc.connect_key_pressed(move |_, t, _, _| {
            if t == gdk::Key::Escape {
                zu();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        w.add_controller(esc);
        w.present();
        feld.grab_focus();
    }

    fn lege_speicher(&self, i: usize, s: Speicher) {
        self.merke(|c| c.setze_speicher(i, s.clone()));
        self.zeige_speicher();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eingabe_und_vorschlaege() {
        assert_eq!(rufzeichen(" db0fbg-r "), Some("DB0FBG-R".into()));
        assert_eq!(rufzeichen("*echotest*"), Some("*ECHOTEST*".into()));
        assert_eq!((rufzeichen("Relais Chemnitz"), rufzeichen("12345"), rufzeichen("")), (None, None, None));
        let st = |r: &str, d: &str| Station { callsign: r.into(), description: d.into(), busy: false, id: 1, ip: std::net::Ipv4Addr::LOCALHOST };
        let v = [st("DA0AAA", "DB0 Freunde"), st("DB0ABC-R", "Ort"), st("DB0TEST-R", "Relais"), st("*DB0-RUNDE*", "Konferenz")];
        let namen = |q: &str| vorschlaege(&v, q, |r| r == "DB0TEST-R").iter().map(|s| s.callsign.clone()).collect::<Vec<_>>();
        assert_eq!(namen(""), ["DB0TEST-R"]);
        assert_eq!(namen("db0"), ["DB0TEST-R", "DB0ABC-R", "*DB0-RUNDE*", "DA0AAA"]);
        assert!(namen("xyz").is_empty());
    }
}
