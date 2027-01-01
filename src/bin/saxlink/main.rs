// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
// Nach LogBeamLink (src/bin/logbeamlink/main.rs), © 2026 Octávio Filipe Pereira Gonçalves, CT7BFV, GPL v3 oder später.
//! SaxLink: ein ruhiges Fenster für das EchoLink-Netz. Links die Stationen, in der Mitte die Verbindung und die
//! Sprechtaste, alles Weitere auf Abruf. Der Netzwerkteil stammt aus LogBeamLink (CT7BFV) und echolink-tui (KI6UIT).
//! `--demo[=ANSICHT]` zeigt Beispielstationen ohne Ton und Netz, für Bilder und zum Ausprobieren.

#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod adif;
mod agenda;
mod assist;
mod chamada_cq;
mod demo;
mod einstellungen;
mod einstieg;
mod gruppen;
mod historico;
mod klangleiste;
#[cfg(windows)]
mod letra;
#[cfg(target_os = "macos")]
mod mac;
mod mapa;
mod menue;
mod netztest;
mod paises;
mod paises_nomes;
mod paises_tabela;
mod qsolog;
mod speicher;
mod standort;
mod stil;
mod textos;
mod vigia;
mod zeichnen;

use echolink::audio;
use echolink::config::{self, Config, ModoPtt};
use echolink::directory::Station;
use echolink::net::Route;
use echolink::qso::{PortBusy, Recusa, State, TX_LIMIT};
use echolink::session::{DirState, Entry, Notice, Notifier, Session, Update, conferencia};
use gtk::prelude::*;
use gtk::{gdk, gio, glib, pango};
use historico::Contacto;
use menue::{Auswahl, Ort, Zahlen};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use stil::{Wahl, klasse, label, rand, senkrecht, text, waagrecht};
use zeichnen::{Analyse, Flaeche, Lage};

const APP_ID: &str = "de.da6nel.SaxLink";
const TAKT: Duration = Duration::from_millis(40);
/// So lange wartet das Schließen auf die Abmeldung beim Verzeichnis.
const ABMELDUNG: Duration = Duration::from_secs(5);
const NEUSTART: &str = "SAXLINK_NEUSTART";
/// Nach dem Empfang wartet VOX, damit der eigene Lautsprecher nicht die Sendung auslöst.
const VOX_PAUSE: Duration = Duration::from_millis(600);
static MELDEN: AtomicBool = AtomicBool::new(true);

const TON_VERBUNDEN: &[(f32, u32)] = &[(523.0, 90), (784.0, 140)];
const TON_GETRENNT: &[(f32, u32)] = &[(784.0, 90), (523.0, 140)];
/// Ganz kurz, nur für einen selbst: Die Sendetaste ist gedrückt.
const TON_SENDEN: &[(f32, u32)] = &[(1250.0, 28)];
/// So lange wartet die Sendung auf diesen Ton, damit ihn das Mikrofon nicht aufnimmt.
const TON_VORLAUF: Duration = Duration::from_millis(50);
const TON_ALARM: &[(f32, u32)] = &[(880.0, 90), (0.0, 50), (1175.0, 120)];
const TON_RUNDE: &[(f32, u32)] = &[(660.0, 120), (0.0, 60), (660.0, 120), (0.0, 60), (880.0, 160)];

const LEISTE: [&str; 4] = ["QSO-ASSIST", "KLANG", "NACHRICHTEN", "DETAILS"];
/// Die Seiten neben dem Menü.
const BEREICHE: [&str; 4] = ["LISTE", "KARTE", "LOGBUCH", "RUNDEN"];

struct Verbindung {
    ruf: String,
    node: u32,
    beginn_utc: i64,
    seit: Instant,
}

struct Zustand {
    sitzung: Option<Session>,
    demo: bool,
    /// So viele Meldungen der Sitzung stehen schon im Fenster.
    gesehen: u64,
    schliesst: Option<Instant>,
    neustart: bool,
    gehalten: bool,
    /// Dann beginnt die Sendung, der Ton davor läuft noch.
    sende_um: Option<Instant>,
    leertaste: bool,
    eingerastet: bool,
    vox: bool,
    vox_bis: Option<Instant>,
    empfang_ende: Option<Instant>,
    qso: Option<Verbindung>,
    logbuch: Vec<Contacto>,
    liste_neu_um: Option<Instant>,
    vorige_liste: Option<vigia::Retrato>,
    hinweis_bis: Option<Instant>,
    cq: Option<chamada_cq::Chamada>,
    minute: i64,
    /// Uhrzeit der letzten Prüfung, ob das neue Rufzeichen freigeschaltet ist.
    geprueft: Option<String>,
    /// Ungelesene Nachrichten.
    neu: bool,
    sichern_um: Option<Instant>,
    auswahl: Auswahl,
    /// Die aufgeklappte Region.
    offen: Option<Ort>,
    nur_freie: bool,
    zahlen: Zahlen,
    log_qsos: bool,
    suche: String,
    analyse: Analyse,
}

struct App {
    /// Kleiner Bildschirm: engere Spalten.
    schmal: bool,
    /// Breite des Bildschirms.
    schirm: i32,
    fenster: gtk::ApplicationWindow,
    /// Der Status: Punkt, Text, FREI oder BESETZT und der Knopf.
    netz: gtk::Box,
    netz_text: gtk::Label,
    frei: Wahl,
    b_netz: gtk::Button,
    rufzeichen: gtk::Label,
    /// Der schmale Streifen mit dem Plus, wenn das Menü ausgeblendet ist.
    menue_zu: gtk::Box,
    /// Dasselbe für die Stationsliste.
    liste_zu: gtk::Box,
    speicher: speicher::Tasten,
    /// Alles im Fenster; hierüber schwebt eine Station, die gerade gezogen wird.
    ganz: gtk::Overlay,
    zug: gruppen::ZugFeld,
    b_leiste: gtk::Button,
    menue: menue::Menue,
    stapel: gtk::Stack,
    mitte: gtk::Box,
    leiste: gtk::Box,
    leiste_stapel: gtk::Stack,
    leiste_wahl: Wahl,
    // Stationen
    titel: gtk::Label,
    untertitel: gtk::Label,
    b_land: gtk::Button,
    /// Der Stift neben dem Namen einer Gruppe und das Feld, das er öffnet.
    b_stift: gtk::Button,
    titel_feld: gtk::Entry,
    titel_gruppe: Cell<Option<usize>>,
    suche: gtk::SearchEntry,
    b_frei: gtk::ToggleButton,
    listen: gtk::Stack,
    laender: gtk::ListBox,
    liste: gio::ListStore,
    sieb: gtk::CustomFilter,
    gesiebt: gtk::FilterListModel,
    sortiert: gtk::SortListModel,
    lv: gtk::ListView,
    leer: gtk::Label,
    b_cq: gtk::Button,
    // Verbindung
    lage: gtk::Label,
    gross: gtk::Label,
    ort: gtk::Label,
    welle: Flaeche,
    taste: Flaeche,
    taste_text: gtk::Label,
    taste_hinweis: gtk::Label,
    k_rasten: gtk::Button,
    k_aufnahme: gtk::Button,
    k_trennen: gtk::Button,
    t_aufnahme: gtk::Label,
    t_trennen: gtk::Label,
    hinweis: gtk::Label,
    roger: Wahl,
    // Karte, Logbuch, Runden
    karte: mapa::Mapa,
    log_liste: gio::ListStore,
    log_leer: gtk::Label,
    runden: Rc<agenda::Pagina>,
    // Leiste
    assist: Rc<assist::Assist>,
    dabei: gtk::Label,
    chat: gtk::ListBox,
    chat_rolle: gtk::ScrolledWindow,
    chat_feld: gtk::Entry,
    spektrum: Flaeche,
    werte: HashMap<&'static str, gtk::Label>,
    laut: gtk::Scale,
    laut_text: gtk::Label,
    laut_symbol: gtk::Stack,
    b_laut: gtk::Button,
    b_neu: gtk::Button,
    neu: RefCell<Option<echolink::aktuell::Neu>>,
    dunkel: gtk::Box,
    /// Ein Dateifenster von Windows ist offen, das GTK nicht kennt.
    datei_offen: Cell<bool>,
    einstieg: RefCell<Option<Rc<einstieg::Einstieg>>>,
    z: RefCell<Zustand>,
}

fn main() -> glib::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--netztest") {
        return netztest::bei_installation();
    }
    if std::env::var_os(NEUSTART).is_some() {
        // SAFETY: noch läuft kein zweiter Thread
        unsafe { std::env::remove_var(NEUSTART) };
        std::thread::sleep(Duration::from_millis(1500));
    }
    echolink::log::init();
    #[cfg(target_os = "macos")]
    mac::vorbereiten();
    let ansicht = args.iter().find_map(|a| a.strip_prefix("--demo")).map(|r| r.trim_start_matches('=').to_string());
    let app = gtk::Application::builder().application_id(APP_ID).flags(gio::ApplicationFlags::NON_UNIQUE).build();
    let laufend: Rc<RefCell<Option<Rc<App>>>> = Rc::default();
    {
        let laufend = laufend.clone();
        app.connect_activate(move |app| *laufend.borrow_mut() = Some(baue(app, ansicht.clone())));
    }
    let code = app.run_with_args(&args[..1]);
    let neustart = laufend.borrow().as_ref().is_some_and(|a| a.z.borrow().neustart);
    if neustart {
        let exe = std::env::current_exe().unwrap_or_else(|_| "saxlink".into());
        if let Err(e) = std::process::Command::new(exe).args(&args[1..]).env(NEUSTART, "1").spawn() {
            echolink::log!("restart failed: {e}");
        }
    }
    code
}

// ── Kleine Helfer ───────────────────────────────────────────────────────────────────────────────────────────────

fn objekt<T: Clone + 'static>(o: &glib::Object) -> Option<T> {
    o.downcast_ref::<glib::BoxedAnyObject>().and_then(|b| b.try_borrow::<T>().ok().map(|r| r.clone()))
}

fn jetzt_utc() -> i64 {
    glib::DateTime::now_utc().map(|d| d.to_unix()).unwrap_or(0)
}

fn utc(sekunden: i64, format: &str) -> String {
    glib::DateTime::from_unix_utc(sekunden).ok().and_then(|d| d.format(format).ok()).map(|s| s.to_string()).unwrap_or_default()
}

/// 6623 wird zu "6.623".
fn tausender(n: usize) -> String {
    let s = n.to_string();
    let mut aus = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            aus.push('.');
        }
        aus.push(c);
    }
    aus
}

/// So viele Stationen sind dort gerade verbunden, bei Konferenzen auch, wie viele Platz haben.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Belegung {
    da: u32,
    platz: Option<u32>,
}

impl Belegung {
    fn text(self) -> String {
        match (self.da, self.platz) {
            (n, Some(p)) => format!("{n} von {p} Stationen verbunden"),
            (1, None) => "1 Station verbunden".into(),
            (n, None) => format!("{n} Stationen verbunden"),
        }
    }
}

/// "Konferenz [3/50]" wird zu ("Konferenz", 3 von 50), "Freiberg   (2)" zu ("Freiberg", 2). Die Zahl schreiben
/// EchoLink und SvxLink selbst ans Ende der Beschreibung; ohne sie ist nichts bekannt, oder niemand verbunden.
fn belegung(beschreibung: &str) -> (String, Option<Belegung>) {
    let zahl = |t: &str| Some(t.trim()).filter(|t| (1..=4).contains(&t.len()) && t.chars().all(|c| c.is_ascii_digit())).and_then(|t| t.parse::<u32>().ok());
    let gut = |b: Belegung| Some(b).filter(|b| b.da > 0);
    if let Some(i) = beschreibung.rfind('[')
        && let Some(j) = beschreibung[i..].find(']')
        && let Some((a, b)) = beschreibung[i + 1..i + j].split_once('/')
        && let (Some(da), Some(platz)) = (zahl(a), zahl(b))
    {
        let rest = format!("{} {}", beschreibung[..i].trim_end(), beschreibung[i + j + 1..].trim_start());
        return (rest.trim().to_string(), gut(Belegung { da, platz: Some(platz) }));
    }
    let t = beschreibung.trim();
    if let Some((vorn, n)) = t.strip_suffix(')').and_then(|t| t.rsplit_once('('))
        && let Some(da) = zahl(n)
    {
        return (vorn.trim().to_string(), gut(Belegung { da, platz: None }));
    }
    (t.to_string(), None)
}

fn sperre(liste: &[String]) -> Option<Recusa> {
    if liste.is_empty() {
        return None;
    }
    let liste = liste.to_vec();
    Some(Arc::new(move |ruf: &str| {
        let r = ruf.trim().to_uppercase();
        let basis = r.split('-').next().unwrap_or("").to_string();
        let land = paises::codigo(&r);
        liste.iter().any(|x| *x == r || *x == basis || land.is_some_and(|l| l == x))
    }))
}

/// Eine Benachrichtigung des Systems. Die Texte stehen in Umgebungsvariablen und nie im Skript: Was aus dem Netz
/// kommt, kann so nie zu einem Befehl werden.
#[cfg(windows)]
fn melde_system(titel: &str, inhalt: &str) {
    use std::os::windows::process::CommandExt;
    const OHNE_FENSTER: u32 = 0x0800_0000;
    const SKRIPT: &str = "$ErrorActionPreference='Stop';\
        [void][Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime];\
        $x=[Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02);\
        $t=$x.GetElementsByTagName('text');\
        [void]$t.Item(0).AppendChild($x.CreateTextNode($env:SAXLINK_TITEL));\
        [void]$t.Item(1).AppendChild($x.CreateTextNode($env:SAXLINK_INHALT));\
        [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($env:SAXLINK_AUMID).Show([Windows.UI.Notifications.ToastNotification]::new($x))";
    if !MELDEN.load(Ordering::Relaxed) {
        return;
    }
    let (titel, inhalt) = (titel.to_string(), inhalt.to_string());
    std::thread::spawn(move || {
        let _ = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", SKRIPT])
            .env("SAXLINK_TITEL", &titel)
            .env("SAXLINK_INHALT", &inhalt)
            .env("SAXLINK_AUMID", APP_ID)
            .creation_flags(OHNE_FENSTER)
            .status();
    });
}

#[cfg(target_os = "macos")]
fn melde_system(titel: &str, inhalt: &str) {
    if MELDEN.load(Ordering::Relaxed) {
        let _ = std::process::Command::new("osascript")
            .args(["-e", "on run argv", "-e", "display notification (item 2 of argv) with title (item 1 of argv)", "-e", "end run", "--", titel, inhalt])
            .spawn();
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn melde_system(titel: &str, inhalt: &str) {
    if MELDEN.load(Ordering::Relaxed) {
        let _ = std::process::Command::new("notify-send").args(["-a", "SAXLINK", "--", titel, inhalt]).spawn();
    }
}

fn ton(s: &Session, folge: &[(f32, u32)]) {
    if s.cfg.sons {
        s.audio.shared.toca(&audio::tons(folge));
    }
}

fn dialog(fenster: &gtk::ApplicationWindow, titel: &str, inhalt: &str) {
    let w = gtk::Window::builder().title("SAXLINK").transient_for(fenster).modal(true).resizable(false).default_width(460).build();
    w.add_css_class("frage");
    let leer = waagrecht(0);
    leer.set_visible(false);
    w.set_titlebar(Some(&leer));
    let k = senkrecht(8);
    rand(&k, 24, 26, 22);
    k.append(&label(titel, &["auswahl-titel"]));
    let l = label(inhalt, &["leise"]);
    l.set_wrap(true);
    l.set_max_width_chars(52);
    k.append(&l);
    let ok = gtk::Button::with_label("OK");
    ok.add_css_class("an");
    ok.add_css_class("hoch");
    ok.set_halign(gtk::Align::End);
    ok.set_margin_top(12);
    let w2 = w.downgrade();
    ok.connect_clicked(move |_| {
        if let Some(w) = w2.upgrade() {
            w.close();
        }
    });
    k.append(&ok);
    w.set_child(Some(&k));
    w.set_default_widget(Some(&ok));
    w.present();
    ok.grab_focus();
}

/// Eine kurze Rückfrage; `ja` läuft nur nach dem rechten Knopf.
fn rueckfrage(fenster: &gtk::ApplicationWindow, frage: &str, gross: &str, inhalt: &str, knopf: &str, ja: impl Fn() + 'static) {
    rueckfrage_mit(fenster, frage, gross, inhalt, vec![(knopf, Box::new(ja))], || {});
}

/// Rückfrage mit ABBRECHEN und einem oder mehreren Knöpfen; der letzte ist die Vorgabe. `nein` gilt auch für Esc und Schließen.
fn rueckfrage_mit(fenster: &gtk::ApplicationWindow, frage: &str, gross: &str, inhalt: &str, knoepfe: Vec<(&str, Box<dyn Fn()>)>, nein: impl Fn() + 'static) {
    let w = gtk::Window::builder().title("SAXLINK").transient_for(fenster).modal(true).resizable(false).default_width(420).build();
    w.add_css_class("frage");
    let leer = waagrecht(0);
    leer.set_visible(false);
    w.set_titlebar(Some(&leer));
    let k = senkrecht(4);
    rand(&k, 24, 26, 22);
    k.append(&label(frage, &["ueberschrift"]));
    let g = label(gross, &["mono", "frage-ruf"]);
    g.set_ellipsize(pango::EllipsizeMode::End);
    g.set_max_width_chars(18);
    k.append(&g);
    let l = label(inhalt, &["warnung"]);
    l.set_wrap(true);
    l.set_max_width_chars(44);
    k.append(&l);
    let u = waagrecht(10);
    u.set_margin_top(18);
    u.set_homogeneous(true);
    k.append(&u);
    w.set_child(Some(&k));
    let gewaehlt = Rc::new(Cell::new(false));
    let g = gewaehlt.clone();
    w.connect_close_request(move |_| {
        if !g.replace(true) {
            nein();
        }
        glib::Propagation::Proceed
    });
    let zu = |w: &gtk::Window| {
        let w = w.downgrade();
        move || {
            if let Some(w) = w.upgrade() {
                w.close();
            }
        }
    };
    let b = gtk::Button::with_label("ABBRECHEN");
    b.add_css_class("hoch");
    let z = zu(&w);
    b.connect_clicked(move |_| z());
    u.append(&b);
    let mut letzter = b;
    for (t, tu) in knoepfe {
        let b = gtk::Button::with_label(t);
        b.add_css_class("hoch");
        let (z, g) = (zu(&w), gewaehlt.clone());
        b.connect_clicked(move |_| {
            g.set(true);
            z();
            tu();
        });
        u.append(&b);
        letzter = b;
    }
    letzter.add_css_class("an");
    w.set_default_widget(Some(&letzter));
    let esc = gtk::EventControllerKey::new();
    let z = zu(&w);
    esc.connect_key_pressed(move |_, t, _, _| {
        if t == gdk::Key::Escape {
            z();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    w.add_controller(esc);
    w.present();
    letzter.grab_focus();
}

fn sichere_klang(z: &Zustand) {
    let Some(a) = z.sitzung.as_ref().filter(|_| !z.demo).map(|s| s.cfg.audio.clone()) else { return };
    if let Err(e) = config::actualiza(|c| {
        c.audio.klang_mikrofon = a.klang_mikrofon.clone();
        c.audio.klang_empfang = a.klang_empfang.clone();
        c.audio.rx_volume = a.rx_volume;
    }) {
        echolink::log!("sound settings not saved: {e:#}");
    }
}

/// Was die Gegenstation über die Anwesenden mitteilt.
fn anwesende(s: &Session) -> String {
    if !s.connected() {
        return "Niemand".into();
    }
    if let Some(c) = conferencia(&s.remote_conf) {
        let v: Vec<String> = c.estacoes.iter().map(|(ruf, _, spricht)| if *spricht { format!("{ruf} spricht") } else { ruf.clone() }).collect();
        return if v.is_empty() { c.titulo } else { v.join("\n") };
    }
    let t: Vec<&str> = s.remote_info.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if t.is_empty() { "Keine Angaben der Station".into() } else { t.join("\n") }
}

// ── Aktionen ────────────────────────────────────────────────────────────────────────────────────────────────────

impl App {
    fn hinweise(&self, t: &str) {
        text(&self.hinweis, t);
        self.z.borrow_mut().hinweis_bis = Some(Instant::now() + Duration::from_secs(14));
    }

    /// Ändert die Einstellungen jetzt und in der Datei.
    fn merke(&self, aendere: impl Fn(&mut Config)) {
        let fehler = {
            let mut z = self.z.borrow_mut();
            let demo = z.demo;
            let Some(s) = z.sitzung.as_mut() else { return };
            aendere(&mut s.cfg);
            if demo { None } else { config::actualiza(|c| aendere(c)).err() }
        };
        if let Some(e) = fehler {
            self.hinweise(&format!("Die Einstellungen ließen sich nicht speichern: {e:#}"));
        }
    }

    /// Sprechtaste oder Leertaste gedrückt (an) oder losgelassen.
    fn sprich(&self, an: bool) {
        let mut z = self.z.borrow_mut();
        let z = &mut *z;
        let Some(s) = z.sitzung.as_mut() else { return };
        if !s.connected() {
            (z.gehalten, z.sende_um) = (false, None);
            return;
        }
        // eingerastet schaltet jeder Druck um, sonst gilt es, solange die Taste gehalten wird
        let senden = if z.eingerastet {
            if !an {
                return;
            }
            !(s.transmitting() || z.sende_um.is_some())
        } else {
            if z.gehalten == an {
                return;
            }
            z.gehalten = an;
            an
        };
        if senden && s.cfg.ton_senden && !s.transmitting() {
            s.audio.shared.piepe(&audio::tons(TON_SENDEN));
            z.sende_um = Some(Instant::now() + TON_VORLAUF);
        } else {
            z.sende_um = None;
            s.ptt(senden);
        }
    }

    fn raste(&self) {
        let mut z = self.z.borrow_mut();
        z.eingerastet = !z.eingerastet;
        if !z.eingerastet && !z.gehalten {
            z.sende_um = None;
            if let Some(s) = z.sitzung.as_mut() && s.transmitting() {
                s.ptt(false);
            }
        }
    }

    /// Beginnt die Sendung, sobald der Ton der Sendetaste vorbei ist.
    fn sende_schritt(&self) {
        let mut z = self.z.borrow_mut();
        let z = &mut *z;
        if z.sende_um.is_some_and(|t| Instant::now() >= t) {
            z.sende_um = None;
            if let Some(s) = z.sitzung.as_mut() && s.connected() {
                s.ptt(true);
            }
        }
    }

    // ── Lautstärke: 100 % ist das Doppelte der empfangenen Lautstärke, 50 % ihre eigene

    /// Der Regler wurde bewegt.
    fn stelle_laut(&self, prozent: f64) {
        {
            let mut z = self.z.borrow_mut();
            let z = &mut *z;
            let Some(s) = z.sitzung.as_mut() else { return };
            let v = prozent as f32 / 50.0;
            if (s.audio.shared.rx_volume() - v).abs() > 0.004 {
                s.audio.shared.set_rx_volume(v);
                // stumm gilt nur für jetzt: Nach dem nächsten Start ist wieder etwas zu hören
                if v > 0.0 {
                    s.cfg.audio.rx_volume = v;
                    z.sichern_um = Some(Instant::now() + Duration::from_millis(900));
                }
            }
        }
        self.zeige_laut();
    }

    fn stumm(&self) {
        let neu = {
            let z = self.z.borrow();
            let Some(s) = z.sitzung.as_ref() else { return };
            if s.audio.shared.rx_volume() > 0.0 { 0.0 } else { s.cfg.audio.rx_volume.max(0.02) }
        };
        self.stelle_laut(neu as f64 * 50.0);
    }

    fn zeige_laut(&self) {
        let v = self.z.borrow().sitzung.as_ref().map(|s| s.audio.shared.rx_volume());
        for w in [self.laut.upcast_ref::<gtk::Widget>(), self.b_laut.upcast_ref()] {
            w.set_sensitive(v.is_some());
        }
        let prozent = (v.unwrap_or(1.0) as f64 * 50.0).round().min(100.0);
        if (self.laut.value() - prozent).abs() >= 0.5 {
            self.laut.set_value(prozent);
        }
        let stumm = prozent < 0.5;
        text(&self.laut_text, &if stumm { "AUS".to_string() } else { format!("{prozent:.0} %") });
        self.laut_symbol.set_visible_child_name(if stumm { "stumm" } else { "laut" });
        klasse(&self.b_laut, "stumm", stumm);
        self.b_laut.set_tooltip_text(Some(if stumm { "Ton wieder einschalten" } else { "Stumm schalten" }));
    }

    // ── Neue Vollversion

    fn suche_version(self: &Rc<Self>) {
        let a = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let neu = gio::spawn_blocking(echolink::aktuell::suche).await.ok().flatten();
            if let (Some(a), Some(n)) = (a.upgrade(), neu) {
                a.zeige_version(n);
            }
        });
    }

    pub fn zeige_version(&self, n: echolink::aktuell::Neu) {
        self.b_neu.set_label(&format!("↓  VERSION {} LADEN", n.version));
        self.b_neu.set_visible(true);
        *self.neu.borrow_mut() = Some(n);
    }

    fn lade_version(&self) {
        if let Some(n) = self.neu.borrow().as_ref() {
            gtk::UriLauncher::new(&n.adresse).launch(Some(&self.fenster), None::<&gio::Cancellable>, |_| {});
        }
    }

    /// Liegt ein anderes Fenster des Programms darüber, wird die Oberfläche dunkler.
    fn dunkel_schritt(&self) {
        let offen = self.datei_offen.get()
            || gtk::Window::list_toplevels().iter().filter_map(|w| w.downcast_ref::<gtk::Window>()).any(|w| w != self.fenster.upcast_ref::<gtk::Window>() && w.is_visible() && w.transient_for().is_some());
        if self.dunkel.is_visible() != offen {
            self.dunkel.set_visible(offen);
            klasse(&self.fenster, "abgedunkelt", offen);
        }
    }

    /// Getrennt von EchoLink lässt sich keine Station rufen.
    fn ist_getrennt(&self) -> bool {
        let g = self.z.borrow().sitzung.as_ref().is_some_and(|s| s.getrennt());
        if g {
            self.hinweise("Du bist von EchoLink getrennt. Mit VERBINDEN oben links gehst du wieder online.");
        }
        g
    }

    /// Der Knopf im Status oben: trennen, verbinden oder nach einer Störung noch einmal versuchen.
    fn netz_knopf(self: &Rc<Self>) {
        let (dabei, trennen) = {
            let z = self.z.borrow();
            let Some(s) = z.sitzung.as_ref() else { return };
            let dabei = match &s.state {
                State::Connected { callsign, .. } => Some(callsign.clone()),
                State::Connecting { label, .. } => Some(label.split(' ').next().unwrap_or("").to_string()),
                State::Idle => None,
            };
            (dabei, !s.getrennt() && s.dir_state != DirState::Error)
        };
        if !trennen {
            if let Some(s) = self.z.borrow_mut().sitzung.as_mut() {
                s.verbinde_netz();
            }
            return;
        }
        let Some(ruf) = dabei else { return self.trenne_netz() };
        let a = Rc::downgrade(self);
        rueckfrage(&self.fenster, "VON ECHOLINK TRENNEN?", &ruf, "Deine Verbindung mit dieser Station wird dabei beendet.", "TRENNEN", move || {
            if let Some(a) = a.upgrade() {
                a.trenne_netz();
            }
        });
    }

    fn trenne_netz(&self) {
        let mut z = self.z.borrow_mut();
        let z = &mut *z;
        // ein laufender CQ-Ruf endet mit
        z.cq = None;
        (z.gehalten, z.sende_um) = (false, None);
        if let Some(s) = z.sitzung.as_mut() {
            s.trenne_netz();
        }
    }

    /// Der Status oben neben dem Rufzeichen.
    fn zeige_netz(&self, s: &Session) {
        let (art, t, knopf) = if s.getrennt() {
            ("aus", "NICHT VERBUNDEN", "VERBINDEN")
        } else {
            match s.dir_state {
                DirState::Online | DirState::Busy => ("an", "ECHOLINK VERBUNDEN", "TRENNEN"),
                DirState::Error => ("fehler", "KEINE VERBINDUNG ZU ECHOLINK", "ERNEUT VERSUCHEN"),
                DirState::LoggingOff | DirState::Off => ("laeuft", "ABMELDUNG LÄUFT", "TRENNEN"),
                DirState::LoggingIn => ("laeuft", "VERBINDE MIT ECHOLINK", "ABBRECHEN"),
            }
        };
        self.netz.set_visible(true);
        for a in ["an", "aus", "laeuft", "fehler"] {
            klasse(&self.netz, a, a == art);
        }
        text(&self.netz_text, t);
        if self.b_netz.label().as_deref() != Some(knopf) {
            self.b_netz.set_label(knopf);
        }
        self.b_netz.set_sensitive(s.dir_state != DirState::LoggingOff);
        // im QSO gilt man immer als besetzt, danach wieder die eigene Wahl
        let im_qso = s.connected();
        self.frei.kasten.set_visible(art == "an");
        self.frei.kasten.set_sensitive(!im_qso);
        self.frei.kasten.set_tooltip_text(Some(if im_qso { "Während einer Verbindung giltst du automatisch als besetzt" } else { "So sehen dich andere in der Stationsliste. Besetzt wirst du nicht angerufen." }));
        self.frei.zeige(Some((im_qso || s.besetzt()) as usize));
    }

    fn verbinde(&self, st: &Station) {
        if self.ist_getrennt() {
            return;
        }
        let mut z = self.z.borrow_mut();
        let demo = z.demo;
        let Some(s) = z.sitzung.as_mut() else { return };
        if matches!(&s.state, State::Connected { callsign, .. } if callsign.eq_ignore_ascii_case(&st.callsign)) {
            return;
        }
        if demo { demo::liga_a(s, st) } else { s.connect(st) }
    }

    pub fn oeffne_einstieg(self: &Rc<Self>, seite: usize) {
        // erst loslassen, dann schließen: das Schließen greift selbst auf das Feld zu
        let alt = self.einstieg.borrow_mut().take();
        if let Some(e) = alt {
            e.fenster.close();
        }
        let e = einstieg::oeffne(self, seite);
        let a = Rc::downgrade(self);
        e.fenster.connect_close_request(move |_| {
            if let Some(a) = a.upgrade() {
                a.einstieg.borrow_mut().take();
            }
            glib::Propagation::Proceed
        });
        *self.einstieg.borrow_mut() = Some(e);
        self.zeige_warten();
    }

    pub fn eigenes_rufzeichen(&self) -> String {
        self.z.borrow().sitzung.as_ref().map(|s| s.cfg.callsign.clone()).unwrap_or_default()
    }

    /// Meldet ein neues Rufzeichen bei EchoLink an.
    pub fn registriere(self: &Rc<Self>, c: Config) -> Result<(), String> {
        config::save(&c).map_err(|e| format!("Die Angaben ließen sich nicht speichern: {e:#}"))?;
        let laeuft = self.z.borrow().sitzung.is_some();
        if laeuft {
            // Rufzeichen und Passwort gelten erst nach einem Neustart
            self.z.borrow_mut().neustart = true;
            let f = self.fenster.clone();
            glib::idle_add_local_once(move || f.close());
            return Ok(());
        }
        self.starte(c);
        if self.z.borrow().sitzung.is_some() { Ok(()) } else { Err("SaxLink konnte nicht starten.".into()) }
    }

    fn wartet(&self) -> bool {
        self.z.borrow().sitzung.as_ref().is_some_and(|s| s.cfg.registrierung)
    }

    pub fn pruefe_freischaltung(&self) {
        if let Some(s) = self.z.borrow_mut().sitzung.as_mut() {
            s.refresh();
        }
        if let Some(e) = self.einstieg.borrow().as_ref() {
            e.warte(&self.eigenes_rufzeichen(), "Wird gerade geprüft …");
        }
    }

    fn zeige_warten(&self) {
        let z = self.z.borrow();
        let (Some(s), Some(e)) = (z.sitzung.as_ref(), self.einstieg.borrow().clone()) else { return };
        let stand = match (&z.geprueft, &s.dir_state) {
            (_, DirState::Error) => "EchoLink nimmt die Anmeldung gerade nicht an. Prüfe die Internetverbindung. Gehörte das Rufzeichen früher jemand anderem, wende dich über echolink.org an den Support.".to_string(),
            (Some(t), _) => format!("Noch nicht freigeschaltet, zuletzt geprüft um {t} Uhr"),
            (None, _) => "Die Anmeldung läuft …".into(),
        };
        e.warte(&s.cfg.callsign, &stand);
    }

    /// Merkt an der Länge der Stationsliste, dass EchoLink das neue Rufzeichen freigeschaltet hat.
    fn freischaltung_schritt(self: &Rc<Self>, neue_liste: bool) {
        if !self.wartet() {
            return;
        }
        if neue_liste {
            let (n, zeit) = (self.z.borrow().sitzung.as_ref().map_or(0, |s| s.stations.len()), glib::DateTime::now_local().ok().and_then(|d| d.format("%H:%M").ok()));
            self.z.borrow_mut().geprueft = zeit.map(|t| t.to_string());
            if n >= einstieg::VOLLE_LISTE {
                self.merke(|c| {
                    c.registrierung = false;
                    c.email.clear();
                });
                melde_system("SAXLINK", "Dein Rufzeichen ist freigeschaltet. Viel Freude beim Funken!");
                ton(self.z.borrow().sitzung.as_ref().unwrap(), TON_RUNDE);
                self.oeffne_einstieg(5);
                return;
            }
        }
        self.zeige_warten();
    }

    pub fn tontest(self: &Rc<Self>) {
        if let Some(st) = self.station("*ECHOTEST*") {
            self.verbinde(&st);
            self.hinweise("Tontest: Halte SPRECHEN gedrückt, sag etwas und lass los. Gleich darauf hörst du dich selbst.");
        }
    }

    fn station(&self, ziel: &str) -> Option<Station> {
        let st = {
            let z = self.z.borrow();
            let s = z.sitzung.as_ref()?;
            match ziel.trim().parse::<u32>() {
                Ok(id) => s.stations.iter().find(|x| x.id == id).cloned(),
                Err(_) => s.find(ziel.trim()).cloned(),
            }
        };
        if st.is_none() {
            self.hinweise(&format!("{} ist gerade nicht online.", ziel.trim()));
        }
        st
    }

    /// Fragt nach, bevor eine Station aus der Liste gerufen wird.
    fn frage_verbinden(self: &Rc<Self>, st: &Station) {
        if self.ist_getrennt() {
            return;
        }
        let bisher = {
            let z = self.z.borrow();
            match z.sitzung.as_ref().map(|s| &s.state) {
                None => return,
                Some(State::Connected { callsign, .. }) if callsign.eq_ignore_ascii_case(&st.callsign) => return,
                Some(State::Connected { callsign, .. }) => Some(callsign.clone()),
                _ => None,
            }
        };
        let w = gtk::Window::builder().title("Verbinden").transient_for(&self.fenster).modal(true).resizable(false).default_width(420).build();
        w.add_css_class("frage");
        // ohne Titelleiste: die Frage steht für sich
        let leer = waagrecht(0);
        leer.set_visible(false);
        w.set_titlebar(Some(&leer));
        let k = senkrecht(4);
        rand(&k, 24, 26, 22);
        k.append(&label("VERBINDUNG HERSTELLEN?", &["ueberschrift"]));
        k.append(&label(&st.callsign, &["mono", "frage-ruf"]));
        let (ort, belegt) = belegung(&st.description);
        for t in [ort, format!("Node {}", st.id)] {
            let l = label(&t, &["leise"]);
            l.set_wrap(true);
            l.set_max_width_chars(44);
            k.append(&l);
        }
        if let Some(b) = belegt {
            let z = waagrecht(6);
            z.add_css_class("zahl-verbunden");
            z.set_margin_top(4);
            z.append(&menue::symbol_gross(menue::S_KONFERENZ, 16));
            z.append(&label(&b.text().replace(" verbunden", if b.da == 1 && b.platz.is_none() { " ist gerade verbunden" } else { " sind gerade verbunden" }), &[]));
            k.append(&z);
        }
        let mut warnung = Vec::new();
        if st.busy {
            warnung.push("Die Station ist gerade besetzt.".to_string());
        }
        if let Some(b) = bisher {
            warnung.push(format!("Deine Verbindung mit {b} wird dabei beendet."));
        }
        if !warnung.is_empty() {
            let l = label(&warnung.join(" "), &["warnung"]);
            l.set_wrap(true);
            l.set_max_width_chars(44);
            l.set_margin_top(8);
            k.append(&l);
        }
        let u = waagrecht(10);
        u.set_margin_top(18);
        u.set_homogeneous(true);
        let nein = gtk::Button::with_label("ABBRECHEN");
        let ja = gtk::Button::with_label("VERBINDEN");
        ja.add_css_class("an");
        for b in [&nein, &ja] {
            b.add_css_class("hoch");
            u.append(b);
        }
        k.append(&u);
        w.set_child(Some(&k));
        w.set_default_widget(Some(&ja));
        let w2 = w.clone();
        nein.connect_clicked(move |_| w2.close());
        let (a, w2, st) = (self.clone(), w.clone(), st.clone());
        ja.connect_clicked(move |_| {
            w2.close();
            a.verbinde(&st);
        });
        let esc = gtk::EventControllerKey::new();
        let w2 = w.downgrade();
        esc.connect_key_pressed(move |_, t, _, _| {
            if t == gdk::Key::Escape && let Some(w) = w2.upgrade() {
                w.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        w.add_controller(esc);
        w.present();
        ja.grab_focus();
    }

    fn trenne(&self) {
        let mut z = self.z.borrow_mut();
        if let Some(s) = z.sitzung.as_mut() {
            s.disconnect();
        }
    }

    fn aufnahme(&self) {
        let (laeuft, sh, ruf, demo) = {
            let z = self.z.borrow();
            let Some(s) = z.sitzung.as_ref() else { return };
            let ruf = match &s.state {
                State::Connected { callsign, .. } => callsign.replace(['*', '/', '\\'], ""),
                _ => String::new(),
            };
            (s.audio.shared.a_gravar().is_some(), s.audio.shared.clone(), ruf, z.demo)
        };
        if laeuft {
            self.beende_aufnahme(&sh);
        } else if ruf.is_empty() || demo {
            self.hinweise("Aufnehmen geht, sobald du mit einer Station verbunden bist.");
        } else {
            let ordner = dirs::audio_dir().or_else(|| dirs::home_dir().map(|h| h.join("Music"))).unwrap_or_default().join("SaxLink");
            let name = format!("{ruf}_{}UTC.wav", utc(jetzt_utc(), "%Y-%m-%d_%H%M%S"));
            match sh.grava_inicia(&ordner.join(&name)) {
                Ok(()) => self.hinweise("Die Aufnahme läuft."),
                Err(e) => self.hinweise(&format!("Die Aufnahme startet nicht: {e}")),
            }
        }
    }

    fn beende_aufnahme(&self, sh: &audio::Shared) {
        match sh.grava_para() {
            Some(Ok((pfad, d))) => self.hinweise(&format!("Aufnahme gesichert ({}): {}", historico::duracao(d.as_secs()), pfad.display())),
            Some(Err(e)) => self.hinweise(&format!("Die Aufnahme ließ sich nicht sichern: {e}")),
            None => {}
        }
    }

    fn cq(self: &Rc<Self>) {
        if self.z.borrow_mut().cq.take().is_some() {
            return self.hinweise("Der CQ-Ruf ist beendet.");
        }
        let Some(wahl) = self.z.borrow().sitzung.as_ref().map(|s| s.cfg.cq.clone()) else { return };
        let app = self.clone();
        chamada_cq::abre(&self.fenster, &wahl, move |wahl| {
            app.merke(|c| c.cq = wahl.clone());
            let mut z = app.z.borrow_mut();
            let z = &mut *z;
            let Some(s) = z.sitzung.as_mut() else { return };
            if s.state != State::Idle || z.cq.is_some() || s.getrennt() {
                return;
            }
            // wer CQ ruft, will angerufen werden
            s.setze_besetzt(false);
            z.cq = Some(if z.demo {
                chamada_cq::Chamada::demonstracao()
            } else {
                let p = chamada_cq::pedido(&s.cfg, matches!(s.route, Route::Proxy(..)), &z.logbuch);
                chamada_cq::Chamada::comeca(s.cfg.password.clone(), p)
            });
        });
    }

    /// Alle 40 ms: Was der CQ-Ruf meldet.
    fn cq_schritt(&self) {
        use chamada_cq::Evento;
        let ereignis = self.z.borrow().cq.as_ref().and_then(|c| c.evento());
        let mut verbinde = None;
        let meldung = match ereignis {
            Some(Evento::Comecou) => Some("CQ läuft. Sobald jemand passt, verbindet SaxLink dich.".to_string()),
            Some(Evento::Par { indicativo, endereco }) => {
                let bekannt = self.z.borrow().sitzung.as_ref().and_then(|s| s.find(&indicativo).cloned());
                verbinde = Some(bekannt.unwrap_or(Station {
                    callsign: indicativo.clone(),
                    description: String::new(),
                    busy: false,
                    id: 0,
                    ip: endereco.unwrap_or(std::net::Ipv4Addr::UNSPECIFIED),
                }));
                Some(format!("{indicativo} antwortet auf dein CQ."))
            }
            Some(Evento::NaoComecou(d)) => Some(format!("CQ ist gerade nicht möglich: {d}")),
            Some(Evento::Acabou) => Some("Niemand hat auf dein CQ geantwortet.".into()),
            Some(Evento::Erro(d)) => Some(format!("Der CQ-Ruf wurde abgebrochen: {d}")),
            None => None,
        };
        if let Some(m) = &meldung {
            if !m.starts_with("CQ läuft") {
                self.z.borrow_mut().cq = None;
            }
            self.hinweise(m);
        }
        let frei = self.z.borrow().sitzung.as_ref().is_some_and(|s| s.state == State::Idle);
        match verbinde {
            Some(st) if frei => self.verbinde(&st),
            _ if !frei => self.z.borrow_mut().cq = None,
            _ => {}
        }
        let z = self.z.borrow();
        let t = match &z.cq {
            Some(c) => format!("CQ BEENDEN  {}", historico::duracao(c.desde.elapsed().as_secs())),
            None => "CQ RUFEN".into(),
        };
        if self.b_cq.label().as_deref() != Some(t.as_str()) {
            self.b_cq.set_label(&t);
        }
        klasse(&self.b_cq, "an", z.cq.is_some());
        let online = z.sitzung.as_ref().is_some_and(|s| s.dir_ok && s.state == State::Idle);
        self.b_cq.set_sensitive(z.cq.is_some() || online);
    }

    // ── Listen und Ansichten ────────────────────────────────────────────────────────────────────────────────────

    fn fuelle_liste(&self) {
        let z = self.z.borrow();
        let Some(s) = z.sitzung.as_ref() else { return };
        let (fav, rest): (Vec<&Station>, Vec<&Station>) = s.stations.iter().partition(|x| s.is_favorite(&x.callsign));
        let zahlen = menue::zaehle(&s.stations);
        // Favoriten, die gerade nicht online sind, bekommen eine blasse Zeile (ohne Node)
        let fort = |r: &&String| !s.stations.is_empty() && s.find(r).is_none();
        let fort: Vec<Station> = s.cfg.favorites.iter().filter(fort).map(|r| Station { callsign: r.clone(), description: String::new(), busy: false, id: 0, ip: std::net::Ipv4Addr::UNSPECIFIED }).collect();
        let v: Vec<glib::BoxedAnyObject> = fav.into_iter().chain(rest).cloned().chain(fort).map(glib::BoxedAnyObject::new).collect();
        drop(z);
        self.z.borrow_mut().zahlen = zahlen;
        // die Liste fragt beim Füllen das Sieb, und das liest den Zustand
        self.liste.splice(0, self.liste.n_items(), &v);
        self.zeige_auswahl();
        self.zeige_speicher();
    }

    fn heimat(&self) -> String {
        self.z.borrow().sitzung.as_ref().and_then(|s| paises::codigo(&s.cfg.callsign)).unwrap_or("DE").to_string()
    }

    fn waehle(self: &Rc<Self>, a: Auswahl) {
        let vorher = self.in_favoriten();
        {
            let mut z = self.z.borrow_mut();
            if let Auswahl::Stationen(o, art) = &a {
                let kopf = art.is_none() && *o != Ort::Welt;
                // ein zweiter Klick auf die Region klappt sie zu
                let zu = kopf && z.offen.as_ref() == Some(o) && z.auswahl == a;
                if zu {
                    z.offen = None;
                } else if *o != Ort::Welt {
                    z.offen = Some(o.clone());
                }
            }
            z.auswahl = a.clone();
            z.suche.clear();
        }
        let fav = self.in_favoriten();
        self.suche.set_text("");
        // wer links eine Liste wählt, will sie auch sehen
        if !matches!(a, Auswahl::Karte | Auswahl::Logbuch | Auswahl::Runden) && self.liste_ist_zu() {
            self.merke(|c| c.menue.liste_zu = false);
        }
        self.zeige_bereich(match a {
            Auswahl::Karte => 1,
            Auswahl::Logbuch => 2,
            Auswahl::Runden => 3,
            _ => 0,
        });
        if !fav {
            self.ordne_liste();
        }
        self.siebe();
        if fav {
            self.ordne_liste();
        }
        if fav != vorher {
            // die Zeilen neu, damit der Griff erscheint oder verschwindet
            self.fuelle_liste();
        }
    }

    fn liste_ist_zu(&self) -> bool {
        self.z.borrow().sitzung.as_ref().is_some_and(|s| s.cfg.menue.liste_zu)
    }

    fn liste_umschalten(&self) {
        let zu = !self.liste_ist_zu();
        self.merke(|c| c.menue.liste_zu = zu);
        self.zeige_bereich(0);
    }

    /// Menü, Überschrift und Länderliste nach der aktuellen Auswahl.
    fn zeige_auswahl(&self) {
        let heimat = self.heimat();
        let z = self.z.borrow();
        let Some(s) = z.sitzung.as_ref() else { return };
        let (titel, unter) = match &z.auswahl {
            Auswahl::Stationen(o, art) => {
                let i = menue::ARTEN.iter().position(|(a, _)| a == art).unwrap_or(0);
                let m = z.zahlen.von(o)[i];
                let n = tausender(m);
                (menue::ortsname(o).to_uppercase(), if i == 0 { format!("{n} Station{}", if m == 1 { "" } else { "en" }) } else { format!("{}, {n} online", menue::ARTEN[i].1) })
            }
            Auswahl::Laender => ("ALLE LÄNDER".into(), format!("{} Länder mit Stationen online", z.zahlen.laender.len())),
            Auswahl::Favoriten => {
                let gruppiert = s.cfg.gruppen.iter().any(|g| !g.rufe.is_empty());
                ("FAVORITEN".into(), format!("{} gemerkt{}", s.cfg.favorites.len(), if gruppiert { ", nach Gruppen" } else { "" }))
            }
            Auswahl::Gruppe(i) => {
                let n = s.cfg.gruppen.get(*i).map_or(0, |g| g.rufe.len());
                (s.cfg.gruppenname(*i).to_uppercase(), if n == 1 { "1 Station in dieser Gruppe".into() } else { format!("{n} Stationen in dieser Gruppe") })
            }
            Auswahl::Alarme => ("ALARME".into(), "SaxLink meldet sich, wenn sie kommen, gehen oder frei werden".into()),
            _ => (String::new(), String::new()),
        };
        text(&self.titel, &titel);
        text(&self.untertitel, &unter);
        let land = match &z.auswahl {
            Auswahl::Stationen(Ort::Land(l), _) if *l != heimat => Some(l),
            _ => None,
        };
        self.b_stift.set_visible(matches!(z.auswahl, Auswahl::Gruppe(_)) && self.titel_gruppe.get().is_none());
        self.b_land.set_visible(land.is_some());
        self.b_land.set_label(if land.is_some_and(|l| s.cfg.menue.laender.contains(l)) { "AUS DEM MENÜ" } else { "INS MENÜ" });
        self.b_frei.set_visible(z.auswahl != Auswahl::Laender);
        self.listen.set_visible_child_name(if z.auswahl == Auswahl::Laender { "laender" } else { "stationen" });
        // ein gewähltes Land steht im Menü, solange es gewählt ist
        let mut laender = s.cfg.menue.laender.clone();
        if let Some(l) = land.filter(|l| !laender.contains(l)) {
            laender.push(l.clone());
        }
        self.menue.zeige(&menue::Stand {
            zahlen: &z.zahlen,
            auswahl: &z.auswahl,
            offen: z.offen.as_ref(),
            heimat: &heimat,
            laender: &laender,
            favoriten: s.cfg.favorites.len(),
            gruppen: &(0..s.cfg.gruppenzahl()).map(|i| (s.cfg.gruppenname(i), s.cfg.gruppen.get(i).map_or(0, |g| g.rufe.len()))).collect::<Vec<_>>(),
            alarme: s.cfg.alarmes.len(),
            qsos: self.assist.anzahl(),
            runden: s.cfg.agenda.len(),
        });
        if z.auswahl == Auswahl::Laender {
            while let Some(r) = self.laender.row_at_index(0) {
                self.laender.remove(&r);
            }
            let mut v: Vec<(&str, &'static str, usize)> =
                z.zahlen.laender.iter().filter_map(|(c, n)| paises::nome(c).map(|name| (name, *c, n[0]))).filter(|(n, _, _)| n.to_lowercase().contains(&z.suche)).collect();
            v.sort_by_key(|(n, _, _)| n.to_lowercase().replace('ä', "a").replace('ö', "o").replace('ü', "u"));
            for (name, c, n) in v {
                let k = waagrecht(10);
                k.add_css_class("land");
                k.append(&gtk::Label::new(Some(&paises::bandeira(c))));
                let l = label(name, &[]);
                l.set_hexpand(true);
                k.append(&l);
                k.append(&label(&tausender(n), &["leise", "klein"]));
                let zeile = gtk::ListBoxRow::builder().child(&k).build();
                zeile.set_widget_name(c);
                self.laender.append(&zeile);
            }
        }
    }

    fn land_merken(&self) {
        let Auswahl::Stationen(Ort::Land(l), _) = self.z.borrow().auswahl.clone() else { return };
        self.merke(|c| {
            if c.menue.laender.contains(&l) {
                c.menue.laender.retain(|x| *x != l);
            } else {
                c.menue.laender.push(l.clone());
            }
        });
        self.zeige_auswahl();
    }

    /// Zeichnet die Zeile einer Station neu (GTK zeichnet nur bei einem neuen Objekt).
    fn zeile_neu(&self, ruf: &str) {
        for i in 0..self.liste.n_items() {
            if let Some(s) = self.liste.item(i).and_then(|o| objekt::<Station>(&o)) && s.callsign.eq_ignore_ascii_case(ruf) {
                self.liste.splice(i, 1, &[glib::BoxedAnyObject::new(s)]);
            }
        }
    }

    fn siebe(&self) {
        self.sieb.changed(gtk::FilterChange::Different);
        self.zeige_auswahl();
    }

    fn passt(&self, st: &Station) -> bool {
        let Ok(z) = self.z.try_borrow() else { return true };
        let da = match z.auswahl {
            Auswahl::Favoriten => z.sitzung.as_ref().is_some_and(|s| s.is_favorite(&st.callsign)),
            Auswahl::Alarme => z.sitzung.as_ref().is_some_and(|s| s.cfg.alarmes.contains(&vigia::chave(&st.callsign))),
            Auswahl::Gruppe(i) => z.sitzung.as_ref().is_some_and(|s| s.cfg.gruppe_von(&st.callsign) == Some(i)),
            _ => st.id != 0 && z.auswahl.passt(st),
        };
        let q = &z.suche;
        da && !(z.nur_freie && (st.busy || st.id == 0))
            && (q.is_empty() || st.callsign.to_lowercase().contains(q) || st.description.to_lowercase().contains(q) || st.id.to_string() == *q)
    }

    fn favorit(self: &Rc<Self>, ruf: &str) {
        if let Some(s) = self.z.borrow_mut().sitzung.as_mut() {
            s.toggle_favorite(ruf);
        }
        self.fuelle_liste();
        self.ordne_liste();
    }

    fn alarm(&self, ruf: &str) {
        let k = vigia::chave(ruf);
        let hat = self.z.borrow().sitzung.as_ref().is_some_and(|s| s.cfg.alarmes.contains(&k));
        self.merke(|c| {
            c.alarmes.retain(|x| *x != k);
            if !hat {
                c.alarmes.push(k.clone());
            }
        });
        self.hinweise(&if hat { format!("Kein Alarm mehr für {k}.") } else { format!("SaxLink meldet sich, wenn {k} kommt, geht oder frei wird.") });
        self.zeile_neu(ruf);
        self.siebe();
    }

    fn fuelle_logbuch(&self) {
        let z = self.z.borrow();
        let v: Vec<LogZeile> = if z.log_qsos {
            self.assist
                .qsos()
                .iter()
                .map(|q| LogZeile {
                    id: q.id,
                    beginn: q.beginn,
                    ruf: q.ruf.clone(),
                    mitte: [q.name.as_str(), q.qth.as_str(), q.notiz.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", "),
                    rechts: match q.qrz {
                        qsolog::Qrz::Nein => String::new(),
                        qsolog::Qrz::Offen => "QRZ offen".into(),
                        qsolog::Qrz::Fertig => "bei QRZ".into(),
                    },
                })
                .collect()
        } else {
            z.logbuch.iter().map(|c| LogZeile { id: 0, beginn: c.inicio, ruf: c.indicativo.clone(), mitte: String::new(), rechts: historico::duracao(c.duracao) }).collect()
        };
        let qsos = z.log_qsos;
        drop(z);
        text(&self.log_leer, if qsos { "Noch keine QSOs geloggt. Das geht rechts im QSO-ASSIST." } else { "Noch keine Verbindungen. Sie erscheinen hier von selbst." });
        self.log_leer.set_visible(v.is_empty());
        let v: Vec<glib::BoxedAnyObject> = v.into_iter().map(glib::BoxedAnyObject::new).collect();
        self.log_liste.splice(0, self.log_liste.n_items(), &v);
    }

    fn fuelle_karte(&self) {
        let z = self.z.borrow();
        let Some(s) = z.sitzung.as_ref() else { return };
        let mut n: HashMap<&'static str, usize> = HashMap::new();
        s.stations.iter().filter_map(|x| paises::codigo(&x.callsign)).for_each(|c| *n.entry(c).or_default() += 1);
        let gearbeitet: HashSet<&'static str> = z.logbuch.iter().filter_map(|c| paises::codigo(&c.indicativo)).collect();
        let punkte = n
            .into_iter()
            .filter_map(|(c, n)| paises::principal(c).map(|e| mapa::Bolha { codigo: c, n, lat: e.lat, lon: e.lon, contactado: gearbeitet.contains(c) }))
            .collect();
        let dort = match &s.state {
            State::Connected { callsign, .. } => paises::codigo(callsign),
            _ => None,
        };
        self.karte.poe(punkte, paises::codigo(&s.cfg.callsign), dort);
    }

    fn zeige_bereich(&self, i: usize) {
        self.stapel.set_visible_child_name(BEREICHE[i]);
        // bei Karte, Logbuch und Runden gehört der Platz dem Inhalt; die Verbindung rückt nach rechts
        let zu = i == 0 && self.liste_ist_zu();
        self.stapel.set_visible(!zu);
        self.liste_zu.set_visible(zu);
        self.stapel.set_hexpand(i > 0);
        self.stapel.set_width_request(if i > 0 { 360 } else if self.schmal { 290 } else { 316 });
        self.mitte.set_hexpand(i == 0);
        klasse(&self.mitte, "leiste", i > 0);
        self.speicher_breite();
        match i {
            1 => self.fuelle_karte(),
            2 => self.fuelle_logbuch(),
            3 => agenda::refaz(&self.runden),
            _ => {}
        }
    }

    fn zeige_leiste(&self, i: Option<usize>) {
        self.leiste.set_visible(i.is_some());
        if let Some(i) = i {
            self.leiste_stapel.set_visible_child_name(LEISTE[i]);
            self.leiste_wahl.zeige(Some(i));
            if i == 2 {
                self.z.borrow_mut().neu = false;
                self.chat_feld.grab_focus();
            }
        }
        self.speicher_breite();
        self.leisten_knoepfe();
    }

    fn leisten_knoepfe(&self) {
        let neu = self.z.borrow().neu;
        self.leiste_wahl.beschrifte(2, if neu { "NACHRICHTEN ●" } else { "NACHRICHTEN" });
        let t = if neu && !self.leiste.is_visible() { "SEITENLEISTE ●" } else { "SEITENLEISTE" };
        if self.b_leiste.label().as_deref() != Some(t) {
            self.b_leiste.set_label(t);
        }
        klasse(&self.b_leiste, "gedrueckt", self.leiste.is_visible());
    }

    fn menue_umschalten(&self) {
        let zeigen = !self.menue.raiz.is_visible();
        self.menue.raiz.set_visible(zeigen);
        self.menue_zu.set_visible(!zeigen);
        self.speicher_breite();
        self.merke(|c| c.menue.ausgeblendet = !zeigen);
    }

    fn sende_nachricht(&self) {
        let t = self.chat_feld.text().trim().to_string();
        if t.is_empty() {
            return;
        }
        let verbunden = {
            let mut z = self.z.borrow_mut();
            let demo = z.demo;
            match z.sitzung.as_mut() {
                Some(s) if s.connected() => {
                    if demo {
                        s.push(Entry::Chat(format!("{}>{t}", s.cfg.callsign)));
                    } else {
                        s.chat(&t);
                    }
                    true
                }
                _ => false,
            }
        };
        if verbunden {
            self.chat_feld.set_text("");
        } else {
            self.hinweise("Verbinde dich zuerst mit einer Station, dann kannst du schreiben.");
        }
    }

    fn blase(&self, von: Option<&str>, t: &str, ich: bool) {
        let k = senkrecht(3);
        rand(&k, 4, 2, 4);
        if let Some(v) = von.filter(|_| !ich) {
            let l = label(v, &["mono", "klein", "leise"]);
            l.set_margin_start(12);
            k.append(&l);
        }
        let l = label(t, if von.is_some() { &["blase"] } else { &["klein", "leise"] });
        klasse(&l, "ich", ich);
        l.set_wrap(true);
        l.set_wrap_mode(pango::WrapMode::WordChar);
        l.set_max_width_chars(30);
        l.set_selectable(von.is_some());
        l.set_halign(if ich { gtk::Align::End } else if von.is_some() { gtk::Align::Start } else { gtk::Align::Center });
        if von.is_none() {
            l.set_justify(gtk::Justification::Center);
        }
        k.append(&l);
        let zeile = gtk::ListBoxRow::builder().child(&k).activatable(false).selectable(false).focusable(false).build();
        self.chat.append(&zeile);
        while self.chat.row_at_index(300).is_some() {
            if let Some(r) = self.chat.row_at_index(0) {
                self.chat.remove(&r);
            }
        }
        // ans Ende rollen, sobald die Zeile ihre Höhe hat
        let v = self.chat_rolle.vadjustment();
        glib::timeout_add_local_once(Duration::from_millis(60), move || v.set_value(v.upper()));
    }

    /// Neue Meldungen und Nachrichten der Sitzung übernehmen.
    fn meldungen(&self) {
        let (neue, ich) = {
            let mut z = self.z.borrow_mut();
            let z = &mut *z;
            let Some(s) = z.sitzung.as_ref() else { return };
            let n = (s.log_added - z.gesehen).min(s.log.len() as u64) as usize;
            z.gesehen = s.log_added;
            (s.log.iter().skip(s.log.len() - n).cloned().collect::<Vec<Entry>>(), s.cfg.callsign.clone())
        };
        for e in neue {
            match e {
                Entry::System(m) => {
                    use echolink::msg::Msg;
                    let t = textos::msg(&m);
                    if !matches!(m, Msg::Audio(_)) {
                        self.blase(None, &t, false);
                    }
                    // was die Mitte ohnehin zeigt, braucht keinen Hinweis
                    let erwartet = matches!(m, Msg::StubList { .. } | Msg::Refreshing | Msg::Stations(_)) && self.wartet();
                    if !erwartet && !matches!(m, Msg::Audio(_) | Msg::Calling { .. } | Msg::Connected { .. } | Msg::Stations(_) | Msg::Disconnected(_)) {
                        self.hinweise(&t);
                    }
                }
                Entry::Chat(c) => {
                    let c = c.trim_end_matches(['\r', '\n', '\0']);
                    let (von, t) = c.split_once('>').unwrap_or(("", c));
                    let eigen = von.eq_ignore_ascii_case(&ich);
                    self.blase(Some(von), t.trim(), eigen);
                    let offen = self.leiste.is_visible() && self.leiste_stapel.visible_child_name().as_deref() == Some(LEISTE[2]);
                    if !eigen && !offen {
                        self.z.borrow_mut().neu = true;
                        self.leisten_knoepfe();
                    }
                }
            }
        }
    }

    // ── Der Takt ────────────────────────────────────────────────────────────────────────────────────────────────

    fn schritt(self: &Rc<Self>) -> glib::ControlFlow {
        self.sende_schritt();
        self.dunkel_schritt();
        self.speicher_breite();
        let ergebnis = self.z.borrow_mut().sitzung.as_mut().map(|s| s.poll());
        let fertig = {
            let z = self.z.borrow();
            matches!(ergebnis, Some(Update::Finished)) || z.schliesst.is_some_and(|t| t.elapsed() > ABMELDUNG)
        };
        if fertig {
            self.qso_wechsel(None);
            self.z.borrow_mut().sitzung = None;
            self.fenster.close();
            return glib::ControlFlow::Break;
        }
        if ergebnis.is_none() {
            self.zeige_lage();
            return glib::ControlFlow::Continue;
        }
        let verbunden = match &self.z.borrow().sitzung.as_ref().unwrap().state {
            State::Connected { callsign, .. } => Some(callsign.clone()),
            _ => None,
        };
        if self.z.borrow().qso.as_ref().map(|q| q.ruf.clone()) != verbunden {
            self.qso_wechsel(verbunden);
            self.zeige_speicher();
        }
        self.freischaltung_schritt(matches!(ergebnis, Some(Update::StationsChanged)));
        if matches!(ergebnis, Some(Update::StationsChanged)) {
            self.vergleiche_listen();
            self.fuelle_liste();
            if self.stapel.visible_child_name().as_deref() == Some(BEREICHE[1]) {
                self.fuelle_karte();
            }
        }
        self.meldungen();
        let (verbunden, leute) = {
            let z = self.z.borrow();
            let s = z.sitzung.as_ref().unwrap();
            match &s.state {
                State::Connected { callsign, .. } => {
                    let node = s.find(callsign).map_or(0, |x| x.id);
                    let mut v: Vec<(String, bool)> = match conferencia(&s.remote_conf) {
                        Some(c) => c.estacoes.iter().filter(|(r, _, _)| !r.ends_with("-R") && !r.starts_with('*')).map(|(r, _, a)| (r.clone(), *a)).collect(),
                        None => assist::rufzeichen(&s.remote_info),
                    };
                    let einzeln = !callsign.starts_with('*') && !callsign.ends_with("-R") && !callsign.ends_with("-L");
                    if einzeln && !v.iter().any(|(r, _)| r == callsign) {
                        v.insert(0, (callsign.clone(), false));
                    }
                    (Some((callsign.clone(), node)), v)
                }
                _ => (None, Vec::new()),
            }
        };
        if let Some(t) = self.assist.schritt(verbunden, leute) {
            self.hinweise(&t);
        }
        if self.assist.geaendert.replace(false) {
            self.fuelle_logbuch();
            self.zeige_auswahl();
        }
        self.cq_schritt();
        self.vox_schritt();
        self.runden_schritt();
        {
            let mut z = self.z.borrow_mut();
            let z = &mut *z;
            let jetzt = Instant::now();
            if z.liste_neu_um.is_some_and(|t| jetzt >= t) {
                z.liste_neu_um = None;
                z.sitzung.as_mut().unwrap().refresh_quietly();
            }
            if z.hinweis_bis.is_some_and(|t| jetzt >= t) {
                z.hinweis_bis = None;
                self.hinweis.set_text("");
            }
            if z.sichern_um.is_some_and(|t| jetzt >= t) {
                z.sichern_um = None;
                sichere_klang(z);
            }
        }
        self.zeige_lage();
        glib::ControlFlow::Continue
    }

    fn qso_wechsel(&self, neu: Option<String>) {
        let alt = self.z.borrow_mut().qso.take();
        let sh = self.z.borrow().sitzung.as_ref().map(|s| s.audio.shared.clone());
        if let Some(q) = &alt {
            if let Some(sh) = &sh {
                self.beende_aufnahme(sh);
            }
            let (demo, abgelehnt) = {
                let z = self.z.borrow();
                (z.demo, z.sitzung.as_ref().and_then(|s| s.declined_at).is_some_and(|t| t >= q.seit))
            };
            if !demo && !abgelehnt {
                let c = Contacto { indicativo: q.ruf.clone(), no: q.node, inicio: q.beginn_utc, duracao: q.seit.elapsed().as_secs() };
                match historico::junta(c) {
                    Ok(v) => {
                        self.z.borrow_mut().logbuch = v;
                        self.fuelle_logbuch();
                    }
                    Err(e) => self.hinweise(&format!("Das QSO ließ sich nicht ins Logbuch schreiben: {e:#}")),
                }
            }
        }
        {
            let mut z = self.z.borrow_mut();
            z.gehalten = false;
            z.vox = false;
            // nach einem Wechsel nie versehentlich auf Dauersendung
            z.eingerastet = false;
            z.liste_neu_um = Some(Instant::now() + Duration::from_secs(20));
            if let Some(s) = z.sitzung.as_ref() {
                if neu.is_some() {
                    ton(s, TON_VERBUNDEN);
                } else if alt.is_some() {
                    ton(s, TON_GETRENNT);
                }
            }
            if let Some(ruf) = &neu {
                let node = z.sitzung.as_ref().and_then(|s| s.find(ruf)).map_or(0, |x| x.id);
                z.qso = Some(Verbindung { ruf: ruf.clone(), node, beginn_utc: jetzt_utc(), seit: Instant::now() });
            }
        }
        for r in alt.iter().map(|q| &q.ruf).chain(neu.iter()) {
            self.zeile_neu(r);
        }
        if self.stapel.visible_child_name().as_deref() == Some(BEREICHE[1]) {
            self.fuelle_karte();
        }
    }

    fn vergleiche_listen(&self) {
        let mut z = self.z.borrow_mut();
        let z = &mut *z;
        let Some(s) = z.sitzung.as_ref() else { return };
        let neu = vigia::retrato(&s.stations);
        // eine viel kürzere Liste ist ein Fehler des Verzeichnisses und kein Abgang
        if neu.is_empty() || z.vorige_liste.as_ref().is_some_and(|a| neu.len() * 2 < a.len()) {
            return;
        }
        if let Some(alt) = z.vorige_liste.replace(neu) {
            let texte: Vec<String> = vigia::compara(&alt, z.vorige_liste.as_ref().unwrap())
                .iter()
                .filter(|m| s.cfg.alarmes.contains(&m.indicativo))
                .map(|m| {
                    let was = match m.tipo {
                        vigia::Tipo::Entrou => "ist jetzt online",
                        vigia::Tipo::Saiu => "ist offline",
                        vigia::Tipo::Livre => "ist wieder frei",
                        vigia::Tipo::Ocupado => "ist besetzt",
                    };
                    format!("{} {was}.", m.indicativo)
                })
                .collect();
            if !texte.is_empty() {
                let t = texte.join("\n");
                text(&self.hinweis, &t);
                z.hinweis_bis = Some(Instant::now() + Duration::from_secs(20));
                melde_system("SAXLINK", &t);
                ton(s, TON_ALARM);
            }
        }
    }

    fn vox_schritt(&self) {
        let mut z = self.z.borrow_mut();
        let z = &mut *z;
        let s = z.sitzung.as_mut().unwrap();
        if s.receiving {
            z.empfang_ende = Some(Instant::now());
        }
        let p = s.cfg.ptt.clone();
        if p.modo == ModoPtt::Vox && s.connected() && !z.gehalten && !z.eingerastet {
            let pegel = s.audio.shared.mic_level.load(Ordering::Relaxed) as f32 / 1000.0;
            let darf = !s.receiving && z.empfang_ende.is_none_or(|t| t.elapsed() > VOX_PAUSE);
            if pegel >= p.vox_nivel && darf {
                z.vox_bis = Some(Instant::now() + Duration::from_millis(p.vox_espera_ms as u64));
                if !z.vox {
                    z.vox = true;
                    s.ptt(true);
                }
            } else if z.vox && z.vox_bis.is_none_or(|t| Instant::now() >= t) {
                z.vox = false;
                s.ptt(false);
            }
        } else if z.vox {
            z.vox = false;
            if !z.gehalten {
                s.ptt(false);
            }
        }
    }

    fn runden_schritt(&self) {
        let minute = jetzt_utc().div_euclid(60);
        if self.z.borrow().minute == minute {
            return;
        }
        let erste = std::mem::replace(&mut self.z.borrow_mut().minute, minute) == 0;
        if self.stapel.visible_child_name().as_deref() == Some(BEREICHE[3]) {
            agenda::refaz(&self.runden);
        }
        if erste {
            return;
        }
        let texte: Vec<String> = {
            let z = self.z.borrow();
            let a = &z.sitzung.as_ref().unwrap().cfg.agenda;
            agenda::avisos(a, minute)
                .into_iter()
                .filter_map(|(i, w)| a.get(i).map(|e| (e, w)))
                .map(|(e, w)| match w {
                    agenda::Aviso::Antes(m) => format!("{} beginnt in {m} Minuten auf {}.", e.nome, e.alvo),
                    agenda::Aviso::Agora => format!("{} beginnt jetzt auf {}.", e.nome, e.alvo),
                })
                .collect()
        };
        for t in texte {
            self.hinweise(&t);
            melde_system("Funkrunde", &t);
            ton(self.z.borrow().sitzung.as_ref().unwrap(), TON_RUNDE);
        }
    }

    fn zeige_lage(&self) {
        let mut z = self.z.borrow_mut();
        let z = &mut *z;
        let Some(s) = z.sitzung.as_ref() else {
            text(&self.lage, "Nicht angemeldet");
            text(&self.gross, "SAXLINK");
            text(&self.ort, "Mit LOSLEGEN richtest du deinen Zugang ein.");
            klasse(&self.lage, "aus", true);
            self.b_cq.set_sensitive(false);
            self.k_rasten.set_sensitive(false);
            self.k_aufnahme.set_sensitive(false);
            self.k_trennen.set_sensitive(false);
            self.taste_beschriften(Lage::Getrennt, "LOSLEGEN", "hier klicken");
            return;
        };
        // Kopfzeile
        text(&self.rufzeichen, &s.cfg.callsign);
        self.zeige_netz(s);
        let anmeldung = match s.dir_state {
            DirState::LoggingIn => "Anmeldung läuft …",
            DirState::Online | DirState::Busy => "Angemeldet",
            DirState::Off => "Abgemeldet",
            DirState::Error => "Keine Anmeldung",
            DirState::LoggingOff => "Abmeldung läuft …",
        };
        let weg = match &s.route {
            Route::Direct => "Direkt".to_string(),
            Route::Proxy(p, Some(ms)) => format!("Proxy {} ({ms} ms)", p.rsplit_once(':').map_or(p.as_str(), |x| x.0)),
            Route::Proxy(p, None) => format!("Proxy {}", p.rsplit_once(':').map_or(p.as_str(), |x| x.0)),
            Route::ProxyDown => "Proxy wird gesucht …".into(),
        };
        self.rufzeichen.set_tooltip_text(Some(&format!("{anmeldung}, {weg}")));

        // Mitte
        let sendet = s.transmitting();
        let sendezeit = s.tx_since.map(|t| t.elapsed()).unwrap_or_default();
        let (lage, zeile, gross, ort) = match &s.state {
            State::Idle => {
                let hinweis = if s.getrennt() { "Mit VERBINDEN oben links gehst du wieder online." } else if matches!(s.dir_state, DirState::Error) { "Prüfe Rufzeichen, Passwort und Internetverbindung." } else if s.stations.is_empty() { "Die Stationsliste kommt gleich." } else if s.besetzt() { "Du giltst als besetzt und wirst nicht angerufen. Selbst rufen kannst du weiterhin." } else { "Wähle eine Station aus der Liste." };
                let pruefung = s.cfg.registrierung && s.dir_ok;
                let hinweis = if pruefung { "EchoLink prüft dein Rufzeichen. SaxLink meldet sich, sobald du freigeschaltet bist." } else { hinweis };
                let laeuft = !s.dir_ok && matches!(s.dir_state, DirState::LoggingIn);
                (Lage::Getrennt, if pruefung { "Angemeldet, noch nicht freigeschaltet".into() } else if s.getrennt() { "Von EchoLink getrennt".into() } else if s.dir_ok { "Keine Station verbunden".to_string() } else if laeuft { "Verbindung zum EchoLink-Netz".into() } else { anmeldung.to_string() }, if pruefung { "IN PRÜFUNG" } else if s.dir_ok { "BEREIT" } else if laeuft { "ANMELDUNG" } else { "OFFLINE" }.to_string(), hinweis.to_string())
            }
            State::Connecting { label, .. } => {
                let ruf = label.split(' ').next().unwrap_or("").to_string();
                let ort = s.find(&ruf).map(|x| belegung(&x.description).0).unwrap_or_default();
                (Lage::Getrennt, "Verbinde …".into(), ruf, ort)
            }
            State::Connected { callsign, name, .. } => {
                let ort = match s.find(callsign) {
                    Some(x) => {
                        let (ort, belegt) = belegung(&x.description);
                        format!("{ort}, Node {}{}", x.id, belegt.map(|b| format!(", {}", b.text())).unwrap_or_default())
                    }
                    None => name.clone(),
                };
                let seit = z.qso.as_ref().map(|q| historico::duracao(q.seit.elapsed().as_secs())).unwrap_or_default();
                let zeile = if sendet {
                    "Du sendest".to_string()
                } else if s.receiving {
                    format!("Empfang, verbunden seit {seit}")
                } else {
                    format!("Verbunden seit {seit}")
                };
                (if sendet { Lage::Sendet } else { Lage::Hoert }, zeile, callsign.clone(), ort)
            }
        };
        text(&self.lage, &zeile);
        klasse(&self.lage, "senden", sendet);
        klasse(&self.lage, "aus", lage == Lage::Getrennt);
        text(&self.gross, &gross);
        klasse(&self.gross, "schmal", gross.chars().count() > 12);
        text(&self.ort, &ort);

        // Sprechtaste
        let rest = TX_LIMIT.saturating_sub(sendezeit);
        let spaet = sendet && rest < Duration::from_secs(30);
        self.taste.sendezeit(lage, if sendet { rest.as_secs_f64() / TX_LIMIT.as_secs_f64() } else { 0.0 }, spaet);
        let hinweis = match lage {
            Lage::Getrennt => "erst verbinden".to_string(),
            Lage::Sendet => format!("noch {}", historico::duracao(rest.as_secs())),
            Lage::Hoert if z.eingerastet => "einmal drücken".into(),
            Lage::Hoert if s.cfg.ptt.modo == ModoPtt::Vox => "oder einfach sprechen".into(),
            Lage::Hoert => "gedrückt halten".into(),
        };
        self.taste_beschriften(lage, if sendet { "SENDUNG" } else { "SPRECHEN" }, &hinweis);

        klasse(&self.k_rasten, "an", z.eingerastet);
        self.k_rasten.set_icon_name(if z.eingerastet { "changes-prevent-symbolic" } else { "changes-allow-symbolic" });
        let aufnahme = s.audio.shared.a_gravar();
        klasse(&self.k_aufnahme, "rot", aufnahme.is_some());
        text(&self.t_aufnahme, &aufnahme.map_or("AUFNEHMEN".into(), |d| historico::duracao(d.as_secs())));
        self.k_trennen.set_sensitive(s.state != State::Idle);
        self.k_aufnahme.set_sensitive(s.connected());
        text(&self.t_trennen, if matches!(s.state, State::Connecting { .. }) { "ABBRECHEN" } else { "TRENNEN" });

        // Ton
        let sh = &s.audio.shared;
        let aktiv = lage != Lage::Getrennt;
        let spur = if z.demo { demo::spur(sendet) } else { sh.letzte(sendet) };
        z.analyse.schritt(&spur, !aktiv || (!sendet && !s.receiving && !z.demo && sh.rx_level.load(Ordering::Relaxed) == 0));
        let pegel = if z.demo { 180 } else if sendet { sh.tx_level.load(Ordering::Relaxed) } else { sh.rx_level.load(Ordering::Relaxed) };
        let db = 20.0 * (pegel as f32 / 1000.0).max(0.001).log10();
        self.welle.ton(lage, &z.analyse, db);

        if self.leiste.is_visible() {
            match self.leiste_stapel.visible_child_name().as_deref() {
                Some("DETAILS") => {
                    self.spektrum.ton(lage, &z.analyse, db);
                    let v = |t: String| if aktiv { t } else { "–".into() };
                    let verlust = if z.demo { 4 } else { sh.perda_x10.load(Ordering::Relaxed) };
                    let jitter = if z.demo { 12 } else { sh.jitter_ms.load(Ordering::Relaxed) };
                    for (k, t) in [
                        ("Pegel", v(if db <= -59.0 { "still".into() } else { format!("{:.0} dB", db).replace('-', "–") })),
                        ("Paketverlust", v(format!("{},{} %", verlust / 10, verlust % 10))),
                        ("Jitter", v(format!("{jitter} ms"))),
                        ("Codec", "GSM 06.10, 8 kHz".into()),
                        ("Verbindung", weg.clone()),
                        ("Anmeldung", anmeldung.trim_end_matches(" …").to_string()),
                    ] {
                        if let Some(l) = self.werte.get(k) {
                            text(l, &t);
                        }
                    }
                }
                Some("NACHRICHTEN") => text(&self.dabei, &anwesende(s)),
                _ => {}
            }
        }
        let leer = self.gesiebt.n_items() == 0 && !s.stations.is_empty();
        if leer {
            text(&self.leer, if matches!(z.auswahl, Auswahl::Gruppe(_)) && z.suche.is_empty() && !z.nur_freie {
                "Noch keine Station. Ziehe eine auf den Namen der Gruppe links, oder klicke in den Favoriten auf ihren Stern."
            } else {
                "Keine Station gefunden."
            });
        }
        self.leer.set_visible(leer);
    }

    fn taste_beschriften(&self, lage: Lage, t: &str, h: &str) {
        text(&self.taste_text, t);
        text(&self.taste_hinweis, h);
        for l in [&self.taste_text, &self.taste_hinweis] {
            klasse(l, "sprechen-aus", lage == Lage::Getrennt);
        }
        if lage == Lage::Getrennt {
            self.taste.sendezeit(lage, 0.0, false);
        }
    }

    fn einstellungen(self: &Rc<Self>, bereich: usize, erster_start: bool) {
        let (cfg, sh, demo) = {
            let z = self.z.borrow();
            let datei = || config::load().ok().flatten();
            match z.sitzung.as_ref() {
                Some(s) if z.demo => (s.cfg.clone(), Some(s.audio.shared.clone()), true),
                Some(s) => {
                    // Klang und Runden stehen im laufenden Programm schon neuer als in der Datei
                    let mut c = datei().unwrap_or_else(|| s.cfg.clone());
                    c.audio = s.cfg.audio.clone();
                    (c, Some(s.audio.shared.clone()), false)
                }
                None => (datei().unwrap_or_else(Config::blank), None, z.demo),
            }
        };
        let app = self.clone();
        einstellungen::oeffne(&self.fenster, cfg, bereich, erster_start, sh, move |n, neustart| {
            if demo {
                return;
            }
            if let Err(e) = config::save(&n) {
                return dialog(&app.fenster, "Nicht gespeichert", &format!("{e:#}"));
            }
            if neustart {
                app.z.borrow_mut().neustart = true;
                let f = app.fenster.clone();
                glib::idle_add_local_once(move || f.close());
                return;
            }
            if let Some(t) = app.assist.setze(&n) {
                app.hinweise(&t);
            }
            let mut z = app.z.borrow_mut();
            if let Some(s) = z.sitzung.as_mut() {
                let sh = &s.audio.shared;
                // stumm bleibt stumm, solange die Lautstärke nicht verstellt wurde
                if sh.rx_volume() > 0.0 || n.audio.rx_volume != s.cfg.audio.rx_volume {
                    sh.set_rx_volume(n.audio.rx_volume);
                }
                sh.set_reduz_ruido(n.audio.reduzir_ruido);
                sh.set_nivela(n.audio.nivelar);
                sh.set_roger(&n.audio.roger);
                MELDEN.store(n.notificacoes, Ordering::Relaxed);
                app.roger.zeige(Some(n.audio.roger.ausgang as usize));
                s.cfg = n;
            }
            drop(z);
            app.zeige_laut();
        });
    }
}

// ── Aufbau ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// Eine Zeile der Stationsliste.
fn station_fabrik(app: Weak<App>) -> gtk::SignalListItemFactory {
    let f = gtk::SignalListItemFactory::new();
    let a = app.clone();
    f.connect_setup(move |_, i| {
        let i = i.downcast_ref::<gtk::ListItem>().unwrap();
        let k = waagrecht(8);
        k.add_css_class("station");
        k.append(&gruppen::griff());
        let t = senkrecht(0);
        t.set_hexpand(true);
        t.set_valign(gtk::Align::Center);
        let ruf = label("", &["ruf"]);
        let ort = label("", &["ort"]);
        ort.set_ellipsize(pango::EllipsizeMode::End);
        t.append(&ruf);
        t.append(&ort);
        let zahl = waagrecht(4);
        zahl.add_css_class("zahl-verbunden");
        zahl.set_valign(gtk::Align::Center);
        zahl.append(&menue::symbol_gross(menue::S_KONFERENZ, 15));
        zahl.append(&label("", &[]));
        let lage = label("", &["lage"]);
        lage.set_xalign(1.0);
        lage.set_width_request(44);
        let stern = gtk::Button::with_label("☆");
        stern.set_valign(gtk::Align::Center);
        stern.set_focusable(false);
        k.append(&t);
        k.append(&zahl);
        k.append(&lage);
        k.append(&stern);
        i.set_child(Some(&k));
        let (a2, i2) = (a.clone(), i.downgrade());
        let ruf_von = move || i2.upgrade().and_then(|i| i.item()).and_then(|o| objekt::<Station>(&o)).map(|s| s.callsign);
        let r = ruf_von.clone();
        stern.connect_clicked(move |b| {
            if let (Some(app), Some(ruf)) = (a2.upgrade(), r()) {
                let fav = app.z.borrow().sitzung.as_ref().is_some_and(|s| s.is_favorite(&ruf));
                if fav { app.sternmenue(b, &ruf) } else { app.favorit(&ruf) }
            }
        });
        // rechte Maustaste: Favorit und Alarm
        let g = gtk::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
        let (a2, k2) = (a.clone(), k.downgrade());
        g.connect_pressed(move |_, _, x, y| {
            let (Some(app), Some(ruf), Some(k)) = (a2.upgrade(), ruf_von(), k2.upgrade()) else { return };
            let (fav, alarm) = {
                let z = app.z.borrow();
                let s = z.sitzung.as_ref();
                (s.is_some_and(|s| s.is_favorite(&ruf)), s.is_some_and(|s| s.cfg.alarmes.contains(&vigia::chave(&ruf))))
            };
            let p = gtk::Popover::new();
            p.set_has_arrow(false);
            p.set_parent(&k);
            p.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
            let m = senkrecht(0);
            for (t, was) in [(if fav { "Aus den Favoriten nehmen" } else { "Zu den Favoriten" }, 0), (if alarm { "Alarm ausschalten" } else { "Alarm einschalten" }, 1)] {
                let b = gtk::Button::new();
                b.set_child(Some(&label(t, &[])));
                let (app, ruf, p) = (app.clone(), ruf.clone(), p.clone());
                b.connect_clicked(move |_| {
                    p.popdown();
                    if was == 0 { app.favorit(&ruf) } else { app.alarm(&ruf) }
                });
                m.append(&b);
            }
            p.set_child(Some(&m));
            p.connect_closed(|p| {
                let p = p.clone();
                glib::idle_add_local_once(move || p.unparent());
            });
            p.popup();
        });
        k.add_controller(g);
    });
    f.connect_bind(move |_, i| {
        let i = i.downcast_ref::<gtk::ListItem>().unwrap();
        let (Some(st), Some(k)) = (i.item().and_then(|o| objekt::<Station>(&o)), i.child()) else { return };
        let app = app.upgrade();
        let z = app.as_ref().and_then(|a| a.z.try_borrow().ok());
        let s = z.as_ref().and_then(|z| z.sitzung.as_ref());
        let hier = s.is_some_and(|s| matches!(&s.state, State::Connected { callsign, .. } if callsign.eq_ignore_ascii_case(&st.callsign)));
        let fav = s.is_some_and(|s| s.is_favorite(&st.callsign));
        let alarm = s.is_some_and(|s| s.cfg.alarmes.contains(&vigia::chave(&st.callsign)));
        let (ort, belegt) = belegung(&st.description);
        // daran erkennt das Ziehen die Station
        k.set_widget_name(&st.callsign);
        let griff = k.first_child().unwrap();
        griff.set_visible(z.as_ref().is_some_and(|z| matches!(z.auswahl, Auswahl::Favoriten | Auswahl::Gruppe(_))));
        klasse(&k, "mit-griff", griff.is_visible());
        let t = griff.next_sibling().unwrap();
        t.first_child().and_downcast::<gtk::Label>().unwrap().set_text(&st.callsign);
        t.last_child().and_downcast::<gtk::Label>().unwrap().set_text(if st.id == 0 { "nicht online" } else { &ort });
        let zahl = t.next_sibling().unwrap();
        zahl.set_visible(belegt.is_some());
        if let Some(b) = belegt {
            zahl.last_child().and_downcast::<gtk::Label>().unwrap().set_text(&b.da.to_string());
            zahl.set_tooltip_text(Some(&b.text()));
        }
        let lage = zahl.next_sibling().and_downcast::<gtk::Label>().unwrap();
        klasse(&k, "fort", st.id == 0 && !hier);
        let l = if hier { "verbunden".to_string() } else if st.id == 0 { String::new() } else if st.busy { "besetzt".into() } else { "frei".to_string() };
        lage.set_text(&if alarm { if l.is_empty() { "Alarm".into() } else { format!("Alarm · {l}") } } else { l });
        klasse(&lage, "besetzt", st.busy && !hier);
        let stern = k.last_child().and_downcast::<gtk::Button>().unwrap();
        stern.set_label(if fav { "★" } else { "☆" });
        stern.set_tooltip_text(Some(if fav { "Favorit: Gruppe wählen oder entfernen" } else { "Zu den Favoriten" }));
        klasse(&stern, "stern", fav);
        klasse(&k, "verbunden", hier);
    });
    f
}

/// Eine Zeile im Logbuch: ein geloggtes QSO (id nicht 0) oder eine Verbindung.
#[derive(Clone)]
struct LogZeile {
    id: i64,
    beginn: i64,
    ruf: String,
    mitte: String,
    rechts: String,
}

fn log_fabrik(app: Weak<App>) -> gtk::SignalListItemFactory {
    let f = gtk::SignalListItemFactory::new();
    f.connect_setup(move |_, i| {
        let i = i.downcast_ref::<gtk::ListItem>().unwrap();
        let k = waagrecht(12);
        k.add_css_class("zeile-log");
        for (b, kl) in [(112, "leise"), (24, ""), (112, "mono"), (0, "leise"), (64, "leise")] {
            let l = label("", &[]);
            if !kl.is_empty() {
                l.add_css_class(kl);
            }
            if b == 0 {
                l.set_hexpand(true);
                l.set_ellipsize(pango::EllipsizeMode::End);
            } else {
                l.set_width_request(b);
            }
            k.append(&l);
        }
        k.last_child().and_downcast::<gtk::Label>().unwrap().set_xalign(1.0);
        i.set_child(Some(&k));
        let g = gtk::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
        let (a, i2, k2) = (app.clone(), i.downgrade(), k.downgrade());
        g.connect_pressed(move |_, _, x, y| {
            let (Some(a), Some(k)) = (a.upgrade(), k2.upgrade()) else { return };
            let Some(z) = i2.upgrade().and_then(|i| i.item()).and_then(|o| objekt::<LogZeile>(&o)).filter(|z| z.id != 0) else { return };
            let p = gtk::Popover::new();
            p.set_has_arrow(false);
            p.set_parent(&k);
            p.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
            let b = gtk::Button::new();
            b.set_child(Some(&label(&format!("QSO mit {} hier löschen", z.ruf), &[])));
            b.set_tooltip_text(Some("Im QRZ-Logbuch bleibt es stehen"));
            let p2 = p.clone();
            b.connect_clicked(move |_| {
                p2.popdown();
                if let Err(e) = a.assist.loesche(z.id) {
                    a.hinweise(&format!("Das QSO ließ sich nicht löschen: {e}"));
                }
            });
            p.set_child(Some(&b));
            p.connect_closed(|p| {
                let p = p.clone();
                glib::idle_add_local_once(move || p.unparent());
            });
            p.popup();
        });
        k.add_controller(g);
    });
    f.connect_bind(|_, i| {
        let i = i.downcast_ref::<gtk::ListItem>().unwrap();
        let (Some(z), Some(k)) = (i.item().and_then(|o| objekt::<LogZeile>(&o)), i.child()) else { return };
        let texte = [utc(z.beginn, "%d.%m.%Y %H:%M"), paises::bandeira_de(&z.ruf), z.ruf, z.mitte, z.rechts];
        let mut w = k.first_child();
        for t in texte {
            if let Some(l) = w.and_downcast_ref::<gtk::Label>() {
                l.set_text(&t);
            }
            w = w.and_then(|x| x.next_sibling());
        }
    });
    f
}

fn kreis(symbol: &str, name: &str) -> (gtk::Box, gtk::Button, gtk::Label) {
    let k = senkrecht(7);
    k.set_width_request(92);
    let b = gtk::Button::from_icon_name(symbol);
    b.add_css_class("kreis");
    b.set_halign(gtk::Align::Center);
    b.set_focus_on_click(false);
    b.update_property(&[gtk::accessible::Property::Label(name)]);
    let l = gtk::Label::new(Some(name));
    l.add_css_class("kreistext");
    k.append(&b);
    k.append(&l);
    (k, b, l)
}

fn baue(gapp: &gtk::Application, ansicht: Option<String>) -> Rc<App> {
    #[cfg(windows)]
    letra::prepara();
    stil::anwenden();
    gtk::Window::set_default_icon_name("saxlink");
    let demo = ansicht.is_some();
    let ansicht = ansicht.unwrap_or_default();
    let demo_cfg = demo::config();
    let datei = if demo { Ok(None) } else { config::load() };
    let (lesefehler, geladen) = match datei {
        Ok(c) => (None, c),
        Err(e) => (Some(format!("{e:#}")), None),
    };
    let ton_cfg = if demo { demo_cfg.audio.clone() } else { geladen.as_ref().map(|c| c.audio.clone()).unwrap_or_default() };

    // Auf kleinen Bildschirmen rücken die Spalten enger zusammen, sonst passt das Fenster nicht hinein
    let breite = gdk::Display::default().and_then(|d| d.monitors().item(0)).and_downcast::<gdk::Monitor>().map_or((1920, 1080), |m| (m.geometry().width(), m.geometry().height()));
    let schmal = breite.0 < 1500;
    let flach = breite.1 < 860;
    let niedrig = breite.1 < 780;

    let app = Rc::new_cyclic(|schwach: &Weak<App>| {
        // Jeder Rückruf holt sich die App erst, wenn er gebraucht wird
        macro_rules! ruf {
            (|$a:ident $(, $p:tt $(: $t:ty)?)*| $k:expr) => {{
                let w = schwach.clone();
                move |$($p $(: $t)?),*| { if let Some($a) = w.upgrade() { $k } }
            }};
        }
        let fenster = gtk::ApplicationWindow::builder().application(gapp).title("SAXLINK").default_width(1280).default_height(780).build();
        fenster.maximize();

        // Kopfzeile
        let kopf = gtk::HeaderBar::new();
        let links = waagrecht(14);
        links.set_margin_start(6);
        let name = waagrecht(5);
        name.append(&label("SAXLINK", &["programm"]));
        // hochgestellt, oben bündig mit den Großbuchstaben
        let fassung = label(&echolink::versao(), &["fassung"]);
        fassung.set_valign(gtk::Align::Center);
        fassung.set_margin_bottom(7);
        fassung.set_tooltip_text(Some("Version"));
        name.append(&fassung);
        links.append(&name);
        let b_neu = gtk::Button::new();
        b_neu.add_css_class("neu");
        b_neu.set_valign(gtk::Align::Center);
        b_neu.set_focus_on_click(false);
        b_neu.set_tooltip_text(Some("Die neue Version herunterladen"));
        b_neu.set_visible(false);
        b_neu.connect_clicked(ruf!(|a, _| a.lade_version()));
        links.append(&b_neu);
        let rufzeichen = label("", &["mono", "leise"]);
        links.append(&rufzeichen);
        let netz = waagrecht(9);
        netz.add_css_class("netz");
        netz.set_valign(gtk::Align::Center);
        netz.set_visible(false);
        let punkt = waagrecht(0);
        punkt.add_css_class("punkt");
        punkt.set_valign(gtk::Align::Center);
        let netz_text = label("", &["netz-text"]);
        let frei = Wahl::neu("frei-wahl", &["FREI", "BESETZT"], Some(0), ruf!(|a, i| {
            if let Some(s) = a.z.borrow_mut().sitzung.as_mut() {
                s.setze_besetzt(i == 1);
            }
        }));
        frei.kasten.set_valign(gtk::Align::Center);
        // nur so breit wie nötig
        frei.kasten.set_hexpand(false);
        let mut k = frei.kasten.first_child();
        while let Some(x) = k {
            x.set_hexpand(false);
            k = x.next_sibling();
        }
        let b_netz = gtk::Button::with_label("TRENNEN");
        b_netz.set_valign(gtk::Align::Center);
        b_netz.set_focus_on_click(false);
        b_netz.connect_clicked(ruf!(|a, _| a.netz_knopf()));
        netz.append(&punkt);
        netz.append(&netz_text);
        netz.append(&frei.kasten);
        netz.append(&b_netz);
        links.append(&netz);
        if demo {
            let l = label("BEISPIELSTATIONEN", &["beispiel"]);
            l.set_valign(gtk::Align::Center);
            l.set_tooltip_text(Some("Zum Ausprobieren, keine echte Verbindung"));
            links.append(&l);
        }
        kopf.pack_start(&links);
        let knopf = |t: &str| {
            let b = gtk::Button::with_label(t);
            b.set_focus_on_click(false);
            b.set_valign(gtk::Align::Center);
            b
        };
        let b_einst = gtk::Button::from_icon_name("emblem-system-symbolic");
        b_einst.add_css_class("rund");
        b_einst.set_valign(gtk::Align::Center);
        b_einst.set_focus_on_click(false);
        b_einst.set_tooltip_text(Some("Einstellungen"));
        b_einst.connect_clicked(ruf!(|a, _| a.einstellungen(0, false)));
        let b_leiste = knopf("SEITENLEISTE");
        b_leiste.set_tooltip_text(Some("QSO-ASSIST, KLANG, NACHRICHTEN und DETAILS ein- oder ausblenden"));
        b_leiste.connect_clicked(ruf!(|a, _| {
            let i = LEISTE.iter().position(|n| a.leiste_stapel.visible_child_name().as_deref() == Some(*n)).unwrap_or(0);
            a.zeige_leiste(if a.leiste.is_visible() { None } else { Some(i) });
        }));
        kopf.set_title_widget(Some(&waagrecht(0)));
        kopf.pack_end(&b_einst);
        kopf.pack_end(&b_leiste);
        fenster.set_titlebar(Some(&kopf));

        let raiz = waagrecht(0);
        // ── Ganz links: das Menü
        let menue = menue::neu(ruf!(|a, x: Auswahl| a.waehle(x)), ruf!(|a| a.menue_umschalten()), ruf!(|a, i: usize, n: String| a.benenne_gruppe(i, &n)), ruf!(|a| a.neue_gruppe()), ruf!(|a, i: usize, b: gtk::Button| a.gruppenmenue(i, &b)));
        let doppelt = gtk::EventControllerLegacy::new();
        doppelt.set_propagation_phase(gtk::PropagationPhase::Capture);
        let (w, letzter) = (schwach.clone(), Cell::new(None::<(Instant, (f64, f64))>));
        doppelt.connect_event(move |_, e| {
            let taste = e.downcast_ref::<gdk::ButtonEvent>().is_some_and(|b| b.event_type() == gdk::EventType::ButtonPress && b.button() == gdk::BUTTON_PRIMARY);
            let (true, Some((x, y)), Some(a)) = (taste, e.position(), w.upgrade()) else { return glib::Propagation::Proceed };
            let (dx, dy) = a.fenster.surface_transform();
            let Some(p) = a.fenster.compute_point(&a.menue.raiz, &gtk::graphene::Point::new((x - dx) as f32, (y - dy) as f32)) else { return glib::Propagation::Proceed };
            let jetzt = Instant::now();
            let zeit = Duration::from_millis(gtk::Settings::default().map_or(400, |s| s.gtk_double_click_time().max(400)) as u64);
            if letzter.take().is_some_and(|(t, (u, v))| jetzt - t < zeit && (u - x).hypot(v - y) < 8.0) && a.menue.doppelklick(p.x() as f64, p.y() as f64) {
                return glib::Propagation::Stop;
            }
            letzter.set(Some((jetzt, (x, y))));
            glib::Propagation::Proceed
        });
        menue.raiz.add_controller(doppelt);
        let daneben = gtk::EventControllerLegacy::new();
        daneben.set_propagation_phase(gtk::PropagationPhase::Capture);
        let w = schwach.clone();
        daneben.connect_event(move |_, e| {
            // beim Loslassen: Der Klick selbst soll noch ankommen
            if let (true, Some((x, y)), Some(a)) = (e.event_type() == gdk::EventType::ButtonRelease, e.position(), w.upgrade()) {
                let (dx, dy) = a.fenster.surface_transform();
                a.klick_daneben(x - dx, y - dy);
            }
            glib::Propagation::Proceed
        });
        fenster.add_controller(daneben);
        menue.raiz.set_width_request(if schmal { 200 } else { 224 });
        raiz.append(&menue.raiz);
        let menue_zu = senkrecht(0);
        menue_zu.add_css_class("menue");
        menue_zu.set_visible(false);
        let b = menue::rund(menue::S_PLUS, "Menü einblenden");
        rand(&b, 16, 8, 0);
        b.connect_clicked(ruf!(|a, _| a.menue_umschalten()));
        menue_zu.append(&b);
        raiz.append(&menue_zu);
        let liste_zu = senkrecht(0);
        liste_zu.add_css_class("leiste");
        liste_zu.add_css_class("links");
        liste_zu.set_visible(false);
        let b = menue::rund(menue::S_PLUS, "Stationen einblenden");
        rand(&b, 16, 10, 0);
        b.connect_clicked(ruf!(|a, _| a.liste_umschalten()));
        liste_zu.append(&b);

        // ── Daneben: Stationen, Karte, Logbuch oder Runden
        let stapel = gtk::Stack::new();
        stapel.set_width_request(if schmal { 290 } else { 316 });
        stapel.set_hexpand(false);
        stapel.set_hhomogeneous(false);
        stapel.set_vhomogeneous(false);
        stapel.add_css_class("leiste");
        stapel.add_css_class("links");

        let seite = senkrecht(0);
        let sp = senkrecht(12);
        rand(&sp, 16, 12, 8);
        sp.set_vexpand(true);
        let k = waagrecht(8);
        rand(&k, 0, 12, 0);
        let t = senkrecht(1);
        t.set_hexpand(true);
        let titel = label("", &["auswahl-titel"]);
        let untertitel = label("", &["hinweis"]);
        let z = waagrecht(5);
        let b_stift = gtk::Button::new();
        b_stift.set_child(Some(&menue::symbol_gross(speicher::S_STIFT, 14)));
        b_stift.add_css_class("titel-stift");
        b_stift.set_valign(gtk::Align::Center);
        b_stift.set_focus_on_click(false);
        b_stift.set_tooltip_text(Some("Gruppe umbenennen"));
        b_stift.set_visible(false);
        b_stift.connect_clicked(ruf!(|a, _| a.benenne_oben()));
        let titel_feld = gtk::Entry::new();
        titel_feld.add_css_class("titel-feld");
        titel_feld.add_css_class("namensfeld");
        titel_feld.set_max_length(24);
        titel_feld.set_width_chars(8);
        titel_feld.set_hexpand(true);
        titel_feld.set_visible(false);
        menue::namensfeld(&titel_feld, ruf!(|a, n: Option<String>| a.benannt_oben(n)));
        for l in [&titel, &untertitel] {
            l.set_wrap(true);
        }
        z.append(&titel);
        z.append(&b_stift);
        z.append(&titel_feld);
        t.append(&z);
        t.append(&untertitel);
        let b_land = knopf("INS MENÜ");
        b_land.set_valign(gtk::Align::Start);
        b_land.set_tooltip_text(Some("Dieses Land dauerhaft unter REGION zeigen"));
        b_land.set_visible(false);
        b_land.connect_clicked(ruf!(|a, _| a.land_merken()));
        k.append(&t);
        k.append(&b_land);
        let b = menue::rund(menue::S_MINUS, "Stationen ausblenden");
        b.set_valign(gtk::Align::Start);
        b.connect_clicked(ruf!(|a, _| a.liste_umschalten()));
        k.append(&b);
        sp.append(&k);
        let k = waagrecht(6);
        let suche = gtk::SearchEntry::new();
        suche.add_css_class("suche");
        suche.set_placeholder_text(Some("Suchen"));
        suche.set_hexpand(true);
        suche.set_width_chars(8);
        suche.connect_search_changed(ruf!(|a, e| {
            let neu = e.text().trim().to_lowercase();
            if a.z.borrow().suche != neu {
                a.z.borrow_mut().suche = neu;
                a.siebe();
            }
        }));
        let b_frei = gtk::ToggleButton::with_label("NUR FREIE");
        b_frei.add_css_class("frei");
        b_frei.set_focus_on_click(false);
        b_frei.set_tooltip_text(Some("Besetzte Stationen ausblenden"));
        b_frei.connect_toggled(ruf!(|a, b| {
            a.z.borrow_mut().nur_freie = b.is_active();
            a.siebe();
        }));
        k.append(&suche);
        k.append(&b_frei);
        sp.append(&k);
        let liste = gio::ListStore::new::<glib::BoxedAnyObject>();
        let w = schwach.clone();
        let sieb = gtk::CustomFilter::new(move |o| match (w.upgrade(), objekt::<Station>(o)) {
            (Some(a), Some(s)) => a.passt(&s),
            _ => true,
        });
        let gesiebt = gtk::FilterListModel::new(Some(liste.clone()), Some(sieb.clone()));
        let sortiert = gtk::SortListModel::new(Some(gesiebt.clone()), None::<gtk::Sorter>);
        let lv = gtk::ListView::new(Some(gtk::NoSelection::new(Some(sortiert.clone()))), Some(station_fabrik(schwach.clone())));
        lv.set_single_click_activate(true);
        lv.connect_activate(ruf!(|a, lv, i| {
            if let Some(st) = lv.model().and_then(|m| m.item(i)).and_then(|o| objekt::<Station>(&o)) {
                if st.id == 0 { a.hinweise(&format!("{} ist gerade nicht online.", st.callsign)) } else { a.frage_verbinden(&st) }
            }
        }));
        // eine Station mit der Maus in eine Gruppe ziehen oder in den Favoriten verschieben
        let g = gtk::GestureDrag::new();
        g.set_button(gdk::BUTTON_PRIMARY);
        g.set_propagation_phase(gtk::PropagationPhase::Capture);
        g.connect_drag_begin(ruf!(|a, g, x, y| {
            if !a.zug_beginnt(x, y) {
                g.set_state(gtk::EventSequenceState::Denied);
            }
        }));
        g.connect_drag_update(ruf!(|a, g, x, y| {
            if a.zug_bewegt(x, y) {
                g.set_state(gtk::EventSequenceState::Claimed);
            }
        }));
        g.connect_drag_end(ruf!(|a, _, _, _| a.zug_endet(true)));
        g.connect_cancel(ruf!(|a, _, _| a.zug_endet(false)));
        lv.add_controller(g);
        let lv_liste = lv.clone();
        let leer = label("Keine Station gefunden.", &["leise"]);
        leer.set_visible(false);
        leer.set_margin_start(12);
        leer.set_wrap(true);
        sp.append(&leer);
        let laender = gtk::ListBox::new();
        laender.add_css_class("laender");
        laender.set_selection_mode(gtk::SelectionMode::None);
        laender.connect_row_activated(ruf!(|a, _, z| {
            let l = z.widget_name().to_string();
            // die Liste wird dabei neu gebaut
            let a = a.clone();
            glib::idle_add_local_once(move || a.waehle(Auswahl::Stationen(Ort::Land(l), None)));
        }));
        let listen = gtk::Stack::new();
        listen.set_vexpand(true);
        listen.add_named(&gtk::ScrolledWindow::builder().child(&lv).hscrollbar_policy(gtk::PolicyType::Never).build(), Some("stationen"));
        listen.add_named(&gtk::ScrolledWindow::builder().child(&laender).hscrollbar_policy(gtk::PolicyType::Never).build(), Some("laender"));
        sp.append(&listen);
        let b_cq = knopf("CQ RUFEN");
        b_cq.connect_clicked(ruf!(|a, _| a.cq()));
        b_cq.set_hexpand(true);
        let unten = waagrecht(0);
        unten.add_css_class("streifen");
        unten.add_css_class("unten");
        unten.append(&b_cq);
        seite.append(&sp);
        seite.append(&unten);
        stapel.add_named(&seite, Some(BEREICHE[0]));

        let kp = senkrecht(12);
        rand(&kp, 20, 20, 16);
        kp.append(&label("KARTE", &["titel"]));
        let karte = mapa::novo(ruf!(|a, l: &str| {
            a.waehle(Auswahl::Stationen(Ort::Land(l.to_string()), None));
        }));
        karte.raiz.set_vexpand(true);
        kp.append(&karte.raiz);
        let t = label("Je größer der Kreis, desto mehr Stationen sind online. Dunkel umrandete Länder stehen schon in deinem Logbuch. Ein Klick zeigt die Stationen des Landes.", &["hinweis"]);
        t.set_wrap(true);
        kp.append(&t);
        stapel.add_named(&kp, Some(BEREICHE[1]));

        let lp = senkrecht(12);
        rand(&lp, 20, 20, 16);
        let k = waagrecht(10);
        let t = label("LOGBUCH", &["titel"]);
        t.set_hexpand(true);
        k.append(&t);
        let b_adif = knopf("ADIF EXPORTIEREN");
        b_adif.connect_clicked(ruf!(|a, _| {
            let d = gtk::FileDialog::builder().title("Logbuch exportieren").initial_name("SAXLINK.adi").modal(true).build();
            let a2 = a.clone();
            a.datei_offen.set(true);
            d.save(Some(&a.fenster), None::<&gio::Cancellable>, move |r| {
                a2.datei_offen.set(false);
                let Some(pfad) = r.ok().and_then(|f| f.path()) else { return };
                let r = {
                    let z = a2.z.borrow();
                    let Some(s) = z.sitzung.as_ref() else { return };
                    let c = &s.cfg;
                    if z.log_qsos {
                        qsolog::exportiere(&pfad, &a2.assist.qsos(), &c.callsign, &c.adif_banda, &c.adif_modo).map_err(|e| format!("{e:#}"))
                    } else {
                        adif::exporta(&pfad, &z.logbuch, &c.callsign, &c.adif_banda, &c.adif_modo).map_err(|e| e.to_string())
                    }
                };
                a2.hinweise(&match r {
                    Ok(n) => format!("{n} Einträge exportiert."),
                    Err(e) => format!("Der Export ist fehlgeschlagen: {e}"),
                });
            });
        }));
        k.append(&b_adif);
        lp.append(&k);
        let w = Wahl::neu("segmente", &["QSOS", "VERBINDUNGEN"], Some(0), ruf!(|a, i| {
            a.z.borrow_mut().log_qsos = i == 0;
            a.fuelle_logbuch();
        }));
        lp.append(&w.kasten);
        let log_leer = label("Noch keine Verbindungen. Sie erscheinen hier von selbst.", &["hinweis"]);
        lp.append(&log_leer);
        let log_liste = gio::ListStore::new::<glib::BoxedAnyObject>();
        let lv = gtk::ListView::new(Some(gtk::NoSelection::new(Some(log_liste.clone()))), Some(log_fabrik(schwach.clone())));
        lv.connect_activate(ruf!(|a, lv, i| {
            if let Some(c) = lv.model().and_then(|m| m.item(i)).and_then(|o| objekt::<LogZeile>(&o)) {
                // ein QSO öffnet die Station im Assistenten, eine Verbindung wird wieder aufgebaut
                if c.id != 0 {
                    a.assist.suche(&c.ruf);
                    a.zeige_leiste(Some(0));
                } else {
                    if let Some(st) = a.station(&c.ruf) {
                        a.frage_verbinden(&st);
                    }
                }
            }
        }));
        lp.append(&gtk::ScrolledWindow::builder().child(&lv).vexpand(true).build());
        lp.append(&label("Zeiten in UTC. Doppelklick: QSO im QSO-ASSIST öffnen oder wieder verbinden. Rechtsklick: QSO löschen.", &["hinweis"]));
        stapel.add_named(&lp, Some(BEREICHE[2]));

        let runden = agenda::pagina(&fenster, Vec::new(), ruf!(|a, z: &str| if let Some(st) = a.station(z) { a.verbinde(&st) }), ruf!(|a, v: Vec<config::Entrada>| a.merke(|c| c.agenda = v.clone())));
        rand(&runden.raiz, 20, 20, 16);
        stapel.add_named(&runden.raiz, Some(BEREICHE[3]));
        raiz.append(&stapel);
        raiz.append(&liste_zu);

        // ── Mitte
        let mitte = senkrecht(0);
        mitte.set_hexpand(true);
        mitte.set_width_request(if schmal { 330 } else { 380 });
        let innen = senkrecht(0);
        rand(&innen, if flach { 12 } else { 28 }, if schmal { 12 } else { 28 }, 8);
        innen.set_vexpand(true);
        let mitten = |l: &gtk::Label| {
            l.set_xalign(0.5);
            l.set_justify(gtk::Justification::Center);
        };
        let lage = label("", &["lage-text"]);
        let gross = label("SAXLINK", &["gross"]);
        gross.set_ellipsize(pango::EllipsizeMode::End);
        let ort = label("", &["leise"]);
        ort.set_wrap(true);
        [&lage, &gross, &ort].into_iter().for_each(mitten);
        innen.append(&lage);
        innen.append(&gross);
        innen.append(&ort);
        let welle = Flaeche::welle();
        welle.widget.set_halign(gtk::Align::Center);
        welle.widget.set_content_width(300);
        if flach {
            welle.widget.set_content_height(if niedrig { 48 } else { 66 });
        }
        rand(&welle.widget, if flach { 4 } else { 18 }, 0, if flach { 6 } else { 20 });
        innen.append(&welle.widget);
        let taste = Flaeche::taste();
        if niedrig {
            taste.widget.set_content_width(160);
            taste.widget.set_content_height(160);
        }
        let ueber = gtk::Overlay::new();
        ueber.set_halign(gtk::Align::Center);
        ueber.set_child(Some(&taste.widget));
        let t = senkrecht(2);
        t.set_can_target(false);
        t.set_valign(gtk::Align::Center);
        let taste_text = label("SPRECHEN", &["sprechen-text"]);
        let taste_hinweis = label("", &["sprechen-hinweis"]);
        [&taste_text, &taste_hinweis].into_iter().for_each(mitten);
        t.append(&taste_text);
        t.append(&taste_hinweis);
        ueber.add_overlay(&t);
        ueber.set_cursor_from_name(Some("pointer"));
        let g = gtk::GestureDrag::new();
        g.set_button(gdk::BUTTON_PRIMARY);
        g.connect_drag_begin(ruf!(|a, _, _, _| {
            if a.z.borrow().sitzung.is_none() {
                let a = a.clone();
                glib::idle_add_local_once(move || a.oeffne_einstieg(1));
            } else {
                a.sprich(true);
            }
        }));
        g.connect_drag_end(ruf!(|a, _, _, _| a.sprich(false)));
        g.connect_cancel(ruf!(|a, _, _| a.sprich(false)));
        ueber.add_controller(g);
        innen.append(&ueber);
        let k = waagrecht(18);
        k.set_halign(gtk::Align::Center);
        k.set_margin_top(if flach { 10 } else { 22 });
        let (k1, k_rasten, _) = kreis("changes-allow-symbolic", "EINRASTEN");
        k_rasten.set_tooltip_text(Some("Einmal drücken startet die Sendung, noch einmal beendet sie"));
        k_rasten.connect_clicked(ruf!(|a, _| a.raste()));
        let (k2, k_aufnahme, t_aufnahme) = kreis("media-record-symbolic", "AUFNEHMEN");
        k_aufnahme.connect_clicked(ruf!(|a, _| a.aufnahme()));
        let (k3, k_trennen, t_trennen) = kreis("window-close-symbolic", "TRENNEN");
        k_trennen.connect_clicked(ruf!(|a, _| a.trenne()));
        [&k1, &k2, &k3].into_iter().for_each(|x| k.append(x));
        innen.append(&k);
        let hinweis = label("", &["hinweis"]);
        mitten(&hinweis);
        hinweis.set_wrap(true);
        hinweis.set_wrap_mode(pango::WrapMode::WordChar);
        hinweis.set_max_width_chars(if schmal { 38 } else { 48 });
        hinweis.set_vexpand(true);
        hinweis.set_lines(4);
        hinweis.set_ellipsize(pango::EllipsizeMode::End);
        innen.append(&hinweis);
        let speicher = speicher::neu(ruf!(|a, i: usize| a.speicher_druck(i)), ruf!(|a, i: usize| a.belege(i)));
        speicher.raiz.set_margin_bottom(if flach { 8 } else { 34 });
        innen.append(&speicher.raiz);
        let k = waagrecht(8);
        k.set_halign(gtk::Align::Center);
        k.set_margin_bottom(if flach { 2 } else { 14 });
        let laut_symbol = gtk::Stack::new();
        laut_symbol.add_named(&menue::symbol_gross(menue::S_LAUT, 20), Some("laut"));
        laut_symbol.add_named(&menue::symbol_gross(menue::S_STUMM, 20), Some("stumm"));
        let b_laut = gtk::Button::new();
        b_laut.set_child(Some(&laut_symbol));
        b_laut.add_css_class("lautsprecher");
        b_laut.set_valign(gtk::Align::Center);
        b_laut.set_focus_on_click(false);
        b_laut.connect_clicked(ruf!(|a, _| a.stumm()));
        let laut = stil::schieber(gtk::Orientation::Horizontal, (0.0, 100.0), 1.0, ton_cfg.rx_volume * 50.0, Some(50.0));
        laut.add_css_class("voll");
        laut.add_css_class("fein");
        laut.set_width_request(if schmal { 210 } else { 320 });
        laut.set_focus_on_click(false);
        laut.set_tooltip_text(Some("Lautstärke der Ausgabe, Doppelklick stellt auf 50 %"));
        laut.connect_value_changed(ruf!(|a, s| a.stelle_laut(s.value())));
        let laut_text = label("", &["klein", "leise"]);
        laut_text.set_width_chars(5);
        laut_text.set_xalign(1.0);
        k.append(&b_laut);
        k.append(&laut);
        k.append(&laut_text);
        innen.append(&k);
        let k = waagrecht(14);
        k.set_halign(gtk::Align::Center);
        k.append(&label("ROGERPIEP", &["ueberschrift"]));
        let roger = Wahl::neu("segmente", &["AUS", "NUR ICH", "BEIDE"], Some(ton_cfg.roger.ausgang as usize), ruf!(|a, i| {
            use echolink::roger::Hoerer;
            a.merke(|c| c.audio.roger.ausgang = [Hoerer::Niemand, Hoerer::Ich, Hoerer::Beide][i]);
            if let Some(s) = a.z.borrow().sitzung.as_ref() {
                s.audio.shared.set_roger(&s.cfg.audio.roger);
            }
        }));
        k.append(&roger.kasten);
        k.set_hexpand(true);
        roger.kasten.set_valign(gtk::Align::Center);
        let unten = waagrecht(0);
        unten.add_css_class("streifen");
        unten.add_css_class("unten");
        unten.append(&k);
        mitte.append(&innen);
        mitte.append(&unten);
        raiz.append(&mitte);

        // ── Rechts: Klang, Nachrichten, Details
        let leiste = senkrecht(0);
        leiste.add_css_class("leiste");
        leiste.add_css_class("rechts");
        leiste.set_width_request(if schmal { 400 } else { 500 });
        leiste.set_visible(false);
        leiste.set_hexpand(false);
        let leiste_innen = senkrecht(16);
        rand(&leiste_innen, 18, 18, 16);
        leiste_innen.set_vexpand(true);
        let leiste_wahl = Wahl::neu("segmente", &LEISTE, Some(0), ruf!(|a, i| a.zeige_leiste(Some(i))));
        let oben = waagrecht(0);
        oben.add_css_class("streifen");
        oben.add_css_class("oben");
        leiste_wahl.kasten.set_hexpand(true);
        oben.append(&leiste_wahl.kasten);
        leiste.append(&oben);
        let leiste_stapel = gtk::Stack::new();
        leiste_stapel.set_vexpand(true);
        leiste_stapel.set_vhomogeneous(false);
        let assist = assist::neu(demo);
        leiste_stapel.add_named(&gtk::ScrolledWindow::builder().child(&assist.raiz).hscrollbar_policy(gtk::PolicyType::Never).build(), Some(LEISTE[0]));
        let klang = klangleiste::baue(
            &ton_cfg.klang_mikrofon,
            &ton_cfg.klang_empfang,
            ruf!(|a, m: &echolink::klang::KlangCfg, e: &echolink::klang::KlangCfg| {
                let mut z = a.z.borrow_mut();
                z.sichern_um = Some(Instant::now() + Duration::from_millis(900));
                if let Some(s) = z.sitzung.as_mut() {
                    s.audio.shared.set_klang(m, e);
                    s.cfg.audio.klang_mikrofon = m.clone();
                    s.cfg.audio.klang_empfang = e.clone();
                }
            }),
            ruf!(|a, c: &echolink::klang::KlangCfg| {
                if let Some(s) = a.z.borrow().sitzung.as_ref() {
                    s.audio.shared.piepe(&echolink::klang::probe(c));
                }
            }),
        );
        leiste_stapel.add_named(&gtk::ScrolledWindow::builder().child(&klang).hscrollbar_policy(gtk::PolicyType::Never).build(), Some(LEISTE[1]));

        let np = senkrecht(8);
        np.append(&label("AUF DER STATION", &["ueberschrift"]));
        let dabei = label("Niemand", &["mono"]);
        dabei.set_wrap(true);
        dabei.set_wrap_mode(pango::WrapMode::WordChar);
        dabei.set_valign(gtk::Align::Start);
        np.append(&gtk::ScrolledWindow::builder().child(&dabei).hscrollbar_policy(gtk::PolicyType::Never).propagate_natural_height(true).max_content_height(170).build());
        let chat = gtk::ListBox::new();
        chat.set_selection_mode(gtk::SelectionMode::None);
        chat.set_valign(gtk::Align::End);
        let chat_rolle = gtk::ScrolledWindow::builder().child(&chat).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build();
        np.append(&chat_rolle);
        let k = waagrecht(8);
        let chat_feld = gtk::Entry::new();
        chat_feld.set_placeholder_text(Some("Nachricht"));
        chat_feld.set_hexpand(true);
        chat_feld.connect_activate(ruf!(|a, _| a.sende_nachricht()));
        let b = knopf("SENDEN");
        b.add_css_class("an");
        b.connect_clicked(ruf!(|a, _| a.sende_nachricht()));
        k.append(&chat_feld);
        k.append(&b);
        np.append(&k);
        leiste_stapel.add_named(&np, Some(LEISTE[2]));

        let dp = senkrecht(14);
        let ka = senkrecht(10);
        ka.add_css_class("karte");
        let k = waagrecht(0);
        let t = label("SPEKTRUM", &["ueberschrift"]);
        t.set_hexpand(true);
        k.append(&t);
        k.append(&label("0 bis 4 kHz", &["klein", "leise"]));
        ka.append(&k);
        let spektrum = Flaeche::spektrum();
        ka.append(&spektrum.widget);
        dp.append(&ka);
        let g = senkrecht(0);
        g.add_css_class("gruppe");
        let mut werte = HashMap::new();
        for (i, n) in ["Pegel", "Paketverlust", "Jitter", "Codec", "Verbindung", "Anmeldung"].into_iter().enumerate() {
            let z = waagrecht(10);
            z.add_css_class("zeile");
            klasse(&z, "folgt", i > 0);
            let l = label(n, &[]);
            l.set_hexpand(true);
            let v = label("–", &["leise"]);
            v.set_ellipsize(pango::EllipsizeMode::End);
            z.append(&l);
            z.append(&v);
            g.append(&z);
            werte.insert(n, v);
        }
        dp.append(&g);
        leiste_stapel.add_named(&dp, Some(LEISTE[3]));
        leiste_innen.append(&leiste_stapel);
        leiste.append(&leiste_innen);
        raiz.append(&leiste);
        // darüber die Abdunklung, sobald ein anderes Fenster offen ist
        let dunkel = waagrecht(0);
        dunkel.add_css_class("dunkel");
        dunkel.set_visible(false);
        let ganz = gtk::Overlay::new();
        ganz.set_child(Some(&raiz));
        ganz.add_overlay(&dunkel);
        fenster.set_child(Some(&ganz));

        // Leertaste sendet, außer man schreibt gerade
        let tasten = gtk::EventControllerKey::new();
        tasten.set_propagation_phase(gtk::PropagationPhase::Capture);
        let w = schwach.clone();
        tasten.connect_key_pressed(move |_, k, _, _| {
            let Some(a) = w.upgrade() else { return glib::Propagation::Proceed };
            let schreibt = gtk::prelude::GtkWindowExt::focus(&a.fenster).is_some_and(|f| f.is::<gtk::Text>() || f.is::<gtk::TextView>());
            if let Some(i) = [gdk::Key::F1, gdk::Key::F2, gdk::Key::F3, gdk::Key::F4].iter().position(|x| *x == k) {
                a.speicher_druck(i);
                return glib::Propagation::Stop;
            }
            if k != gdk::Key::space || schreibt {
                return glib::Propagation::Proceed;
            }
            // die Tastenwiederholung zählt nicht
            if !std::mem::replace(&mut a.z.borrow_mut().leertaste, true) {
                a.sprich(true);
            }
            glib::Propagation::Stop
        });
        tasten.connect_key_released(ruf!(|a, _, k, _, _| {
            if k == gdk::Key::space && std::mem::take(&mut a.z.borrow_mut().leertaste) {
                a.sprich(false);
            }
        }));
        fenster.add_controller(tasten);
        fenster.connect_is_active_notify(ruf!(|a, f| {
            if !f.is_active() {
                // das Loslassen kommt bei einem anderen Fenster an: eine gehaltene Taste gilt als losgelassen
                a.z.borrow_mut().leertaste = false;
                let halten = !a.z.borrow().eingerastet;
                if halten {
                    a.sprich(false);
                }
            }
        }));
        let w = schwach.clone();
        fenster.connect_close_request(move |_| {
            let Some(a) = w.upgrade() else { return glib::Propagation::Proceed };
            let mut z = a.z.borrow_mut();
            let z = &mut *z;
            match z.sitzung.as_mut() {
                None => glib::Propagation::Proceed,
                Some(s) => {
                    if z.schliesst.is_none() {
                        a.assist.beende();
                        s.quit();
                        z.cq = None;
                        if z.sichern_um.take().is_some() {
                            sichere_klang(z);
                        }
                        z.schliesst = Some(Instant::now());
                    }
                    glib::Propagation::Stop
                }
            }
        });

        App {
            schmal, schirm: breite.0, fenster, netz, netz_text, frei, b_netz, rufzeichen, menue_zu, liste_zu, speicher, ganz, zug: Default::default(), b_leiste, menue, stapel, mitte, leiste, leiste_stapel, leiste_wahl,
            titel, untertitel, b_land, b_stift, titel_feld, titel_gruppe: Cell::new(None), suche, b_frei, listen, laender, liste, sieb, gesiebt, sortiert, lv: lv_liste, leer, b_cq, lage, gross, ort, welle, taste, taste_text,
            taste_hinweis, k_rasten, k_aufnahme, k_trennen, t_aufnahme, t_trennen, hinweis, roger, karte, log_liste, log_leer, runden,
            assist, dabei, chat, chat_rolle, chat_feld, spektrum, werte, laut, laut_text, laut_symbol, b_laut, b_neu, dunkel,
            neu: RefCell::new(None),
            datei_offen: Cell::new(false),
            einstieg: RefCell::new(None),
            z: RefCell::new(Zustand {
                sitzung: None, demo, gesehen: 0, schliesst: None, neustart: false, gehalten: false, sende_um: None, leertaste: false, eingerastet: false,
                vox: false, vox_bis: None, empfang_ende: None, qso: None, logbuch: Vec::new(), liste_neu_um: None, vorige_liste: None,
                hinweis_bis: None, cq: None, minute: 0, geprueft: None, neu: false, sichern_um: None, 
                auswahl: Auswahl::Stationen(Ort::Welt, None), offen: None, nur_freie: false, zahlen: Zahlen::default(), log_qsos: true,
                suche: String::new(), analyse: Analyse::neu(),
            }),
        }
    });
    app.fenster.present();
    // der Cursor soll nicht im Suchfeld stehen, sonst schreibt die Leertaste statt zu senden
    gtk::prelude::GtkWindowExt::set_focus(&app.fenster, None::<&gtk::Widget>);

    if demo {
        demo::starte(&app, demo_cfg, &ansicht);
    } else {
        app.z.borrow_mut().logbuch = historico::le();
        match geladen {
            Some(cfg) if cfg.complete() => app.starte(cfg),
            _ => {
                if let Some(e) = lesefehler {
                    // über der Anleitung, die gleich erscheint
                    let a = Rc::downgrade(&app);
                    glib::timeout_add_local_once(Duration::from_millis(1300), move || {
                        if let Some(a) = a.upgrade() {
                            dialog(&a.fenster, "Die Einstellungen sind nicht lesbar", &e);
                        }
                    });
                }
                // die Ports sind noch frei: jetzt im Hintergrund prüfen, ob die direkte Verbindung geht
                netztest::im_hintergrund();
                app.spaeter(|a| a.oeffne_einstieg(1));
            }
        }
    }
    app.zeige_laut();
    if !demo {
        app.suche_version();
    }
    app.fuelle_logbuch();
    let a = Rc::downgrade(&app);
    glib::timeout_add_local(TAKT, move || a.upgrade().map_or(glib::ControlFlow::Break, |a| a.schritt()));
    app
}

impl App {
    /// Kurz nach dem Start, wenn das Hauptfenster seinen Platz hat: Fenster darüber liegen dann in der Mitte.
    fn spaeter(self: &Rc<Self>, tu: impl FnOnce(&Rc<App>) + 'static) {
        let a = Rc::downgrade(self);
        glib::timeout_add_local_once(Duration::from_millis(600), move || {
            if let Some(a) = a.upgrade() {
                tu(&a);
            }
        });
    }

    /// Menü, Leiste und Assistent nach den Einstellungen; am Anfang zeigt die Liste das eigene Land.
    fn richte_ein(self: &Rc<Self>, cfg: &Config) {
        self.menue.raiz.set_visible(!cfg.menue.ausgeblendet);
        self.menue_zu.set_visible(cfg.menue.ausgeblendet);
        {
            let mut z = self.z.borrow_mut();
            let o = paises::codigo(&cfg.callsign).map_or(Ort::Europa, |l| Ort::Land(l.to_string()));
            z.auswahl = Auswahl::Stationen(o.clone(), None);
            z.offen = Some(o);
        }
        if let Some(t) = self.assist.setze(cfg) {
            self.hinweise(&t);
        }
        self.zeige_bereich(0);
        self.ordne_liste();
        self.zeige_leiste(cfg.assist.zeigen.then_some(0));
        self.zeige_laut();
        self.siebe();
    }

    fn starte(self: &Rc<Self>, mut cfg: Config) {
        if cfg.merke_echotest() && let Err(e) = config::actualiza(|c| {
            c.merke_echotest();
        }) {
            echolink::log!("favorites not saved: {e:#}");
        }
        let netz = netztest::anwenden(&mut cfg);
        MELDEN.store(cfg.notificacoes, Ordering::Relaxed);
        let aktiv = Arc::new(AtomicBool::new(true));
        let a2 = aktiv.clone();
        self.fenster.connect_is_active_notify(move |f| a2.store(f.is_active(), Ordering::Relaxed));
        let melder: Notifier = Box::new(move |n: Notice| {
            if !aktiv.load(Ordering::Relaxed) {
                match n {
                    Notice::Incoming(c) => melde_system("SAXLINK", &format!("{c} ruft dich an.")),
                    Notice::Chat(c) => melde_system("Neue Nachricht", c.trim_end_matches(['\r', '\n', '\0'])),
                }
            }
        });
        let (gesperrt, runden, eigene) = (sperre(&cfg.recusa), cfg.agenda.clone(), cfg.clone());
        match Session::start(cfg, "SAXLINK", Some(melder), gesperrt) {
            Ok(s) => {
                self.z.borrow_mut().sitzung = Some(s);
                self.richte_ein(&eigene);
                // beim Anlegen steht der Einstieg schon offen, nach einem Neustart geht es beim Warten weiter
                if eigene.registrierung && self.einstieg.borrow().is_none() {
                    self.spaeter(|a| a.oeffne_einstieg(4));
                }
                agenda::poe(&self.runden, runden);
                if let Some(t) = netz {
                    self.hinweise(&t);
                }
            }
            Err(e) => {
                let t = match e.downcast_ref::<PortBusy>() {
                    Some(p) => format!("Der UDP-Port {} ist belegt. Beende das andere EchoLink-Programm und starte SaxLink neu, oder wähle in den Einstellungen unter Verbindung den automatischen Proxy.", p.0),
                    None => format!("{e:#}"),
                };
                self.spaeter(move |a| dialog(&a.fenster, "SaxLink kann nicht starten", &t));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn belegung_und_zahlen() {
        assert_eq!(belegung("Sachsenrunde [12/50]"), ("Sachsenrunde".into(), Some(Belegung { da: 12, platz: Some(50) })));
        assert_eq!(belegung("[Svx] Freiberg          (3)"), ("[Svx] Freiberg".into(), Some(Belegung { da: 3, platz: None })));
        assert_eq!(belegung("Leer [0/50]"), ("Leer".into(), None));
        assert_eq!(belegung("Leipzig (DMR)"), ("Leipzig (DMR)".into(), None));
        assert_eq!(belegung("(1) Klub Dresden"), ("(1) Klub Dresden".into(), None));
        assert_eq!(Belegung { da: 1, platz: None }.text(), "1 Station verbunden");
        assert_eq!(belegung("Freiberg [JO60]"), ("Freiberg [JO60]".into(), None));
        assert_eq!((tausender(6623), tausender(12), tausender(1_234_567)), ("6.623".into(), "12".into(), "1.234.567".into()));
    }

    #[test]
    fn sperrliste() {
        assert!(sperre(&[]).is_none());
        let f = sperre(&["N0DEMO".into(), "FR".into()]).unwrap();
        assert!(f("n0demo-l") && f("F4DEMO") && !f("DA6NEL"));
    }
}
