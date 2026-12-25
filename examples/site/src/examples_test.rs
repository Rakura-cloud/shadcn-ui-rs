//! Every example in the docs is there to be tried: this presses each control of each one, and what the popups they
//! open hold, and fails when something does not answer.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col, row};
use serde_json::Value;
use shadcn_ui_rs::Theme;

use super::State;
use super::page::{Block, Page};
use super::pages::PAGES;

/// Something on the screen that can be pressed or typed into.
#[derive(Clone, PartialEq, Debug)]
struct Control {
    role: String,
    name: String,
    at: [f32; 2],
    /// Its left and right ends.
    ends: [f32; 2],
    /// The choice already made, or an entry that only opens a submenu.
    settled: bool,
}

/// The room for an example on a phone 390 points wide.
const PHONE: f32 = 300.0;

type Build = fn(&Theme, &mut Vec<El>, &State) -> Option<El>;

thread_local! {
    /// The example on this thread's stage: a runtime's view cannot capture it.
    static BUILD: Cell<Option<Build>> = const { Cell::new(None) };
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let theme = Theme::light();
    let mut layer = Vec::new();
    let live = BUILD.get().and_then(|build| build(&theme, &mut layer, s));
    let stage = row().w_full().max_w(560.0).justify_center().items_center().children(live);
    col().w_full().h_full().items_center().py(200.0).child(stage).children(layer)
}

struct Stage(Runtime<State>);

impl Stage {
    fn new(build: Build) -> Stage {
        Stage::wide(build, 900.0)
    }

    fn wide(build: Build, width: f32) -> Stage {
        BUILD.set(Some(build));
        let mut stage = Stage(Runtime::new(State::new(), view, (width, 900.0), Env::new(false, 1.0)));
        stage.settle();
        stage
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            self.0.frame(0.5);
        }
    }

    fn press(&mut self, c: &Control) {
        let [x, y] = c.at;
        self.0.pointer_move(x, y);
        self.settle();
        self.0.pointer_down(x, y);
        self.0.pointer_up(x, y);
        self.settle();
        // A field answers to typing, a resize handle to the arrows.
        if c.role.contains("text") || c.role == "group" {
            self.key(Key::Text("7".into()));
        }
        if c.name == "Resize" {
            self.key(Key::Right);
        }
    }

    /// What there is without a button: a chart's bars under the pointer, a list to scroll, a right click.
    fn answers_to_the_pointer(&mut self) -> bool {
        let (before, [x, y]) = (self.told().0, [450.0, 330.0]);
        let tries: [fn(&mut Runtime<State>, f32, f32); 3] = [
            |rt, x, y| rt.pointer_move(x, y),
            |rt, x, y| rt.wheel(x, y, -60.0),
            |rt, x, y| {
                rt.secondary_down(x, y);
                rt.secondary_up(x, y);
            },
        ];
        tries.into_iter().any(|act| {
            act(&mut self.0, x, y);
            self.settle();
            self.told().0 != before
        })
    }

    fn key(&mut self, key: Key) {
        self.0.key(KeyEvent { key, mods: Mods::default() });
        self.settle();
    }

    /// All that a screen reader is told but where the focus is, and the controls in sight.
    fn told(&self) -> (Vec<String>, Vec<Control>) {
        self.told_within([0.0, 0.0, 900.0, 900.0])
    }

    fn told_within(&self, sight: [f32; 4]) -> (Vec<String>, Vec<Control>) {
        fn walk(v: &Value, sight: [f32; 4], said: &mut Vec<String>, controls: &mut Vec<Control>) {
            let mut said_of = v.as_object().cloned().unwrap_or_default();
            let (children, actions) = (said_of.remove("children"), said_of.remove("actions"));
            let mut states: Vec<String> = said_of.remove("states").and_then(|s| serde_json::from_value(s).ok()).unwrap_or_default();
            states.retain(|s| s != "focused");
            said.push(format!("{said_of:?} {states:?}"));
            let has = |state: &str| states.iter().any(|s| s == state);
            let can = |action: &str| actions.as_ref().and_then(Value::as_array).is_some_and(|a| a.iter().any(|a| a == action));
            let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
            let b: Vec<f32> = serde_json::from_value(v["bounds"].clone()).unwrap_or_default();
            let [x, y, w, h] = b[..] else { return };
            // Not the middle, which is where a slider may already be.
            let at = [x + w * 0.3, y + h * 0.5];
            let seen = at[0] > sight[0] && at[1] > sight[1] && at[0] < sight[0] + sight[2] && at[1] < sight[1] + sight[3];
            // A text takes the focus for the links in it, which are controls of their own.
            let focusable = can("focus") && v["role"] != "label";
            if seen && !has("disabled") && (can("click") || focusable) {
                controls.push(Control {
                    role: text("role"),
                    name: text("name"),
                    at,
                    ends: [x, x + w],
                    settled: has("checked") || has("selected") || has("collapsed") || has("expanded"),
                });
            }
            let list = matches!(v["role"].as_str(), Some("menu" | "list-box" | "scroll-view"));
            let sight = if list { [x, y, w, h] } else { sight };
            for child in children.iter().filter_map(Value::as_array).flatten() {
                walk(child, sight, said, controls);
            }
        }
        let (mut said, mut controls) = (Vec::new(), Vec::new());
        walk(&self.0.accessibility_json(), sight, &mut said, &mut controls);
        (said, controls)
    }
}

#[derive(Default)]
struct Report {
    pressed: usize,
    dead: Vec<String>,
    /// Controls a phone's screen cuts off.
    cut: Vec<String>,
    /// Pages with nothing to try.
    still: Vec<String>,
}

fn check(page: &Page, report: &mut Report) {
    let examples = page.blocks.iter().filter_map(|b| if let Block::Example(_, build) = b { Some(*build) } else { None });
    let mut lively = false;
    for (n, build) in examples.enumerate() {
        let place = format!("{} #{n}", page.slug);
        let (before, controls) = Stage::new(build).told();
        // One day of a calendar stands for all of them.
        let day = |c: &Control| c.name.split_once(' ').filter(|(_, n)| n.parse::<u32>().is_ok()).map(|(month, _)| month.to_string());
        // On a phone, the example and whatever it opens.
        let everywhere = [-1e4, -1e4, 2e4, 2e4];
        let (_, on_a_phone) = Stage::wide(build, PHONE).told_within(everywhere);
        let opened = on_a_phone.iter().filter(|c| day(c).is_none()).flat_map(|c| {
            let mut stage = Stage::wide(build, PHONE);
            stage.press(c);
            stage.told_within(everywhere).1
        });
        for c in on_a_phone.iter().cloned().chain(opened).filter(|c| c.ends[0] < -0.5 || c.ends[1] > PHONE + 0.5) {
            let line = format!("{place}: {} \"{}\" from {} to {}", c.role, c.name, c.ends[0], c.ends[1]);
            if !report.cut.contains(&line) {
                report.cut.push(line);
            }
        }
        lively |= !controls.is_empty() || Stage::new(build).answers_to_the_pointer();
        let mut seen = BTreeSet::new();
        for c in controls.iter().filter(|c| day(c).is_none_or(|month| seen.insert(month))) {
            let mut stage = Stage::new(build);
            stage.0.pointer_move(c.at[0], c.at[1]);
            stage.settle();
            let hovered = stage.told().0 != before;
            stage.press(c);
            let (after, now) = stage.told();
            report.pressed += 1;
            // One that is chosen already answers once another is.
            let after_another = || {
                controls.iter().filter(|other| *other != c).any(|other| {
                    let mut stage = Stage::new(build);
                    stage.press(other);
                    let (changed, now) = stage.told();
                    now.iter().find(|again| again.role == c.role && again.name == c.name).is_some_and(|again| {
                        stage.press(again);
                        stage.told().0 != changed
                    })
                })
            };
            if after == before && !hovered && !after_another() {
                report.dead.push(format!("{place}: {} \"{}\"", c.role, c.name));
            }
            // What a popup offers has to do more than close it.
            let entry = |i: &&Control| !i.settled && (i.role.contains("item") || i.role.contains("option"));
            for item in now.iter().filter(entry).filter(|i| !controls.iter().any(|c| c.role == i.role && c.name == i.name)) {
                let mut stage = Stage::new(build);
                stage.press(c);
                stage.press(item);
                stage.key(Key::Escape);
                report.pressed += 1;
                if stage.told().0 == before {
                    report.dead.push(format!("{place}: \"{}\" > {} \"{}\"", c.name, item.role, item.name));
                }
            }
        }
    }
    if !lively {
        report.still.push(page.slug.to_string());
    }
}

#[test]
fn every_control_of_every_example_answers() {
    let next = AtomicUsize::new(0);
    let reports: Vec<Report> = std::thread::scope(|scope| {
        let work = || {
            let mut report = Report::default();
            while let Some(page) = PAGES.get(next.fetch_add(1, Ordering::Relaxed)) {
                check(page, &mut report);
            }
            report
        };
        let threads: Vec<_> = (0..std::thread::available_parallelism().map_or(4, |n| n.get())).map(|_| scope.spawn(work)).collect();
        threads.into_iter().map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    let all = |list: fn(&Report) -> &Vec<String>| {
        let mut all: Vec<String> = reports.iter().flat_map(|r| list(r).clone()).collect();
        all.sort();
        all
    };
    println!("{} presses", reports.iter().map(|r| r.pressed).sum::<usize>());
    let dead = all(|r| &r.dead);
    assert!(dead.is_empty(), "{} do nothing:\n{}", dead.len(), dead.join("\n"));
    let cut = all(|r| &r.cut);
    assert!(cut.is_empty(), "{} stick out of the {PHONE} points a phone has:\n{}", cut.len(), cut.join("\n"));
    let still = all(|r| &r.still);
    assert!(still.is_empty(), "pages with nothing to try: {}", still.join(", "));
}
