#!/usr/bin/env python3
# SAXLINK © 2026 Daniel Gappel, DA6NEL. GPL v3 oder später.
# Baut SAXLINK.app mit GTK im Bauch, samt Lizenzen und Liste der fremden Bausteine. GTK kommt aus conda-forge, wenn GTK_CONDA
# dessen Ordner nennt, sonst aus Homebrew.
# Aufruf nach cargo build --release: python3 packaging/mac/app.py PROGRAMM VERSION ZIELORDNER [ART]
# Zum Prüfen danach: packaging/mac/bilder.sh SAXLINK.app ZIEL
import glob, hashlib, json, os, plistlib, re, shutil, subprocess, sys
programm, version, ziel = sys.argv[1:4]
art = sys.argv[4] if len(sys.argv) > 4 else ""
R = os.path.abspath(os.path.join(os.path.dirname(__file__), "../.."))
B = subprocess.run(["brew", "--prefix"], capture_output=True, text=True, check=True).stdout.strip()
C = os.environ.get("GTK_CONDA", "")
P = C or B               # hier liegt GTK
W = os.environ.get("GTK_WERKZEUG") or P   # und hier die Werkzeuge, die auf diesem Rechner laufen
conda = {}               # Datei -> Beschreibung ihres Pakets
for j in glob.glob(f"{C}/conda-meta/*.json") if C else []:
    m = json.load(open(j))
    for x in m["files"]: conda[x] = m
A = os.path.join(ziel, "SAXLINK.app"); I = A + "/Contents"
shutil.rmtree(A, ignore_errors=True)
for d in ("MacOS", "Frameworks", "Resources/Fonts", "Resources/share/icons", "Resources/share/glib-2.0/schemas", "Resources/Lizenzen"):
    os.makedirs(f"{I}/{d}")
def lauf(*a):
    r = subprocess.run(a, capture_output=True, text=True)
    if r.returncode: raise SystemExit(f"{' '.join(a)[:300]} … {a[-1]}\n{r.stderr[-1500:]}")
    return r.stdout
exe = f"{I}/MacOS/saxlink"
shutil.copy(programm, exe)
benutzt, benutzt_conda = set(), {}
def paket(pfad):
    p = os.path.realpath(pfad)
    if "/Cellar/" in p:
        benutzt.add("/".join(p.split("/Cellar/")[1].split("/")[:2]))
    elif C:
        m = conda.get(os.path.relpath(pfad, C)) or conda.get(os.path.relpath(p, os.path.realpath(C)))
        if m: benutzt_conda[m["name"]] = m
        elif not p.endswith((".cache", ".compiled")): raise SystemExit(f"{p} gehört zu keinem Paket")
    return p

# Bildlader von gdk-pixbuf (SVG), wenn es welche als eigene Dateien gibt
lader = f"{I}/Resources/loaders"
quellen = [x for m in ("dylib", "so") for x in glob.glob(f"{P}/lib/gdk-pixbuf-2.0/2.10.0/loaders/*.{m}")]
if quellen:
    os.makedirs(lader)
    for q in quellen: shutil.copy(paket(q), f"{lader}/{os.path.basename(q)}")
    ablage = f"{W}/lib/gdk-pixbuf-2.0/2.10.0/loaders.cache"
    eigene = [f"{W}/lib/gdk-pixbuf-2.0/2.10.0/loaders/{os.path.basename(q)}" for q in quellen]
    cache = open(ablage).read() if os.path.exists(ablage) else lauf(f"{W}/bin/gdk-pixbuf-query-loaders", *eigene)
    cache = "\n".join(z for z in cache.splitlines() if not z.startswith("#"))
    cache = re.sub(r'^"[^"]*/([^/"]+\.(?:dylib|so))"', r'"@LADER@/\1"', cache, flags=re.M)
    open(f"{lader}/loaders.cache", "w").write(cache + "\n")

# alle Bibliotheken, die nicht zu macOS gehören
def rpaths(f): return re.findall(r"cmd LC_RPATH\n\s*cmdsize \d+\n\s*path (.+?) \(offset", lauf("otool", "-l", f))
def braucht(f): return [z.split(" (")[0].strip() for z in lauf("otool", "-L", f).splitlines()[1:]]
def finde(n, herkunft):
    if n.startswith("@"):
        rest = n.split("/", 1)[1]
        orte = [os.path.dirname(herkunft)] if n.startswith("@loader_path") else []
        orte += [r.replace("@loader_path", os.path.dirname(herkunft)) for r in rpaths(herkunft)] + [os.path.dirname(herkunft), f"{P}/lib", f"{B}/lib"]
        for o in orte:
            if os.path.exists(f"{o}/{rest}"): return f"{o}/{rest}"
        raise SystemExit(f"{n} nicht gefunden (für {herkunft})")
    return n
dateien = {exe: programm} | {f"{lader}/{os.path.basename(q)}": os.path.realpath(q) for q in quellen}
offen = list(dateien.items())
while offen:
    f, herkunft = offen.pop()
    os.chmod(f, 0o755)
    aendern = []
    for n in braucht(herkunft):
        if n.startswith(("/usr/lib/", "/System/")): continue
        q = finde(n, herkunft); name = os.path.basename(n)
        if os.path.basename(f) == name: continue
        z = f"{I}/Frameworks/{name}"
        if z not in dateien:
            echt = paket(q); shutil.copy(echt, z); dateien[z] = echt; offen.append((z, echt))
        neu = f"@loader_path/{name}" if f.startswith(f"{I}/Frameworks/") else f"@executable_path/../Frameworks/{name}"
        if n != neu: aendern += ["-change", n, neu]
    if f != exe: aendern += ["-id", f"@executable_path/../{os.path.relpath(f, I)}"]
    for r in set(rpaths(f)): aendern += ["-delete_rpath", r]
    if aendern: lauf("install_name_tool", *aendern, f)
for f in dateien:
    rest = [n for n in braucht(f) if not n.startswith(("/usr/lib/", "/System/", "@executable_path/", "@loader_path/"))]
    if rest: raise SystemExit(f"{f} hängt noch an {rest}")
print(len(dateien) - 1, "Bibliotheken")

# Daten: Schemas, Symbole, Schrift
for s in glob.glob(f"{P}/share/glib-2.0/schemas/org.gtk.gtk4.*.xml"):
    paket(s); shutil.copy(s, f"{I}/Resources/share/glib-2.0/schemas/")
lauf(f"{W}/bin/glib-compile-schemas", f"{I}/Resources/share/glib-2.0/schemas")
for n in ("Adwaita", "hicolor"):
    q = f"{P}/share/icons/{n}"
    if os.path.isdir(q):
        for w, _, fs in os.walk(q, followlinks=True):
            if fs: paket(os.path.join(w, fs[0]))
        shutil.copytree(q, f"{I}/Resources/share/icons/{n}", ignore=shutil.ignore_patterns("icon-theme.cache"))
shutil.copytree(f"{R}/packaging/icons/hicolor", f"{I}/Resources/share/icons/hicolor", dirs_exist_ok=True)
for f in glob.glob(f"{R}/packaging/schrift/*.ttf"): shutil.copy(f, f"{I}/Resources/Fonts/")
shutil.copy(f"{R}/packaging/mac/saxlink.icns", f"{I}/Resources/")

# Lizenzen
L = f"{I}/Resources/Lizenzen"
for q, n in (("LICENSE", "LICENSE.txt"), ("LIZENZEN.md", "LIZENZEN.md"), ("packaging/copyright", "copyright.txt"), ("packaging/lizenzen/rust-bausteine.txt", "rust-bausteine.txt"),
             ("packaging/schrift/LIZENZ.txt", "Schrift-LIZENZ.txt"), ("data/cty.dat.LICENSE", "cty.dat.LICENSE.txt")):
    shutil.copy(f"{R}/{q}", f"{L}/{n}")
fehlt = []
namen = sorted({b.split("/")[0] for b in benutzt})
gsm = os.environ.get("GSM_QUELLE")
info = {f["name"]: f for f in json.loads(lauf("brew", "info", "--json=v2", "--formula", *(namen + (["libgsm"] if gsm else []))))["formulae"]}
with open(f"{L}/bibliotheken.txt", "w") as a:
    a.write(f"SAXLINK für Mac: fremde Bibliotheken\n\nSie stammen aus Homebrew (https://brew.sh) und conda-forge (https://conda-forge.org), jede unter ihrer eigenen Lizenz. Die Lizenztexte liegen im Ordner\nbibliotheken. Alle Quelltexte liegen bei der Veröffentlichung unter https://github.com/da6nel/saxlink/releases in der\nDatei SAXLINK-<Version>-Mac-{art}-Bibliotheken-Quellen.tar. Du darfst die Bibliotheken unter SAXLINK.app/Contents/Frameworks\ndurch eigene Fassungen ersetzen (danach neu signieren: codesign --force --deep -s - SAXLINK.app).\n")
    if gsm:
        i = info["libgsm"]; z = f"{L}/bibliotheken/libgsm"; os.makedirs(z); shutil.copy(f"{gsm}/COPYRIGHT", z)
        a.write(f"\nlibgsm {i['versions']['stable']} (fest eingebaut)\n    Lizenz: {i['license']}\n    Quelle: {i['urls']['stable']['url']}\n")
    for b in sorted(benutzt):
        n, v = b.split("/"); i = info.get(n) or next(x for x in info.values() if n in x.get("aliases", []) + x.get("oldnames", []))
        a.write(f"\n{n} {v}\n    Lizenz: {i['license']}\n    Quelle: {i['urls']['stable']['url']}\n")
        o = f"{B}/Cellar/{b}"; z = f"{L}/bibliotheken/{n}"; os.makedirs(z)
        gefunden = 0
        for w, ds, fs in os.walk(o):
            if w.count("/") - o.count("/") > 3: ds[:] = []
            for f in fs:
                if re.match(r"(licen[cs]e|copying|copyright|notice)", f, re.I) and not f.endswith((".h", ".py", ".html")):
                    shutil.copy(f"{w}/{f}", f"{z}/{f}"); gefunden += 1
        if os.path.exists(f"{o}/.brew/{n}.rb"): shutil.copy(f"{o}/.brew/{n}.rb", z)
        if not gefunden: fehlt.append((n, i["license"], z))
    for n, m in sorted(benutzt_conda.items()):
        info_ = os.path.join(m["extracted_package_dir"], "info") if os.path.isdir(m.get("extracted_package_dir", "")) else os.path.join(os.environ["MAMBA_ROOT_PREFIX"], "pkgs", f"{n}-{m['version']}-{m['build']}", "info")
        text = "".join(open(x, errors="replace").read() for x in glob.glob(f"{info_}/recipe/meta.yaml") + glob.glob(f"{info_}/recipe/rendered_recipe.yaml"))
        urls = list(dict.fromkeys(re.findall(r"(?:url:|-)\s*[\"']?((?:https?|ftp)://[^\s\"']+\.(?:tar\.\w+|tgz|zip|tar))", text)))
        a.write(f"\n{n} {m['version']} ({m['build']})\n    Lizenz: {m.get('license')}\n    Quelle: {' '.join(urls) or 'im Ordner rezepte'}\n")
        z = f"{L}/bibliotheken/{n}"
        if os.path.isdir(f"{info_}/licenses"): shutil.copytree(f"{info_}/licenses", z, dirs_exist_ok=True)
        else: os.makedirs(z, exist_ok=True); fehlt.append((n, m.get("license") or "", z))
        shutil.copytree(f"{info_}/recipe", os.path.join(ziel, "rezepte", n), dirs_exist_ok=True)
        with open(os.path.join(ziel, "adressen.txt"), "a") as q: q.write("".join(f"{n} {u}\n" for u in urls) or f"{n} OHNE\n")
# Bringt ein Paket seinen Lizenztext nicht mit, gilt der gleiche Text eines anderen Pakets
for n, l, z in fehlt:
    vorrat = [x for w in ("COPYING-LGPL-2.1", "COPYING.LGPL-2.1", "COPYING.LIB", "COPYING") for x in glob.glob(f"{L}/bibliotheken/*/{w}") if "LGPL-2.1" in l and "2.1, February 1999" in open(x, errors="replace").read()]
    if vorrat: shutil.copy(vorrat[0], f"{z}/LGPL-2.1.txt")
    print("ohne eigene Lizenzdatei:", n, l, "->", vorrat[:1] or "FEHLT")
open(os.path.join(ziel, "pakete.txt"), "w").write("".join(n + "\n" for n in namen + (["libgsm"] if gsm else [])))
# das älteste macOS, das alle Teile zulassen
mindest = max((tuple(map(int, v.split("."))) for f in dateien for v in re.findall(r"(?:minos|cmd LC_VERSION_MIN_MACOSX\n\s*cmdsize \d+\n\s*version) ([\d.]+)", lauf("otool", "-l", f))), default=(15, 0))
mindest = ".".join(map(str, mindest)); print("ab macOS", mindest)

plistlib.dump({
    "CFBundleName": "SAXLINK", "CFBundleDisplayName": "SAXLINK", "CFBundleIdentifier": "de.da6nel.SaxLink", "CFBundleExecutable": "saxlink",
    "CFBundleIconFile": "saxlink.icns", "CFBundlePackageType": "APPL", "CFBundleShortVersionString": version.split("-")[0], "CFBundleVersion": version.split("-")[0],
    "CFBundleDevelopmentRegion": "de", "LSMinimumSystemVersion": mindest, "LSApplicationCategoryType": "public.app-category.utilities",
    "NSHighResolutionCapable": True, "ATSApplicationFontsPath": "Fonts",
    "NSMicrophoneUsageDescription": "SAXLINK braucht das Mikrofon, damit andere Stationen dich hören. Übertragen wird nur, während du sprichst.",
    "NSHumanReadableCopyright": "© 2026 Daniel Gappel DA6NEL, Octávio Filipe Pereira Gonçalves CT7BFV, KI6UIT · GPL-3.0-or-later",
}, open(f"{I}/Info.plist", "wb"))
for f in [x for x in dateien if x != exe]: lauf("codesign", "--force", "-s", "-", f)
lauf("codesign", "--force", "-s", "-", A)
lauf("codesign", "--verify", "--deep", "--strict", A)
print(lauf("du", "-sh", A).strip())
