#!/usr/bin/env python3
# SAXLINK © 2026 Daniel Gappel, DA6NEL. GPL v3 oder später.
# Der Text zur Veröffentlichung, nur mit den Dateien, die es wirklich gibt. Aufruf: text.py VERSION DATEI_MIT_NAMEN
import re, sys
v, da = sys.argv[1], set(open(sys.argv[2]).read().split())
for z in open("docs/veroeffentlichung.md", encoding="utf-8").read().replace("@VERSION@", v).split("\n"):
    m = re.search(r"/releases/download/v[^/]+/([^)]+)\)", z)
    if not m or m[1] in da:
        print(z)
    elif z.startswith("|"):
        print(z.split("|")[1].join(["|", "| folgt in Kürze |"]))
