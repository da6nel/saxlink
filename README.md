# SaxLink

EchoLink-Programm für Windows von Daniel Gappel, DA6NEL. Testversion.

## Herunterladen

Unter [Releases](https://github.com/da6nel/saxlink/releases) liegt `SaxLink-Setup-….exe` für Windows 10 und 11 (64 Bit).
Administratorrechte sind nicht nötig. Der Installer ist nicht signiert, deshalb fragt Windows beim ersten Start nach:
„Weitere Informationen“, dann „Trotzdem ausführen“.

## Neu bei EchoLink?

Du brauchst ein eigenes Amateurfunk-Rufzeichen. Beim ersten Start führt SaxLink dich hindurch:

1. **Zugang anlegen:** Rufzeichen, E-Mail und ein selbst gewähltes Passwort eintragen.
2. **Lizenz nachweisen:** Foto oder Scan deiner Rufzeichenzuteilung auf
   [echolink.org/validation](https://www.echolink.org/validation/) hochladen.
3. **Kurz warten:** SaxLink meldet sich, sobald EchoLink dich freigeschaltet hat, und bietet dir einen Tontest an.

Mit ERST EINMAL UMSEHEN probierst du SaxLink ohne Anmeldung mit Beispielstationen aus. Hast du schon einen Zugang, trägst
du nur Rufzeichen und Passwort ein.
Melde dich nicht gleichzeitig mit einem anderen EchoLink-Programm unter demselben Rufzeichen an.

## Bedienung

- Links wählst du die **REGION**: dein Land, Europa, alle Länder oder weltweit, jeweils nach Relais, Links und Nutzern.
  Das Minus neben REGION blendet das Menü aus, SEITENLEISTE die rechte Leiste.
- Ein Klick auf eine Station fragt nach und verbindet dich dann. Rechtsklick: Favorit und Alarm.
- **SPRECHEN** gedrückt halten oder die Leertaste. **EINRASTEN**: einmal drücken startet, noch einmal beendet. Nach drei
  Minuten endet jede Sendung von selbst.
- **KLANG**: Equalizer mit zehn Bändern, Boost und Echo, getrennt für Mikrofon und Empfang. Doppelklick setzt auf null.
- **QSO-ASSIST**: Rufzeichen eingeben, Enter. Name, QTH, Locator und Foto kommen von QRZ.com (Zugang unter
  Einstellungen, QSO-Assistent; volle Daten mit QRZ-Abo ab der Stufe XML). QSO LOGGEN speichert das QSO und überträgt es
  auf Wunsch ins QRZ-Logbuch.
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
