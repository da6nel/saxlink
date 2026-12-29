# SaxLink

EchoLink-Programm für Windows von Daniel Gappel, DA6NEL. Testversion.

## Herunterladen

Unter [Releases](https://github.com/da6nel/saxlink/releases) liegt `SaxLink-Setup-….exe` für Windows 10 und 11 (64 Bit).
Administratorrechte sind nicht nötig. Der Installer ist nicht signiert, deshalb fragt Windows beim ersten Start nach:
„Weitere Informationen“, dann „Trotzdem ausführen“.

Du brauchst ein bei [echolink.org](https://www.echolink.org) freigeschaltetes Rufzeichen und dein EchoLink-Passwort.
Melde dich nicht gleichzeitig mit einem anderen EchoLink-Programm unter demselben Rufzeichen an.

## Bedienung

- Ein Klick auf eine Station verbindet dich. Rechtsklick: Favorit und Alarm.
- **SPRECHEN** gedrückt halten oder die Leertaste. **EINRASTEN**: einmal drücken startet, noch einmal beendet. Nach drei
  Minuten endet jede Sendung von selbst.
- **KLANG**: Equalizer mit zehn Bändern, Boost und Echo, getrennt für Mikrofon und Empfang. Doppelklick setzt auf null.
- **ROGERPIEP**: eigene CW-Zeichen unter Einstellungen.
- Aufnahmen liegen unter Musik\SaxLink.

## Selbst bauen

`cargo build --release` (Linux mit GTK 4.12, libgsm und ALSA). Den Windows-Installer baut
`.github/workflows/windows.yml`. Ohne Netz und Ton ausprobieren: `saxlink --demo`.

## Herkunft und Lizenz

SaxLink steht unter der [GPL v3 oder später](LICENSE) und beruht auf
[LogBeamLink](https://github.com/octaviofilipepereira/LogBeamLink) von Octávio Filipe Pereira Gonçalves, CT7BFV, dessen
Netzwerkteil auf [echolink-tui](https://github.com/KI6UIT/echolink-tui) von KI6UIT zurückgeht. Alle Bausteine nennt
[packaging/copyright](packaging/copyright). Fehler in SaxLink bitte nicht dort melden.

EchoLink® ist eine eingetragene Marke von Synergenics, LLC. SaxLink gehört nicht dazu und wird von dort nicht unterstützt.
