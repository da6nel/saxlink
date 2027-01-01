# SAXLINK: Anleitung

[Installieren](#installieren) · [Erster Start](#erster-start) · [Funken](#funken) · [Stationen](#stationen-finden) ·
[QSO-ASSIST](#qso-assist-und-logbuch) · [Klang](#klang-und-rogerpiep) · [Hilfe](#wenn-etwas-nicht-klappt) ·
[Entfernen](#aktualisieren-und-entfernen)

## Installieren

Alle Dateien: [neueste Version](https://github.com/da6nel/saxlink/releases/latest).

### Windows

1. `SAXLINK-…-Windows-Setup.exe` herunterladen und starten.
2. Meldet Windows „Der Computer wurde durch Windows geschützt“: **Weitere Informationen**, dann **Trotzdem ausführen**.
3. Durchklicken. Administratorrechte brauchst du nicht.
4. Fragt die Firewall, ob SAXLINK ins Netz darf: zulassen.

### Mac

1. Die `.dmg` für deinen Mac herunterladen und öffnen. Apple-Chip oder Intel? Das steht im Apfel-Menü unter „Über diesen
   Mac“.
2. SAXLINK auf den Ordner Programme (Applications) ziehen und dort öffnen.
3. Der Mac meldet, dass er den Entwickler nicht prüfen kann. Auf **Fertig** klicken, dann **Systemeinstellungen,
   Datenschutz & Sicherheit** öffnen, nach unten blättern und bei SAXLINK **Dennoch öffnen** wählen. Das ist nur beim
   ersten Mal nötig.
4. Fragt der Mac nach dem Mikrofon: erlauben. Sonst hört dich niemand.

### Ubuntu, Mint und Debian

`SAXLINK-…-Linux-Ubuntu-Debian-Mint.deb` herunterladen und doppelklicken. Oder im Terminal, im Ordner der Datei:

    sudo apt install ./SAXLINK-*.deb

### Andere Linux-Systeme

    flatpak install --user ./SAXLINK-*.flatpak

Beim ersten Mal holt Flatpak dazu die GNOME-Laufzeit von Flathub.

## Erster Start

SAXLINK fragt, wie es losgehen soll:

- **ICH HABE SCHON EINEN ZUGANG:** Rufzeichen und EchoLink-Passwort eintragen, fertig.
- **ICH BIN NEU BEI ECHOLINK:** SAXLINK führt dich in drei Schritten hindurch. Du legst Rufzeichen, E-Mail und Passwort
  fest, lädst auf [echolink.org/validation](https://www.echolink.org/validation/) deine Rufzeichenzuteilung hoch und
  wartest auf die Freischaltung. SAXLINK meldet sich, sobald es so weit ist.
- **ERST EINMAL UMSEHEN:** Beispielstationen ohne Anmeldung, ohne Netz und Ton.

Danach am besten **\*ECHOTEST\*** in den Favoriten anklicken: Er spielt zurück, was du sprichst.

**Wichtig:** Melde dich nie gleichzeitig mit zwei Programmen unter demselben Rufzeichen an, auch nicht mit der App auf dem
Handy. EchoLink erlaubt das nicht.

## Funken

![Das Hauptfenster](docs/bilder/hauptfenster.png)

- **Verbinden:** Station anklicken und bestätigen. Beenden mit TRENNEN unter der Sprechtaste.
- **Speichertasten M1 bis M4:** Ein Klick oder F1 bis F4 ruft die Station auf der Taste. Der Stift rechts unten öffnet das
  Fenster zum Belegen: Station suchen, auf Wunsch eine eigene Beschriftung, ÜBERNEHMEN. LEEREN macht die Taste wieder frei.
  Der Punkt ist petrol bei frei, orange bei besetzt und grau, wenn die Station nicht online ist.
- **Sprechen:** SPRECHEN gedrückt halten oder die Leertaste. Ein kurzer Ton, den nur du hörst, bestätigt das Drücken.
- **EINRASTEN:** einmal drücken startet, noch einmal beendet. Nach drei Minuten endet jeder Durchgang von selbst.
- **AUFNEHMEN** speichert das QSO im Ordner Musik unter `SaxLink`. Frag die anderen vorher, siehe
  [Lizenzen und Rechte](LIZENZEN.md#aufnahmen).
- **Lautstärke:** Regler in der Mitte. Ein Klick auf den Lautsprecher schaltet stumm.
- **FREI und BESETZT** oben: Mit BESETZT bleibst du online, wirst aber nicht angerufen. Beim nächsten Start ist wieder FREI
  eingestellt.
- **TRENNEN** oben meldet dich bei EchoLink ab, SAXLINK läuft weiter. **VERBINDEN** meldet dich wieder an.
- **CQ RUFEN** sucht über EchoLink jemanden, der auch gerade CQ ruft.

**Auf Relais gelten die Regeln des Funkbetriebs:** erst hören, Umschaltpausen lassen, Rufzeichen nennen.

## Stationen finden

- Links wählst du die **REGION**: dein Land, Europa, alle Länder oder weltweit, jeweils nach Relais, Links und Nutzern.
- Die Zahl neben dem Personen-Symbol sagt, wie viele Stationen dort gerade verbunden sind. Nicht jede Station teilt sie mit.
- Der Stern macht eine Station zum Favoriten. Ein Rechtsklick auf die Station bietet auch einen Alarm, wenn sie kommt, geht oder frei wird.
- **Runden:** feste Termine eintragen, SAXLINK erinnert dich vorher und zum Beginn.
- Das Minus neben REGION blendet das Menü aus, das Minus neben der Überschrift die Stationsliste, SEITENLEISTE oben die
  rechte Leiste. Mit Plus holst du Menü und Liste zurück.

### Favoriten in Gruppen

![Favoriten, nach Gruppen geordnet](docs/bilder/gruppen.png)

Unter Favoriten stehen vier leere Gruppen bereit, bis zu zwölf sind möglich.

- **Füllen:** Station mit der Maus links auf die Gruppe ziehen. Oder auf den Stern eines Favoriten klicken und die Gruppe
  wählen. Jede Station liegt in höchstens einer Gruppe.
- **Umbenennen:** Doppelklick auf den Namen im Menü, oder Gruppe öffnen und auf den Stift neben der Überschrift klicken.
- **Neue Gruppe:** auf **+ Neue Gruppe** klicken und gleich den Namen eintippen.
- **Löschen:** Rechtsklick auf die Gruppe. Die Stationen darin bleiben Favoriten.
- **Reihenfolge:** In den Favoriten eine Station an den sechs Punkten anfassen und verschieben.
- **Entfernen:** Klick auf den Stern, dann **Aus Favoriten entfernen**.

## QSO-ASSIST und Logbuch

1. Unter **Einstellungen, QSO-Assistent** deinen Zugang zu QRZ.com eintragen. Die vollen Daten gibt QRZ.com nur mit einem Abo
   ab der Stufe XML heraus.
2. Rufzeichen eingeben und Enter, oder eines der Rufzeichen „Auf der Station“ anklicken.
3. **QSO LOGGEN** speichert das QSO auf deinem Rechner. Mit Häkchen und API-Schlüssel geht es auch ins QRZ-Logbuch.

Das **Kreuz** im Feld leert Rufzeichen und Ansicht für das nächste QSO. Ginge dabei ein nicht geloggtes QSO verloren, fragt
SAXLINK nach: LOGGEN oder VERWERFEN.

Das Logbuch liegt links unter MEINE und lässt sich als ADIF ausgeben. Die Karte STANDORT blendest du mit Minus und Plus aus
und ein.

## Klang und Rogerpiep

- **KLANG** in der rechten Leiste: Equalizer, Boost und Echo, getrennt für dein Mikrofon und den Empfang. Ein Doppelklick
  setzt einen Regler zurück. ANHÖREN spielt dir das Echo vor.
- Weniger ist mehr: Zu viel Boost übersteuert. Prüfe den Klang mit \*ECHOTEST\*.
- **ROGERPIEP** unten: aus, nur für dich oder für beide Seiten. Die CW-Zeichen legst du unter Einstellungen, Rogerpiep fest.

## Wenn etwas nicht klappt

| Problem | Lösung |
|---|---|
| Niemand hört dich | Einstellungen, Ton: das richtige Mikrofon wählen. Am Mac und unter Windows prüfen, ob SAXLINK das Mikrofon benutzen darf. |
| Liste da, aber keine Verbindung | Einstellungen, Verbindung: **Automatischer Proxy**. Oder im Router die UDP-Ports 5198 und 5199 auf deinen Rechner leiten. |
| „Port ist belegt“ | Ein anderes EchoLink-Programm läuft noch. Beenden und SAXLINK neu starten. |
| Anmeldung abgelehnt | Rufzeichen und Passwort prüfen. Vergessene Passwörter setzt nur [echolink.org](https://www.echolink.org) zurück. |
| Keine Freischaltung | Sie macht EchoLink, nicht SAXLINK. Hinweise stehen auf [echolink.org/validation](https://www.echolink.org/validation/). |
| Etwas anderes | [Issue anlegen](https://github.com/da6nel/saxlink/issues), mit System, Version und kurzer Beschreibung. **Nie Passwörter oder den API-Schlüssel mitschicken.** |

Das Aktivitätsprotokoll öffnest du unter Einstellungen, Allgemein. Es enthält Rufzeichen, sieh es vor dem Weitergeben durch.

## Aktualisieren und entfernen

Gibt es eine neue Version, pulsiert oben ein Knopf. Er lädt die passende Datei, unter Linux öffnet er die Seite mit den
Dateien. Einfach darüber installieren, deine Einstellungen bleiben erhalten.

- **Windows:** Einstellungen, Apps, SAXLINK, Deinstallieren
- **Mac:** SAXLINK aus dem Ordner Programme in den Papierkorb ziehen
- **Ubuntu, Mint, Debian:** `sudo apt remove saxlink`
- **Flatpak:** `flatpak uninstall de.da6nel.SaxLink`

Einstellungen und Logbuch bleiben dabei liegen. Willst du auch sie löschen, entferne den Ordner `saxlink`: unter Windows in
`%APPDATA%` und `%LOCALAPPDATA%`, am Mac in `~/Library/Application Support`, unter Linux in `~/.config`, `~/.local/share` und
`~/.local/state`, bei Flatpak den Ordner `~/.var/app/de.da6nel.SaxLink`.
