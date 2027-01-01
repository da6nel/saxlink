// SaxLink © 2026 Daniel Gappel, DA6NEL. Lizenz: GPL v3 oder später.
//! Aussehen: Farben, Schriften und die kleinen Bausteine, aus denen die Fenster bestehen.

use gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

pub const AKZENT: (f64, f64, f64) = (0.043, 0.478, 0.612);
pub const SENDEN: (f64, f64, f64) = (0.788, 0.282, 0.102);
pub const GRAU: (f64, f64, f64) = (0.78, 0.78, 0.80);

const CSS: &str = r#"
window, .weiss { background-color: #ffffff; color: #1d1d1f; }
window { font-family: "Segoe UI Variable Text", "Segoe UI", "Inter", "Ubuntu", "Noto Sans", sans-serif, "LogBeamLink Flags"; font-size: 14px; }
headerbar { background: #f5f5f7; border-bottom: 1px solid #e3e3e8; box-shadow: none; min-height: 50px; padding: 0 10px; color: #1d1d1f; }
.mono { font-family: "DA6NEL Mono", "Cascadia Mono", "Consolas", monospace, "LogBeamLink Flags"; }
.programm { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 21px; font-weight: 400; }
.fassung { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 11.5px; font-weight: 300; letter-spacing: 0.4px; color: #6e6e73; }
@keyframes neu { from { box-shadow: 0 0 0 0 rgba(11,122,156,0.45); } 70% { box-shadow: 0 0 0 9px rgba(11,122,156,0); } to { box-shadow: 0 0 0 9px rgba(11,122,156,0); } }
button.neu { background-color: #0b7a9c; color: #ffffff; border-radius: 14px; font-size: 11px; font-weight: 600; min-height: 18px; padding: 5px 12px; animation: neu 2.4s ease-out infinite; }
button.neu:hover { background-color: #096883; }
.dunkel { background-color: rgba(20,22,28,0.42); }
headerbar { transition: filter 160ms; }
.abgedunkelt headerbar { filter: brightness(0.61); }
.netz { border: 1px solid #dedee5; border-radius: 15px; background-color: #ececf0; padding: 3px 3px 3px 12px; min-height: 22px; }
.netz-text { font-size: 11px; font-weight: 600; letter-spacing: 0.4px; color: #55555b; }
.netz button { margin: 0; background-color: #ffffff; border-radius: 11px; font-size: 10.5px; font-weight: 600; min-height: 20px; padding: 1px 11px; }
.netz button:hover { background-color: #f3f3f6; }
.netz.an { background-color: #e3f0f4; border-color: #c9e0e7; }
.netz.an .netz-text { color: #084f66; }
.netz.an .punkt { background-color: #0b7a9c; }
.netz.aus > button { background-color: #0b7a9c; color: #ffffff; }
.netz.aus > button:hover { background-color: #096a88; }
.netz.fehler { background-color: #fbe6dc; border-color: #f3cfbe; }
.netz.fehler .netz-text, .netz.fehler > button { color: #93350f; }
.netz.fehler .punkt { background-color: #c9481a; }
@keyframes such { 0% { opacity: 1; } 50% { opacity: 0.25; } 100% { opacity: 1; } }
.netz.laeuft .punkt { background-color: #0b7a9c; animation: such 1.4s ease-in-out infinite; }
.frei-wahl { background-color: #cfe2e8; border-radius: 11px; padding: 2px; }
.netz .frei-wahl button { background-color: transparent; border-radius: 9px; min-height: 16px; padding: 1px 10px; color: #3f6977; }
.netz .frei-wahl button:hover { background-color: #bfd7de; }
.netz .frei-wahl button:checked { background-color: #ffffff; color: #084f66; }
.netz .frei-wahl button:last-child:checked { color: #a8420f; }
.zahl-verbunden, .zahl-verbunden label { color: #0b6f8f; font-size: 12px; }
.station.verbunden .zahl-verbunden, .station.verbunden .zahl-verbunden label { color: #ffffff; }
.karte.flach { padding: 0; }
.segmente.eng-karte button { font-size: 10.5px; min-height: 16px; padding: 4px 9px; }
button.rundknopf { background-color: #e6e6eb; color: #1d1d1f; border-radius: 11px; min-width: 22px; min-height: 22px; padding: 0; font-size: 15px; font-weight: 500; }
button.rundknopf:hover { background-color: #d0d0d8; }
.karten-ruf { font-size: 13px; text-shadow: 0 0 2px #f7f7f9, 0 0 2px #f7f7f9, 0 0 3px #f7f7f9; }
.karten-ort { font-size: 9px; color: #5c5c62; letter-spacing: 0.3px; }
button.lautsprecher { background-color: transparent; border-radius: 16px; min-width: 22px; min-height: 22px; padding: 5px; }
button.lautsprecher:hover { background-color: #ececf0; }
button.lautsprecher.stumm { color: #a8420f; }
scale.fein trough, scale.fein highlight { min-height: 2px; }
.leise { color: #6e6e73; }
.klein { font-size: 12px; }
.ueberschrift { font-size: 11px; font-weight: 600; letter-spacing: 0.4px; color: #6e6e73; }
.titel { font-size: 20px; font-weight: 600; letter-spacing: 0.4px; }
.punkt { min-width: 7px; min-height: 7px; border-radius: 4px; background-color: #b8b8bf; }
.punkt.an { background-color: #0b7a9c; }
.punkt.fehler { background-color: #c9481a; }

button { background-image: none; background-color: #e6e6eb; border: none; box-shadow: none; outline-offset: 2px; border-radius: 9px; color: #1d1d1f; font-size: 12px; font-weight: 500; letter-spacing: 0.3px; min-height: 22px; padding: 5px 14px; text-shadow: none; }
button:hover { background-color: #dcdce2; }
button:active, button:checked { background-color: #d2d2d9; }
button:disabled { color: #a0a0a6; background-color: #efeff2; }
button.an, button.suggested-action { background-color: #0b7a9c; color: #ffffff; }
button.an:hover, button.suggested-action:hover { background-color: #096a88; }
button.rund { min-width: 24px; min-height: 24px; padding: 5px; }
windowcontrols button { background-color: transparent; min-width: 26px; min-height: 26px; padding: 4px; }
windowcontrols button:hover { background-color: #e0e0e5; }

.segmente { background-color: #e6e6eb; border-radius: 9px; padding: 2px; }
.segmente button { background-color: transparent; border-radius: 7px; font-size: 11px; min-height: 18px; padding: 5px 12px; }
.segmente.eng button { padding: 5px 4px; }
.segmente button:hover { background-color: #dcdce2; }
.segmente button:checked { background-color: #ffffff; box-shadow: 0 1px 3px rgba(0,0,0,0.16); }
.filter button { border-radius: 14px; background-color: #ececf0; font-size: 11px; padding: 4px 9px; min-height: 18px; }
.filter button:checked { background-color: #1d1d1f; color: #ffffff; }
.reiter button { background-color: transparent; border-radius: 0; border-bottom: 2px solid transparent; padding: 4px 2px; font-size: 11px; font-weight: 600; color: #6e6e73; }
.reiter button:checked { border-bottom-color: #0b7a9c; color: #1d1d1f; }

.leiste { background-color: #f9f9fb; }
.leiste.links { border-right: 1px solid #e3e3e8; }
.leiste.rechts { border-left: 1px solid #e3e3e8; }
entry { background-color: #ffffff; border: 1px solid #d6d6dc; border-radius: 9px; box-shadow: none; min-height: 32px; padding: 0 10px; outline: none; }
entry:focus-within { border-color: #0b7a9c; box-shadow: inset 0 0 0 1px #0b7a9c; }
entry.suche { background-color: #e9e9ee; border-color: transparent; }
entry.schlicht, passwordentry.schlicht, .schlicht.password { background-color: transparent; border-color: transparent; }
spinbutton { background-color: #ffffff; border: 1px solid #d6d6dc; border-radius: 9px; }
spinbutton button { background-color: transparent; border-radius: 0; }

listview, list { background-color: transparent; }
listview row { padding: 1px 0; border-radius: 10px; background-color: transparent; outline: none; }
listview row:hover, listview row:selected { background-color: transparent; }
.station { padding: 6px 4px 6px 12px; border-radius: 10px; min-height: 40px; }
row:hover .station { background-color: #ececf0; }
.station .ruf { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 16px; }
.station .ort { font-size: 13px; color: #6e6e73; }
.station .lage { font-size: 12px; color: #6e6e73; }
.station .lage.besetzt { color: #a8420f; }
.station button { background-color: transparent; color: #b8b8bf; padding: 2px 6px; font-size: 15px; }
.station button.stern { color: #0b7a9c; }
.station.verbunden, row:hover .station.verbunden { background-color: #0b7a9c; }
.station.verbunden label, .station.verbunden button { color: #ffffff; }

.lage-text { font-size: 13px; font-weight: 500; color: #0b6f8f; }
.lage-text.senden { color: #b23e14; }
.lage-text.aus { color: #6e6e73; }
.gross { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 46px; font-weight: 300; }
.gross.schmal { font-size: 32px; }
.sprechen-text { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 25px; letter-spacing: 1.2px; color: #ffffff; }
.sprechen-hinweis { font-size: 13px; color: #ffffff; }
.sprechen-aus { color: #6e6e73; }
.kreis { border-radius: 24px; min-width: 38px; min-height: 38px; padding: 5px; background-color: #ececf0; }
.kreis.an { background-color: #0b7a9c; color: #ffffff; }
.kreis.rot { background-color: #c9481a; color: #ffffff; }
.kreistext { font-size: 11px; font-weight: 500; letter-spacing: 0.3px; }
.hinweis { font-size: 13px; color: #6e6e73; }

.karte { background-color: #ffffff; border: 1px solid #ebebef; border-radius: 14px; padding: 12px 14px; }
.gruppe { background-color: #ffffff; border-radius: 12px; }
.gruppe .zeile { min-height: 38px; padding: 6px 16px; }
.gruppe .zeile + .zeile, .gruppe .zeile.folgt { border-top: 1px solid #ececf0; }
.einstellungen { background-color: #f5f5f7; }
.einstellungen .seite { background-color: #ebebf0; padding: 20px 12px; }
.einstellungen .seite button { background-color: transparent; font-size: 14px; font-weight: 400; letter-spacing: 0; padding: 7px 12px; border-radius: 8px; }
.einstellungen .seite button:hover { background-color: #dedee4; }
.einstellungen .seite button:checked { background-color: #0b7a9c; color: #ffffff; }
.fehlertext, .error { color: #b3261e; }

scale { padding: 0; margin: 0; }
scale.horizontal { min-height: 24px; }
scale.vertical { min-width: 24px; }
scale trough { background-color: #dcdce1; border: none; border-radius: 2px; min-height: 3px; min-width: 3px; box-shadow: none; outline: none; }
scale.horizontal trough { margin: 0 9px; }
scale.vertical trough { margin: 8px 0; }
scale highlight { background-color: transparent; background-image: none; border: none; min-height: 3px; min-width: 3px; }
scale.voll highlight { background-color: #0b7a9c; }
scale slider { background-image: none; background-color: #ffffff; border: none; border-radius: 10px; min-width: 16px; min-height: 16px; margin: -7px; box-shadow: 0 0 0 1px rgba(0,0,0,0.13), 0 1px 3px rgba(0,0,0,0.2); outline: none; }

.blase { padding: 8px 14px; border-radius: 18px; background-color: #e9e9ee; }
.blase.ich { background-color: #0b7a9c; color: #ffffff; }
switch { border: none; background-color: #d6d6dc; }
switch:checked { background-color: #0b7a9c; background-image: none; }
checkbutton check:checked, checkbutton radio:checked { background-color: #0b7a9c; background-image: none; border-color: #0b7a9c; color: #ffffff; }
.boxed-list, frame { border: 1px solid #ebebef; border-radius: 12px; background-color: #ffffff; }
.boxed-list > row + row { border-top: 1px solid #ececf0; }
.dim-label { color: #6e6e73; opacity: 1; }
.heading { font-size: 11px; font-weight: 600; letter-spacing: 0.4px; color: #6e6e73; }
popover contents { background-color: #ffffff; border-radius: 12px; border: 1px solid #dcdce1; padding: 6px; }
popover button { background-color: transparent; font-weight: 400; font-size: 14px; letter-spacing: 0; }
dropdown > button { background-color: #f0f0f3; font-weight: 400; font-size: 13px; letter-spacing: 0; }
.zeile-log { padding: 8px 14px; }

/* vertiefte Streifen: Reiter oben, CQ RUFEN und Rogerpiep unten */
.streifen { background-color: #ececf1; }
.streifen.oben { border-bottom: 1px solid #d2d2da; box-shadow: 0 1px 0 #ffffff; padding: 12px 18px; }
.streifen.unten { border-top: 1px solid #d2d2da; box-shadow: inset 0 1px 0 #ffffff; padding: 0 14px; min-height: 60px; }
.streifen .segmente { background-color: #dedee5; }
.streifen .segmente button { min-height: 21px; }
.streifen .segmente button:hover { background-color: #d3d3db; }
.streifen .segmente button:checked { background-color: #ffffff; }
.streifen > button { background-color: #dedee5; }
.streifen > button:hover { background-color: #d3d3db; }
.streifen > button:disabled { background-color: #e4e4ea; }
.streifen > button.an { background-color: #0b7a9c; }
button.gedrueckt { background-color: #d5e8ee; color: #084f66; }
button.gedrueckt:hover { background-color: #c6dfe7; }
.einstieg-titel { font-size: 26px; font-weight: 600; }
.einstieg-unter { font-size: 15px; }
.einstieg-wahl { font-size: 16px; font-weight: 600; letter-spacing: 0; }
.einstieg-ruf { font-size: 26px; font-weight: 300; }
.halbfett { font-weight: 500; }
.haken { color: #0b7a9c; font-weight: 600; }
.pfeil { font-size: 21px; color: #0b7a9c; }
button.auswahlkarte { background-color: #ffffff; border: 1px solid #e3e3e8; border-radius: 14px; padding: 15px 20px; font-size: 14px; font-weight: 400; letter-spacing: 0; }
button.auswahlkarte:hover { background-color: #ffffff; border-color: #0b7a9c; }
.gross-feld { min-height: 38px; font-size: 15px; }
passwordentry.gross-feld, .gross-feld.password { background-color: #ffffff; border: 1px solid #d6d6dc; border-radius: 9px; padding: 0 10px; box-shadow: none; }
.schritt { min-width: 7px; min-height: 7px; border-radius: 4px; background-color: #d2d2da; }
.schritt.da { background-color: #0b7a9c; }
.schritt.hier { min-width: 22px; }
.beispiel { font-size: 11px; font-weight: 600; letter-spacing: 0.3px; padding: 5px 11px; border-radius: 9px; background-color: #fbe6dc; color: #93350f; }
button.knapp { font-size: 11px; min-height: 18px; padding: 4px 11px; }
button.hoch { min-height: 30px; padding: 5px 20px; }
button.frei:checked { background-color: #1d1d1f; color: #ffffff; }

.menue { background-color: #f1f1f4; border-right: 1px solid #e3e3e8; }
.menue button { background-color: transparent; font-size: 13.5px; font-weight: 400; letter-spacing: 0; padding: 3px 10px; border-radius: 8px; min-height: 22px; }
.menue button:hover { background-color: #e4e4ea; }
.menue button.kopf { font-weight: 600; }
.menue button.aktiv { background-color: #d5e8ee; color: #084f66; font-weight: 600; }
.menue .zahl { font-size: 12px; font-weight: 400; color: #6e6e73; }
.menue button.aktiv .zahl { color: #084f66; }
.menue button.rundknopf { background-color: #dedee5; color: #1d1d1f; border-radius: 11px; min-width: 22px; min-height: 22px; padding: 0; font-size: 15px; font-weight: 500; }
.menue button.rundknopf:hover { background-color: #d0d0d8; }
window.frage { background-color: #ffffff; border-radius: 16px; }
.frage-ruf { font-size: 34px; font-weight: 300; }
.warnung { font-size: 13px; color: #93350f; }
.auswahl-titel { font-size: 17px; font-weight: 600; letter-spacing: 0.2px; }
.land { padding: 8px 12px; border-radius: 10px; }
list.laender row { border-radius: 10px; }
list.laender row:hover { background-color: #ececf0; }

.station.mit-griff { padding-left: 7px; }
.griff { color: #b9b9c2; }
.mit-griff .griff:hover { color: #6e6e73; }
.station.verbunden .griff { color: #8fc3d3; }
.station.fort label { color: #8a8a92; }
.station.davor { box-shadow: inset 0 2px 0 #0b7a9c; }
.station.danach { box-shadow: inset 0 -2px 0 #0b7a9c; }
.station.verbunden.davor { box-shadow: inset 0 3px 0 #ffb48f; }
.station.verbunden.danach { box-shadow: inset 0 -3px 0 #ffb48f; }
listview header { background-color: transparent; padding: 0; border: none; }
.gruppenkopf { padding: 15px 11px 4px 11px; }
.gruppenkopf.erster { padding-top: 2px; }
.gruppenzahl { font-size: 11px; color: #6e6e73; }
.gruppenstrich { min-height: 1px; background-color: #e3e3e8; }
.gruppenkopf.ziel label { color: #084f66; }
.gruppenkopf.ziel .gruppenstrich { background-color: #0b7a9c; }
.geist { background-color: #ffffff; border-radius: 10px; padding: 7px 13px; box-shadow: 0 0 0 1px #c9e0e7, 0 10px 24px -8px rgba(0,0,0,0.4); }
.geist .ruf { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 16px; }
.menue button.blass { color: #6e6e73; }
.menue button.ziel { background-color: #e3f0f4; color: #084f66; outline: 2px dashed #0b7a9c; outline-offset: -2px; }
.menue entry.gruppenname { min-height: 26px; font-size: 13.5px; padding: 0 9px 0 55px; border-radius: 8px; }
.sternmenue button { padding: 5px 10px; border-radius: 7px; }
.sternmenue button:hover { background-color: #ececf0; }
.sternmenue button.gewaehlt { background-color: #d5e8ee; color: #084f66; }
.sternmenue button.entfernen { color: #a8420f; }
.sternmenue separator { background-color: #e3e3e8; min-height: 1px; margin: 4px 0; }

.menue button.neue-gruppe { color: #0b6f8f; }
button.titel-stift { background-color: transparent; color: #6e6e73; border-radius: 7px; min-width: 14px; min-height: 14px; padding: 4px; }
button.titel-stift:hover { background-color: #dcdce2; color: #1d1d1f; }
entry.titel-feld { font-size: 16px; font-weight: 600; min-height: 24px; padding: 0 9px; margin: -4px 0 -1px -10px; border-radius: 8px; }

button.speicher { background-color: #f5f5f7; border: 1px solid #e3e3e8; border-radius: 11px; padding: 4px 10px 5px 11px; min-height: 37px; letter-spacing: 0; }
button.speicher:hover { background-color: #ececf0; }
.sp-ruf { font-size: 15px; font-weight: 400; }
.sp-ort { font-size: 10.5px; font-weight: 400; color: #6e6e73; }
.sp-nummer { font-size: 10.5px; font-weight: 300; color: #6e6e73; }
.sp-punkt { min-width: 6px; min-height: 6px; border-radius: 3px; background-color: #0b7a9c; margin-right: 1px; }
.speicher.besetzt .sp-punkt { background-color: #c9481a; }
.speicher.fort .sp-punkt { background-color: #b9b9c2; }
.speicher.fort .sp-ruf { color: #8a8a92; }
button.speicher.hier { background-color: #0b7a9c; border-color: #0b7a9c; color: #ffffff; }
button.speicher.hier:hover { background-color: #096a88; }
.speicher.hier .sp-punkt { background-color: #ffffff; }
.speicher.hier .sp-ort, .speicher.hier .sp-nummer { color: #d5e8ee; }
button.speicher.leer { background-color: transparent; border: 1px dashed #b9b9c2; color: #6e6e73; }
button.speicher.leer:hover { background-color: #f5f5f7; }
.speicher.leer .sp-ruf { font-family: "Segoe UI Variable Text", "Segoe UI", "Inter", "Ubuntu", "Noto Sans", sans-serif; font-size: 11px; font-weight: 600; letter-spacing: 0.4px; }
button.speicher.eng { padding-left: 8px; padding-right: 8px; }
.speicher.eng .sp-ruf { font-size: 13px; }
.speicher.enger .sp-ruf { font-size: 12px; }
.speicher.sehr-eng .sp-ruf { font-size: 10.5px; }
button.speicher.sehr-eng { padding-left: 6px; padding-right: 6px; }
.speicher.leer.eng .sp-ruf { font-size: 10px; }
button.sp-stift { background-color: transparent; color: #6e6e73; border-radius: 7px; min-width: 11px; min-height: 11px; padding: 4px; margin: 0 5px 4px 0; }
button.sp-stift:hover { background-color: #dcdce2; color: #1d1d1f; }
.speicher.hier + button.sp-stift { color: #d5e8ee; }
.speicher.hier + button.sp-stift:hover { background-color: #075a73; color: #ffffff; }
window.belegen { background-color: #f5f5f7; }
.vorschlagsliste { background-color: #ffffff; border: 1px solid #e3e3e8; border-radius: 11px; padding: 4px; }
.vorschlagsliste button { background-color: transparent; border-radius: 8px; padding: 6px 12px; font-weight: 400; letter-spacing: 0; }
.vorschlagsliste button:hover, .vorschlagsliste button.gewaehlt { background-color: #d5e8ee; }
.vs-ruf { font-size: 15px; }
.vs-besetzt { color: #a8420f; }

entry.rufzeichen { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 25px; letter-spacing: 0.8px; min-height: 48px; border-radius: 12px; padding: 0 42px 0 15px; }
button.rundknopf.feld-leeren { margin-right: 12px; background-color: #dcdce2; color: #4a4a50; }
button.rundknopf.feld-leeren:hover { background-color: #c9c9d1; }
.assist-ruf { font-size: 28px; font-weight: 300; }
.assist-name { font-size: 16px; font-weight: 500; }
.assist-wert { font-size: 17px; }
.assist-werte { border-top: 1px solid #ececf0; padding-top: 12px; }
.akzent { color: #0b6f8f; }
.foto { background-color: #ececf0; border-radius: 12px; color: #8a8a90; }
.marke { font-size: 12px; font-weight: 500; padding: 3px 10px; border-radius: 10px; background-color: #d5e8ee; color: #084f66; }
.marke.erstes { background-color: #fbe6dc; color: #93350f; }
flowboxchild { padding: 0; outline: none; background-color: transparent; }
button.vorschlag { font-family: "DA6NEL Mono", "Consolas", monospace; font-size: 13.5px; font-weight: 400; border-radius: 15px; padding: 4px 11px; }
button.vorschlag.gewaehlt { background-color: #d5e8ee; color: #084f66; }
"#;

pub fn anwenden() {
    if let Some(s) = gtk::Settings::default() {
        s.set_gtk_application_prefer_dark_theme(false);
        // Ein dunkles Windows-Thema würde sonst Teile der Steuerelemente umfärben
        s.set_gtk_theme_name(Some("Default"));
    }
    let p = gtk::CssProvider::new();
    p.load_from_string(CSS);
    if let Some(d) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(&d, &p, gtk::STYLE_PROVIDER_PRIORITY_USER);
    }
}

pub fn klasse(w: &impl IsA<gtk::Widget>, name: &str, an: bool) {
    if an != w.has_css_class(name) {
        if an { w.add_css_class(name) } else { w.remove_css_class(name) }
    }
}

/// Setzt den Text nur, wenn er sich ändert.
pub fn text(l: &gtk::Label, t: &str) {
    let t = mit_namen(t);
    if l.text().as_str() != t {
        l.set_attributes(schrift(&t).as_ref());
        l.set_text(&t);
    }
}

const NAME: &str = "SAXLINK";

/// Der Programmname steht überall in Großbuchstaben.
pub fn mit_namen(t: &str) -> std::borrow::Cow<'_, str> {
    if t.contains("SaxLink") { t.replace("SaxLink", NAME).into() } else { t.into() }
}

/// Und überall in DA6NEL Mono, auch mitten im Satz.
fn schrift(t: &str) -> Option<gtk::pango::AttrList> {
    let stellen: Vec<usize> = t.match_indices(NAME).map(|(i, _)| i).collect();
    (!stellen.is_empty()).then(|| {
        let l = gtk::pango::AttrList::new();
        for i in stellen {
            let mut a = gtk::pango::AttrString::new_family("DA6NEL Mono");
            a.set_start_index(i as u32);
            a.set_end_index((i + NAME.len()) as u32);
            l.insert(a);
        }
        l
    })
}

pub fn senkrecht(abstand: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, abstand)
}

pub fn waagrecht(abstand: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Horizontal, abstand)
}

pub fn rand(w: &impl IsA<gtk::Widget>, oben: i32, seite: i32, unten: i32) {
    w.set_margin_top(oben);
    w.set_margin_bottom(unten);
    w.set_margin_start(seite);
    w.set_margin_end(seite);
}

pub fn label(t: &str, klassen: &[&str]) -> gtk::Label {
    let t = mit_namen(t);
    let l = gtk::Label::new(Some(&t));
    l.set_attributes(schrift(&t).as_ref());
    l.set_xalign(0.0);
    klassen.iter().for_each(|k| l.add_css_class(k));
    l
}

/// Eine Gruppe von Knöpfen, von denen immer genau einer gewählt ist.
#[derive(Clone)]
pub struct Wahl {
    pub kasten: gtk::Box,
    knoepfe: Vec<gtk::ToggleButton>,
    still: Rc<Cell<bool>>,
}

impl Wahl {
    pub fn neu(klasse: &str, namen: &[&str], gewaehlt: Option<usize>, geaendert: impl Fn(usize) + 'static) -> Wahl {
        let kasten = waagrecht(if klasse == "filter" { 4 } else if klasse == "reiter" { 22 } else { 0 });
        klasse.split(' ').for_each(|k| kasten.add_css_class(k));
        let still = Rc::new(Cell::new(false));
        let geaendert = Rc::new(geaendert);
        let knoepfe: Vec<gtk::ToggleButton> = namen.iter().map(|n| gtk::ToggleButton::with_label(n)).collect();
        for (i, b) in knoepfe.iter().enumerate() {
            b.set_hexpand(klasse != "reiter");
            b.set_focus_on_click(false);
            // ein gemeinsamer Verbund: das Drücken des einen löst den anderen
            if i > 0 {
                b.set_group(Some(&knoepfe[0]));
            }
            b.set_active(gewaehlt == Some(i));
            let (still, g) = (still.clone(), geaendert.clone());
            b.connect_toggled(move |b| {
                if b.is_active() && !still.get() {
                    g(i);
                }
            });
            kasten.append(b);
        }
        Wahl { kasten, knoepfe, still }
    }

    pub fn beschrifte(&self, i: usize, t: &str) {
        if self.knoepfe[i].label().as_deref() != Some(t) {
            self.knoepfe[i].set_label(t);
        }
    }

    /// Zeigt eine Wahl an, ohne sie noch einmal zu melden; None: keiner ist gedrückt.
    pub fn zeige(&self, i: Option<usize>) {
        self.still.set(true);
        for (k, b) in self.knoepfe.iter().enumerate() {
            let soll = i == Some(k);
            if b.is_active() != soll {
                // in einem Verbund lässt sich der letzte nur ohne Verbund lösen
                b.set_active(soll);
            }
        }
        self.still.set(false);
    }
}

/// Ein Schieber ohne Zahl; Doppelklick setzt ihn auf `mitte` zurück.
pub fn schieber(o: gtk::Orientation, bereich: (f32, f32), schritt: f32, wert: f32, mitte: Option<f32>) -> gtk::Scale {
    let s = gtk::Scale::with_range(o, bereich.0 as f64, bereich.1 as f64, schritt as f64);
    s.set_draw_value(false);
    s.set_value(wert as f64);
    s.set_round_digits(if schritt < 1.0 { 1 } else { 0 });
    if o == gtk::Orientation::Vertical {
        s.set_inverted(true);
    }
    if let Some(m) = mitte {
        let g = gtk::GestureClick::new();
        g.set_propagation_phase(gtk::PropagationPhase::Capture);
        let s2 = s.downgrade();
        g.connect_pressed(move |g, n, _, _| {
            if n == 2 && let Some(s) = s2.upgrade() {
                g.set_state(gtk::EventSequenceState::Claimed);
                s.set_value(m as f64);
            }
        });
        s.add_controller(g);
    }
    s
}

/// "+4,5" oder "–3" oder "0".
pub fn mit_vorzeichen(v: f32) -> String {
    let v = (v * 2.0).round() / 2.0;
    let zahl = if v.fract() == 0.0 { format!("{}", v.abs()) } else { format!("{:.1}", v.abs()).replace('.', ",") };
    format!("{}{zahl}", if v > 0.0 { "+" } else if v < 0.0 { "–" } else { "" })
}
