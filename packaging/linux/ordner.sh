#!/bin/bash
# SAXLINK © 2026 Daniel Gappel, DA6NEL. GPL v3 oder später.
# Legt Programm, Symbole, Schrift und Lizenzen unter ZIEL ab. Aufruf: ordner.sh PROGRAMM ZIEL (dort: bin, share)
set -euo pipefail
R=$(cd "$(dirname "$0")/../.." && pwd); P=$1; Z=$2
install -Dm755 "$P" "$Z/bin/saxlink"
install -Dm644 "$R/packaging/linux/de.da6nel.SaxLink.desktop" -t "$Z/share/applications"
install -Dm644 "$R/packaging/linux/de.da6nel.SaxLink.metainfo.xml" -t "$Z/share/metainfo"
for g in "$R"/packaging/icons/hicolor/*/; do
    for f in "$g"apps/saxlink.*; do
        n=$(basename "$g")
        install -Dm644 "$f" "$Z/share/icons/hicolor/$n/apps/saxlink.${f##*.}"
        install -Dm644 "$f" "$Z/share/icons/hicolor/$n/apps/de.da6nel.SaxLink.${f##*.}"
    done
done
install -Dm644 "$R"/packaging/schrift/*.ttf -t "$Z/share/fonts/truetype/saxlink"
D="$Z/share/doc/saxlink"
install -Dm644 "$R/packaging/copyright" "$R/LICENSE" "$R/LIZENZEN.md" "$R/ANLEITUNG.md" "$R/packaging/lizenzen/rust-bausteine.txt" "$R/data/cty.dat.LICENSE" -t "$D"
install -Dm644 "$R/packaging/schrift/LIZENZ.txt" "$D/Schrift-LIZENZ.txt"
