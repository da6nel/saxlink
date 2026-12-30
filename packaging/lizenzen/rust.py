#!/usr/bin/env python3
# SAXLINK © 2026 Daniel Gappel, DA6NEL. GPL v3 oder später.
# Schreibt rust-bausteine.txt neu: alle Rust-Bausteine, die im fertigen Programm stecken, mit Lizenz und Lizenztext.
# Aufruf im Projektordner, nach jeder Änderung an Cargo.lock: python3 packaging/lizenzen/rust.py
import json, subprocess, os, hashlib
ZIELE = ["x86_64-pc-windows-gnu", "x86_64-unknown-linux-gnu", "x86_64-apple-darwin", "aarch64-apple-darwin"]
drin = {}
for z in ZIELE:
    m = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", z], capture_output=True, check=True, text=True).stdout)
    p = {x["id"]: x for x in m["packages"]}
    knoten = {n["id"]: n for n in m["resolve"]["nodes"]}
    offen = [m["resolve"]["root"]]
    gesehen = set()
    while offen:
        i = offen.pop()
        if i in gesehen:
            continue
        gesehen.add(i)
        if p[i]["source"]:
            drin[(p[i]["name"], p[i]["version"])] = p[i]
        if any("proc-macro" in t["kind"] for t in p[i]["targets"]):
            continue
        offen += [d["pkg"] for d in knoten[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
texte, wer, ohne = {}, {}, []
for (n, v), x in sorted(drin.items()):
    ordner = os.path.dirname(x["manifest_path"])
    fs = [f for f in sorted(os.listdir(ordner)) if f.lower().startswith(("licen", "copying", "copyright", "unlicense", "notice")) and os.path.isfile(os.path.join(ordner, f))]
    if not fs:
        ohne.append(f"{n} {v}")
    for f in fs:
        t = open(os.path.join(ordner, f), encoding="utf-8", errors="replace").read().replace("\r\n", "\n").strip()
        h = hashlib.sha256(" ".join(t.split()).encode()).hexdigest()
        texte[h] = t
        wer.setdefault(h, []).append(f"{n} {v}")
with open("packaging/lizenzen/rust-bausteine.txt", "w", encoding="utf-8") as a:
    a.write("SAXLINK: Rust-Bausteine im Programm\n\nDiese freien Bausteine sind fest eingebaut. Ihr Quelltext steht unter der genannten Adresse und liegt vollständig in\nder Datei SAXLINK-<Version>-Quelltext.tar.xz bei jeder Veröffentlichung. Dazu kommt die Standardbibliothek von Rust\n(https://www.rust-lang.org, MIT oder Apache-2.0). Die Lizenztexte stehen darunter, gleiche Texte nur einmal.\n\n")
    for (n, v), x in sorted(drin.items()):
        a.write(f"{n} {v}\n    Lizenz: {x['license']}\n    Quelle: https://crates.io/crates/{n}/{v}\n")
        if x.get("authors"):
            a.write(f"    Von:    {', '.join(x['authors'])}\n")
    if ohne:
        a.write("\nOhne eigene Lizenzdatei im Paket, es gelten die unten abgedruckten Texte der genannten Lizenz: " + ", ".join(ohne) + "\n")
    for h, t in texte.items():
        a.write("\n" + "=" * 100 + "\n" + ", ".join(wer[h]) + "\n" + "=" * 100 + "\n\n" + t + "\n")
print(len(drin), "Bausteine,", len(texte), "Texte, ohne Lizenzdatei:", ohne)
