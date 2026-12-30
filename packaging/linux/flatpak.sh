#!/bin/bash
# SAXLINK © 2026 Daniel Gappel, DA6NEL. GPL v3 oder später.
# Die eine Datei für alle anderen Linux-Systeme. Nötig: flatpak, org.gnome.Platform und org.gnome.Sdk.
# Aufruf nach cargo build --release: flatpak.sh PROGRAMM VERSION ZIELORDNER
set -euo pipefail
LAUFZEIT=50; ID=de.da6nel.SaxLink
H=$(cd "$(dirname "$0")" && pwd); P=$(realpath "$1"); V=$2; mkdir -p "$3"; Z=$(realpath "$3")
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
flatpak build-init "$T/b" $ID org.gnome.Sdk org.gnome.Platform $LAUFZEIT
bash "$H/ordner.sh" "$P" "$T/b/files"
# nur die Symbole mit dem Namen des Programms, und die Schrift dort, wo Flatpak sucht
find "$T/b/files/share/icons" -name 'saxlink.*' -delete
mv "$T/b/files/share/fonts/truetype/saxlink"/*.ttf "$T/b/files/share/fonts/"; rm -r "$T/b/files/share/fonts/truetype"
# der Sprachcodec, den die Laufzeit nicht mitbringt
G=$(ldd "$P" | awk '/libgsm/ {print $3}'); install -Dm644 "$(realpath "$G")" "$T/b/files/lib/$(basename "$G")"
flatpak build "$T/b" sh -c 'ldd /app/bin/saxlink' | tee "$T/ldd"
! grep -q 'not found' "$T/ldd"
flatpak build-finish "$T/b" --command=saxlink --share=network --share=ipc --socket=wayland --socket=fallback-x11 \
    --socket=pulseaudio --device=dri --filesystem=xdg-music:create --talk-name=org.freedesktop.Notifications
flatpak build-export "$T/r" "$T/b" stable
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo "$T/r" "$Z/SAXLINK-$V-Linux.flatpak" $ID stable
