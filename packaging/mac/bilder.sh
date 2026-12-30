#!/bin/bash
# Probe auf dem Mac: öffnet die Ansichten mit Beispielstationen und legt Bilder ab. Aufruf: bilder.sh SAXLINK.app ZIEL
P="$1/Contents/MacOS/saxlink"; mkdir -p "$2"; F=0
for a in x einstellungen:4 einstellungen:6 klang karte start1 trennen; do
    "$P" "--demo=$a" > "$2/${a/:/-}.log" 2>&1 & N=$!
    sleep 9
    if kill -0 $N 2>/dev/null; then screencapture -x "$2/${a/:/-}.png" || echo "kein Bild: $a"; kill $N; wait $N 2>/dev/null; else echo "BEENDET: $a"; F=1; fi
    grep -iE "critical|panick|error|warning" "$2/${a/:/-}.log" | sort | uniq -c | head -5
done
for r in cairo gl ngl vulkan; do
    GSK_DEBUG=renderer GSK_RENDERER=$r "$P" --demo=x > "$2/zeichner-$r.log" 2>&1 & N=$!
    sleep 7; screencapture -x "$2/zeichner-$r.png"; kill $N; wait $N 2>/dev/null; head -5 "$2/zeichner-$r.log"
done
exit $F
