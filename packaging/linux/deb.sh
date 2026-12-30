#!/bin/bash
# SAXLINK © 2026 Daniel Gappel, DA6NEL. GPL v3 oder später.
# Das Paket für Ubuntu, Mint und Debian. Aufruf nach cargo build --release: deb.sh PROGRAMM VERSION ZIELORDNER
set -euo pipefail
H=$(cd "$(dirname "$0")" && pwd); P=$(realpath "$1"); V=$2; mkdir -p "$3"; Z=$(realpath "$3")
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; chmod 755 "$T"
bash "$H/ordner.sh" "$P" "$T/p/usr"
mkdir -p "$T/debian" "$T/p/DEBIAN"; echo "Source: saxlink" > "$T/debian/control"
B=$(cd "$T" && dpkg-shlibdeps -O "p/usr/bin/saxlink" 2>/dev/null | sed 's/^shlibs:Depends=//')
cat > "$T/p/DEBIAN/control" <<C
Package: saxlink
Version: ${V/-/\~}
Architecture: $(dpkg --print-architecture)
Maintainer: Daniel Gappel DA6NEL <da6nel@users.noreply.github.com>
Section: hamradio
Priority: optional
Homepage: https://github.com/da6nel/saxlink
Installed-Size: $(du -sk "$T/p/usr" | cut -f1)
Depends: $B
Recommends: fonts-noto-color-emoji, libasound2-plugins, libnotify-bin
Description: EchoLink-Programm für Funkamateure
 SAXLINK verbindet Funkamateure über das EchoLink-Netz mit Relais, Links und
 anderen Stationen, mit Equalizer, QSO-Assistent und Logbuch. Nötig ist ein
 eigenes Amateurfunk-Rufzeichen. Kein offizielles Programm von EchoLink.
C
dpkg-deb --root-owner-group -Zxz --build "$T/p" "$Z/SAXLINK-$V-Linux-Ubuntu-Debian-Mint.deb"
