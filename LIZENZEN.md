# SAXLINK: Lizenzen und Rechte

Diese Seite erklärt in einfachen Worten, was gilt. Verbindlich sind die Lizenztexte selbst. Sie ist keine Rechtsberatung.

## Das Programm

SAXLINK steht unter der **GNU General Public License, Version 3 oder später** ([Text](LICENSE)).

© 2026 Daniel Gappel, DA6NEL (Änderungen für SAXLINK)
© 2026 Octávio Filipe Pereira Gonçalves, CT7BFV ([LogBeamLink](https://github.com/octaviofilipepereira/LogBeamLink))
© 2026 KI6UIT ([echolink-tui](https://github.com/KI6UIT/echolink-tui), GPL v2 oder später)

SAXLINK ist eine veränderte Fassung von LogBeamLink. Geändert seit Dezember 2026: neue Oberfläche, Equalizer, Boost, Echo,
Rogerpiep, QSO-Assistent, Karte, geführter Einstieg und Pakete für Linux und Mac. SAXLINK ist nicht LogBeamLink und wird von
dessen Autor nicht unterstützt.

**Du darfst** SAXLINK kostenlos benutzen, weitergeben, den Quelltext lesen und verändern, auch gewerblich.

**Gibst du SAXLINK weiter,** verändert oder nicht, dann

- lass Lizenz und Urhebervermerke stehen und gib den Text der GPL mit,
- gib den vollständigen Quelltext mit oder biete ihn an derselben Stelle an,
- stell deine Fassung ebenfalls unter die GPL v3 oder später,
- kennzeichne deine Änderungen mit Datum,
- nenn eine veränderte Fassung bitte anders, damit niemand sie mit SAXLINK von DA6NEL verwechselt.

**Keine Gewährleistung:** SAXLINK wird so abgegeben, wie es ist, ohne jede Garantie, soweit das Gesetz es zulässt
(GPL v3, Abschnitte 15 und 16).

## Der Quelltext

Zu jeder Veröffentlichung liegen bei den [Dateien](https://github.com/da6nel/saxlink/releases):

- `SAXLINK-…-Quelltext.tar.xz`: SAXLINK mit allen eingebauten Rust-Bausteinen
- `SAXLINK-…-Bibliotheken-Quellen.tar`, je eine für Windows, Mac mit Apple-Chip und Mac mit Intel: die mitgelieferten
  fremden Bibliotheken

## Mitgelieferte Bausteine

| Baustein | Wofür | Lizenz |
|---|---|---|
| [GTK, GLib, Pango und weitere](https://www.gtk.org) | Fenster, nur in den Paketen für Windows und Mac | überwiegend LGPL 2.1 oder später |
| [libgsm](https://www.quut.com/gsm/), Technische Universität Berlin | Sprachcodec von EchoLink | TU-Berlin-2.0 |
| [nnnoiseless](https://github.com/jneem/nnnoiseless) (RNNoise) | Rauschunterdrückung | BSD-3-Clause |
| 139 Rust-Bausteine | Ton, Netz, Verschlüsselung | MIT, Apache 2.0, BSD und ähnliche, alle mit der GPL v3 vereinbar, [Liste mit Texten](packaging/lizenzen/rust-bausteine.txt) |
| [Country Files (cty.dat)](https://www.country-files.com), Jim Reisert AD1C | Land zum Rufzeichen | [MIT](data/cty.dat.LICENSE) |
| [Natural Earth](https://www.naturalearthdata.com) | Karten | gemeinfrei |
| [Twemoji](https://github.com/twitter/twemoji), © 2020 Twitter, Inc und andere | Flaggen, nur unter Windows | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de), [Änderungen](packaging/windows/LogBeamLinkFlags.LICENCE.txt) |
| Schrift DA6NEL Mono, © 2026 Daniel Gappel | Rufzeichen und Programmname | [eigene Lizenz](packaging/schrift/LIZENZ.txt), nicht GPL |

Die genauen Urhebervermerke stehen in [packaging/copyright](packaging/copyright). In den Paketen für Windows und Mac liegt im
Ordner `licencas` oder `Lizenzen` eine Liste aller Bibliotheken mit Version, Lizenz und Lizenztext.

## Marken und fremde Dienste

- **EchoLink®** ist eine eingetragene Marke von Synergenics, LLC. SAXLINK nennt den Namen nur, um zu sagen, wofür es gedacht
  ist. Es gibt keine Verbindung zum Anbieter. Mit deiner Anmeldung gelten seine
  [Zugangsregeln](https://www.echolink.org/access_policies.htm), zum Beispiel:
  - nur für Funkamateure mit eigenem Rufzeichen, bloßes Mithören ohne Lizenz ist nicht erlaubt,
  - das Passwort nie weitergeben,
  - je Rufzeichen nur eine Anmeldung zur selben Zeit.
- **QRZ.com** ist ein fremder Dienst mit eigenen Bedingungen. SAXLINK benutzt dort nur deinen eigenen Zugang. Fotos und Daten
  gehören QRZ.com oder den Funkamateuren, veröffentliche sie nicht ohne Erlaubnis.
- **PayPal, Windows, macOS, Apple, Ubuntu** und andere Namen gehören ihren Inhabern.

## Amateurfunk

Führt deine Verbindung über ein Relais oder einen Link, geht deine Stimme über Funk. Dann gelten Amateurfunkgesetz und
Amateurfunkverordnung oder die Regeln deines Landes. Du bist für deine Aussendung verantwortlich: Rufzeichen nennen, keine
geschäftlichen Inhalte, keine Musik.

## Aufnahmen

Nimm Gespräche nur auf und gib sie nur weiter, wenn alle Beteiligten einverstanden sind. In Deutschland kann eine heimliche
Aufnahme strafbar sein (§ 201 StGB).

## Datenschutz

SAXLINK hat keinen eigenen Server, keine Werbung und keine Auswertung. DA6NEL erhält keine Daten von dir. Dein Rechner spricht
direkt mit:

| Wohin | Was | Wann |
|---|---|---|
| Server von EchoLink | Rufzeichen, Passwort, Standort, Status, eine zufällige Kennung und deine IP-Adresse, bei der Neuanmeldung auch die E-Mail | bei der Anmeldung und danach alle paar Minuten |
| die andere Station | Rufzeichen, Name, Infotext, Sprache, Nachrichten und deine IP-Adresse | während einer Verbindung |
| ein EchoLink-Proxy | der gesamte Verkehr mit den Stationen | nur wenn der Proxy eingeschaltet ist |
| QRZ.com | dein QRZ-Zugang, gesuchte Rufzeichen, geloggte QSOs | nur wenn du es einrichtest |
| GitHub | Name und Nummer des Programms und deine IP-Adresse | beim Start, für die Suche nach einer neuen Version |

Andere Nutzer sehen dein Rufzeichen, deinen Standorttext und deinen Status in der EchoLink-Liste. **Dein Passwort geht
verschlüsselt an EchoLink.** Nur wenn ein Server das nicht anbietet, nutzt SAXLINK die ältere, unverschlüsselte Anmeldung.
Sprache und Nachrichten sind bei EchoLink nicht verschlüsselt. Nimm für EchoLink ein Passwort, das du nirgendwo sonst
verwendest.

Einstellungen, Passwörter, Logbuch und Aufnahmen liegen nur auf deinem Rechner, die Passwörter in lesbarer Form in der Datei
`config.toml`. Gib diese Datei nie weiter.

## Spenden

Spenden an [paypal.me/dgappel](https://www.paypal.com/paypalme/dgappel) sind freiwillig. Es gibt dafür keine Gegenleistung,
keinen Anspruch auf Hilfe oder neue Funktionen und keine Spendenbescheinigung.

## Etwas stimmt nicht?

Fehlt ein Name oder ein Hinweis, oder siehst du deine Rechte verletzt, schreib bitte unter
[Issues](https://github.com/da6nel/saxlink/issues). Es wird schnell geändert.
