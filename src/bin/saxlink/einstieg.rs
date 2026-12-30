// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Der geführte Einstieg: Zugang vorhanden oder neu bei EchoLink? Neue Nutzer melden ihr Rufzeichen an, weisen auf
//! der Seite von EchoLink ihre Lizenz nach und warten; SaxLink merkt an der vollen Stationsliste, dass das Rufzeichen
//! freigeschaltet ist, und bietet den Tontest an.

use crate::App;
use crate::stil::{klasse, label, rand, senkrecht, text, waagrecht};
use echolink::config;
use gtk::prelude::*;
use gtk::{gdk, glib, pango};
use std::cell::Cell;
use std::rc::Rc;

pub const NACHWEIS: &str = "https://www.echolink.org/validation/";
/// Kürzer ist die Liste nur, solange EchoLink das Rufzeichen nicht freigeschaltet hat.
pub const VOLLE_LISTE: usize = 100;

pub struct Einstieg {
    pub fenster: gtk::Window,
    stapel: gtk::Stack,
    punkte: gtk::Box,
    seite: Cell<usize>,
    wart_ruf: gtk::Label,
    wart_stand: gtk::Label,
}

/// Prüft die Angaben für ein neues Rufzeichen; Err sagt, was fehlt.
pub fn pruefe(ruf: &str, email: &str, name: &str, ort: &str, passwort: &str, noch_einmal: &str) -> Result<(), &'static str> {
    if !echolink::session::parece_indicativo(ruf) || ruf.contains(['*', '-', '/']) {
        return Err("Das Rufzeichen stimmt so nicht. Trage es ohne Zusätze wie -L oder /P ein.");
    }
    let gut = email.is_ascii() && email.len() <= 80 && !email.contains(|c: char| c.is_whitespace() || c.is_control());
    if !gut || !email.split_once('@').is_some_and(|(a, b)| !a.is_empty() && !b.contains('@') && b.split('.').count() > 1 && b.split('.').all(|t| !t.is_empty())) {
        return Err("Die E-Mail-Adresse stimmt so nicht.");
    }
    if name.is_empty() || ort.is_empty() {
        return Err("Trage noch Vorname und Ort ein.");
    }
    if passwort.chars().count() < 8 {
        return Err("Das Passwort braucht mindestens 8 Zeichen.");
    }
    // der senkrechte Strich trennt bei der Anmeldung das Passwort ab
    if passwort.len() > 32 || !passwort.chars().all(|c| c.is_ascii_graphic() && c != '|') {
        return Err("Nimm für das Passwort höchstens 32 Buchstaben, Ziffern und einfache Zeichen, ohne Umlaute und Leerzeichen.");
    }
    if passwort != noch_einmal {
        return Err("Die beiden Passwörter sind verschieden.");
    }
    Ok(())
}

fn knopf(t: &str, haupt: bool) -> gtk::Button {
    let b = gtk::Button::with_label(t);
    b.add_css_class("hoch");
    klasse(&b, "an", haupt);
    b
}

fn seite(titel: &str, unter: &str) -> gtk::Box {
    let s = senkrecht(12);
    s.append(&label(titel, &["einstieg-titel"]));
    let u = label(unter, &["leise", "einstieg-unter"]);
    u.set_wrap(true);
    u.set_max_width_chars(70);
    u.set_margin_bottom(8);
    s.append(&u);
    s
}

fn fuss(s: &gtk::Box, links: Option<&gtk::Button>, rechts: &[&gtk::Button]) {
    let k = waagrecht(10);
    k.set_valign(gtk::Align::End);
    k.set_vexpand(true);
    k.set_margin_top(8);
    if let Some(b) = links {
        k.append(b);
    }
    let luft = waagrecht(0);
    luft.set_hexpand(true);
    k.append(&luft);
    rechts.iter().for_each(|b| k.append(*b));
    s.append(&k);
}

fn punkt(g: &gtk::Box, titel: &str, t: &str) {
    let k = waagrecht(12);
    k.add_css_class("zeile");
    klasse(&k, "folgt", g.first_child().is_some());
    let h = label("✓", &["haken"]);
    h.set_valign(gtk::Align::Start);
    k.append(&h);
    let s = senkrecht(1);
    s.append(&label(titel, &["halbfett"]));
    let l = label(t, &["leise"]);
    l.set_wrap(true);
    l.set_max_width_chars(74);
    s.append(&l);
    k.append(&s);
    g.append(&k);
}

/// Öffnet SaxLink ein zweites Mal mit erfundenen Stationen, ohne Ton und Netz.
fn umsehen() {
    let exe = std::env::current_exe().unwrap_or_else(|_| "saxlink".into());
    if let Err(e) = std::process::Command::new(exe).arg("--demo").spawn() {
        echolink::log!("demo not started: {e}");
    }
}

pub fn oeffne(app: &Rc<App>, erste: usize) -> Rc<Einstieg> {
    let w = gtk::Window::builder().title("Erste Schritte").transient_for(&app.fenster).modal(true).default_width(800).default_height(640).build();
    w.add_css_class("einstellungen");
    let raiz = senkrecht(22);
    rand(&raiz, 22, 42, 26);
    let k = waagrecht(7);
    let l = label("SAXLINK", &["programm"]);
    l.set_hexpand(true);
    k.append(&l);
    let punkte = waagrecht(7);
    punkte.set_valign(gtk::Align::Center);
    for _ in 0..3 {
        let p = waagrecht(0);
        p.add_css_class("schritt");
        punkte.append(&p);
    }
    k.append(&punkte);
    raiz.append(&k);
    let stapel = gtk::Stack::new();
    stapel.set_vexpand(true);
    raiz.append(&stapel);
    w.set_child(Some(&raiz));
    let wart_ruf = label("", &["mono", "einstieg-ruf"]);
    let wart_stand = label("", &["leise"]);
    wart_stand.set_wrap(true);
    wart_stand.set_max_width_chars(64);
    let e = Rc::new(Einstieg { fenster: w.clone(), stapel: stapel.clone(), punkte, seite: Cell::new(1), wart_ruf: wart_ruf.clone(), wart_stand: wart_stand.clone() });
    let gehe = |b: &gtk::Button, n: usize| {
        let e = Rc::downgrade(&e);
        b.connect_clicked(move |_| {
            if let Some(e) = e.upgrade() {
                e.zeige(n);
            }
        });
    };

    // ── Willkommen
    let s = seite("WILLKOMMEN BEI SAXLINK", "Funken über das Internet, mit Funkamateuren in aller Welt. Du brauchst dafür ein eigenes Amateurfunk-Rufzeichen und einen kostenlosen EchoLink-Zugang.");
    let wahl = |titel: &str, t: &str| {
        let k = waagrecht(16);
        let x = senkrecht(2);
        x.set_hexpand(true);
        x.append(&label(titel, &["einstieg-wahl"]));
        x.append(&label(t, &["leise"]));
        k.append(&x);
        k.append(&label("›", &["pfeil"]));
        let b = gtk::Button::new();
        b.add_css_class("auswahlkarte");
        b.set_child(Some(&k));
        s.append(&b);
        b
    };
    let alt = wahl("ICH HABE SCHON EINEN ZUGANG", "Rufzeichen und Passwort eingeben, fertig");
    let neu = wahl("ICH BIN NEU BEI ECHOLINK", "SaxLink führt dich in drei Schritten hindurch");
    let nur = wahl("ERST EINMAL UMSEHEN", "SaxLink mit Beispielstationen ausprobieren, ohne Anmeldung");
    let (a, w2) = (app.clone(), w.clone());
    alt.connect_clicked(move |_| {
        w2.close();
        a.einstellungen(0, true);
    });
    gehe(&neu, 2);
    nur.connect_clicked(|_| umsehen());
    stapel.add_named(&s, Some("1"));

    // ── 1. Zugang anlegen
    let bisher = config::load().ok().flatten().unwrap_or_else(config::Config::blank);
    let s = seite("1. ZUGANG ANLEGEN", "Dein Rufzeichen ist dein Benutzername. Das Passwort denkst du dir selbst aus.");
    let g = gtk::Grid::builder().column_spacing(18).row_spacing(12).column_homogeneous(true).build();
    let setze = |i: i32, name: &str, w: &gtk::Widget| {
        let k = senkrecht(4);
        k.append(&label(name, &["leise", "klein"]));
        w.set_hexpand(true);
        w.add_css_class("gross-feld");
        k.append(w);
        g.attach(&k, i % 2, i / 2, 1, 1);
    };
    let feld = |t: &str, p: &str| gtk::Entry::builder().text(t).placeholder_text(p).build();
    let geheim = |p: &str| gtk::PasswordEntry::builder().show_peek_icon(true).placeholder_text(p).build();
    let ruf = feld(&bisher.callsign, "Zum Beispiel DL1ABC");
    let email = feld(&bisher.email, "Für Nachrichten von EchoLink");
    let name = feld(&bisher.name, "Dein Vorname");
    let ort = feld(&bisher.location, "Dein Wohnort");
    ort.set_max_length(27);
    let (p1, p2) = (geheim("Mindestens 8 Zeichen"), geheim("Noch einmal dasselbe"));
    setze(0, "Rufzeichen", ruf.upcast_ref());
    setze(1, "E-Mail", email.upcast_ref());
    setze(2, "Vorname", name.upcast_ref());
    setze(3, "Ort, für alle in der Stationsliste sichtbar", ort.upcast_ref());
    setze(4, "Neues Passwort", p1.upcast_ref());
    setze(5, "Passwort wiederholen", p2.upcast_ref());
    s.append(&g);
    let t = label("Notiere dir das Passwort. Du brauchst es auch für EchoLink auf dem Handy. Mit RUFZEICHEN ANMELDEN gehen Rufzeichen, Ort, E-Mail und Passwort an die Server von EchoLink.", &["hinweis"]);
    t.set_wrap(true);
    t.set_max_width_chars(82);
    s.append(&t);
    let fehler = label("", &["fehlertext"]);
    fehler.set_wrap(true);
    fehler.set_max_width_chars(82);
    s.append(&fehler);
    let (zurueck, weiter) = (knopf("ZURÜCK", false), knopf("RUFZEICHEN ANMELDEN", true));
    gehe(&zurueck, 1);
    fuss(&s, Some(&zurueck), &[&weiter]);
    {
        let (a, e) = (app.clone(), Rc::downgrade(&e));
        weiter.connect_clicked(move |_| {
            let t = |f: &gtk::Entry| f.text().trim().to_string();
            let (r, m, n, o) = (t(&ruf).to_uppercase(), t(&email), t(&name), t(&ort));
            if let Err(f) = pruefe(&r, &m, &n, &o, &p1.text(), &p2.text()) {
                return crate::stil::text(&fehler, f);
            }
            crate::stil::text(&fehler, "");
            let mut c = config::load().ok().flatten().unwrap_or_else(config::Config::blank);
            (c.callsign, c.email, c.name, c.location, c.password, c.registrierung) = (r, m, n, o, p1.text().to_string(), true);
            match a.registriere(c) {
                Ok(()) => {
                    if let Some(e) = e.upgrade() {
                        e.zeige(3);
                    }
                }
                Err(f) => crate::stil::text(&fehler, &f),
            }
        });
    }
    stapel.add_named(&s, Some("2"));

    // ── 2. Lizenz nachweisen
    let s = seite("2. LIZENZ NACHWEISEN", "EchoLink prüft, dass wirklich du das Rufzeichen besitzt. Das geht auf der Internetseite von EchoLink, sie ist auf Englisch.");
    s.append(&label("DAS LEGST DU BEREIT", &["ueberschrift"]));
    let g = senkrecht(0);
    g.add_css_class("gruppe");
    punkt(&g, "Deine Rufzeichenzuteilung", "Foto oder Scan der Urkunde. Rufzeichen und Name müssen lesbar sein.");
    punkt(&g, "Alles sichtbar lassen", "Geschwärzte oder veränderte Kopien lehnt EchoLink ab.");
    punkt(&g, "Keine QSL-Karte, kein Callbook", "Nur die amtliche Urkunde zählt.");
    s.append(&g);
    let t = label("Du lädst die Urkunde direkt bei EchoLink hoch, SaxLink sieht sie nicht. Dein Rufzeichen liegt dann schon in der Zwischenablage: auf der Seite einfügen und auf „Continue“ klicken. Kennt die Seite dein Rufzeichen noch nicht, warte ein paar Minuten. Hilft das nicht, melde dich einmal mit demselben Passwort in der EchoLink-App auf dem Handy an.", &["hinweis"]);
    t.set_wrap(true);
    t.set_max_width_chars(84);
    s.append(&t);
    let (zurueck, auf, erledigt) = (knopf("ZURÜCK", false), knopf("SEITE VON ECHOLINK ÖFFNEN", true), knopf("HABE ICH ERLEDIGT", false));
    gehe(&zurueck, 2);
    gehe(&erledigt, 4);
    let (a, w2) = (app.clone(), w.clone());
    auf.connect_clicked(move |b| {
        b.clipboard().set_text(&a.eigenes_rufzeichen());
        gtk::UriLauncher::new(NACHWEIS).launch(Some(&w2), None::<&gtk::gio::Cancellable>, |_| {});
    });
    fuss(&s, Some(&zurueck), &[&auf, &erledigt]);
    stapel.add_named(&s, Some("3"));

    // ── 3. Warten
    let s = seite("3. KURZ WARTEN", "Bei EchoLink prüfen Freiwillige jeden Antrag. Rechne mit ein bis zwei Tagen.");
    let k = waagrecht(18);
    k.add_css_class("karte");
    let kreis = gtk::Spinner::new();
    kreis.set_size_request(34, 34);
    kreis.start();
    k.append(&kreis);
    let x = senkrecht(2);
    x.append(&wart_ruf);
    x.append(&wart_stand);
    k.append(&x);
    s.append(&k);
    let g = senkrecht(0);
    g.add_css_class("gruppe");
    punkt(&g, "Du musst nichts tun", "Solange SaxLink läuft, fragt es alle fünf Minuten nach und meldet sich, sobald du freigeschaltet bist. Du kannst es auch schließen und später wieder öffnen.");
    punkt(&g, "Schau in deine E-Mails", "Dort meldet sich EchoLink, wenn etwas fehlt. Sieh auch im Spam-Ordner nach.");
    s.append(&g);
    let (zurueck, jetzt, um) = (knopf("ZURÜCK", false), knopf("JETZT PRÜFEN", false), knopf("INZWISCHEN UMSEHEN", true));
    gehe(&zurueck, 3);
    let a = app.clone();
    jetzt.connect_clicked(move |_| a.pruefe_freischaltung());
    um.connect_clicked(|_| umsehen());
    fuss(&s, Some(&zurueck), &[&jetzt, &um]);
    stapel.add_named(&s, Some("4"));

    // ── Geschafft
    let s = seite("DU BIST FREIGESCHALTET", "Mach zuerst den Tontest. Er verbindet dich mit einer Station, die dir deine eigene Stimme zurückspielt.");
    let k = senkrecht(10);
    k.add_css_class("karte");
    k.set_vexpand(true);
    let i = senkrecht(10);
    i.set_valign(gtk::Align::Center);
    i.set_vexpand(true);
    let r = label("*ECHOTEST*", &["mono", "einstieg-ruf"]);
    let t = label("Halte SPRECHEN gedrückt, sag dein Rufzeichen, lass los und hör zu.", &["leise"]);
    for l in [&r, &t] {
        l.set_xalign(0.5);
        l.set_wrap(true);
        l.set_wrap_mode(pango::WrapMode::WordChar);
        l.set_justify(gtk::Justification::Center);
        i.append(l);
    }
    k.append(&i);
    s.append(&k);
    let (weg, test) = (knopf("ÜBERSPRINGEN", false), knopf("TONTEST STARTEN", true));
    let w2 = w.clone();
    weg.connect_clicked(move |_| w2.close());
    let (a, w2) = (app.clone(), w.clone());
    test.connect_clicked(move |_| {
        w2.close();
        a.tontest();
    });
    fuss(&s, None, &[&weg, &test]);
    stapel.add_named(&s, Some("5"));

    let esc = gtk::EventControllerKey::new();
    let w2 = w.downgrade();
    esc.connect_key_pressed(move |_, t, _, _| match (t, w2.upgrade()) {
        (gdk::Key::Escape, Some(w)) => {
            w.close();
            glib::Propagation::Stop
        }
        _ => glib::Propagation::Proceed,
    });
    w.add_controller(esc);
    e.zeige(erste);
    w.present();
    e
}

impl Einstieg {
    pub fn zeige(&self, n: usize) {
        self.seite.set(n);
        self.stapel.set_visible_child_name(&n.to_string());
        self.punkte.set_visible((2..=4).contains(&n));
        let mut w = self.punkte.first_child();
        for i in 2..=4 {
            if let Some(p) = &w {
                klasse(p, "da", i <= n);
                klasse(p, "hier", i == n);
            }
            w = w.and_then(|p| p.next_sibling());
        }
    }

    pub fn warte(&self, ruf: &str, stand: &str) {
        text(&self.wart_ruf, ruf);
        text(&self.wart_stand, stand);
    }
}

#[cfg(test)]
mod tests {
    use super::pruefe;

    #[test]
    fn angaben_werden_geprueft() {
        let ok = |r, m, p| pruefe(r, m, "Max", "Freiberg", p, p).is_ok();
        assert!(ok("DL1ABC", "max@example.org", "geheim123"));
        assert!(!ok("DL1ABC-L", "max@example.org", "geheim123") && !ok("*TEST*", "max@example.org", "geheim123") && !ok("MAX", "max@example.org", "geheim123"));
        for m in ["max", "max@", "@example.org", "max@example", "a b@example.org", "a@b@c.de", "max@example..org", "max@x.de\rx"] {
            assert!(!ok("DL1ABC", m, "geheim123"), "{m}");
        }
        for p in ["kurz", "mit leer 123", "strich|strich", "umlaut-äöü-1"] {
            assert!(!ok("DL1ABC", "max@example.org", p), "{p}");
        }
        assert!(pruefe("DL1ABC", "max@example.org", "Max", "Ort", "geheim123", "geheim124").is_err());
        assert!(pruefe("DL1ABC", "max@example.org", "", "Ort", "geheim123", "geheim123").is_err());
    }
}
