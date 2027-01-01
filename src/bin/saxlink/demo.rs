// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! `--demo`: erfundene Stationen ohne Ton und Netz, für Bilder und zum Ausprobieren.

use crate::historico::Contacto;
use crate::menue::Auswahl;
use crate::qsolog::{Qrz, Qso};
use crate::{App, LEISTE};
use echolink::config::{Config, Speicher, Entrada};
use echolink::directory::Station;
use echolink::klang::KlangCfg;
use echolink::msg::Msg;
use echolink::qrz::Info;
use echolink::qso::State;
use echolink::session::{Entry, Session};
use std::cell::Cell;
use std::net::Ipv4Addr;
use std::rc::Rc;
use std::time::{Duration, Instant};

const STATIONEN: &[(&str, &str, u32, bool)] = &[
    ("*ECHOTEST*", "Audiotest", 9999, false),
    ("DB0DEMO-R", "Relais Freiberg (3)", 200006, false),
    ("DB0TEST-R", "Relais Chemnitz (8)", 200007, true),
    ("*SACHSEN-DEMO*", "Konferenz [12/50]", 200100, false),
    ("DL1DEMO-L", "Link Dresden (1)", 200015, false),
    ("DL2DEMO", "Brand-Erbisdorf", 200021, false),
    ("OE1DEMO-R", "Relais Wien", 200033, false),
    ("HB9DEMO", "Zürich", 200041, true),
    ("F4DEMO", "Orléans", 200052, false),
    ("G4DEMO-R", "London", 200053, false),
    ("EA4DEMO", "Madrid", 200054, false),
    ("K1DEMO", "Boston", 200055, false),
    ("K2DEMO-R", "New York", 200056, false),
    ("JA1DEMO", "Tokyo", 200057, true),
    ("PY2DEMO", "São Paulo", 200058, false),
    ("VK3DEMO-R", "Melbourne", 200059, false),
];

pub fn config() -> Config {
    let mut c = Config::blank();
    c.callsign = "DM1DEMO".into();
    c.password = "demo".into();
    c.name = "Max".into();
    c.location = "Freiberg".into();
    c.favorites = vec!["DB0DEMO-R".into(), "*ECHOTEST*".into(), "DL2DEMO".into()];
    c.favorites.extend(["DB0TEST-R", "DL1DEMO-L", "OE9DEMO-R"].map(String::from));
    c.benenne_gruppe(0, "Sachsen");
    c.benenne_gruppe(1, "Konferenzen");
    c.setze_gruppe("DB0DEMO-R", Some(0));
    c.setze_gruppe("DB0TEST-R", Some(0));
    c.setze_gruppe("*SACHSEN-DEMO*", Some(1));
    for (i, (r, o)) in [("DB0DEMO-R", "Relais Freiberg"), ("DB0TEST-R", "Relais Chemnitz"), ("*ECHOTEST*", "Audiotest")].into_iter().enumerate() {
        c.setze_speicher(i, Speicher { ruf: r.into(), ort: o.into(), name: String::new() });
    }
    c.alarmes = vec!["OE1DEMO-R".into()];
    c.audio.klang_mikrofon = KlangCfg {
        eq: [-9.0, -6.0, -3.0, 0.0, 0.0, 3.0, 3.0, 6.0, 3.0, 0.0],
        boost_db: 9.0,
        echo_anteil: 18.0,
        echo_ms: 70.0,
        echo_nachklang: 30.0,
        echo_weichheit: 65.0,
    };
    c.agenda = vec![
        Entrada { nome: "Sachsenrunde".into(), alvo: "*SACHSEN-DEMO*".into(), dias: vec![0], hora: "19:00".into(), aviso_min: 10 },
        Entrada { nome: "OV-Runde Freiberg".into(), alvo: "DB0DEMO-R".into(), dias: vec![4], hora: "18:30".into(), aviso_min: 5 },
    ];
    c
}

pub fn info(ruf: &str) -> Option<Info> {
    let (name, qth, land, locator) = match ruf {
        "DL2DEMO" => ("Peter Muster", "Dresden", "Germany", "JO61UB"),
        "DL1DEMO" => ("Sabine Beispiel", "Chemnitz", "Germany", "JO60LT"),
        "DL5DEMO" => ("Jens Beispiel", "Hamburg", "Germany", "JO43XN"),
        "JA1DEMO" => ("Kenji Beispiel", "Tokio", "Japan", "PM95VQ"),
        "OE1DEMO" => ("Franz Beispiel", "Wien", "Austria", "JN88EE"),
        _ => return None,
    };
    let vorname = name.split(' ').next().unwrap_or("").to_string();
    Some(Info { ruf: ruf.into(), name: name.into(), vorname, qth: qth.into(), land: land.into(), locator: locator.into(), ..Default::default() })
}

/// Statt eines Fotos das Programmsymbol, um die Anzeige zu prüfen.
pub fn foto(ruf: &str) -> Option<gtk::gdk::Texture> {
    const BILD: &[u8] = include_bytes!("../../../packaging/icons/hicolor/256x256/apps/saxlink.png");
    (ruf == "DL2DEMO").then(|| gtk::gdk::Texture::from_bytes(&gtk::glib::Bytes::from_static(BILD)).ok()).flatten()
}

pub fn qsos() -> Vec<Qso> {
    [(1, "DL2DEMO", "Peter", "Dresden", 1_797_100_000, "Antenne neu, G5RV"), (2, "DL1DEMO", "Sabine", "Chemnitz", 1_795_200_000, "Sachsenrunde"), (3, "DL2DEMO", "Peter", "Dresden", 1_791_000_000, "")]
        .into_iter()
        .map(|(id, r, n, q, t, z)| Qso {
            id, ruf: r.into(), beginn: t, ende: t + 900, gesendet: "59".into(), erhalten: "59".into(), name: n.into(), qth: q.into(),
            notiz: z.into(), ueber: "DB0DEMO-R".into(), node: 200006, qrz: if id == 3 { Qrz::Nein } else { Qrz::Fertig }, ..Default::default()
        })
        .collect()
}

fn logbuch() -> Vec<Contacto> {
    let tag = 1_798_502_400; // 29.12.2026, 00:00 UTC
    [("DB0DEMO-R", 200006, 18 * 3600 + 720, 1452), ("*ECHOTEST*", 9999, 18 * 3600, 41), ("OE1DEMO-R", 200033, -20_000, 713), ("DL2DEMO", 200021, -90_000, 1825)]
        .into_iter()
        .map(|(r, no, t, d)| Contacto { indicativo: r.into(), no, inicio: tag + t, duracao: d })
        .collect()
}

pub fn liga_a(s: &mut Session, st: &Station) {
    s.push(Entry::System(Msg::Connected { callsign: st.callsign.clone() }));
    s.state = State::Connected { ip: st.ip, callsign: st.callsign.clone(), name: st.description.clone() };
    s.remote_info = format!("{}\nDL2DEMO\nDL1DEMO-L\nOE1DEMO", st.callsign);
}

/// Eine künstliche Stimme für die Anzeige.
pub fn spur(sendet: bool) -> Vec<f32> {
    thread_local!(static T: Cell<f32> = const { Cell::new(0.0) });
    let t = T.with(|t| t.replace(t.get() + 0.05));
    let silbe = (0.55 + 0.3 * (t * 4.1).sin() + 0.25 * (t * 9.3).sin()).max(0.05) * if sendet { 0.16 } else { 0.11 };
    let f = [500.0 + 180.0 * (t * 1.7).sin(), 1400.0 + 420.0 * (t * 1.1).sin(), 2600.0 + 200.0 * t.sin()];
    (0..echolink::audio::SPUR)
        .map(|i| {
            let x = std::f32::consts::TAU * i as f32 / 8000.0;
            silbe * ((x * 130.0).sin() * 0.5 + (x * f[0]).sin() + 0.45 * (x * f[1]).sin() + 0.2 * (x * f[2]).sin())
        })
        .collect()
}

pub fn starte(app: &Rc<App>, mut cfg: Config, ansicht: &str) {
    cfg.assist.karte_zu |= ansicht == "ortzu";
    if ansicht == "auto" {
        cfg.assist.loggen = echolink::config::Loggen::Automatisch;
    }
    let stationen = STATIONEN
        .iter()
        .enumerate()
        .map(|(i, (r, d, id, b))| Station { callsign: r.to_string(), description: d.to_string(), busy: *b, id: *id, ip: Ipv4Addr::new(192, 0, 2, i as u8 + 10) })
        .collect();
    let (runden, eigene) = (cfg.agenda.clone(), cfg.clone());
    let mut s = Session::demo(cfg, stationen);
    if ansicht != "bereit" {
        let st = s.find("DB0DEMO-R").cloned().unwrap();
        liga_a(&mut s, &st);
        s.push(Entry::Chat("DL2DEMO>Glück auf nach Brand-Erbisdorf!".into()));
        s.push(Entry::Chat("DM1DEMO>Danke, Signal ist sauber. 73".into()));
    }
    {
        let mut z = app.z.borrow_mut();
        z.logbuch = logbuch();
        z.sitzung = Some(s);
    }
    app.richte_ein(&eigene);
    crate::agenda::poe(&app.runden, runden);
    app.fuelle_liste();
    let (app, ansicht) = (app.clone(), ansicht.to_string());
    gtk::glib::timeout_add_local_once(Duration::from_millis(300), move || {
        if let Some(q) = app.z.borrow_mut().qso.as_mut() {
            q.seit = Instant::now().checked_sub(Duration::from_secs(255)).unwrap_or(q.seit);
        }
        let name = ansicht.to_uppercase();
        if ["x", "ohnemenue", "ortzu", "auto"].contains(&ansicht.as_str()) {
            app.assist.suche("DL2DEMO");
        }
        if let Some(r) = [("ort1", "DL5DEMO"), ("ort2", "OE1DEMO"), ("ort3", "JA1DEMO"), ("neu", "DL5DEMO")].into_iter().find(|(a, _)| *a == ansicht).map(|x| x.1) {
            app.assist.suche(r);
        }
        if let Some(s) = app.z.borrow_mut().sitzung.as_mut() {
            match ansicht.as_str() {
                "besetzt" => {
                    s.disconnect();
                    s.setze_besetzt(true);
                }
                "getrennt" => s.trenne_netz(),
                _ => {}
            }
        }
        if ansicht == "trennen" {
            app.netz_knopf();
        }
        if ansicht == "neu" {
            app.zeige_version(echolink::aktuell::Neu { version: "1.0.0".into(), adresse: "https://github.com/".into() });
        }
        if ansicht == "erstes" {
            app.assist.suche("OE1DEMO");
        } else if ansicht == "belegen" {
            app.belege(3);
        } else if ansicht == "belegen2" {
            app.belege(1);
        } else if ansicht == "listezu" {
            app.liste_umschalten();
        } else if ansicht == "favoriten" || ansicht == "umbenennen" {
            app.waehle(Auswahl::Favoriten);
            if ansicht == "umbenennen" {
                app.menue.umbenennen(2);
            }
        } else if ansicht == "zwoelf" {
            app.waehle(Auswahl::Gruppe(1));
            app.merke(|c| while c.neue_gruppe().is_some() {});
            app.fuelle_liste();
        } else if ansicht == "oben" {
            app.waehle(Auswahl::Gruppe(0));
            app.benenne_oben();
        } else if ansicht == "gruppe" {
            app.waehle(Auswahl::Gruppe(0));
        } else if ansicht == "ohnemenue" {
            app.menue_umschalten();
        } else if ansicht == "frage" || ansicht == "frage2" {
            let st = app.z.borrow().sitzung.as_ref().and_then(|s| s.find(if ansicht == "frage" { "DL2DEMO" } else { "DB0TEST-R" }).cloned());
            if let Some(st) = st {
                app.frage_verbinden(&st);
            }
        } else if let Some(n) = ansicht.strip_prefix("start") {
            app.oeffne_einstieg(n.parse().unwrap_or(1));
        } else if ansicht == "zu" {
            app.zeige_leiste(None);
        } else if let Some(i) = LEISTE.iter().position(|x| *x == name) {
            app.zeige_leiste(Some(i));
        } else if let Some(a) = [("KARTE", Auswahl::Karte), ("LOGBUCH", Auswahl::Logbuch), ("RUNDEN", Auswahl::Runden), ("LAENDER", Auswahl::Laender)].into_iter().find(|(n, _)| *n == name) {
            app.waehle(a.1);
        } else if let Some(i) = ansicht.strip_prefix("einstellungen") {
            app.einstellungen(i.trim_start_matches(':').parse().unwrap_or(0), false);
        } else if ansicht == "cq" {
            app.z.borrow_mut().sitzung.as_mut().unwrap().disconnect();
            app.cq();
        }
    });
}
