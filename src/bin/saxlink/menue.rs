// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Das Menü links: REGION, WELTWEIT und MEINE. Es steuert, was die Liste daneben zeigt.

use crate::paises;
use crate::stil::{klasse, label, senkrecht, waagrecht};
use echolink::directory::{Kind, Station};
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Ort {
    Welt,
    Europa,
    Land(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Auswahl {
    Stationen(Ort, Option<Kind>),
    Laender,
    Karte,
    Favoriten,
    /// Eine der Gruppen in den Favoriten.
    Gruppe(usize),
    Alarme,
    Logbuch,
    Runden,
}

pub const ARTEN: [(Option<Kind>, &str); 5] =
    [(None, "Alle"), (Some(Kind::Repeater), "Relais"), (Some(Kind::Link), "Links"), (Some(Kind::Conference), "Konferenzen"), (Some(Kind::User), "Nutzer")];

/// Anzahl je Ort: alle, Relais, Links, Konferenzen, Nutzer.
pub type Zahl = [usize; 5];

#[derive(Default)]
pub struct Zahlen {
    pub welt: Zahl,
    pub europa: Zahl,
    pub laender: HashMap<&'static str, Zahl>,
}

pub fn europaeisch(land: &str) -> bool {
    paises::principal(land).is_some_and(|e| e.continente == "EU")
}

pub fn zaehle(stationen: &[Station]) -> Zahlen {
    let mut z = Zahlen::default();
    for s in stationen {
        let i = 1 + match s.kind() {
            Kind::Repeater => 0,
            Kind::Link => 1,
            Kind::Conference => 2,
            Kind::User => 3,
        };
        let plus = |n: &mut Zahl| {
            n[0] += 1;
            n[i] += 1;
        };
        plus(&mut z.welt);
        if let Some(l) = paises::codigo(&s.callsign) {
            if europaeisch(l) {
                plus(&mut z.europa);
            }
            plus(z.laender.entry(l).or_default());
        }
    }
    z
}

impl Zahlen {
    pub fn von(&self, o: &Ort) -> Zahl {
        match o {
            Ort::Welt => self.welt,
            Ort::Europa => self.europa,
            Ort::Land(l) => self.laender.get(l.as_str()).copied().unwrap_or_default(),
        }
    }
}

impl Auswahl {
    /// Gehört die Station in diese Auswahl? Favoriten und Alarme entscheidet das Fenster.
    pub fn passt(&self, s: &Station) -> bool {
        match self {
            Auswahl::Stationen(o, art) => {
                art.is_none_or(|a| s.kind() == a)
                    && match o {
                        Ort::Welt => true,
                        Ort::Europa => paises::codigo(&s.callsign).is_some_and(europaeisch),
                        Ort::Land(l) => paises::codigo(&s.callsign) == Some(l.as_str()),
                    }
            }
            _ => true,
        }
    }
}

pub fn ortsname(o: &Ort) -> String {
    match o {
        Ort::Welt => "Weltweit".into(),
        Ort::Europa => "Europa".into(),
        Ort::Land(l) => paises::nome(l).unwrap_or(l).to_string(),
    }
}

const S_ALLE: &str = "M3 4.5h12M3 9h12M3 13.5h12";
const S_RELAIS: &str = "M9 8v7.5M6 15.5h6M6.2 9.8a4 4 0 1 1 5.6 0M4 12a7 7 0 1 1 10 0";
const S_LINK: &str = "M7.5 10.5l3-3M8 5.5l1.2-1.2a3.2 3.2 0 0 1 4.5 4.5L12.5 10M10 12.5l-1.2 1.2a3.2 3.2 0 0 1-4.5-4.5L5.5 8";
const S_KONF: &str = "M6.5 3.9a2.3 2.3 0 1 0 0 4.6a2.3 2.3 0 1 0 0-4.6M2.5 14.5c0-2.2 1.8-3.8 4-3.8s4 1.6 4 3.8M11.8 4a2 2 0 1 1 0 4M12.6 10.6c1.8.2 3 1.6 3 3.6";
const S_NUTZER: &str = "M9 2.9a2.8 2.8 0 1 0 0 5.6a2.8 2.8 0 1 0 0-5.6M3.8 15c0-2.6 2.3-4.2 5.2-4.2s5.2 1.6 5.2 4.2";
const S_WELT: &str = "M9 2.500a6.500 6.500 0 1 0 0 13a6.500 6.500 0 1 0 0-13M2.700 9h12.600M9 2.500c-4.300 4.200-4.300 8.800 0 13M9 2.500c4.300 4.200 4.300 8.800 0 13";
const S_FAHNE: &str = "M5 15.500v-13M5 3.500h8.500l-2 3 2 3H5";
const S_KARTE: &str = "M2.500 5l4.300-1.800 4.400 1.800 4.300-1.800v9.800l-4.300 1.800-4.400-1.800L2.500 14.800zM6.800 3.200V13M11.200 5v9.800";
const S_STERN: &str = "M9 2.700l1.900 4 4.400.5-3.200 3 .9 4.300L9 12.300l-4 2.200.9-4.300-3.200-3 4.400-.5z";
pub const S_PLUS: &str = "M9 4.800v8.400M4.800 9h8.400";
pub const S_MINUS: &str = "M4.800 9h8.400";
pub const S_KREUZ: &str = "M5.800 5.800l6.400 6.400M12.200 5.800l-6.400 6.400";
pub const S_ORDNER: &str = "M2.700 4.700h4.300l1.500 1.800h6.800v7.700H2.700z";
const S_GLOCKE: &str = "M4.500 12.500V8a4.500 4.500 0 0 1 9 0v4.500M3.200 12.500h11.600M7.600 15.200h2.800";
const S_BUCH: &str = "M4 2.800h10v12.400H4zM6.700 6h4.600M6.700 9h4.600M6.700 12h2.600";
const S_KALENDER: &str = "M3 4.200h12v11H3zM3 7.500h12M6 2.700v2.600M12 2.700v2.600";

pub const S_LAUT: &str = "M2.8 7H5.3L9 4V14L5.3 11H2.8ZM11.4 6.8A3.1 3.1 0 0 1 11.4 11.2M13.3 4.9A5.8 5.8 0 0 1 13.3 13.1";
pub const S_STUMM: &str = "M2.8 7H5.3L9 4V14L5.3 11H2.8ZM11.8 7.2L15.4 10.8M15.4 7.2L11.8 10.8";
/// Zwei Personen: so viele sind verbunden.
pub const S_KONFERENZ: &str = "M6.8 8.4A2.6 2.6 0 1 0 6.8 3.2A2.6 2.6 0 0 0 6.8 8.4ZM1.8 14.6C2.2 11.9 4.1 10.4 6.8 10.4S11.4 11.9 11.8 14.6M11.6 3.4A2.5 2.5 0 0 1 11.6 8.2M13.4 10.7C15 11.2 16 12.6 16.2 14.6";
pub const S_PERSON: &str = S_NUTZER;

fn symbol(pfad: &'static str) -> gtk::DrawingArea {
    symbol_gross(pfad, 18)
}

pub fn symbol_gross(pfad: &'static str, groesse: i32) -> gtk::DrawingArea {
    let d = gtk::DrawingArea::new();
    d.set_content_width(groesse);
    d.set_content_height(groesse);
    d.set_valign(gtk::Align::Center);
    let p = gtk::gsk::Path::parse(pfad).ok();
    d.set_draw_func(move |d, c, _, _| {
        let f = d.color();
        c.set_source_rgba(f.red() as f64, f.green() as f64, f.blue() as f64, f.alpha() as f64);
        let m = groesse as f64 / 18.0;
        c.scale(m, m);
        c.set_line_width(if groesse > 30 { 0.7 } else { 1.4 });
        c.set_line_cap(gtk::cairo::LineCap::Round);
        c.set_line_join(gtk::cairo::LineJoin::Round);
        if let Some(p) = &p {
            p.to_cairo(c);
            let _ = c.stroke();
        }
    });
    d
}

pub struct Menue {
    pub raiz: gtk::ScrolledWindow,
    kasten: gtk::Box,
    waehle: Rc<dyn Fn(Auswahl)>,
    schliesse: Rc<dyn Fn()>,
    benenne: Rc<dyn Fn(usize, String)>,
    neue: Rc<dyn Fn()>,
    /// Rechtsklick auf eine Gruppe.
    gruppenmenue: Rc<dyn Fn(usize, gtk::Button)>,
    /// Hierher lässt sich eine Station ziehen: Favoriten (None) und die Gruppen.
    pub ziele: RefCell<Vec<(Option<usize>, gtk::Button)>>,
    /// Gerade wird eine Gruppe umbenannt; so lange bleibt das Menü, wie es ist.
    schreibt: Rc<Cell<bool>>,
}

pub struct Stand<'a> {
    pub zahlen: &'a Zahlen,
    pub auswahl: &'a Auswahl,
    pub offen: Option<&'a Ort>,
    /// Das eigene Land zuerst, dann Europa, dann die selbst gewählten.
    pub heimat: &'a str,
    pub laender: &'a [String],
    pub favoriten: usize,
    /// Name und Anzahl der Gruppen.
    pub gruppen: &'a [(String, usize)],
    pub alarme: usize,
    pub qsos: usize,
    pub runden: usize,
}

/// Der kleine runde Knopf, mit dem das Menü auf- und zugeht.
/// Das Zeichen ist gezeichnet und keine Schrift: Nur so steht es auf jedem System genau in der Mitte.
pub fn rund(zeichen: &'static str, hinweis: &str) -> gtk::Button {
    let b = gtk::Button::new();
    setze_zeichen(&b, zeichen);
    b.add_css_class("rundknopf");
    b.set_focus_on_click(false);
    b.set_valign(gtk::Align::Center);
    b.set_halign(gtk::Align::Center);
    b.set_tooltip_text(Some(hinweis));
    b
}

/// Legt ein gezeichnetes Zeichen genau in die Mitte eines Knopfes.
pub fn setze_zeichen(b: &gtk::Button, zeichen: &'static str) {
    let z = symbol(zeichen);
    z.set_halign(gtk::Align::Center);
    b.set_child(Some(&z));
}

pub fn neu(
    waehle: impl Fn(Auswahl) + 'static,
    schliesse: impl Fn() + 'static,
    benenne: impl Fn(usize, String) + 'static,
    neue: impl Fn() + 'static,
    gruppenmenue: impl Fn(usize, gtk::Button) + 'static,
) -> Menue {
    let kasten = senkrecht(14);
    crate::stil::rand(&kasten, 16, 10, 14);
    let raiz = gtk::ScrolledWindow::builder().child(&kasten).hscrollbar_policy(gtk::PolicyType::Never).build();
    raiz.add_css_class("menue");
    raiz.set_hexpand(false);
    Menue {
        raiz,
        kasten,
        waehle: Rc::new(waehle),
        schliesse: Rc::new(schliesse),
        benenne: Rc::new(benenne),
        neue: Rc::new(neue),
        gruppenmenue: Rc::new(gruppenmenue),
        ziele: RefCell::default(),
        schreibt: Rc::default(),
    }
}

impl Menue {
    pub fn zeige(&self, s: &Stand) {
        if self.schreibt.get() {
            return;
        }
        self.ziele.borrow_mut().clear();
        while let Some(w) = self.kasten.first_child() {
            self.kasten.remove(&w);
        }
        let mut orte = vec![Ort::Land(s.heimat.to_string()), Ort::Europa];
        if s.heimat.is_empty() {
            orte.remove(0);
        }
        orte.extend(s.laender.iter().filter(|l| *l != s.heimat).map(|l| Ort::Land(l.clone())));
        let g = self.gruppe("REGION");
        // rechts neben der Überschrift: Menü ausblenden
        if let Some(t) = g.first_child() {
            g.remove(&t);
            t.set_hexpand(true);
            t.set_margin_bottom(0);
            let k = waagrecht(6);
            k.set_margin_bottom(3);
            let b = rund(S_MINUS, "Menü ausblenden");
            b.set_margin_end(4);
            let s = self.schliesse.clone();
            b.connect_clicked(move |_| {
                let s = s.clone();
                gtk::glib::idle_add_local_once(move || s());
            });
            k.append(&t);
            k.append(&b);
            g.prepend(&k);
        }
        for o in &orte {
            let n = s.zahlen.von(o);
            let offen = s.offen == Some(o);
            let hier = matches!(s.auswahl, Auswahl::Stationen(x, _) if x == o);
            let bild: gtk::Widget = match o {
                Ort::Land(l) => {
                    let f = gtk::Label::new(Some(&paises::bandeira(l)));
                    f.set_width_request(18);
                    f.upcast()
                }
                _ => symbol(S_WELT).upcast(),
            };
            let b = self.punkt(&g, &bild, &ortsname(o), Some(n[0]), hier && !offen, 0, Auswahl::Stationen(o.clone(), None));
            klasse(&b, "kopf", offen || hier);
            if offen {
                for (i, (art, name)) in ARTEN.iter().enumerate() {
                    // eine Konferenz trägt einen Namen und kein Rufzeichen, also auch kein Land
                    if *art == Some(Kind::Conference) {
                        continue;
                    }
                    let a = Auswahl::Stationen(o.clone(), *art);
                    self.punkt(&g, &symbol(arten_symbol(*art)), name, Some(n[i]), *s.auswahl == a, 20, a);
                }
            }
        }
        let laender = s.zahlen.laender.len();
        self.punkt(&g, &symbol(S_FAHNE), "Alle Länder", Some(laender), *s.auswahl == Auswahl::Laender, 0, Auswahl::Laender);
        self.punkt(&g, &symbol(S_KARTE), "Karte", None, *s.auswahl == Auswahl::Karte, 0, Auswahl::Karte);
        let g = self.gruppe("WELTWEIT");
        for (i, (art, name)) in ARTEN.iter().enumerate() {
            let a = Auswahl::Stationen(Ort::Welt, *art);
            self.punkt(&g, &symbol(arten_symbol(*art)), name, Some(s.zahlen.welt[i]), *s.auswahl == a, 0, a);
        }
        let g = self.gruppe("MEINE");
        for (bild, name, n, a) in [
            (S_STERN, "Favoriten", s.favoriten, Auswahl::Favoriten),
            (S_GLOCKE, "Alarme", s.alarme, Auswahl::Alarme),
            (S_BUCH, "Logbuch", s.qsos, Auswahl::Logbuch),
            (S_KALENDER, "Runden", s.runden, Auswahl::Runden),
        ] {
            let fav = a == Auswahl::Favoriten;
            let b = self.punkt(&g, &symbol(bild), name, Some(n), *s.auswahl == a, 0, a);
            if fav {
                self.ziele.borrow_mut().push((None, b));
                self.gruppen(&g, s);
            }
        }
    }

    fn gruppen(&self, g: &gtk::Box, s: &Stand) {
        for (i, (name, n)) in s.gruppen.iter().enumerate() {
            let a = Auswahl::Gruppe(i);
            let b = self.punkt(g, &symbol(S_ORDNER), name, Some(*n), *s.auswahl == a, 20, a);
            klasse(&b, "blass", *n == 0 && *s.auswahl != Auswahl::Gruppe(i));
            b.set_tooltip_text(Some("Stationen hierher ziehen. Doppelklick: umbenennen. Rechtsklick: löschen"));
            let rechts = gtk::GestureClick::builder().button(3).build();
            let (m, w) = (self.gruppenmenue.clone(), b.downgrade());
            rechts.connect_pressed(move |_, _, _, _| {
                if let Some(b) = w.upgrade() {
                    m(i, b);
                }
            });
            b.add_controller(rechts);
            self.ziele.borrow_mut().push((Some(i), b));
        }
        if s.gruppen.len() < echolink::config::GRUPPEN_MAX {
            let k = waagrecht(9);
            k.set_margin_start(20);
            k.append(&symbol(S_PLUS));
            k.append(&label("Neue Gruppe", &[]));
            let b = gtk::Button::new();
            b.set_child(Some(&k));
            b.add_css_class("neue-gruppe");
            b.set_focus_on_click(false);
            let n = self.neue.clone();
            b.connect_clicked(move |_| {
                let n = n.clone();
                gtk::glib::idle_add_local_once(move || n());
            });
            g.append(&b);
        }
    }

    /// Doppelklick auf eine Gruppe: umbenennen. Das Menü wird beim ersten Klick neu gebaut, also zählt das Menü selbst
    /// und nicht der Knopf.
    pub fn doppelklick(&self, x: f64, y: f64) -> bool {
        let p = gtk::graphene::Point::new(x as f32, y as f32);
        let i = self.ziele.borrow().iter().find(|(g, b)| g.is_some() && b.is_mapped() && b.compute_bounds(&self.raiz).is_some_and(|r| r.contains_point(&p))).and_then(|(g, _)| *g);
        if let Some(i) = i.filter(|_| !self.schreibt.get()) {
            self.umbenennen(i);
            return true;
        }
        false
    }

    /// Öffnet das Namensfeld der Gruppe, wie nach einem Doppelklick.
    pub fn umbenennen(&self, i: usize) {
        let b = self.ziele.borrow().iter().find(|(g, _)| *g == Some(i)).map(|(_, b)| b.clone());
        if let Some(b) = b {
            let name = b.child().and_then(|k| k.first_child()).and_then(|x| x.next_sibling()).and_downcast::<gtk::Label>().map(|l| l.text().to_string()).unwrap_or_default();
            schreibe(&b, i, &name, self.schreibt.clone(), self.benenne.clone());
        }
    }

    fn gruppe(&self, t: &str) -> gtk::Box {
        let g = senkrecht(1);
        let l = label(t, &["ueberschrift"]);
        crate::stil::rand(&l, 0, 10, 4);
        g.append(&l);
        self.kasten.append(&g);
        g
    }

    #[allow(clippy::too_many_arguments)]
    fn punkt(&self, g: &gtk::Box, bild: &impl IsA<gtk::Widget>, name: &str, n: Option<usize>, an: bool, einzug: i32, a: Auswahl) -> gtk::Button {
        let k = waagrecht(9);
        k.set_margin_start(einzug);
        k.append(bild);
        let l = label(name, &[]);
        l.set_hexpand(true);
        l.set_ellipsize(gtk::pango::EllipsizeMode::End);
        k.append(&l);
        if let Some(n) = n {
            k.append(&label(&crate::tausender(n), &["zahl"]));
        }
        let b = gtk::Button::new();
        b.set_child(Some(&k));
        b.set_focus_on_click(false);
        klasse(&b, "aktiv", an);
        let w = self.waehle.clone();
        b.connect_clicked(move |_| {
            // das Menü wird dabei neu gebaut, also erst, wenn der Klick zu Ende ist
            let (w, a) = (w.clone(), a.clone());
            gtk::glib::idle_add_local_once(move || w(a));
        });
        g.append(&b);
        b
    }
}

/// Setzt an die Stelle des Knopfes ein Feld für den Namen. Enter oder ein Klick daneben übernimmt, Esc nicht.
fn schreibe(b: &gtk::Button, i: usize, name: &str, schreibt: Rc<Cell<bool>>, benenne: Rc<dyn Fn(usize, String)>) {
    let Some(g) = b.parent().and_downcast::<gtk::Box>() else { return };
    schreibt.set(true);
    let e = gtk::Entry::new();
    e.add_css_class("gruppenname");
    e.set_text(name);
    e.set_max_length(24);
    e.set_width_chars(8);
    e.add_css_class("namensfeld");
    g.insert_child_after(&e, Some(b));
    b.set_visible(false);
    let alt = name.to_string();
    namensfeld(&e, move |neu| {
        if schreibt.replace(false) {
            let (benenne, name) = (benenne.clone(), neu.unwrap_or_else(|| alt.clone()));
            gtk::glib::idle_add_local_once(move || benenne(i, name));
        }
    });
    e.grab_focus();
}

/// Meldet das Ende der Eingabe: den neuen Text bei Enter oder wenn das Feld den Fokus verliert, None bei Esc.
/// Enter nimmt dem Feld auch den Fokus, also kann es zweimal kommen; nur das erste Mal zählt.
pub fn namensfeld(e: &gtk::Entry, fertig: impl Fn(Option<String>) + 'static) {
    let fertig: Rc<dyn Fn(Option<String>)> = Rc::new(fertig);
    let f = fertig.clone();
    e.connect_activate(move |e| f(Some(e.text().to_string())));
    let esc = gtk::EventControllerKey::new();
    esc.set_propagation_phase(gtk::PropagationPhase::Capture);
    let f = fertig.clone();
    esc.connect_key_pressed(move |_, t, _, _| {
        if t == gtk::gdk::Key::Escape {
            f(None);
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    e.add_controller(esc);
    let fokus = gtk::EventControllerFocus::new();
    let e2 = e.downgrade();
    fokus.connect_leave(move |_| fertig(e2.upgrade().map(|e| e.text().to_string())));
    e.add_controller(fokus);
}

fn arten_symbol(a: Option<Kind>) -> &'static str {
    match a {
        None => S_ALLE,
        Some(Kind::Repeater) => S_RELAIS,
        Some(Kind::Link) => S_LINK,
        Some(Kind::Conference) => S_KONF,
        Some(Kind::User) => S_NUTZER,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn st(r: &str) -> Station {
        Station { callsign: r.into(), description: String::new(), busy: false, id: 1, ip: std::net::Ipv4Addr::LOCALHOST }
    }

    #[test]
    fn zaehlen_und_auswaehlen() {
        let v = [st("DB0DEMO-R"), st("DL1DEMO-L"), st("DL2DEMO"), st("OE1DEMO-R"), st("K1DEMO"), st("*TEST*")];
        let z = zaehle(&v);
        assert_eq!(z.welt, [6, 2, 1, 1, 2]);
        assert_eq!(z.europa, [4, 2, 1, 0, 1]);
        assert_eq!(z.von(&Ort::Land("DE".into())), [3, 1, 1, 0, 1]);
        let n = |a: Auswahl| v.iter().filter(|s| a.passt(s)).count();
        assert_eq!(n(Auswahl::Stationen(Ort::Europa, None)), 4);
        assert_eq!(n(Auswahl::Stationen(Ort::Land("DE".into()), Some(Kind::Repeater))), 1);
        assert_eq!(n(Auswahl::Stationen(Ort::Welt, Some(Kind::Conference))), 1);
    }
}
