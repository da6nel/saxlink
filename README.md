# SAXLINK

EchoLink-Programm für Windows von Daniel Gappel, DA6NEL. Testversion.

## Herunterladen

Unter [Releases](https://github.com/da6nel/saxlink/releases) liegt `SaxLink-Setup-….exe` für Windows 10 und 11 (64 Bit).
Administratorrechte sind nicht nötig. Der Installer ist nicht signiert, deshalb fragt Windows beim ersten Start nach:
„Weitere Informationen“, dann „Trotzdem ausführen“.

## Neu bei EchoLink?

Du brauchst ein eigenes Amateurfunk-Rufzeichen. Beim ersten Start führt SAXLINK dich hindurch:

1. **Zugang anlegen:** Rufzeichen, E-Mail und ein selbst gewähltes Passwort eintragen.
2. **Lizenz nachweisen:** Foto oder Scan deiner Rufzeichenzuteilung auf
   [echolink.org/validation](https://www.echolink.org/validation/) hochladen.
3. **Kurz warten:** SAXLINK meldet sich, sobald EchoLink dich freigeschaltet hat, und bietet dir einen Tontest an.

Mit ERST EINMAL UMSEHEN probierst du SAXLINK ohne Anmeldung mit Beispielstationen aus. Hast du schon einen Zugang, trägst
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
- Oben neben deinem Rufzeichen steht, ob du mit EchoLink verbunden bist. TRENNEN meldet dich ab, SAXLINK läuft weiter, VERBINDEN meldet dich wieder an.
- Mit BESETZT bleibst du online, wirst aber nicht angerufen. Beim nächsten Start beginnt SAXLINK wieder mit FREI.
- Die Zahl neben dem Personen-Symbol sagt, wie viele Stationen dort gerade verbunden sind. Nicht jede Station teilt sie mit.
- Im QSO-ASSIST zeigt die Karte STANDORT nach dem Locator, wo die Gegenstation ist. Minus und Plus blenden sie aus und ein.
- Der Regler in der Mitte stellt die Lautstärke ein, ein Klick auf den Lautsprecher schaltet stumm.
- Beim Drücken von SPRECHEN hörst nur du einen kurzen Ton (Einstellungen, Ton).
- Aufnahmen liegen unter Musik\SaxLink.

## Selbst bauen

`cargo build --release` (Linux mit GTK 4.12, libgsm und ALSA). Den Windows-Installer baut
`.github/workflows/windows.yml`. Ohne Netz und Ton ausprobieren: `saxlink --demo`.

## Herkunft und Lizenz

SAXLINK steht unter der [GPL v3 oder später](LICENSE) und beruht auf
[LogBeamLink](https://github.com/octaviofilipepereira/LogBeamLink) von Octávio Filipe Pereira Gonçalves, CT7BFV, dessen
Netzwerkteil auf [echolink-tui](https://github.com/KI6UIT/echolink-tui) von KI6UIT zurückgeht. Alle Bausteine nennt
[packaging/copyright](packaging/copyright). Fehler in SAXLINK bitte nicht dort melden.

EchoLink® ist eine eingetragene Marke von Synergenics, LLC. SAXLINK gehört nicht dazu und wird von dort nicht unterstützt.
