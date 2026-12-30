// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Die Einstellungen: links die Bereiche, rechts immer nur ein Thema.

use crate::stil::{Wahl, label, text, rand, schieber, senkrecht, waagrecht};
use echolink::audio::{self, Shared};
use echolink::config::{AssistCfg, Config, Loggen, ModoPtt};
use echolink::roger::{self, HZ, Hoerer, RogerCfg, WPM};
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

pub const BEREICHE: [&str; 7] = ["Station", "Verbindung", "Ton", "Rogerpiep", "QSO-Assistent", "Allgemein", "Spende"];
const BETRAEGE: [u32; 3] = [5, 10, 20];
/// Das PayPal-Konto von DA6NEL, vom Autor für die Spenden bestimmt.
const PAYPAL: &str = "paypal.me/dgappel";

/// Die Spendenseite von PayPal mit Empfänger und Betrag; bezahlt wird nur dort.
fn spendenseite(euro: u32) -> String {
    format!("https://www.paypal.com/donate/?business={}&amount={euro}&currency_code=EUR&item_name=SAXLINK&no_recurring=1", PAYPAL.replace('@', "%40"))
}

fn gruppe() -> gtk::Box {
    let g = senkrecht(0);
    g.add_css_class("gruppe");
    g
}

fn zeile(g: &gtk::Box, name: &str, w: &impl IsA<gtk::Widget>) -> gtk::Box {
    let z = waagrecht(14);
    z.add_css_class("zeile");
    if g.first_child().is_some() {
        z.add_css_class("folgt");
    }
    let l = label(name, &[]);
    l.set_hexpand(true);
    l.set_valign(gtk::Align::Center);
    w.set_valign(gtk::Align::Center);
    // ein Klick auf den Namen setzt den Cursor ins Feld
    if w.is::<gtk::Entry>() || w.is::<gtk::PasswordEntry>() {
        let klick = gtk::GestureClick::new();
        let feld = w.clone().upcast::<gtk::Widget>();
        klick.connect_released(move |_, _, _, _| {
            feld.grab_focus();
        });
        l.add_controller(klick);
        l.set_cursor_from_name(Some("text"));
    }
    z.append(&l);
    z.append(w);
    g.append(&z);
    z
}

fn feld(inhalt: &str, breite: i32, platzhalter: &str) -> gtk::Entry {
    let e = gtk::Entry::new();
    e.set_text(inhalt);
    e.set_width_request(breite);
    e.set_placeholder_text(Some(platzhalter));
    gtk::prelude::EntryExt::set_alignment(&e, 1.0);
    e.add_css_class("schlicht");
    e
}

fn schalter(an: bool) -> gtk::Switch {
    let s = gtk::Switch::new();
    s.set_active(an);
    s
}

fn hinweis(t: &str) -> gtk::Label {
    let l = label(t, &["leise"]);
    l.add_css_class("hinweis");
    l.set_wrap(true);
    l.set_max_width_chars(62);
    rand(&l, 0, 16, 6);
    l
}

fn abschnitt(t: &str) -> gtk::Label {
    let l = label(t, &["ueberschrift"]);
    rand(&l, 8, 16, 0);
    l
}

fn seite(titel: &str) -> gtk::Box {
    let s = senkrecht(8);
    let t = label(&titel.to_uppercase(), &["titel"]);
    t.set_margin_bottom(6);
    s.append(&t);
    s
}

fn geraete(namen: &[String], gewaehlt: &Option<String>) -> gtk::DropDown {
    let mut alle = vec!["Windows-Standard".to_string()];
    if cfg!(not(windows)) {
        alle[0] = "Systemstandard".into();
    }
    alle.extend(namen.iter().map(|n| audio::friendly(n)));
    let texte: Vec<&str> = alle.iter().map(String::as_str).collect();
    let d = gtk::DropDown::from_strings(&texte);
    let i = gewaehlt.as_ref().and_then(|g| namen.iter().position(|n| n == g)).map_or(0, |i| i + 1);
    d.set_selected(i as u32);
    d.set_width_request(260);
    d
}

/// Öffnet das Fenster. `fertig` bekommt die neuen Einstellungen und ob ein Neustart nötig ist.
pub fn oeffne(
    pai: &gtk::ApplicationWindow,
    cfg: Config,
    bereich: usize,
    erster_start: bool,
    ton: Option<Arc<Shared>>,
    fertig: impl Fn(Config, bool) + 'static,
) -> gtk::Window {
    let w = gtk::Window::builder()
        .title("Einstellungen")
        .transient_for(pai)
        .modal(true)
        .default_width(860)
        .default_height(640)
        .build();
    w.add_css_class("einstellungen");
    let raiz = waagrecht(0);
    let links = senkrecht(2);
    links.add_css_class("seite");
    links.set_width_request(200);
    let kopf = label("EINSTELLUNGEN", &["ueberschrift"]);
    rand(&kopf, 0, 12, 10);
    links.append(&kopf);
    let stapel = gtk::Stack::new();
    stapel.set_vexpand(true);
    let mut erster: Option<gtk::ToggleButton> = None;
    for (i, name) in BEREICHE.iter().enumerate() {
        let b = gtk::ToggleButton::new();
        b.set_child(Some(&label(name, &[])));
        b.set_group(erster.as_ref());
        b.set_active(i == bereich);
        erster.get_or_insert_with(|| b.clone());
        let stapel = stapel.clone();
        b.connect_toggled(move |b| {
            if b.is_active() {
                stapel.set_visible_child_name(name);
            }
        });
        links.append(&b);
    }
    raiz.append(&links);

    // ── Station
    let s = seite("Station");
    let g = gruppe();
    let rufzeichen = feld(&cfg.callsign, 240, "Dein Rufzeichen");
    rufzeichen.add_css_class("mono");
    let erstes_feld = rufzeichen.clone();
    let passwort = gtk::PasswordEntry::builder().show_peek_icon(true).text(&cfg.password).placeholder_text("Erforderlich").xalign(1.0).width_request(240).build();
    passwort.add_css_class("schlicht");
    let name = feld(&cfg.name, 240, "Dein Vorname");
    let ort = feld(&cfg.location, 240, "Dein Ort");
    ort.set_max_length(27);
    zeile(&g, "Rufzeichen", &rufzeichen);
    zeile(&g, "Passwort", &passwort);
    zeile(&g, "Name", &name);
    zeile(&g, "Standort", &ort);
    s.append(&g);
    s.append(&hinweis("Es gilt das Passwort, mit dem dein Rufzeichen bei EchoLink freigeschaltet ist. Neue Rufzeichen schaltest du auf echolink.org frei."));
    let g = gruppe();
    let info = feld(&cfg.info_texto.replace('\n', " / "), 300, "Zum Beispiel: FT-991A, JO60");
    zeile(&g, "Infotext", &info);
    s.append(&g);
    s.append(&hinweis("Den Infotext sehen andere, wenn sie mit dir verbunden sind. Bleibt er leer, erscheinen Name und Standort."));
    stapel.add_named(&s, Some(BEREICHE[0]));

    // ── Verbindung
    let s = seite("Verbindung");
    let g = gruppe();
    let direkt = gtk::CheckButton::new();
    let auto = gtk::CheckButton::new();
    let eigen = gtk::CheckButton::new();
    auto.set_group(Some(&direkt));
    eigen.set_group(Some(&direkt));
    match cfg.proxy.as_deref() {
        None => direkt.set_active(true),
        Some("auto") => auto.set_active(true),
        Some(_) => eigen.set_active(true),
    }
    zeile(&g, "Direkt", &direkt);
    zeile(&g, "Automatischer Proxy", &auto);
    zeile(&g, "Eigener Proxy", &eigen);
    let adresse = feld(cfg.proxy.as_deref().filter(|p| *p != "auto").unwrap_or(""), 240, "proxy.beispiel.de:8100");
    let proxy_pw = feld(cfg.proxy_password.as_deref().unwrap_or(""), 240, "PUBLIC");
    let z1 = zeile(&g, "Adresse", &adresse);
    let z2 = zeile(&g, "Proxy-Passwort", &proxy_pw);
    for z in [&z1, &z2] {
        eigen.bind_property("active", z, "visible").sync_create().build();
    }
    s.append(&g);
    s.append(&hinweis("Direkt braucht die UDP-Ports 5198 und 5199, freigegeben im Router (Fritzbox). Der automatische Proxy geht ohne Freigabe, auch mit mobilem Internet."));
    let g = gruppe();
    let annehmen = schalter(cfg.accept_incoming);
    let sperre = feld(&cfg.recusa.join(", "), 260, "Rufzeichen oder Länder, z. B. XX1XX, FR");
    zeile(&g, "Anrufe annehmen, wenn ich frei bin", &annehmen);
    zeile(&g, "Sperrliste", &sperre);
    s.append(&g);
    stapel.add_named(&s, Some(BEREICHE[1]));

    // ── Ton
    let s = seite("Ton");
    let (ein, aus) = audio::devices();
    let g = gruppe();
    let mikrofon = geraete(&ein, &cfg.audio.input);
    let lautsprecher = geraete(&aus, &cfg.audio.output);
    let laut = schieber(gtk::Orientation::Horizontal, (0.0, 200.0), 2.0, cfg.audio.rx_volume * 100.0, Some(100.0));
    laut.set_width_request(260);
    laut.add_css_class("voll");
    zeile(&g, "Mikrofon", &mikrofon);
    zeile(&g, "Lautsprecher", &lautsprecher);
    zeile(&g, "Lautstärke", &laut);
    s.append(&g);
    let g = gruppe();
    g.set_margin_top(10);
    let rauschen = schalter(cfg.audio.reduzir_ruido);
    let angleichen = schalter(cfg.audio.nivelar);
    zeile(&g, "Rauschen unterdrücken", &rauschen);
    zeile(&g, "Laute und leise Stationen angleichen", &angleichen);
    let ton_senden = schalter(cfg.ton_senden);
    zeile(&g, "Kurzer Ton beim Drücken von SPRECHEN, nur für dich", &ton_senden);
    s.append(&g);
    let g = gruppe();
    g.set_margin_top(10);
    let vox = schalter(cfg.ptt.modo == ModoPtt::Vox);
    let vox_schwelle = schieber(gtk::Orientation::Horizontal, (1.0, 60.0), 1.0, cfg.ptt.vox_nivel * 100.0, None);
    vox_schwelle.set_width_request(260);
    zeile(&g, "Sprachsteuerung (VOX)", &vox);
    let z = zeile(&g, "Empfindlichkeit, rechts muss es lauter sein", &vox_schwelle);
    vox.bind_property("active", &z, "visible").sync_create().build();
    s.append(&g);
    if let Some(t) = &ton {
        let t = t.clone();
        laut.connect_value_changed(move |s| t.set_rx_volume(s.value() as f32 / 100.0));
    }
    stapel.add_named(&s, Some(BEREICHE[2]));

    // ── Rogerpiep
    let s = seite("Rogerpiep");
    let r = Rc::new(RefCell::new(cfg.audio.roger.clone()));
    let infos: Rc<RefCell<Vec<(gtk::Label, bool)>>> = Rc::default();
    let zeige = {
        let (r, infos) = (r.clone(), infos.clone());
        move || {
            let r = r.borrow();
            for (l, eingang) in infos.borrow().iter() {
                let t = if *eingang { &r.eingang_text } else { &r.ausgang_text };
                l.set_text(&if t.is_empty() { "kein Zeichen".to_string() } else { format!("{}   {} ms", roger::bild(t), roger::dauer_ms(t, r.wpm)) });
            }
        }
    };
    let cw_zeile = |g: &gtk::Box, eingang: bool| {
        let k = waagrecht(10);
        let info = label("", &["leise"]);
        let e = gtk::Entry::new();
        e.set_text(if eingang { &cfg.audio.roger.eingang_text } else { &cfg.audio.roger.ausgang_text });
        e.set_max_length(roger::MAX_ZEICHEN as i32);
        e.set_max_width_chars(6);
        e.set_width_chars(6);
        e.add_css_class("mono");
        infos.borrow_mut().push((info.clone(), eingang));
        let (r2, zeige2) = (r.clone(), zeige.clone());
        e.connect_changed(move |e| {
            let sauber = roger::gueltig(&e.text());
            if eingang { r2.borrow_mut().eingang_text = sauber.clone() } else { r2.borrow_mut().ausgang_text = sauber.clone() }
            if e.text() != sauber {
                // erst nach dem Tippen berichtigen, das Feld ist gerade beschäftigt
                let e = e.clone();
                gtk::glib::idle_add_local_once(move || {
                    if e.text() != sauber {
                        e.set_text(&sauber);
                        e.set_position(-1);
                    }
                });
            }
            zeige2();
        });
        let b = gtk::Button::with_label("ANHÖREN");
        b.set_sensitive(ton.is_some());
        let (r2, ton) = (r.clone(), ton.clone());
        b.connect_clicked(move |_| {
            if let Some(t) = &ton {
                let r = r2.borrow();
                t.piepe(&r.piep(if eingang { &r.eingang_text } else { &r.ausgang_text }));
            }
        });
        k.append(&info);
        k.append(&e);
        k.append(&b);
        zeile(g, "CW-Zeichen", &k);
    };
    s.append(&abschnitt("VOR DEM DURCHGANG DER GEGENSTATION"));
    let g = gruppe();
    let r2 = r.clone();
    let wahl = Wahl::neu("segmente", &["AUS", "EIN"], Some(cfg.audio.roger.eingang as usize), move |i| r2.borrow_mut().eingang = i == 1);
    zeile(&g, "Hörst nur du", &wahl.kasten);
    cw_zeile(&g, true);
    s.append(&g);
    s.append(&abschnitt("NACH DEINEM DURCHGANG"));
    let g = gruppe();
    let r2 = r.clone();
    let wahl = Wahl::neu("segmente", &["NIEMAND", "NUR ICH", "BEIDE"], Some(cfg.audio.roger.ausgang as usize), move |i| {
        r2.borrow_mut().ausgang = [Hoerer::Niemand, Hoerer::Ich, Hoerer::Beide][i]
    });
    zeile(&g, "Zu hören für", &wahl.kasten);
    cw_zeile(&g, false);
    s.append(&g);
    s.append(&abschnitt("TON"));
    let g = gruppe();
    type Setze = fn(&mut RogerCfg, f32);
    let regler: [(&str, (f32, f32), f32, f32, &str, Setze); 3] = [
        ("Tempo", WPM, 1.0, cfg.audio.roger.wpm, "WpM", |r, v| r.wpm = v),
        ("Tonhöhe", HZ, 10.0, cfg.audio.roger.hz, "Hz", |r, v| r.hz = v),
        ("Lautstärke", (0.0, 100.0), 1.0, cfg.audio.roger.lautstaerke, "%", |r, v| r.lautstaerke = v),
    ];
    for (name, bereich, schritt, wert, einheit, setze) in regler {
        let k = waagrecht(12);
        let sch = schieber(gtk::Orientation::Horizontal, bereich, schritt, wert, None);
        sch.set_width_request(230);
        let l = label(&format!("{} {einheit}", wert.round()), &["leise"]);
        l.set_xalign(1.0);
        l.set_width_chars(8);
        k.append(&sch);
        k.append(&l);
        let (r2, zeige2) = (r.clone(), zeige.clone());
        sch.connect_value_changed(move |s| {
            setze(&mut r2.borrow_mut(), s.value().round() as f32);
            l.set_text(&format!("{} {einheit}", s.value().round()));
            zeige2();
        });
        zeile(&g, name, &k);
    }
    s.append(&g);
    zeige();
    stapel.add_named(&s, Some(BEREICHE[3]));

    // ── QSO-Assistent
    let s = seite("QSO-Assistent");
    let g = gruppe();
    let zeigen = schalter(cfg.assist.zeigen);
    let uebernehmen = schalter(cfg.assist.ruf_uebernehmen);
    let locator = feld(&cfg.assist.locator, 160, "Zum Beispiel JO60PU");
    zeile(&g, "Seitenleiste beim Start zeigen", &zeigen);
    zeile(&g, "Bei Einzelstationen das Rufzeichen selbst eintragen", &uebernehmen);
    zeile(&g, "Eigener Locator", &locator);
    s.append(&g);
    s.append(&hinweis("Aus dem Locator berechnet SaxLink Entfernung und Richtung. Bleibt er leer, nimmt es deinen Eintrag bei QRZ.com."));
    s.append(&abschnitt("QRZ.COM NACHSCHLAGEN"));
    let g = gruppe();
    let nachschlagen = schalter(cfg.assist.nachschlagen);
    let qrz_nutzer = feld(if cfg.assist.qrz_nutzer.is_empty() { &cfg.callsign } else { &cfg.assist.qrz_nutzer }, 240, "Rufzeichen bei QRZ.com");
    let geheim = |t: &str, p: &str| {
        let e = gtk::PasswordEntry::builder().show_peek_icon(true).text(t).placeholder_text(p).xalign(1.0).width_request(270).build();
        e.add_css_class("schlicht");
        e
    };
    let qrz_passwort = geheim(&cfg.assist.qrz_passwort, "Passwort bei QRZ.com");
    zeile(&g, "Name, QTH, Locator und Foto holen", &nachschlagen);
    zeile(&g, "Benutzername", &qrz_nutzer);
    zeile(&g, "Passwort", &qrz_passwort);
    s.append(&g);
    s.append(&hinweis("Die vollen Daten gibt es mit einem QRZ-Abo ab der Stufe XML."));
    s.append(&abschnitt("LOGBUCH"));
    let g = gruppe();
    let loggen = Rc::new(std::cell::Cell::new(cfg.assist.loggen));
    let l2 = loggen.clone();
    let wahl = Wahl::neu("segmente", &["AUS", "PER KNOPF", "AUTOMATISCH"], Some(cfg.assist.loggen as usize), move |i| {
        l2.set([Loggen::Aus, Loggen::Knopf, Loggen::Automatisch][i])
    });
    let hochladen = schalter(cfg.assist.hochladen);
    let qrz_schluessel = geheim(&cfg.assist.qrz_schluessel, "Aus QRZ, My Logbook, Settings");
    let band = feld(&cfg.adif_banda, 140, "z. B. 70cm");
    let modus = feld(&cfg.adif_modo, 140, "z. B. FM");
    zeile(&g, "QSOs loggen", &wahl.kasten);
    zeile(&g, "Ins QRZ-Logbuch übertragen", &hochladen);
    zeile(&g, "API-Schlüssel", &qrz_schluessel);
    zeile(&g, "Band, falls ein Logbuch es verlangt", &band);
    zeile(&g, "Betriebsart, falls ein Logbuch sie verlangt", &modus);
    s.append(&g);
    s.append(&hinweis("Automatisch loggt beim nächsten Rufzeichen und beim Trennen. Jedes QSO ist als Internetverbindung gekennzeichnet. Passwort und Schlüssel bleiben wie dein EchoLink-Passwort in den Einstellungen auf diesem Rechner."));
    let k = waagrecht(14);
    rand(&k, 4, 16, 6);
    let pruefen = gtk::Button::with_label("VERBINDUNG PRÜFEN");
    pruefen.set_valign(gtk::Align::Center);
    let ergebnis = label("", &["klein", "akzent"]);
    ergebnis.set_wrap(true);
    ergebnis.set_max_width_chars(46);
    ergebnis.set_hexpand(true);
    k.append(&pruefen);
    k.append(&ergebnis);
    s.append(&k);
    {
        let (n, p, a) = (qrz_nutzer.clone(), qrz_passwort.clone(), qrz_schluessel.clone());
        pruefen.connect_clicked(move |b| {
            let (n, p, a) = (n.text().to_string(), p.text().to_string(), a.text().to_string());
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(echolink::qrz::pruefe(&n, &p, &a));
            });
            b.set_sensitive(false);
            ergebnis.set_text("QRZ.com wird gefragt …");
            let (b, e) = (b.clone(), ergebnis.clone());
            gtk::glib::timeout_add_local(std::time::Duration::from_millis(150), move || match rx.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => gtk::glib::ControlFlow::Continue,
                r => {
                    e.set_text(&r.unwrap_or_else(|_| "Die Prüfung wurde abgebrochen.".into()));
                    b.set_sensitive(true);
                    gtk::glib::ControlFlow::Break
                }
            });
        });
    }
    stapel.add_named(&s, Some(BEREICHE[4]));

    // ── Allgemein
    let s = seite("Allgemein");
    let g = gruppe();
    let melden = schalter(cfg.notificacoes);
    let toene = schalter(cfg.sons);
    zeile(&g, "Windows-Benachrichtigungen", &melden);
    zeile(&g, "Töne beim Verbinden und Trennen", &toene);
    s.append(&g);
    s.append(&abschnitt("ÜBER SAXLINK"));
    let g = gruppe();
    zeile(&g, "Version", &label(&format!("{} Testversion", echolink::versao()), &["leise"]));
    zeile(&g, "Aktivitätsprotokoll", &{
        let b = gtk::Button::with_label("ORDNER ÖFFNEN");
        let w2 = w.clone();
        b.connect_clicked(move |_| {
            let f = gtk::gio::File::for_path(echolink::log::path());
            gtk::FileLauncher::new(Some(&f)).open_containing_folder(Some(&w2), None::<&gtk::gio::Cancellable>, |_| {});
        });
        b
    });
    s.append(&g);
    s.append(&hinweis(
        "© 2026 Daniel Gappel, DA6NEL. Freie Software unter der GPL v3. SaxLink beruht auf LogBeamLink von Octávio Filipe Pereira Gonçalves (CT7BFV) und echolink-tui von KI6UIT. Länder: cty.dat von AD1C. Karte: Natural Earth. Flaggen: Twemoji (CC BY 4.0). EchoLink® ist eine eingetragene Marke von Synergenics, LLC. SaxLink steht mit dem Anbieter in keiner Verbindung.",
    ));
    stapel.add_named(&s, Some(BEREICHE[5]));
    // ── Spende
    let s = seite("Spende");
    let l = label("SaxLink ist kostenlos und bleibt es. Wenn dir das Programm gefällt, kannst du die Weiterentwicklung mit einer freiwilligen Spende unterstützen.", &[]);
    l.set_wrap(true);
    l.set_max_width_chars(62);
    rand(&l, 0, 16, 10);
    s.append(&l);
    let g = gruppe();
    let k = waagrecht(12);
    let betrag = Rc::new(std::cell::Cell::new(BETRAEGE[1]));
    let spenden = gtk::Button::with_label(&format!("{} € SPENDEN", betrag.get()));
    spenden.add_css_class("an");
    spenden.set_width_request(130);
    let (b2, s2) = (betrag.clone(), spenden.clone());
    let wahl = Wahl::neu("segmente", &["5 €", "10 €", "20 €"], Some(1), move |i| {
        b2.set(BETRAEGE[i]);
        s2.set_label(&format!("{} € SPENDEN", BETRAEGE[i]));
    });
    wahl.kasten.set_valign(gtk::Align::Center);
    spenden.set_valign(gtk::Align::Center);
    k.append(&wahl.kasten);
    k.append(&spenden);
    zeile(&g, "Spende per PayPal", &k);
    s.append(&g);
    s.append(&hinweis("PayPal öffnet sich im Browser. Dort siehst du Empfänger und Betrag und bestätigst die Zahlung selbst. SaxLink erfährt davon nichts. Eine Spendenbescheinigung gibt es nicht."));
    let stand = label("", &["klein", "akzent"]);
    stand.set_wrap(true);
    rand(&stand, 0, 16, 0);
    s.append(&stand);
    let w2 = w.downgrade();
    spenden.connect_clicked(move |_| {
        let stand = stand.clone();
        gtk::UriLauncher::new(&spendenseite(betrag.get())).launch(w2.upgrade().as_ref(), None::<&gtk::gio::Cancellable>, move |r| {
            text(&stand, if r.is_ok() { "Danke! PayPal ist jetzt in deinem Browser geöffnet." } else { "Der Browser ließ sich nicht öffnen." });
        });
    });
    stapel.add_named(&s, Some(BEREICHE[6]));
    stapel.set_visible_child_name(BEREICHE[bereich.min(6)]);

    let rechts = senkrecht(10);
    rechts.set_hexpand(true);
    rand(&rechts, 22, 28, 18);
    let rolle = gtk::ScrolledWindow::builder().child(&stapel).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();
    rechts.append(&rolle);
    let fuss = waagrecht(10);
    let fehler = label("", &["fehlertext"]);
    fehler.set_hexpand(true);
    fehler.set_wrap(true);
    let abbrechen = gtk::Button::with_label("ABBRECHEN");
    let sichern = gtk::Button::with_label(if erster_start { "LOSLEGEN" } else { "SICHERN" });
    sichern.add_css_class("suggested-action");
    fuss.append(&fehler);
    fuss.append(&abbrechen);
    fuss.append(&sichern);
    rechts.append(&fuss);
    raiz.append(&rechts);
    w.set_child(Some(&raiz));

    {
        let (w, ton, alt) = (w.clone(), ton.clone(), ton.as_ref().map(|t| t.rx_volume()));
        abbrechen.connect_clicked(move |_| {
            if let (Some(t), Some(alt)) = (&ton, alt) {
                t.set_rx_volume(alt);
            }
            w.close();
        });
    }
    {
        let w = w.clone();
        sichern.connect_clicked(move |_| {
            let mut n = cfg.clone();
            n.callsign = rufzeichen.text().trim().to_uppercase();
            n.password = passwort.text().to_string();
            n.name = name.text().trim().to_string();
            n.location = ort.text().trim().to_string();
            n.info_texto = info.text().split(" / ").map(str::trim).collect::<Vec<_>>().join("\n").trim().to_string();
            let melde = |t: &str| text(&fehler, t);
            if !echolink::session::parece_indicativo(&n.callsign) {
                return melde("Trage unter Station ein gültiges Rufzeichen ein.");
            }
            if n.password.is_empty() {
                return melde("Trage unter Station dein EchoLink-Passwort ein.");
            }
            let a = adresse.text().trim().to_string();
            n.proxy = if auto.is_active() {
                Some("auto".into())
            } else if eigen.is_active() {
                if a.is_empty() {
                    return melde("Trage unter Verbindung die Adresse deines Proxys ein.");
                }
                Some(a)
            } else {
                None
            };
            n.proxy_password = Some(proxy_pw.text().trim().to_string()).filter(|p| eigen.is_active() && !p.is_empty());
            n.accept_incoming = annehmen.is_active();
            n.recusa = sperre.text().split([',', ';', ' ']).map(|x| x.trim().to_uppercase()).filter(|x| !x.is_empty()).collect();
            let geraet = |d: &gtk::DropDown, namen: &[String]| (d.selected() as usize).checked_sub(1).and_then(|i| namen.get(i).cloned());
            n.audio.input = geraet(&mikrofon, &ein);
            n.audio.output = geraet(&lautsprecher, &aus);
            n.audio.rx_volume = laut.value() as f32 / 100.0;
            n.audio.reduzir_ruido = rauschen.is_active();
            n.audio.nivelar = angleichen.is_active();
            n.audio.roger = r.borrow().clone();
            n.ptt.modo = if vox.is_active() { ModoPtt::Vox } else { ModoPtt::Manter };
            n.ptt.vox_nivel = vox_schwelle.value() as f32 / 100.0;
            n.notificacoes = melden.is_active();
            n.sons = toene.is_active();
            n.ton_senden = ton_senden.is_active();
            let l = locator.text().trim().to_uppercase();
            if !l.is_empty() && echolink::qrz::locator(&l).is_none() {
                return melde("Der Locator unter QSO-Assistent ist ungültig. Beispiel: JO60PU.");
            }
            n.assist = AssistCfg {
                zeigen: zeigen.is_active(),
                ruf_uebernehmen: uebernehmen.is_active(),
                nachschlagen: nachschlagen.is_active(),
                qrz_nutzer: qrz_nutzer.text().trim().to_string(),
                qrz_passwort: qrz_passwort.text().to_string(),
                loggen: loggen.get(),
                hochladen: hochladen.is_active(),
                qrz_schluessel: qrz_schluessel.text().trim().to_string(),
                locator: l,
                karte_zu: cfg.assist.karte_zu,
            };
            n.adif_banda = band.text().trim().to_string();
            n.adif_modo = modus.text().trim().to_string();
            // Anmeldung, Netz und Tongeräte werden nur beim Start eingerichtet
            let kern = |c: &Config| {
                (
                    (c.callsign.clone(), c.password.clone(), c.name.clone(), c.location.clone(), c.info_texto.clone()),
                    (c.proxy.clone(), c.proxy_password.clone(), c.accept_incoming, c.recusa.clone()),
                    (c.audio.input.clone(), c.audio.output.clone()),
                )
            };
            let neustart = erster_start || kern(&n) != kern(&cfg);
            fertig(n, neustart);
            w.close();
        });
    }
    w.present();
    if erster_start {
        erstes_feld.grab_focus();
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn die_spende_nennt_empfaenger_und_betrag() {
        for b in BETRAEGE {
            let u = spendenseite(b);
            assert!(u.starts_with("https://www.paypal.com/donate/?business=dgappel&"));
            assert!(u.contains(&format!("&amount={b}&currency_code=EUR&")));
        }
    }
}
