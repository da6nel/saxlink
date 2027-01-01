// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Favoriten in vier eigenen Gruppen: Sternmenü, Ziehen mit der Maus, Reihenfolge und Überschriften in der Liste.
//! Das Ziehen ist selbst gebaut, damit es auf allen Systemen gleich aussieht und nur innerhalb des Fensters gilt.

use crate::menue::{self, Auswahl};
use crate::stil::{klasse, label, senkrecht, waagrecht};
use crate::{App, objekt};
use echolink::config::GRUPPEN_MAX;
use echolink::directory::Station;
use gtk::prelude::*;
use gtk::{gdk, glib, graphene};
use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Erst ab diesem Weg gilt es als Ziehen, sonst ist es ein Klick.
const SCHWELLE: f64 = 7.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Ziel {
    /// Eine Gruppe im Menü oder eine Überschrift in der Liste; None: ohne Gruppe.
    Gruppe(Option<usize>),
    /// Vor (true) oder hinter eine andere Station.
    Neben(String, bool),
}

pub struct Zug {
    ruf: String,
    start: (f64, f64),
    geist: Option<gtk::Box>,
    ziel: Option<Ziel>,
    markiert: Vec<gtk::Widget>,
}

/// Sechs Punkte: hier lässt sich die Zeile anfassen.
pub fn griff() -> gtk::DrawingArea {
    let d = gtk::DrawingArea::new();
    d.add_css_class("griff");
    d.set_content_width(10);
    d.set_content_height(16);
    d.set_valign(gtk::Align::Center);
    d.set_draw_func(|d, c, _, _| {
        let f = d.color();
        c.set_source_rgba(f.red() as f64, f.green() as f64, f.blue() as f64, f.alpha() as f64);
        for (x, y) in [(2.5, 3.0), (7.5, 3.0), (2.5, 8.0), (7.5, 8.0), (2.5, 13.0), (7.5, 13.0)] {
            c.arc(x, y, 1.4, 0.0, std::f64::consts::TAU);
            let _ = c.fill();
        }
    });
    d
}

/// Das nächste Widget nach oben, auf das die Bedingung passt.
fn hinauf(w: Option<gtk::Widget>, passt: impl Fn(&gtk::Widget) -> bool) -> Option<gtk::Widget> {
    let mut w = w;
    while let Some(x) = w {
        if passt(&x) {
            return Some(x);
        }
        w = x.parent();
    }
    None
}

/// Die Überschriften in der Liste: der Name der Gruppe und wie viele Stationen darin sind.
pub fn kopf_fabrik(app: Weak<App>) -> gtk::SignalListItemFactory {
    let f = gtk::SignalListItemFactory::new();
    f.connect_setup(|_, h| {
        let h = h.downcast_ref::<gtk::ListHeader>().unwrap();
        let k = waagrecht(7);
        k.add_css_class("gruppenkopf");
        k.append(&label("", &["ueberschrift"]));
        k.append(&label("", &["gruppenzahl"]));
        let strich = waagrecht(0);
        strich.add_css_class("gruppenstrich");
        strich.set_hexpand(true);
        strich.set_valign(gtk::Align::Center);
        k.append(&strich);
        h.set_child(Some(&k));
        h.connect_n_items_notify(|h| {
            if let Some(l) = h.child().and_then(|k| k.first_child()).and_then(|l| l.next_sibling()).and_downcast::<gtk::Label>() {
                l.set_text(&h.n_items().to_string());
            }
        });
    });
    f.connect_bind(move |_, h| {
        let h = h.downcast_ref::<gtk::ListHeader>().unwrap();
        let (Some(st), Some(k)) = (h.item().and_then(|o| objekt::<Station>(&o)), h.child()) else { return };
        let Some(app) = app.upgrade() else { return };
        let Ok(z) = app.z.try_borrow() else { return };
        let Some(s) = z.sitzung.as_ref() else { return };
        let g = s.cfg.gruppe_von(&st.callsign);
        let name = g.map_or("OHNE GRUPPE".to_string(), |i| s.cfg.gruppenname(i).to_uppercase());
        k.set_widget_name(&g.map_or("ohne".to_string(), |i| i.to_string()));
        klasse(&k, "erster", h.start() == 0);
        let l = k.first_child().and_downcast::<gtk::Label>().unwrap();
        crate::text(&l, &name);
        l.next_sibling().and_downcast::<gtk::Label>().unwrap().set_text(&h.n_items().to_string());
    });
    f
}

impl App {
    /// Zeigt die Liste gerade Favoriten, alle oder eine Gruppe?
    pub fn in_favoriten(&self) -> bool {
        self.z.try_borrow().is_ok_and(|z| matches!(z.auswahl, Auswahl::Favoriten | Auswahl::Gruppe(_)))
    }

    fn rang(&self, o: &glib::Object) -> (usize, usize) {
        let ende = (GRUPPEN_MAX, usize::MAX);
        let (Some(st), Ok(z)) = (objekt::<Station>(o), self.z.try_borrow()) else { return ende };
        let Some(c) = z.sitzung.as_ref().map(|s| &s.cfg) else { return ende };
        (c.gruppe_von(&st.callsign).unwrap_or(GRUPPEN_MAX), c.favorites.iter().position(|f| f.eq_ignore_ascii_case(&st.callsign)).unwrap_or(usize::MAX))
    }

    /// In den Favoriten gilt die eigene Reihenfolge, bei allen zusammen mit einer Überschrift je Gruppe.
    pub fn ordne_liste(self: &Rc<Self>) {
        let (fav, alle) = {
            let z = self.z.borrow();
            let gruppiert = z.sitzung.as_ref().is_some_and(|s| s.cfg.gruppen.iter().any(|g| !g.rufe.is_empty()));
            (matches!(z.auswahl, Auswahl::Favoriten | Auswahl::Gruppe(_)), z.auswahl == Auswahl::Favoriten && gruppiert)
        };
        let sorter = |nach: fn((usize, usize), (usize, usize)) -> std::cmp::Ordering| {
            let a = Rc::downgrade(self);
            gtk::CustomSorter::new(move |x, y| match a.upgrade() {
                Some(a) => nach(a.rang(x), a.rang(y)).into(),
                None => gtk::Ordering::Equal,
            })
        };
        // ohne Überschriften bleibt die Liste ein Stück
        self.sortiert.set_section_sorter(alle.then(|| sorter(|a, b| a.0.cmp(&b.0))).as_ref());
        self.sortiert.set_sorter(fav.then(|| sorter(|a, b| a.cmp(&b))).as_ref());
        self.lv.set_header_factory(alle.then(|| kopf_fabrik(Rc::downgrade(self))).as_ref());
    }

    fn aendere_gruppen(self: &Rc<Self>, wie: impl Fn(&mut echolink::config::Config)) {
        self.merke(wie);
        self.fuelle_liste();
        self.ordne_liste();
    }

    pub fn setze_gruppe(self: &Rc<Self>, ruf: &str, g: Option<usize>) {
        self.aendere_gruppen(|c| c.setze_gruppe(ruf, g));
    }

    pub fn benenne_gruppe(self: &Rc<Self>, i: usize, name: &str) {
        self.aendere_gruppen(|c| c.benenne_gruppe(i, name));
        self.fokus_weg();
    }

    /// Ist ein Feld oder ein kleines Menü weg, gibt GTK den Fokus dem nächsten Knopf, und die Eingabetaste löst ihn aus.
    fn fokus_weg(&self) {
        let f = self.fenster.downgrade();
        glib::timeout_add_local_once(std::time::Duration::from_millis(80), move || {
            use gtk::prelude::GtkWindowExt;
            if let Some(f) = f.upgrade() && GtkWindowExt::focus(&f).is_some_and(|w| w.is::<gtk::Button>()) {
                GtkWindowExt::set_focus(&f, None::<&gtk::Widget>);
            }
        });
    }

    /// "+ Neue Gruppe" im Menü: anlegen, öffnen und gleich benennen.
    pub fn neue_gruppe(self: &Rc<Self>) {
        let neu = std::cell::Cell::new(None);
        self.merke(|c| neu.set(c.neue_gruppe()));
        if let Some(i) = self.z.borrow().sitzung.as_ref().map(|s| s.cfg.gruppenzahl() - 1).filter(|_| neu.get().is_some()) {
            let a = Rc::downgrade(self);
            glib::idle_add_local_once(move || {
                if let Some(a) = a.upgrade() {
                    a.waehle(Auswahl::Gruppe(i));
                    a.menue.umbenennen(i);
                }
            });
        }
    }

    /// Löscht eine Gruppe; liegen Stationen darin, fragt es vorher.
    pub fn loesche_gruppe(self: &Rc<Self>, i: usize) {
        let (name, n) = {
            let z = self.z.borrow();
            let Some(s) = z.sitzung.as_ref() else { return };
            (s.cfg.gruppenname(i), s.cfg.gruppen.get(i).map_or(0, |g| g.rufe.len()))
        };
        let a = Rc::downgrade(self);
        let weg = move || {
            let Some(a) = a.upgrade() else { return };
            a.merke(|c| c.loesche_gruppe(i));
            let neu = match &a.z.borrow().auswahl {
                Auswahl::Gruppe(j) if *j == i => Auswahl::Favoriten,
                Auswahl::Gruppe(j) if *j > i => Auswahl::Gruppe(j - 1),
                x => x.clone(),
            };
            if neu != a.z.borrow().auswahl {
                a.waehle(neu);
            }
            a.fuelle_liste();
            a.ordne_liste();
        };
        if n == 0 {
            return weg();
        }
        let inhalt = if n == 1 { "Die Station darin bleibt ein Favorit und steht danach unter OHNE GRUPPE.".to_string() } else { format!("Die {n} Stationen darin bleiben Favoriten und stehen danach unter OHNE GRUPPE.") };
        crate::rueckfrage(&self.fenster, "GRUPPE LÖSCHEN?", &name, &inhalt, "LÖSCHEN", weg);
    }

    /// Ein kleines Menü an einem Knopf, mit allem am Fenster: Liste und Menü bauen sich immer wieder neu.
    fn aufklapper(self: &Rc<Self>, an: &gtk::Button, rechts: bool) -> Option<(gtk::Popover, gtk::Box)> {
        let ort = an.compute_bounds(&self.ganz)?;
        let p = gtk::Popover::new();
        p.add_css_class("sternmenue");
        p.set_has_arrow(false);
        p.set_parent(&self.ganz);
        p.set_position(gtk::PositionType::Bottom);
        p.set_halign(if rechts { gtk::Align::End } else { gtk::Align::Start });
        let links = if rechts { 0 } else { 60 };
        p.set_pointing_to(Some(&gdk::Rectangle::new(ort.x() as i32 + links, ort.y() as i32, ort.width() as i32 - links, ort.height() as i32)));
        let m = senkrecht(0);
        p.set_child(Some(&m));
        let a = Rc::downgrade(self);
        p.connect_closed(move |p| {
            let (p, a) = (p.clone(), a.clone());
            glib::idle_add_local_once(move || {
                p.unparent();
                a.upgrade().inspect(|a| a.fokus_weg());
            });
        });
        Some((p, m))
    }

    /// Rechtsklick auf eine Gruppe im Menü.
    pub fn gruppenmenue(self: &Rc<Self>, i: usize, an: &gtk::Button) {
        let Some((p, m)) = self.aufklapper(an, false) else { return };
        m.set_width_request(170);
        for (t, loeschen) in [("Umbenennen", false), ("Gruppe löschen", true)] {
            let b = gtk::Button::new();
            b.set_child(Some(&label(t, &[])));
            klasse(&b, "entfernen", loeschen);
            let (a, p) = (Rc::downgrade(self), p.downgrade());
            b.connect_clicked(move |_| {
                p.upgrade().inspect(|p| p.popdown());
                let a = a.clone();
                // erst wenn das Menü zu ist, sonst nimmt es dem Namensfeld den Fokus
                glib::timeout_add_local_once(std::time::Duration::from_millis(60), move || {
                    if let Some(a) = a.upgrade() {
                        if loeschen { a.loesche_gruppe(i) } else { a.menue.umbenennen(i) }
                    }
                });
            });
            m.append(&b);
        }
        p.popup();
    }

    /// Stift neben der Überschrift: Der Name wird dort zum Feld.
    pub fn benenne_oben(&self) {
        let Auswahl::Gruppe(i) = self.z.borrow().auswahl else { return };
        let Some(name) = self.z.borrow().sitzung.as_ref().map(|s| s.cfg.gruppenname(i)) else { return };
        self.titel_feld.set_text(&name);
        self.titel_gruppe.set(Some(i));
        self.titel.set_visible(false);
        self.b_stift.set_visible(false);
        self.titel_feld.set_visible(true);
        self.titel_feld.grab_focus();
    }

    pub fn benannt_oben(self: &Rc<Self>, neu: Option<String>) {
        let Some(i) = self.titel_gruppe.take() else { return };
        self.titel_feld.set_visible(false);
        self.titel.set_visible(true);
        self.b_stift.set_visible(true);
        if let Some(n) = neu {
            let a = Rc::downgrade(self);
            glib::idle_add_local_once(move || {
                if let Some(a) = a.upgrade() {
                    a.benenne_gruppe(i, &n);
                }
            });
        }
    }

    /// Ein Klick neben ein offenes Namensfeld übernimmt den Namen. Die meisten Knöpfe nehmen dem Feld den Fokus nicht selbst.
    pub fn klick_daneben(&self, x: f64, y: f64) {
        use gtk::prelude::GtkWindowExt;
        let feld = |w: Option<gtk::Widget>| hinauf(w, |w| w.has_css_class("namensfeld"));
        let Some(f) = feld(GtkWindowExt::focus(&self.fenster)) else { return };
        if feld(self.fenster.pick(x, y, gtk::PickFlags::DEFAULT)).is_none_or(|g| g != f) {
            GtkWindowExt::set_focus(&self.fenster, None::<&gtk::Widget>);
        }
    }

    /// Klick auf den Stern eines Favoriten: in welche Gruppe?
    pub fn sternmenue(self: &Rc<Self>, stern: &gtk::Button, ruf: &str) {
        let (namen, hier) = {
            let z = self.z.borrow();
            let Some(s) = z.sitzung.as_ref() else { return };
            ((0..s.cfg.gruppenzahl()).map(|i| s.cfg.gruppenname(i)).collect::<Vec<_>>(), s.cfg.gruppe_von(ruf))
        };
        let Some((p, m)) = self.aufklapper(stern, true) else { return };
        m.set_width_request(200);
        for (i, name) in namen.iter().enumerate() {
            let k = waagrecht(9);
            k.append(&menue::symbol_gross(menue::S_ORDNER, 18));
            let l = label(name, &[]);
            l.set_hexpand(true);
            k.append(&l);
            if hier == Some(i) {
                k.append(&label("✓", &[]));
            }
            let b = gtk::Button::new();
            b.set_child(Some(&k));
            klasse(&b, "gewaehlt", hier == Some(i));
            let (a, p, ruf) = (Rc::downgrade(self), p.downgrade(), ruf.to_string());
            b.connect_clicked(move |_| {
                p.upgrade().inspect(|p| p.popdown());
                if let Some(a) = a.upgrade() {
                    // noch ein Klick auf die gewählte Gruppe nimmt die Station wieder heraus
                    a.setze_gruppe(&ruf, (hier != Some(i)).then_some(i));
                }
            });
            m.append(&b);
        }
        m.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        let b = gtk::Button::new();
        b.set_child(Some(&label("Aus Favoriten entfernen", &[])));
        b.add_css_class("entfernen");
        let (a, p2, ruf) = (Rc::downgrade(self), p.downgrade(), ruf.to_string());
        b.connect_clicked(move |_| {
            p2.upgrade().inspect(|p| p.popdown());
            if let Some(a) = a.upgrade() {
                a.favorit(&ruf);
            }
        });
        m.append(&b);
        p.popup();
    }

    /// Die Station in der Zeile unter dem Punkt, mit der Zeile selbst.
    fn zeile_bei(&self, x: f64, y: f64) -> Option<gtk::Widget> {
        hinauf(self.lv.pick(x, y, gtk::PickFlags::DEFAULT), |w| w.has_css_class("station"))
    }

    pub fn zug_beginnt(&self, x: f64, y: f64) -> bool {
        let auf_knopf = hinauf(self.lv.pick(x, y, gtk::PickFlags::DEFAULT), |w| w.is::<gtk::Button>() || w.has_css_class("station")).is_none_or(|w| w.is::<gtk::Button>());
        let Some(k) = self.zeile_bei(x, y).filter(|_| !auf_knopf) else { return false };
        *self.zug.borrow_mut() = Some(Zug { ruf: k.widget_name().to_string(), start: (x, y), geist: None, ziel: None, markiert: Vec::new() });
        true
    }

    /// true, sobald es wirklich ein Ziehen ist.
    pub fn zug_bewegt(&self, dx: f64, dy: f64) -> bool {
        let mut zug = self.zug.borrow_mut();
        let Some(zug) = zug.as_mut() else { return false };
        if zug.geist.is_none() && dx.hypot(dy) < SCHWELLE {
            return false;
        }
        let (x, y) = (zug.start.0 + dx, zug.start.1 + dy);
        let Some(p) = self.lv.compute_point(&self.ganz, &graphene::Point::new(x as f32, y as f32)) else { return false };
        let geist = zug.geist.get_or_insert_with(|| {
            let g = waagrecht(9);
            g.add_css_class("geist");
            g.set_can_target(false);
            g.set_halign(gtk::Align::Start);
            g.set_valign(gtk::Align::Start);
            g.set_width_request(220);
            g.append(&griff());
            let t = senkrecht(0);
            t.append(&label(&zug.ruf, &["ruf"]));
            let ort = self.z.borrow().sitzung.as_ref().and_then(|s| s.find(&zug.ruf)).map(|s| crate::belegung(&s.description).0).unwrap_or_default();
            if !ort.is_empty() {
                let l = label(&ort, &["klein", "leise"]);
                l.set_ellipsize(gtk::pango::EllipsizeMode::End);
                l.set_max_width_chars(24);
                t.append(&l);
            }
            g.append(&t);
            self.ganz.add_overlay(&g);
            self.ganz.set_cursor_from_name(Some("grabbing"));
            g
        });
        geist.set_margin_start((p.x() as i32 + 12).max(0));
        geist.set_margin_top((p.y() as i32 + 8).max(0));
        for w in zug.markiert.drain(..) {
            for k in ["ziel", "davor", "danach"] {
                w.remove_css_class(k);
            }
        }
        zug.ziel = None;
        let drin = |w: &gtk::Widget| w.is_mapped() && w.compute_bounds(&self.ganz).is_some_and(|b| b.contains_point(&p));
        if drin(self.menue.raiz.upcast_ref()) {
            if let Some((g, b)) = self.menue.ziele.borrow().iter().find(|(_, b)| drin(b.upcast_ref())) {
                b.add_css_class("ziel");
                zug.markiert.push(b.clone().upcast());
                zug.ziel = Some(Ziel::Gruppe(*g));
            }
        } else if self.in_favoriten() && drin(self.lv.upcast_ref()) {
            if let Some(k) = self.zeile_bei(x, y) {
                let davor = self.lv.compute_point(&k, &graphene::Point::new(x as f32, y as f32)).is_some_and(|q| q.y() < k.height() as f32 / 2.0);
                let ruf = k.widget_name().to_string();
                if !ruf.eq_ignore_ascii_case(&zug.ruf) {
                    k.add_css_class(if davor { "davor" } else { "danach" });
                    zug.markiert.push(k);
                    zug.ziel = Some(Ziel::Neben(ruf, davor));
                }
            } else if let Some(k) = hinauf(self.lv.pick(x, y, gtk::PickFlags::DEFAULT), |w| w.has_css_class("gruppenkopf")) {
                k.add_css_class("ziel");
                zug.ziel = Some(Ziel::Gruppe(k.widget_name().parse().ok()));
                zug.markiert.push(k);
            }
        }
        true
    }

    /// Loslassen (gilt) oder Abbruch.
    pub fn zug_endet(self: &Rc<Self>, gilt: bool) {
        let Some(zug) = self.zug.borrow_mut().take() else { return };
        for w in &zug.markiert {
            for k in ["ziel", "davor", "danach"] {
                w.remove_css_class(k);
            }
        }
        let Some(g) = zug.geist else { return };
        self.ganz.remove_overlay(&g);
        self.ganz.set_cursor_from_name(None);
        match zug.ziel.filter(|_| gilt) {
            Some(Ziel::Gruppe(g)) => self.setze_gruppe(&zug.ruf, g),
            Some(Ziel::Neben(r, davor)) => self.aendere_gruppen(|c| c.schiebe_favorit(&zug.ruf, &r, davor)),
            None => {}
        }
    }
}

pub type ZugFeld = RefCell<Option<Zug>>;
