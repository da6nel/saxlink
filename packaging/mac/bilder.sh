#!/bin/bash
# Probe auf dem Mac: öffnet die Ansichten mit Beispielstationen und legt Bilder ab. Aufruf: bilder.sh SAXLINK.app ZIEL
P="$1/Contents/MacOS/saxlink"; mkdir -p "$2"; F=0
# Zeichnet das Programm wirklich? Schwarz darf höchstens der kleinere Teil des Bildes sein
hell() {
    sips -s format bmp "$1" --out /tmp/probe.bmp > /dev/null 2>&1
    python3 -c "
import struct
d = open('/tmp/probe.bmp', 'rb').read(); a, b = struct.unpack('<I', d[10:14])[0], struct.unpack('<H', d[28:30])[0] // 8
p = [max(d[i:i + 3]) for i in range(a, len(d) - 3, b * 97)]
raise SystemExit(sum(x < 16 for x in p) > len(p) * 0.4)"
}
for a in x einstellungen:4 einstellungen:6 klang karte start1 trennen; do
    "$P" "--demo=$a" > "$2/${a/:/-}.log" 2>&1 & N=$!
    sleep 9
    if kill -0 $N 2>/dev/null; then screencapture -x "$2/${a/:/-}.png" || echo "kein Bild: $a"; hell "$2/${a/:/-}.png" || { echo "SCHWARZ: $a"; F=1; }; kill $N; wait $N 2>/dev/null; else echo "BEENDET: $a"; F=1; fi
    grep -iE "critical|panick|error|warning" "$2/${a/:/-}.log" | sort | uniq -c | head -5
done
system_profiler SPDisplaysDataType | head -20
for r in cairo gl ngl vulkan; do
    GSK_DEBUG=renderer GSK_RENDERER=$r "$P" --demo=x > "$2/zeichner-$r.log" 2>&1 & N=$!
    sleep 7; screencapture -x "$2/zeichner-$r.png"; kill $N; wait $N 2>/dev/null; head -5 "$2/zeichner-$r.log"
done
exit $F
