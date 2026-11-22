#!/usr/bin/env python3
"""Reads one element's fill over time after an input, from `--tree --at`, to compare a colour
transition with the CSS one (Tailwind's `transition-*`: 150 ms, `cubic-bezier(0.4, 0, 0.2, 1)`).

    scripts/colour-probe.py SCENE ROLE LABEL ACTION [times=0.55,0.6,...] [nth=0] [px=X,Y]
    ACTION: tap:X,Y | move:X,Y   (at 0.5 s)

It runs target/debug/site as it is: `cargo build -p site` first.
"""
import json, subprocess, sys, os, tempfile
SITE = os.path.join(os.path.dirname(__file__), "..", "target", "debug", "site")
scene, role, label, action = sys.argv[1:5]
args = dict(a.split("=", 1) for a in sys.argv[5:])
times = [float(t) for t in args.get("times", "0.5,0.56,0.6,0.64,0.7,0.8,1.0").split(",")]
nth = int(args.get("nth", 0))
kind, xy = action.split(":")
x, y = map(float, xy.split(","))
script = [{"t": 0.48, "type": "move", "x": x - 250, "y": y - 60}] if kind == "move" else []
script.append({"t": 0.5, "type": kind, "x": x, "y": y})
d = tempfile.mkdtemp()
sp = os.path.join(d, "s.json"); json.dump(script, open(sp, "w"))
for at in times:
    tp = os.path.join(d, "t.json")
    subprocess.run([SITE, "--scene", scene, "--size", "1280x800", "--script", sp, "--tree", tp, "--snap", os.path.join(d, "x.png"), "--at", str(at)],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    found = []
    def walk(n):
        if isinstance(n, dict):
            if n.get("role") == role and (n.get("label") == label or not label):
                found.append(n)
            for v in n.values():
                if isinstance(v, (list, dict)): walk(v)
        elif isinstance(n, list):
            for v in n: walk(v)
    walk(json.load(open(tp)))
    n = found[nth] if len(found) > nth else {}
    px = ""
    if "px" in args:
        # the drawn colour at a point (the tree has the fill, not what a hover paints over it)
        X, Y = [int(float(v) * 2) for v in args["px"].split(",")]
        px = subprocess.run(["magick", os.path.join(d, "x.png"), "-crop", "1x1+%d+%d" % (X, Y), "-format", "%[hex:p{0,0}]", "info:"], capture_output=True, text=True).stdout
    print(at, n.get("fill"), "hover", n.get("hover"), "drawn", px)
