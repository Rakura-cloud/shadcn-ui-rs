//! Checks and measurements on headless runs of the gallery and the site.
//!
//! - `a11y-audit BINARY SCENE...`: fails when a scene has an interactive control or a dialog with no accessible name,
//!   or a checked/selected state on a node whose role does not take one. This is the tree a desktop screen reader gets
//!   (UI Automation, NSAccessibility, AT-SPI); the browser keeps a thinner copy of it.
//! - `motion-probe SCENE open=X,Y|label:LABEL[#N] [close=key:Escape|X,Y|mv:X,Y] [size=1280x800] [theme=light]
//!   [pick=NAME] [track=NAME] [hover=1] [movers=1] [list=1]`: taps at 0.5 s, closes at 2.0 s and reads `--trace`. The
//!   probed element is the largest one that appears after the open tap (or the one whose trace name contains NAME).
//!   Prints, for open and close, the ms from the input to 10 / 50 / 90 / 99 % of its opacity change and its movement:
//!   compare them with the CSS duration the React version sets (`docs/animations.md`).
//! - `colour-probe SCENE ROLE LABEL tap:X,Y|move:X,Y [times=0.55,0.6,...] [nth=0] [px=X,Y]`: one element's fill over
//!   time after an input at 0.5 s, from `--tree --at`, to compare a colour transition with the CSS one (Tailwind's
//!   `transition-*`: 150 ms, `cubic-bezier(0.4, 0, 0.2, 1)`). `px` reads the drawn colour there (needs ImageMagick).
//!
//! The probes run target/debug/site as it is: `cargo build -p site` first.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use crate::Result;

/// AccessKit's role names, as `--tree` prints them.
const CONTROLS: [&str; 14] = [
    "button",
    "check-box",
    "switch",
    "radio-button",
    "tab",
    "menu-item",
    "slider",
    "text-input",
    "multiline-text-input",
    "combo-box",
    "link",
    "list-box-option",
    "menu-item-check-box",
    "menu-item-radio",
];
const STATES: [&str; 5] = ["checked", "unchecked", "mixed", "selected", "pressed"];
const FPS: f64 = 60.0;

fn site() -> PathBuf {
    crate::root().join("target/debug/site")
}

/// A fresh folder for one run's files.
fn scratch(name: &str) -> Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("xtask-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Runs a headless app and fails with its last stderr line if it fails.
fn headless(binary: &PathBuf, args: &[String]) -> Result {
    let out = Command::new(binary).args(args).stdout(Stdio::null()).output()?;
    if out.status.success() {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(format!("{} failed: {}", binary.display(), err.trim().lines().last().unwrap_or("no output")).into())
}

/// `key=value` arguments.
fn options(args: &[String]) -> Result<HashMap<&str, &str>> {
    args.iter().map(|a| a.split_once('=').ok_or_else(|| format!("expected key=value, got `{a}`").into())).collect()
}

fn pair(s: &str) -> Result<(f64, f64)> {
    let (x, y) = s.split_once(',').ok_or_else(|| format!("expected X,Y, got `{s}`"))?;
    Ok((x.trim().parse()?, y.trim().parse()?))
}

/// Every object in a JSON document, depth first.
fn objects<'a>(v: &'a Value, out: &mut Vec<&'a Value>) {
    match v {
        Value::Object(map) => {
            out.push(v);
            map.values().for_each(|child| objects(child, out));
        }
        Value::Array(items) => items.iter().for_each(|child| objects(child, out)),
        _ => {}
    }
}

fn str_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn a11y_audit(args: &[String]) -> Result {
    let (binary, scenes) = args.split_first().ok_or("usage: cargo xtask a11y-audit BINARY SCENE...")?;
    let binary = PathBuf::from(binary);
    let dir = scratch("a11y")?;
    let mut problems = Vec::new();
    for scene in scenes {
        let out = dir.join(format!("{scene}.json"));
        fs::remove_file(&out).ok(); // never read an older run's tree
        let run =
            [&["--tree".into(), out.display().to_string()][..], &["--scene".into(), scene.clone(), "--size".into(), "980x1400".into()]];
        if let Err(e) = headless(&binary, &run.concat()) {
            problems.push(format!("{scene}: {e}"));
            continue;
        }
        let tree = fs::read_to_string(&out).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok());
        let Some(tree) = tree.as_ref().and_then(|t| t.get("accessibility")) else {
            problems.push(format!("{scene}: no accessibility tree"));
            continue;
        };
        let mut nodes = Vec::new();
        walk(tree, &mut nodes);
        for node in nodes {
            let role = str_of(node, "role");
            let states: Vec<&str> =
                node.get("states").and_then(Value::as_array).map_or(vec![], |s| s.iter().filter_map(Value::as_str).collect());
            let control = CONTROLS.contains(&role);
            if (control || role == "dialog" || role == "alert-dialog") && str_of(node, "name").is_empty() {
                let bounds: Vec<String> = node
                    .get("bounds")
                    .and_then(Value::as_array)
                    .map_or(vec![], |b| b.iter().filter_map(Value::as_f64).map(|v| format!("{v:.0}")).collect());
                problems.push(format!("{scene}: {role} at [{}] has no name", bounds.join(", ")));
            }
            if states.iter().any(|s| STATES.contains(s)) && !(control || role == "grid-cell") {
                problems.push(format!("{scene}: {role} has state {states:?} but is not a control"));
            }
        }
    }
    fs::remove_dir_all(&dir).ok();
    for p in &problems {
        println!("{p}");
    }
    println!("{} scenes, {} problems", scenes.len(), problems.len());
    if problems.is_empty() { Ok(()) } else { Err(format!("{} problems", problems.len()).into()) }
}

fn walk<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
    out.push(node);
    for child in node.get("children").and_then(Value::as_array).into_iter().flatten() {
        walk(child, out);
    }
}

pub fn colour_probe(args: &[String]) -> Result {
    let usage = "usage: cargo xtask colour-probe SCENE ROLE LABEL tap:X,Y|move:X,Y [times=..] [nth=0] [px=X,Y]";
    let [scene, role, label, action, rest @ ..] = args else { return Err(usage.into()) };
    let opts = options(rest)?;
    let times: Vec<f64> =
        opts.get("times").unwrap_or(&"0.5,0.56,0.6,0.64,0.7,0.8,1.0").split(',').map(str::parse).collect::<std::result::Result<_, _>>()?;
    let nth: usize = opts.get("nth").unwrap_or(&"0").parse()?;
    let (kind, xy) = action.split_once(':').ok_or(usage)?;
    let (x, y) = pair(xy)?;
    let mut script = if kind == "move" { vec![json!({"t": 0.48, "type": "move", "x": x - 250.0, "y": y - 60.0})] } else { vec![] };
    script.push(json!({"t": 0.5, "type": kind, "x": x, "y": y}));
    let dir = scratch("colour")?;
    let (sp, tp, png) = (dir.join("s.json"), dir.join("t.json"), dir.join("x.png"));
    fs::write(&sp, Value::Array(script).to_string())?;
    for at in times {
        let run: Vec<String> = ["--scene", scene, "--size", "1280x800", "--script", &sp.display().to_string()]
            .into_iter()
            .chain(["--tree", &tp.display().to_string(), "--snap", &png.display().to_string(), "--at", &at.to_string()])
            .map(String::from)
            .collect();
        headless(&site(), &run)?;
        let tree: Value = serde_json::from_str(&fs::read_to_string(&tp)?)?;
        let mut all = Vec::new();
        objects(&tree, &mut all);
        let found: Vec<&Value> =
            all.into_iter().filter(|n| str_of(n, "role") == role && (label.is_empty() || str_of(n, "label") == label)).collect();
        let node = found.get(nth).copied();
        let field = |k: &str| match node.and_then(|n| n.get(k)) {
            Some(Value::String(s)) => s.clone(),
            Some(v) => v.to_string(),
            None => "None".into(),
        };
        let mut drawn = String::new();
        if let Some(px) = opts.get("px") {
            // the drawn colour at a point (the tree has the fill, not what a hover paints over it); the snapshot is 2x
            let (px, py) = pair(px)?;
            let crop = format!("1x1+{}+{}", (px * 2.0) as i64, (py * 2.0) as i64);
            let out = Command::new("magick").arg(&png).args(["-crop", &crop, "-format", "%[hex:p{0,0}]", "info:"]).output()?;
            drawn = String::from_utf8_lossy(&out.stdout).into_owned();
        }
        println!("{at:?} {} hover {} drawn {drawn}", field("fill"), field("hover"));
    }
    fs::remove_dir_all(&dir).ok();
    Ok(())
}

/// Per frame, every traced element's id with its x, y, w, h and opacity (and what follows them in the trace).
type Frames = Vec<BTreeMap<i64, Vec<f64>>>;

fn trace(scene: &str, script: &[Value], size: &str, theme: &str) -> Result<(Frames, BTreeMap<i64, String>)> {
    let dir = scratch("motion")?;
    let (sp, tp) = (dir.join("s.json"), dir.join("t.jsonl"));
    fs::write(&sp, Value::Array(script.to_vec()).to_string())?;
    let run: Vec<String> = ["--scene", scene, "--size", size, "--script", &sp.display().to_string(), "--trace", &tp.display().to_string()]
        .into_iter()
        .chain(["--frames", "240", "--fps", "60", "--theme", theme, "--trace-all"])
        .map(String::from)
        .collect();
    headless(&site(), &run)?;
    let (mut frames, mut names): (Frames, BTreeMap<i64, String>) = (Vec::new(), BTreeMap::new());
    for line in fs::read_to_string(&tp)?.lines() {
        let j: Value = serde_json::from_str(line)?;
        if j["type"] == "header" {
            continue;
        }
        for m in j["m"].as_array().into_iter().flatten() {
            names.insert(m["id"].as_i64().ok_or("a trace id that is not a number")?, str_of(m, "nm").to_string());
        }
        // `e` lists only the elements that changed in the frame; the others keep what they had
        let mut state = frames.last().cloned().unwrap_or_default();
        for e in j["e"].as_array().into_iter().flatten() {
            let e = e.as_array().ok_or("a trace entry that is not a list")?;
            let id = e.first().and_then(Value::as_i64).ok_or("a trace entry with no id")?;
            state.insert(id, e.iter().skip(1).take(6).filter_map(Value::as_f64).collect());
        }
        frames.push(state);
    }
    fs::remove_dir_all(&dir).ok();
    Ok((frames, names))
}

/// The centre of the `nth` element whose accessible label is `label`, from `--tree`.
fn find_label(scene: &str, label: &str, size: &str, theme: &str, nth: usize) -> Result<(f64, f64)> {
    let dir = scratch("label")?;
    let (tp, png) = (dir.join("t.json"), dir.join("x.png"));
    let run: Vec<String> =
        ["--scene", scene, "--size", size, "--theme", theme, "--tree", &tp.display().to_string(), "--snap", &png.display().to_string()]
            .map(String::from)
            .into();
    headless(&site(), &run)?;
    let tree: Value = serde_json::from_str(&fs::read_to_string(&tp)?)?;
    fs::remove_dir_all(&dir).ok();
    let mut all = Vec::new();
    objects(&tree, &mut all);
    let found: Vec<Vec<f64>> = all
        .into_iter()
        .filter(|n| (if str_of(n, "label").is_empty() { str_of(n, "name") } else { str_of(n, "label") }) == label)
        .filter_map(|n| n.get("bounds").and_then(Value::as_array).filter(|b| b.len() == 4))
        .map(|b| b.iter().filter_map(Value::as_f64).collect())
        .collect();
    let b = found.get(nth).filter(|b| b.len() == 4).ok_or_else(|| format!("no element {nth} labelled `{label}` in {scene}"))?;
    Ok((b[0] + b[2] / 2.0, b[1] + b[3] / 2.0))
}

/// The first frame at which `series` has covered 10, 50, 90 and 99 % of its way from its first to its last value.
fn crossing(series: &[f64]) -> Vec<(u32, usize)> {
    let (Some(&a), Some(&b)) = (series.first(), series.last()) else { return vec![] };
    if (b - a).abs() < 1e-6 {
        return vec![];
    }
    [(10, 0.1), (50, 0.5), (90, 0.9), (99, 0.99)]
        .into_iter()
        .filter_map(|(pct, frac)| series.iter().position(|v| (v - a) / (b - a) >= frac).map(|i| (pct, i)))
        .collect()
}

fn timings(c: &[(u32, usize)]) -> String {
    c.iter().map(|(pct, i)| format!("{pct}%: {}ms", (*i as f64 * 1000.0 / FPS).round())).collect::<Vec<_>>().join("  ")
}

fn rect(r: &[f64]) -> String {
    format!("[{}]", r.iter().take(4).map(|v| format!("{v:.1}")).collect::<Vec<_>>().join(", "))
}

pub fn motion_probe(args: &[String]) -> Result {
    let (scene, rest) = args.split_first().ok_or("usage: cargo xtask motion-probe SCENE open=X,Y|label:LABEL [...]")?;
    let opts = options(rest)?;
    let flag = |k: &str| opts.get(k).is_some_and(|v| !v.is_empty());
    let size = opts.get("size").copied().unwrap_or("1280x800");
    let theme = opts.get("theme").copied().unwrap_or("light");
    let open = opts.get("open").ok_or("open=X,Y or open=label:LABEL is required")?;
    let (ox, oy) = match open.strip_prefix("label:") {
        Some(l) => {
            let (label, nth) = l.split_once('#').unwrap_or((l, "0"));
            find_label(scene, label, size, theme, nth.parse()?)?
        }
        None => pair(open)?,
    };
    let mut close = opts.get("close").copied().unwrap_or("key:Escape");
    let (t_open, t_close) = (0.5, 2.0);
    let mut script = if flag("hover") {
        close = "mv:60,760";
        vec![
            json!({"t": t_open - 0.02, "type": "move", "x": ox - 25.0, "y": oy - 8.0}),
            json!({"t": t_open, "type": "move", "x": ox, "y": oy}),
        ]
    } else {
        vec![json!({"t": t_open, "type": "tap", "x": ox, "y": oy})]
    };
    script.push(if let Some(xy) = close.strip_prefix("mv:") {
        let (cx, cy) = pair(xy)?;
        json!({"t": t_close, "type": "move", "x": cx, "y": cy})
    } else if let Some(key) = close.strip_prefix("key:") {
        json!({"t": t_close, "type": "key", "name": key})
    } else {
        let (cx, cy) = pair(close)?;
        json!({"t": t_close, "type": "tap", "x": cx, "y": cy})
    });
    let (frames, names) = trace(scene, &script, size, theme)?;
    let (f_open, f_close) = ((t_open * FPS) as usize, (t_close * FPS) as usize);
    if frames.len() <= f_close {
        return Err(format!("the trace has {} frames, fewer than the run needs", frames.len()).into());
    }
    let name = |i: &i64| names.get(i).map_or("", String::as_str);
    let (at_open, at_rest) = (&frames[f_open - 1], &frames[f_close - 1]);
    let before: BTreeSet<i64> = at_open.keys().copied().collect();
    // elements that exist at the end of the open phase and not before it
    let mut opened: Vec<i64> = at_rest.keys().copied().filter(|i| !before.contains(i)).collect();
    if let Some(pick) = opts.get("pick") {
        opened.retain(|i| name(i).contains(pick));
    }
    if flag("movers") {
        // every element that was already there and moved, resized or changed opacity because of the tap
        for i in &before {
            let (Some(a), Some(b)) = (at_open.get(i), at_rest.get(i)) else { continue };
            for (key, k) in [("x", 0), ("y", 1), ("w", 2), ("h", 3), ("opacity", 4)] {
                let threshold = if key == "opacity" { 0.05 } else { 1.0 };
                let (Some(va), Some(vb)) = (a.get(k), b.get(k)) else { continue };
                if (vb - va).abs() >= threshold {
                    let series: Vec<f64> =
                        frames[f_open..f_close].iter().filter_map(|f| f.get(i).and_then(|r| r.get(k)).copied()).collect();
                    let short: String = name(i).chars().rev().take(45).collect::<Vec<_>>().into_iter().rev().collect();
                    println!("{i} {short} {key} {va:.2}->{vb:.2}  {}", timings(&crossing(&series)));
                }
            }
        }
        return Ok(());
    }
    if let Some(track) = opts.get("track") {
        // an element that is already there: follow it instead of looking for a new one
        let mut tracked: Vec<i64> =
            names.keys().copied().filter(|i| name(i).contains(track) && at_rest.contains_key(i) && before.contains(i)).collect();
        tracked.sort_by_key(|i| name(i).len());
        opened = tracked.into_iter().take(1).collect();
    }
    if opened.is_empty() {
        println!("no element appeared after the open tap");
        return Ok(());
    }
    if flag("list") {
        for i in &opened {
            println!("{i} {} {}", name(i), rect(&at_rest[i]));
        }
        return Ok(());
    }
    let (wide, high) = size.split_once('x').ok_or("size is WxH")?;
    let window = wide.parse::<f64>()? * high.parse::<f64>()?;
    let area = |i: &i64| at_rest[i].get(2).unwrap_or(&0.0) * at_rest[i].get(3).unwrap_or(&0.0);
    // the surface, not the full-window scrim or layer
    let surfaces: Vec<i64> = opened.iter().copied().filter(|i| area(i) < 0.9 * window).collect();
    let candidates = if surfaces.is_empty() { &opened } else { &surfaces };
    let el = candidates.iter().copied().fold(candidates[0], |best, i| if area(&i) > area(&best) { i } else { best });
    println!("element {el} {} rect at rest {}", name(&el), rect(&at_rest[&el]));
    for (label, a, b) in [("open", f_open, f_close), ("close", f_close, frames.len())] {
        if !frames[a..b].iter().any(|f| f.contains_key(&el)) {
            println!("{label} element gone at once");
            continue;
        }
        // after removal an element vanishes from the trace: it keeps its last rect, fully transparent
        let mut series: [Vec<f64>; 5] = Default::default();
        for f in &frames[a..b] {
            let r = match f.get(&el) {
                Some(r) => r.clone(),
                None => (0..4).map(|k| series[k].last().copied().unwrap_or(0.0)).chain([0.0]).collect(),
            };
            for (k, s) in series.iter_mut().enumerate() {
                s.push(r.get(k).copied().unwrap_or(0.0));
            }
        }
        let ends = |at: fn(&Vec<f64>) -> Option<&f64>| (0..4).map(|k| at(&series[k]).copied().unwrap_or(0.0)).collect::<Vec<_>>();
        println!(
            "-- {label} (ms from the first frame it shows): first/last opacity {:.2}/{:.2}, first/last rect {} -> {}",
            series[4].first().unwrap_or(&0.0),
            series[4].last().unwrap_or(&0.0),
            rect(&ends(|s| s.first())),
            rect(&ends(|s| s.last()))
        );
        let first = if opts.contains_key("track") { 0 } else { series[2].iter().position(|w| *w > 0.0).unwrap_or(0) };
        for (key, k) in [("opacity", 4), ("x", 0), ("y", 1), ("w", 2), ("h", 3)] {
            let part = &series[k][first..];
            if key != "opacity" && (part.last().unwrap_or(&0.0) - part.first().unwrap_or(&0.0)).abs() < 3.0 {
                continue; // did not move or resize
            }
            let c = crossing(part);
            if !c.is_empty() {
                println!("   {key:7} {}", timings(&c));
            }
        }
    }
    Ok(())
}
