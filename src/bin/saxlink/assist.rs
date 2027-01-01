// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! QSO-ASSIST: Rufzeichen eingeben, Angaben und Foto von QRZ.com, frühere QSOs, loggen und ins QRZ-Logbuch
//! übertragen. Vorbild ist der QSO-Assistent der CWKey FT-991A Edition (DA6NEL).

use crate::qsolog::{self, Qrz, Qso};
use crate::stil::{klasse, label, senkrecht, text, waagrecht};
use crate::{adif, demo, paises, utc};
use echolink::config::{AssistCfg, Config, Loggen};
use echolink::qrz::{self, Antwort, Auftrag, Dienst, Info};
use gtk::prelude::*;
use gtk::{gdk, glib, pango};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// So viele Vorschläge "auf der Station" haben Platz.
const VORSCHLAEGE: usize = 9;

struct Aktuell {
    ruf: String,
    beginn: i64,
    info: Option<Info>,
    ueber: String,
    node: u32,
    gesichert: bool,
}

#[derive(Default)]
struct Zustand {
    cfg: AssistCfg,
    meins: String,
    band: String,
    modus: String,
    demo: bool,
    dienst: Option<Dienst>,
    qsos: Vec<Qso>,
    aktuell: Option<Aktuell>,
    verbunden: Option<(String, u32)>,
    leute: Vec<(String, bool)>,
    eigener_ort: Option<(f64, f64)>,
    eigener_gefragt: bool,
}

pub struct Assist {
    pub raiz: gtk::Box,
    ruf: gtk::Entry,
    vorschlaege: gtk::FlowBox,
    /// Steht da, wenn es niemanden vorzuschlagen gibt, und die Überschrift davor.
    niemand: gtk::Label,
    l_station: gtk::Label,
    kreuz: gtk::Button,
    /// Name und QTH, wie SAXLINK sie eingetragen hat.
    vorgabe: RefCell<[String; 2]>,
    meldung: gtk::Label,
    karte: gtk::Box,
    foto: gtk::Picture,
    k_ruf: gtk::Label,
    k_name: gtk::Label,
    k_ort: gtk::Label,
    marke: gtk::Label,
    werte: [gtk::Label; 3],
    frueher: gtk::Box,
    formular: gtk::Box,
    beginn: gtk::Label,
    felder: [gtk::Entry; 4],
    notiz: gtk::Entry,
    hoch: gtk::CheckButton,
    knopf: gtk::Button,
    stand: gtk::Label,
    standort: Rc<crate::standort::Standort>,
    leer: gtk::Box,
    letzte: gtk::Box,
    z: RefCell<Zustand>,
    /// Das Logbuch hat sich geändert.
    pub geaendert: Cell<bool>,
}

fn qso_zeile(q: &Qso, mit_ruf: bool) -> gtk::Box {
    let z = waagrecht(14);
    let d = label(&utc(q.beginn, "%d.%m.%Y"), &["klein"]);
    d.set_width_request(76);
    let w = label(if mit_ruf { &q.ruf } else { &q.ueber }, &["mono"]);
    w.set_width_request(104);
    let t = if mit_ruf { [q.name.as_str(), q.qth.as_str()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ") } else { q.notiz.clone() };
    let n = label(&t, &["leise", "klein"]);
    n.set_hexpand(true);
    n.set_ellipsize(pango::EllipsizeMode::End);
    n.set_tooltip_text(Some(&t).filter(|t| !t.is_empty()).map(|t| t.as_str()));
    z.append(&d);
    z.append(&w);
    z.append(&n);
    z
}

fn leere(k: &gtk::Box) {
    while let Some(w) = k.first_child() {
        k.remove(&w);
    }
}

/// Rufzeichen der Gegenstation ohne "-L" und "-R".
fn sauber(t: &str) -> String {
    adif::indicativo(&t.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-')).collect::<String>())
}

pub fn neu(demo: bool) -> Rc<Assist> {
    let raiz = senkrecht(14);
    let k = waagrecht(8);
    let ruf = gtk::Entry::new();
    ruf.set_placeholder_text(Some("RUFZEICHEN"));
    ruf.add_css_class("rufzeichen");
    ruf.set_hexpand(true);
    ruf.set_width_chars(8);
    ruf.set_max_length(14);
    let suchen = gtk::Button::with_label("SUCHEN");
    suchen.add_css_class("an");
    suchen.add_css_class("hoch");
    // das Kreuz liegt rechts im Feld, sobald etwas darin steht
    let kreuz = gtk::Button::new();
    kreuz.set_child(Some(&crate::menue::symbol_gross(crate::menue::S_KREUZ, 18)));
    kreuz.add_css_class("rundknopf");
    kreuz.add_css_class("feld-leeren");
    kreuz.set_halign(gtk::Align::End);
    kreuz.set_valign(gtk::Align::Center);
    kreuz.set_focus_on_click(false);
    kreuz.set_visible(false);
    kreuz.set_tooltip_text(Some("Feld und Ansicht leeren"));
    let feld = gtk::Overlay::new();
    feld.set_child(Some(&ruf));
    feld.add_overlay(&kreuz);
    k.append(&feld);
    k.append(&suchen);
    raiz.append(&k);

    let k = waagrecht(10);
    let l = label("AUF DER STATION", &["ueberschrift"]);
    let l_station = l.clone();
    let niemand = label("niemand", &["leise"]);
    niemand.set_valign(gtk::Align::BaselineFill);
    k.set_size_request(-1, 30);
    let vorschlaege = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).column_spacing(6).row_spacing(6).max_children_per_line(4).min_children_per_line(1).hexpand(true).build();
    k.append(&l);
    k.append(&niemand);
    k.append(&vorschlaege);
    raiz.append(&k);
    let meldung = label("", &["klein", "leise"]);
    meldung.set_wrap(true);
    meldung.set_visible(false);
    raiz.append(&meldung);

    // ── Karte der Gegenstation
    let karte = senkrecht(12);
    karte.add_css_class("karte");
    let k = waagrecht(16);
    let rahmen = gtk::Overlay::new();
    rahmen.add_css_class("foto");
    rahmen.set_size_request(132, 132);
    rahmen.set_valign(gtk::Align::Start);
    rahmen.set_hexpand(false);
    rahmen.set_overflow(gtk::Overflow::Hidden);
    let ohne_foto = waagrecht(0);
    let bild = crate::menue::symbol_gross(crate::menue::S_PERSON, 64);
    bild.set_hexpand(true);
    bild.set_halign(gtk::Align::Center);
    ohne_foto.append(&bild);
    rahmen.set_child(Some(&ohne_foto));
    let foto = gtk::Picture::new();
    foto.set_content_fit(gtk::ContentFit::Cover);
    foto.set_can_shrink(true);
    foto.set_visible(false);
    rahmen.add_overlay(&foto);
    k.append(&rahmen);
    let t = senkrecht(1);
    t.set_hexpand(true);
    let k_ruf = label("", &["mono", "assist-ruf"]);
    k_ruf.set_hexpand(true);
    k_ruf.set_ellipsize(pango::EllipsizeMode::End);
    let seite = gtk::Button::with_label("QRZ.COM ÖFFNEN");
    seite.set_tooltip_text(Some("Die Seite des Rufzeichens im Browser öffnen"));
    seite.set_halign(gtk::Align::Start);
    seite.set_margin_top(8);
    seite.add_css_class("knapp");
    t.append(&k_ruf);
    let k_name = label("", &["assist-name"]);
    let k_ort = label("", &["leise"]);
    for l in [&k_name, &k_ort] {
        l.set_wrap(true);
        l.set_wrap_mode(pango::WrapMode::WordChar);
        t.append(l);
    }
    let marke = label("", &["marke"]);
    marke.set_halign(gtk::Align::Start);
    marke.set_margin_top(6);
    t.append(&marke);
    t.append(&seite);
    k.append(&t);
    karte.append(&k);
    let w = waagrecht(12);
    w.add_css_class("assist-werte");
    w.set_homogeneous(true);
    let werte = ["Locator", "Entfernung", "Richtung"].map(|n| {
        let s = senkrecht(1);
        s.append(&label(n, &["klein", "leise"]));
        let v = label("–", &["mono", "assist-wert"]);
        s.append(&v);
        w.append(&s);
        v
    });
    karte.append(&w);
    raiz.append(&karte);

    let frueher = senkrecht(6);
    crate::stil::rand(&frueher, 0, 15, 0);
    raiz.append(&frueher);

    // ── Loggen
    let formular = senkrecht(10);
    formular.add_css_class("karte");
    let k = waagrecht(8);
    let l = label("QSO LOGGEN", &["ueberschrift"]);
    l.set_hexpand(true);
    let beginn = label("", &["klein", "leise"]);
    beginn.set_ellipsize(pango::EllipsizeMode::End);
    k.append(&l);
    k.append(&beginn);
    formular.append(&k);
    let eintrag = |name: &str, breite: i32| {
        let s = senkrecht(3);
        s.append(&label(name, &["klein", "leise"]));
        let e = gtk::Entry::new();
        e.set_width_chars(breite);
        e.set_max_width_chars(breite.max(6));
        e.set_hexpand(breite > 4);
        s.set_hexpand(breite > 4);
        s.append(&e);
        (s, e)
    };
    let k = waagrecht(10);
    let felder = [("Gesendet", 4), ("Erhalten", 4), ("Name", 7), ("QTH", 7)].map(|(n, b)| {
        let (s, e) = eintrag(n, b);
        k.append(&s);
        e
    });
    formular.append(&k);
    let (s, notiz) = eintrag("Notiz", 20);
    notiz.set_placeholder_text(Some("Erscheint beim nächsten QSO wieder"));
    formular.append(&s);
    let k = waagrecht(10);
    let hoch = gtk::CheckButton::with_label("Auch ins QRZ-Logbuch");
    hoch.set_hexpand(true);
    hoch.set_focus_on_click(false);
    let knopf = gtk::Button::with_label("QSO LOGGEN");
    knopf.add_css_class("an");
    knopf.add_css_class("hoch");
    k.append(&hoch);
    k.append(&knopf);
    formular.append(&k);
    let stand = label("", &["klein", "akzent"]);
    stand.set_wrap(true);
    stand.set_visible(false);
    formular.append(&stand);
    raiz.append(&formular);

    // ── Karte mit dem Standort
    let standort = crate::standort::neu(move |zu| {
        if !demo && let Err(e) = echolink::config::actualiza(|c| c.assist.karte_zu = zu) {
            echolink::log!("map setting not saved: {e:#}");
        }
    });
    raiz.append(&standort.raiz);

    // ── noch kein Rufzeichen
    let leer = senkrecht(16);
    let k = senkrecht(2);
    k.add_css_class("karte");
    k.append(&label("Mit wem sprichst du?", &["assist-name"]));
    let l = label("Tippe das Rufzeichen ein und drücke Enter, oder klicke oben eine Station an.", &["leise"]);
    l.set_wrap(true);
    k.append(&l);
    leer.append(&k);
    let letzte = senkrecht(6);
    crate::stil::rand(&letzte, 0, 15, 0);
    leer.append(&letzte);
    raiz.append(&leer);

    let a = Rc::new(Assist {
        raiz, ruf, vorschlaege, niemand, l_station, kreuz, vorgabe: Default::default(), meldung, karte, foto, k_ruf, k_name, k_ort, marke, werte, frueher, formular, beginn, felder, notiz, hoch, knopf,
        stand, standort, leer, letzte, z: RefCell::new(Zustand { demo, ..Default::default() }), geaendert: Cell::new(true),
    });
    {
        let los = {
            let w = Rc::downgrade(&a);
            move || {
                if let Some(a) = w.upgrade() {
                    let t = a.ruf.text().to_string();
                    if sauber(&t).is_empty() && a.z.borrow().aktuell.is_some() {
                        return a.leere_wunsch();
                    }
                    a.suche(&t);
                    // danach soll die Leertaste wieder senden
                    a.gib_frei();
                }
            }
        };
        let l2 = los.clone();
        a.ruf.connect_activate(move |_| l2());
        suchen.connect_clicked(move |_| los());
        let w = Rc::downgrade(&a);
        a.kreuz.connect_clicked(move |_| {
            if let Some(a) = w.upgrade() {
                a.leere_wunsch();
            }
        });
        let w = Rc::downgrade(&a);
        a.ruf.connect_changed(move |e| {
            if let Some(a) = w.upgrade() {
                a.kreuz.set_visible(!e.text().is_empty());
            }
            if e.text().is_empty() {
                // Wer ein Rufzeichen überschreibt, leert das Feld nur für einen Augenblick
                let w = w.clone();
                glib::idle_add_local_once(move || {
                    if let Some(a) = w.upgrade().filter(|a| a.ruf.text().is_empty() && a.z.borrow().aktuell.is_some()) {
                        a.leere_wunsch();
                    }
                });
            }
            let gross = e.text().to_uppercase();
            if e.text() != gross {
                // erst nach dem Tippen, das Feld ist gerade beschäftigt
                let e = e.clone();
                glib::idle_add_local_once(move || {
                    let gross = e.text().to_uppercase();
                    if e.text() != gross {
                        let p = e.position();
                        e.set_text(&gross);
                        e.set_position(p);
                    }
                });
            }
        });
        let w = Rc::downgrade(&a);
        a.knopf.connect_clicked(move |_| {
            if let Some(a) = w.upgrade() {
                a.logge();
                a.gib_frei();
            }
        });
        let w = Rc::downgrade(&a);
        seite.connect_clicked(move |b| {
            let Some(a) = w.upgrade() else { return };
            let ruf = a.z.borrow().aktuell.as_ref().map(|x| x.ruf.clone());
            if let Some(r) = ruf {
                let f = b.root().and_downcast::<gtk::Window>();
                gtk::UriLauncher::new(&format!("https://www.qrz.com/db/{}", glib::Uri::escape_string(&r, None, false)))
                    .launch(f.as_ref(), None::<&gtk::gio::Cancellable>, |_| {});
            }
        });
    }
    a.zeige();
    a
}

impl Assist {
    fn gib_frei(&self) {
        if let Some(w) = self.raiz.root().and_downcast::<gtk::Window>() {
            gtk::prelude::GtkWindowExt::set_focus(&w, None::<&gtk::Widget>);
        }
    }

    /// Übernimmt die Einstellungen; beim ersten Mal liest er auch das Logbuch und holt offene Übertragungen nach.
    pub fn setze(&self, c: &Config) -> Option<String> {
        let mut fehler = None;
        {
            let mut z = self.z.borrow_mut();
            let z = &mut *z;
            let erstes = z.meins.is_empty();
            z.cfg = c.assist.clone();
            z.meins = c.callsign.clone();
            z.band = c.adif_banda.clone();
            z.modus = c.adif_modo.clone();
            z.eigener_ort = qrz::locator(&c.assist.locator);
            z.eigener_gefragt = z.eigener_ort.is_some();
            if z.demo {
                z.qsos = demo::qsos();
                z.eigener_ort = qrz::locator("JO60PU");
            } else {
                if erstes {
                    match qsolog::lies(&qsolog::pfad()) {
                        Ok(v) => z.qsos = v,
                        Err(e) => fehler = Some(format!("Das QSO-Logbuch ist nicht lesbar: {e:#}")),
                    }
                }
                let d = z.dienst.get_or_insert_with(Dienst::start);
                d.sende(Auftrag::Zugang {
                    nutzer: z.cfg.qrz_nutzer.clone(),
                    passwort: z.cfg.qrz_passwort.clone(),
                    schluessel: z.cfg.qrz_schluessel.clone(),
                });
                if !z.cfg.qrz_schluessel.is_empty() {
                    for q in z.qsos.iter().filter(|q| q.qrz == Qrz::Offen) {
                        d.sende(Auftrag::Hochladen { id: q.id, adif: q.adif(&z.meins, &z.band, &z.modus) });
                    }
                }
            }
            self.standort.klappe(!z.cfg.karte_zu);
            let kann = z.demo || !z.cfg.qrz_schluessel.is_empty();
            self.hoch.set_sensitive(kann);
            self.hoch.set_active(kann && z.cfg.hochladen);
            self.hoch.set_tooltip_text((!kann).then_some("Dafür fehlt der API-Schlüssel (Einstellungen, QSO-Assistent)"));
        }
        self.geaendert.set(true);
        self.zeige();
        fehler
    }

    pub fn qsos(&self) -> Vec<Qso> {
        self.z.borrow().qsos.clone()
    }

    pub fn anzahl(&self) -> usize {
        self.z.borrow().qsos.len()
    }

    pub fn loesche(&self, id: i64) -> Result<(), String> {
        let r = {
            let mut z = self.z.borrow_mut();
            let neu: Vec<Qso> = z.qsos.iter().filter(|q| q.id != id).cloned().collect();
            let r = if z.demo { Ok(()) } else { qsolog::schreibe(&qsolog::pfad(), &neu).map_err(|e| format!("{e:#}")) };
            if r.is_ok() {
                z.qsos = neu;
            }
            r
        };
        self.geaendert.set(true);
        self.zeige();
        r
    }

    /// Steht im Formular etwas, das SAXLINK nicht selbst eingetragen hat?
    fn etwas_eingetragen(&self) -> bool {
        let v = self.vorgabe.borrow();
        let t = |e: &gtk::Entry| e.text().trim().to_string();
        !t(&self.notiz).is_empty() || t(&self.felder[0]) != "59" || t(&self.felder[1]) != "59" || t(&self.felder[2]) != v[0].trim() || t(&self.felder[3]) != v[1].trim()
    }

    /// Kreuz im Feld oder das Rufzeichen von Hand gelöscht: Ansicht leeren. Ginge dabei ein QSO verloren, fragt es vorher.
    pub fn leere_wunsch(self: &Rc<Self>) {
        let offen = {
            let z = self.z.borrow();
            z.aktuell.as_ref().filter(|a| !a.gesichert && z.cfg.loggen != Loggen::Aus).map(|a| (a.ruf.clone(), z.cfg.loggen == Loggen::Automatisch && !a.ueber.is_empty() && echolink::session::parece_indicativo(&a.ruf)))
        };
        let Some((ruf, fenster)) = offen.filter(|(_, auto)| *auto || self.etwas_eingetragen()).map(|(r, _)| r).zip(self.raiz.root().and_downcast::<gtk::ApplicationWindow>()) else {
            return self.leere_alles();
        };
        let (a, b, c, r, r2) = (Rc::downgrade(self), Rc::downgrade(self), Rc::downgrade(self), ruf.clone(), ruf.clone());
        crate::rueckfrage_mit(
            &fenster,
            "QSO NOCH NICHT GELOGGT",
            &ruf,
            "Soll das QSO ins Logbuch, bevor das Feld geleert wird?",
            vec![
                ("VERWERFEN", Box::new(move || {
                    a.upgrade().inspect(|a| a.leere_alles());
                })),
                ("LOGGEN", Box::new(move || {
                    let Some(a) = b.upgrade() else { return };
                    a.logge();
                    // ließ es sich nicht speichern, bleibt alles stehen
                    if a.z.borrow().aktuell.as_ref().is_some_and(|x| x.gesichert) { a.leere_alles() } else { a.ruf.set_text(&r) }
                })),
            ],
            move || {
                c.upgrade().inspect(|c| c.ruf.set_text(&r2));
            },
        );
    }

    fn leere_alles(&self) {
        self.z.borrow_mut().aktuell = None;
        self.suche("");
        self.ruf.grab_focus();
    }

    pub fn suche(&self, eingabe: &str) {
        let ruf = sauber(eingabe);
        self.logge_automatisch();
        {
            let mut z = self.z.borrow_mut();
            let z = &mut *z;
            if ruf.is_empty() {
                z.aktuell = None;
                self.ruf.set_text("");
            } else {
                if self.ruf.text() != ruf {
                    self.ruf.set_text(&ruf);
                }
                let (ueber, node) = z.verbunden.clone().unwrap_or_default();
                z.aktuell = Some(Aktuell { ruf: ruf.clone(), beginn: crate::jetzt_utc(), info: None, ueber, node, gesichert: false });
            }
            self.foto.set_visible(false);
            self.foto.set_paintable(None::<&gdk::Paintable>);
            self.felder[0].set_text("59");
            self.felder[1].set_text("59");
            // Name und QTH vom letzten Mal, QRZ.com ergänzt nur, was fehlt
            let alt = z.qsos.iter().find(|q| q.ruf == ruf);
            self.felder[2].set_text(alt.map_or("", |q| &q.name));
            self.felder[3].set_text(alt.map_or("", |q| &q.qth));
            *self.vorgabe.borrow_mut() = [self.felder[2].text().into(), self.felder[3].text().into()];
            self.notiz.set_text("");
            self.sage(&self.stand, "");
            self.sage(&self.meldung, "");
            if ruf.is_empty() {
            } else if !echolink::session::parece_indicativo(&ruf) && !ruf.contains('/') {
                self.sage(&self.meldung, "Das sieht nicht wie ein Rufzeichen aus.");
            } else if z.demo {
                if let Some(a) = z.aktuell.as_mut() {
                    a.info = demo::info(&ruf);
                }
                if let Some(t) = demo::foto(&ruf) {
                    self.foto.set_paintable(Some(&t));
                    self.foto.set_visible(true);
                }
            } else if !z.cfg.nachschlagen {
            } else if z.cfg.qrz_nutzer.is_empty() || z.cfg.qrz_passwort.is_empty() {
                self.sage(&self.meldung, "Name, QTH und Foto kommen von QRZ.com, sobald du dort angemeldet bist (Einstellungen, QSO-Assistent).");
            } else if let Some(d) = &z.dienst {
                self.sage(&self.meldung, "Suche bei QRZ.com …");
                d.sende(Auftrag::Suche(ruf));
                // einmal der eigene Standort, für Entfernung und Richtung
                if !std::mem::replace(&mut z.eigener_gefragt, true) {
                    d.sende(Auftrag::Suche(z.meins.clone()));
                }
            }
        }
        self.info_in_felder();
        self.zeige();
    }

    fn sage(&self, l: &gtk::Label, t: &str) {
        text(l, t);
        l.set_visible(!t.is_empty());
    }

    fn info_in_felder(&self) {
        let z = self.z.borrow();
        if let Some(i) = z.aktuell.as_ref().and_then(|a| a.info.as_ref()) {
            for (n, (e, t)) in [(&self.felder[2], &i.vorname), (&self.felder[3], &i.qth)].into_iter().enumerate() {
                if e.text().is_empty() {
                    e.set_text(t);
                    self.vorgabe.borrow_mut()[n] = t.to_string();
                }
            }
        }
    }

    fn logge_automatisch(&self) {
        let ja = {
            let z = self.z.borrow();
            z.cfg.loggen == Loggen::Automatisch && z.aktuell.as_ref().is_some_and(|a| !a.gesichert && !a.ueber.is_empty() && echolink::session::parece_indicativo(&a.ruf))
        };
        if ja {
            self.logge();
        }
    }

    fn logge(&self) {
        let meldung = {
            let mut z = self.z.borrow_mut();
            let z = &mut *z;
            let Some(a) = z.aktuell.as_mut().filter(|a| !a.gesichert) else { return };
            let t = |e: &gtk::Entry| e.text().trim().to_string();
            let hoch = self.hoch.is_active() && self.hoch.is_sensitive();
            let q = Qso {
                id: glib::real_time(),
                ruf: a.ruf.clone(),
                beginn: a.beginn,
                ende: crate::jetzt_utc(),
                gesendet: t(&self.felder[0]),
                erhalten: t(&self.felder[1]),
                name: t(&self.felder[2]),
                qth: t(&self.felder[3]),
                locator: a.info.as_ref().map(|i| i.locator.to_uppercase()).unwrap_or_default(),
                notiz: t(&self.notiz),
                ueber: a.ueber.clone(),
                node: a.node,
                qrz: if hoch { Qrz::Offen } else { Qrz::Nein },
            };
            let adif = q.adif(&z.meins, &z.band, &z.modus);
            let id = q.id;
            let mut neu = z.qsos.clone();
            neu.insert(0, q);
            match if z.demo { Ok(()) } else { qsolog::schreibe(&qsolog::pfad(), &neu) } {
                Err(e) => format!("Das QSO ließ sich nicht speichern: {e:#}"),
                Ok(()) => {
                    a.gesichert = true;
                    z.qsos = neu;
                    match (&z.dienst, hoch) {
                        (Some(d), true) => {
                            d.sende(Auftrag::Hochladen { id, adif });
                            "Gespeichert. Übertragung zu QRZ.com läuft …".into()
                        }
                        (None, true) => "Gespeichert und zu QRZ.com übertragen.".into(),
                        _ => "Im Logbuch gespeichert.".into(),
                    }
                }
            }
        };
        self.sage(&self.stand, &meldung);
        self.geaendert.set(true);
        self.zeige();
    }

    /// Alle 40 ms: die Verbindung, wer dort ist, und die Antworten von QRZ.com. Gibt einen Hinweis zurück.
    pub fn schritt(&self, verbunden: Option<(String, u32)>, leute: Vec<(String, bool)>) -> Option<String> {
        let mut hinweis = None;
        let wechsel = self.z.borrow().verbunden != verbunden;
        if wechsel {
            if self.z.borrow().verbunden.is_some() {
                self.logge_automatisch();
            }
            let uebernimm = {
                let mut z = self.z.borrow_mut();
                let z = &mut *z;
                z.verbunden = verbunden.clone();
                // erst das Rufzeichen eingetippt, dann verbunden: das QSO läuft trotzdem über diese Station
                if let (Some(a), Some((r, n))) = (z.aktuell.as_mut().filter(|a| a.ueber.is_empty() && !a.gesichert), &verbunden) {
                    (a.ueber, a.node) = (r.clone(), *n);
                }
                z.cfg.ruf_uebernehmen
            };
            if let Some((r, _)) = verbunden.filter(|(r, _)| uebernimm && !r.starts_with('*') && !r.ends_with("-R") && !r.ends_with("-L")) {
                self.suche(&r);
            }
            self.zeige();
        }
        if self.z.borrow().leute != leute {
            self.z.borrow_mut().leute = leute;
            self.zeige_leute();
        }
        loop {
            let Some(a) = self.z.borrow().dienst.as_ref().and_then(|d| d.antwort()) else { break };
            match a {
                Antwort::Info(ruf, r) => {
                    {
                        let mut z = self.z.borrow_mut();
                        let z = &mut *z;
                        if ruf == z.meins && z.eigener_ort.is_none() {
                            z.eigener_ort = r.as_ref().ok().and_then(|i| i.as_ref()).and_then(|i| qrz::locator(&i.locator).or(i.ort));
                        }
                        if let Some(a) = z.aktuell.as_mut().filter(|a| a.ruf == ruf) {
                            match r {
                                Ok(Some(i)) => {
                                    a.info = Some(i);
                                    self.sage(&self.meldung, "");
                                }
                                Ok(None) => self.sage(&self.meldung, "QRZ.com kennt dieses Rufzeichen nicht. Loggen kannst du trotzdem."),
                                Err(e) => self.sage(&self.meldung, &e),
                            }
                        }
                    }
                    self.info_in_felder();
                    self.zeige();
                }
                Antwort::Foto(ruf, b) => {
                    if self.z.borrow().aktuell.as_ref().is_some_and(|a| a.ruf == ruf) {
                        match gdk::Texture::from_bytes(&glib::Bytes::from_owned(b)) {
                            Ok(t) => {
                                self.foto.set_paintable(Some(&t));
                                self.foto.set_visible(true);
                            }
                            Err(e) => echolink::log!("qrz: photo not readable: {e}"),
                        }
                    }
                }
                Antwort::Hochgeladen(id, r) => {
                    let (neuestes, ruf) = {
                        let mut z = self.z.borrow_mut();
                        let z = &mut *z;
                        if r.is_ok() {
                            if let Some(q) = z.qsos.iter_mut().find(|q| q.id == id) {
                                q.qrz = Qrz::Fertig;
                            }
                            if let Err(e) = qsolog::schreibe(&qsolog::pfad(), &z.qsos) {
                                echolink::log!("qso log not saved: {e:#}");
                            }
                        }
                        let ruf = z.qsos.iter().find(|q| q.id == id).map(|q| q.ruf.clone()).unwrap_or_default();
                        (z.qsos.first().is_some_and(|q| q.id == id) && self.stand.is_visible(), ruf)
                    };
                    let t = match r {
                        Ok(()) => format!("{ruf}: im Logbuch gespeichert und zu QRZ.com übertragen."),
                        Err(e) => format!("{ruf}: im Logbuch gespeichert, aber nicht bei QRZ.com. {e} Beim nächsten Start versucht SaxLink es erneut."),
                    };
                    if neuestes { self.sage(&self.stand, &t) } else { hinweis = Some(t) }
                    self.geaendert.set(true);
                }
            }
        }
        hinweis
    }

    fn zeige_leute(&self) {
        while let Some(w) = self.vorschlaege.first_child() {
            self.vorschlaege.remove(&w);
        }
        let z = self.z.borrow();
        let ich = sauber(&z.meins);
        let mut schon: Vec<String> = Vec::new();
        for (r, spricht) in &z.leute {
            let r = sauber(r);
            if r.is_empty() || r == ich || schon.contains(&r) || schon.len() == VORSCHLAEGE {
                continue;
            }
            let b = gtk::Button::with_label(&if *spricht { format!("{r} spricht") } else { r.clone() });
            b.add_css_class("vorschlag");
            b.set_focus_on_click(false);
            b.set_halign(gtk::Align::Start);
            klasse(&b, "gewaehlt", z.aktuell.as_ref().is_some_and(|a| a.ruf == r));
            // der Knopf schreibt nur ins Feld und löst dort die Suche aus
            let (e, r2) = (self.ruf.clone(), r.clone());
            b.connect_clicked(move |_| {
                e.set_text(&r2);
                e.emit_activate();
            });
            self.vorschlaege.insert(&b, -1);
            schon.push(r);
        }
        // Steht nur Text daneben, teilen sich beide die Schriftlinie; neben Knöpfen zählt die erste Reihe
        let leer = schon.is_empty();
        text(&self.niemand, if z.verbunden.is_some() { "keine Angaben" } else { "niemand" });
        self.niemand.set_visible(leer);
        self.vorschlaege.set_visible(!leer);
        self.l_station.set_valign(if leer { gtk::Align::BaselineFill } else { gtk::Align::Start });
        self.l_station.set_margin_top(if leer { 0 } else { 8 });
    }

    fn zeige(&self) {
        self.zeige_leute();
        let z = self.z.borrow();
        let da = z.aktuell.is_some();
        self.karte.set_visible(da);
        self.leer.set_visible(!da);
        self.formular.set_visible(da && z.cfg.loggen != Loggen::Aus);
        leere(&self.frueher);
        leere(&self.letzte);
        let Some(a) = &z.aktuell else {
            self.frueher.set_visible(false);
            self.standort.zeige("", None, None);
            if !z.qsos.is_empty() {
                self.letzte.append(&label("LETZTE QSOS", &["ueberschrift"]));
                z.qsos.iter().take(6).for_each(|q| self.letzte.append(&qso_zeile(q, true)));
            }
            return;
        };
        text(&self.k_ruf, &a.ruf);
        let land = paises::codigo(&a.ruf).and_then(paises::nome).unwrap_or("");
        let (name, qth) = a.info.as_ref().map(|i| (i.name.as_str(), i.qth.as_str())).unwrap_or(("", ""));
        text(&self.k_name, name);
        self.k_name.set_visible(!name.is_empty());
        text(&self.k_ort, &[qth, land].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", "));
        // das eben geloggte QSO zählt nicht als früheres
        let alte: Vec<&Qso> = z.qsos.iter().filter(|q| q.ruf == a.ruf && !(a.gesichert && q.beginn == a.beginn)).collect();
        text(&self.marke, &if alte.is_empty() { "Erstes QSO".to_string() } else { format!("Schon {}-mal gesprochen", alte.len()) });
        klasse(&self.marke, "erstes", alte.is_empty());
        let ort = a.info.as_ref().and_then(|i| qrz::locator(&i.locator).or(i.ort));
        let weg = z.eigener_ort.zip(ort).map(|(v, n)| qrz::weg(v, n));
        self.standort.zeige(&a.ruf, ort, z.eigener_ort);
        text(&self.werte[0], a.info.as_ref().map(|i| i.locator.as_str()).filter(|l| !l.is_empty()).unwrap_or("–"));
        text(&self.werte[1], &weg.map_or("–".into(), |(km, _)| format!("{} km", crate::tausender(km.round() as usize))));
        text(&self.werte[2], &weg.map_or("–".into(), |(_, r)| format!("{:.0}°", r)));
        self.frueher.set_visible(!alte.is_empty());
        if !alte.is_empty() {
            self.frueher.append(&label("FRÜHERE QSOS", &["ueberschrift"]));
            alte.iter().take(4).for_each(|q| self.frueher.append(&qso_zeile(q, false)));
        }
        let ueber = if a.ueber.is_empty() { "ohne Verbindung".to_string() } else { format!("über {}", a.ueber) };
        text(&self.beginn, &format!("Beginn {} UTC, {ueber}", utc(a.beginn, "%H:%M")));
        self.knopf.set_label(if a.gesichert { "GELOGGT" } else { "QSO LOGGEN" });
        self.knopf.set_sensitive(!a.gesichert);
    }

    pub fn beende(&self) {
        self.logge_automatisch();
    }
}

/// Rufzeichen aus den Angaben der Gegenstation: je Zeile das erste Wort, wenn es wie ein Rufzeichen aussieht.
pub fn rufzeichen(info: &str) -> Vec<(String, bool)> {
    let mut v: Vec<(String, bool)> = Vec::new();
    for z in info.lines() {
        let spricht = z.trim_start().starts_with("->");
        let w = z.trim_start().trim_start_matches("->").split_whitespace().next().unwrap_or("").trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let r = w.to_uppercase();
        if !r.ends_with("-R") && echolink::session::parece_indicativo(&r) && paises::codigo(&r).is_some() && !v.iter().any(|(x, _)| *x == r) {
            v.push((r, spricht));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rufzeichen_aus_dem_infotext() {
        let v = rufzeichen("SvxLink v1.8\nWillkommen in Freiberg\nDB0DEMO-R\n->DL2DEMO  Peter\nDL1DEMO-L Sabine\n(OE1DEMO)\nDL2DEMO\n");
        assert_eq!(v, vec![("DL2DEMO".into(), true), ("DL1DEMO-L".into(), false), ("OE1DEMO".into(), false)]);
    }

    #[test]
    fn eingabe_wird_gesaeubert() {
        assert_eq!((sauber(" dl2demo-l "), sauber("*x*"), sauber("oe/dl1demo")), ("DL2DEMO".into(), "X".into(), "OE/DL1DEMO".into()));
    }
}
