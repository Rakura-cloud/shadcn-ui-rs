#!/usr/bin/env python3
"""Measures how long a component's open and close animation runs in the native site.

    scripts/motion-probe.py SCENE open=X,Y [close=key:Escape|X,Y] [size=1280x800] [pick=NAME] [theme=light]

It runs target/debug/site as it is: `cargo build -p site` first.

Taps (X, Y) at 0.5 s, closes at 2.0 s, and reads `--trace` (per-frame rect and opacity of every element).
The probed element is the largest one that appears after the open tap (or the one whose trace name
contains NAME). Prints, for open and for close, the ms from the input to 10 / 50 / 90 / 99 % of its
opacity change and of its movement, and the first and last frame values: compare them with the
CSS duration the React version sets (`docs/animations.md`).
"""
import json, subprocess, sys, os, tempfile

SITE = os.path.join(os.path.dirname(__file__), "..", "target", "debug", "site")
FPS = 60.0


def run(scene, script, size, theme, frames=240):
    d = tempfile.mkdtemp()
    sp, tp = os.path.join(d, "s.json"), os.path.join(d, "t.jsonl")
    json.dump(script, open(sp, "w"))
    cmd = [SITE, "--scene", scene, "--size", size, "--script", sp, "--trace", tp, "--frames", str(frames), "--fps", "60", "--theme", theme, "--trace-all"]
    subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    frames_, names = [], {}
    for line in open(tp):
        j = json.loads(line)
        if j.get("type") == "header":
            continue
        for m in j.get("m", []):
            names[m["id"]] = m["nm"]
                # `e` lists only the elements that changed in the frame; the others keep what they had
        state = dict(frames_[-1]) if frames_ else {}
        state.update({e[0]: e[1:7] for e in j.get("e", [])})
        frames_.append(state)
    return frames_, names


def find_label(scene, label, size, theme, nth=0):
    """Centre of the nth element whose accessible label is `label`, from `--tree`."""
    d = tempfile.mkdtemp()
    tp = os.path.join(d, "t.json")
    subprocess.run([SITE, "--scene", scene, "--size", size, "--theme", theme, "--tree", tp, "--snap", os.path.join(d, "x.png")],
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
    found = []
    def walk(n):
        if isinstance(n, dict):
            if (n.get("label") or n.get("name")) == label and n.get("bounds"):
                found.append(n["bounds"])
            for v in n.values():
                if isinstance(v, (list, dict)): walk(v)
        elif isinstance(n, list):
            for v in n: walk(v)
    walk(json.load(open(tp)))
    x, y, w, h = found[nth]
    return x + w / 2, y + h / 2


def crossing(series, lo, hi):
    """First index where the series has covered `frac` of its way from its first to its last value."""
    out = {}
    a, b = series[0], series[-1]
    if abs(b - a) < 1e-6:
        return out
    for frac in (0.1, 0.5, 0.9, 0.99):
        for i, v in enumerate(series):
            if (v - a) / (b - a) >= frac:
                out[frac] = i
                break
    return out


def main():
    scene = sys.argv[1]
    args = dict(a.split("=", 1) for a in sys.argv[2:])
    size = args.get("size", "1280x800")
    theme = args.get("theme", "light")
    if args["open"].startswith("label:"):
        label, _, nth = args["open"][6:].partition("#")
        ox, oy = find_label(scene, label, size, theme, int(nth or 0))
    else:
        ox, oy = map(float, args["open"].split(","))
    close = args.get("close", "key:Escape")
    t_open, t_close = 0.5, 2.0
    if args.get("hover"):
        script = [{"t": t_open - 0.02, "type": "move", "x": ox - 25, "y": oy - 8}, {"t": t_open, "type": "move", "x": ox, "y": oy}]
        close = "mv:60,760"
    else:
        script = [{"t": t_open, "type": "tap", "x": ox, "y": oy}]
    if close.startswith("mv:"):
        cx, cy = map(float, close[3:].split(","))
        script.append({"t": t_close, "type": "move", "x": cx, "y": cy})
    elif close.startswith("key:"):
        script.append({"t": t_close, "type": "key", "name": close[4:]})
    else:
        cx, cy = map(float, close.split(","))
        script.append({"t": t_close, "type": "tap", "x": cx, "y": cy})
    frames, names = run(scene, script, size, theme)
    f_open, f_close = int(t_open * FPS), int(t_close * FPS)
    before = set(frames[f_open - 1])
    # elements that exist at the end of the open phase and not before it
    opened = [i for i in frames[f_close - 1] if i not in before]
    pick = args.get("pick")
    if pick:
        opened = [i for i in opened if pick in names.get(i, "")]
    if args.get("movers"):
        # every element that was already there and moved, resized or changed opacity because of the tap
        for i in sorted(before):
            a_, b_ = frames[f_open - 1].get(i), frames[f_close - 1].get(i)
            if not a_ or not b_:
                continue
            names_ = {"x": 0, "y": 1, "w": 2, "h": 3, "opacity": 4}
            for key, k in names_.items():
                thr = 0.05 if key == "opacity" else 1.0
                if abs(b_[k] - a_[k]) >= thr:
                    ser = [frames[f][i][k] for f in range(f_open, f_close) if i in frames[f]]
                    c = crossing(ser, 0, 1)
                    print(f"{i} {names.get(i, '')[-45:]} {key} {a_[k]:.2f}->{b_[k]:.2f}  " + "  ".join(f"{int(fr*100)}%: {round(ix * 1000 / FPS)}ms" for fr, ix in c.items()))
        return
    track = args.get("track")
    if track:
        # an element that is already there: follow it instead of looking for a new one
        opened = sorted((i for i, n in names.items() if track in n and i in frames[f_close - 1] and i in before), key=lambda i: len(names[i]))[:1]
    if not opened:
        print("no element appeared after the open tap"); return
    if args.get("list"):
        for i in opened:
            print(i, names.get(i), [round(v, 1) for v in frames[f_close - 1][i][:4]])
        return
    wide, high = map(float, size.split("x"))
    # the surface, not the full-window scrim or layer
    cands = [i for i in opened if frames[f_close - 1][i][2] * frames[f_close - 1][i][3] < 0.9 * wide * high] or opened
    el = max(cands, key=lambda i: frames[f_close - 1][i][2] * frames[f_close - 1][i][3])
    print("element", el, names.get(el), "rect at rest", [round(v, 1) for v in frames[f_close - 1][el][:4]])
    for label, a, b in (("open", f_open, f_close), ("close", f_close, len(frames))):
        rows = [(i, frames[i].get(el)) for i in range(a, b)]
        rows = [(i, r) for i, r in rows if r is not None]
        if not rows:
            print(label, "element gone at once"); continue
        # pad: after removal an element vanishes from the trace; treat as fully transparent
        series = {"opacity": [], "x": [], "y": [], "w": [], "h": []}
        for i in range(a, b):
            r = frames[i].get(el)
            if r is None:
                r = [series["x"][-1] if series["x"] else 0, series["y"][-1] if series["y"] else 0, series["w"][-1] if series["w"] else 0, series["h"][-1] if series["h"] else 0, 0.0]
            series["x"].append(r[0]); series["y"].append(r[1]); series["w"].append(r[2]); series["h"].append(r[3]); series["opacity"].append(r[4])
        print(f"-- {label} (ms from the first frame it shows): first/last opacity {series['opacity'][0]:.2f}/{series['opacity'][-1]:.2f}, first/last rect "
              f"{[round(series[k][0],1) for k in 'xywh']} -> {[round(series[k][-1],1) for k in 'xywh']}")
        first = 0 if track else next((k for k, w in enumerate(series["w"]) if w > 0), 0)
        for key in ("opacity", "x", "y", "w", "h"):
            part = series[key][first:]
            if key != "opacity" and abs(part[-1] - part[0]) < 3:
                continue  # did not move or resize
            c = crossing(part, 0, 1)
            if c:
                print(f"   {key:7s}", "  ".join(f"{int(f*100)}%: {round(i * 1000 / FPS)}ms" for f, i in c.items()))


if __name__ == "__main__":
    main()
