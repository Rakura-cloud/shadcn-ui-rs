//! Rust-coloured grain scattered around the page, drawn as a grid of small `+` signs.
//!
//! It is the site's mark that this is shadcn/ui for Rune, not the React original. The page is a
//! 3x3 grid of slots; [`PATCHES`] says which slots get a patch, where its heart is and how far it
//! reaches, so some corners are heavier than others, two sides get one and the centre a little.
//! Each patch is one canvas of fixed size, so layout needs no window size. A patch is computed
//! once; every cell comes from a hash of its position, so it never changes.
//!
//! The page starts clean and rusts later: each patch is built in [`LAYERS`] layers, from its heart
//! outward, and the site's clock mounts them one after another (`stage`), each fading in, at an
//! accelerating pace ([`gap`]). See [`STAGES`] and `poll` in `lib.rs`.
//!
//! Look: blotchy patches with ragged edges in dull brown, red-brown and tan, a few dark pits. No
//! glow, no gradient, no bright orange (that reads as fire, not rust).

use std::sync::OnceLock;

use rune::color::hex;
use rune::{Color, El, LineCap, Path, Shape, Transition, canvas, col, el, row};
use shadcn_rune::motion::pair;

/// Width and height of one patch, in points.
const SIZE: f32 = 130.0;
/// Distance between two `+`.
const STEP: f32 = 5.0;
/// Stroke width of one `+` arm.
const ARM: f32 = 0.9;

/// Palette as (hex, used for): index 0..4 rust, 4..6 tan, 6 pit. Dull browns read as rust on black;
/// on white they turn to mud, so the light page gets the orange-brown of fresh rust instead.
const DARK: [&str; 7] = ["#5c281a", "#702f1e", "#843e24", "#944828", "#a0643a", "#b0764a", "#4a2418"];
const LIGHT: [&str; 7] = ["#a8420f", "#b7410e", "#c4501a", "#cf6a2a", "#dd9a5c", "#e8b57e", "#7c3112"];

/// Layers a patch is built in. Layer 0 is the densest part around its heart; the last is the thin edge.
pub const LAYERS: usize = 4;
/// Stages in all: the latest patch to start, plus its layers. Stage `n` shows every layer whose
/// patch `start` plus layer number is below `n`.
pub const STAGES: usize = 5 + LAYERS;
/// Seconds clean after the page loads.
pub const FIRST_DELAY: f64 = 1.0;
/// Seconds before the second stage; each gap after it is [`DECAY`] times the one before, so the
/// rust starts slowly and then takes over, as it does.
const FIRST_GAP: f64 = 1.4;
const DECAY: f64 = 0.75;
/// Seconds a layer takes to fade in.
const FADE: f32 = 1.2;

/// Seconds from stage `stage` to the next one.
pub fn gap(stage: usize) -> f64 {
    FIRST_GAP * DECAY.powi(stage as i32)
}

/// One patch of grain.
struct Patch {
    /// Where on the page, 0..9 row by row: 0 top left, 1 top middle, 2 top right, 3 left middle,
    /// 4 centre, 5 right middle, 6 bottom left, 7 bottom middle, 8 bottom right.
    slot: usize,
    /// The patch's heart as a share of its box (0, 0 is its top left corner).
    focus: (f32, f32),
    /// How far from the heart the grain reaches, in points. Keep it under what the box holds on
    /// the sides that are not the page edge (half of [`SIZE`] for a middle slot), or it is cut off.
    reach: f32,
    /// The stage its first layer appears at (0 is the first thing to rust).
    start: usize,
}

/// Slots not listed stay clear. Corners differ in weight; of the sides only left and bottom get one.
const PATCHES: [Patch; 7] = [
    Patch { slot: 0, focus: (0.0, 0.0), reach: 125.0, start: 0 },
    Patch { slot: 2, focus: (1.0, 0.0), reach: 80.0, start: 3 },
    Patch { slot: 3, focus: (0.0, 0.5), reach: 64.0, start: 2 },
    Patch { slot: 4, focus: (0.5, 0.5), reach: 55.0, start: 4 },
    Patch { slot: 6, focus: (0.0, 1.0), reach: 105.0, start: 1 },
    Patch { slot: 7, focus: (0.5, 1.0), reach: 60.0, start: 5 },
    Patch { slot: 8, focus: (1.0, 1.0), reach: 125.0, start: 2 },
];

/// The patches, to sit behind the page's content, as far along as `stage` (0 is clean, [`STAGES`] is
/// done). A layer that is not there yet is not in the tree, so it fades in when it is added. On a
/// light page the grain has its own palette.
pub fn corners(dark: bool, stage: usize) -> El {
    static SHAPES: OnceLock<[Vec<Vec<Shape>>; 2]> = OnceLock::new();
    let both = SHAPES.get_or_init(|| [LIGHT, DARK].map(|colors| PATCHES.iter().map(|p| shape(p, &colors)).collect()));
    let shapes = &both[usize::from(dark)];
    let fade = Transition::opacity().springs(pair(FADE, FADE));
    let slot = |n: usize| {
        let mut cell = el().w(SIZE).h(SIZE);
        if let Some(i) = PATCHES.iter().position(|p| p.slot == n) {
            let patch = &PATCHES[i];
            for (layer, shape) in shapes[i].iter().enumerate().take_while(|(layer, _)| patch.start + layer < stage) {
                cell = cell.child(
                    canvas(shape.clone().view_box(SIZE, SIZE))
                        .key(format!("rust-{n}-{layer}"))
                        .absolute(0.0, 0.0)
                        .w(SIZE)
                        .h(SIZE)
                        .transition(fade),
                );
            }
        }
        cell
    };
    let band = |r: usize| row().w_full().justify_between().children((0..3).map(|c| slot(r * 3 + c)));
    col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).justify_between().children((0..3).map(band))
}

/// One patch as [`LAYERS`] shapes; its slot seeds the noise so no two are copies of each other.
fn shape(patch: &Patch, palette: &[&str; 7]) -> Vec<Shape> {
    let colors: Vec<Color> = palette.iter().map(|c| hex(c).unwrap_or(Color::TRANSPARENT)).collect();
    let mut paths = vec![vec![Path::new(); colors.len()]; LAYERS];
    let cells = (SIZE / STEP) as i32;
    let seed = patch.slot as u32 * 7919 + 1;
    for j in 0..cells {
        for i in 0..cells {
            let (x, y) = ((i as f32 + 0.5) * STEP, (j as f32 + 0.5) * STEP);
            let reach = 1.0 - (x - patch.focus.0 * SIZE).hypot(y - patch.focus.1 * SIZE) / patch.reach;
            let (cx, cy) = (x / 26.0 + seed as f32, y / 26.0);
            let v = reach * 0.9 + (fbm(cx, cy, seed) - 0.5) * 0.9;
            let m = fbm(x / 9.0 + 50.0, y / 9.0 + 50.0, seed);
            let q = hash(i as u32 + seed, j as u32);
            // (colour index, arm radius as a share of half a step), or nothing here.
            let pick = |set: &[usize], t: f32| set[((t * set.len() as f32) as usize).min(set.len() - 1)];
            let (color, radius) = if v > 0.1 && q < 0.06 {
                (6, 0.95)
            } else if v > 0.3 {
                (if q > 0.85 { pick(&[4, 5], m) } else { pick(&[0, 1, 2, 3], m * 0.7 + q * 0.3) }, 0.75 + 0.25 * q)
            } else if v > 0.2 && q > 0.55 {
                (pick(&[0, 1, 2, 3], m), 0.45)
            } else {
                continue;
            };
            // Rust spreads outward: the densest cells come first, the thin edge last.
            let layer = if v > 0.6 {
                0
            } else if v > 0.45 {
                1
            } else if v > 0.3 {
                2
            } else {
                3
            };
            let arm = radius * STEP * 0.5 * 0.95;
            let path = std::mem::take(&mut paths[layer][color]);
            paths[layer][color] = path.move_to([x - arm, y]).line_to([x + arm, y]).move_to([x, y - arm]).line_to([x, y + arm]);
        }
    }
    paths
        .iter()
        .map(|layer| {
            layer.iter().zip(&colors).fold(Shape::new(), |shape, (path, color)| shape.stroke_path(path, ARM, LineCap::Butt, *color))
        })
        .collect()
}

/// A hash of a cell to 0..1.
fn hash(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) as f64 / 4_294_967_296.0) as f32
}

/// Smooth value noise in 0..1.
fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (xf, yf) = (x - xi, y - yi);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let h = |dx: f32, dy: f32| hash((xi + dx) as i32 as u32 ^ seed, (yi + dy) as i32 as u32);
    let (sx, sy) = (smooth(xf), smooth(yf));
    let top = h(0.0, 0.0) + (h(1.0, 0.0) - h(0.0, 0.0)) * sx;
    let bottom = h(0.0, 1.0) + (h(1.0, 1.0) - h(0.0, 1.0)) * sx;
    top + (bottom - top) * sy
}

/// Three octaves of noise, so patches have ragged edges.
fn fbm(x: f32, y: f32, seed: u32) -> f32 {
    noise(x, y, seed) * 0.5 + noise(x * 2.1, y * 2.1, seed) * 0.3 + noise(x * 4.3, y * 4.3, seed) * 0.2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_patch_has_grain_and_they_differ() {
        let shapes: Vec<Vec<Shape>> = PATCHES.iter().map(|p| shape(p, &DARK)).collect();
        assert!(shapes.iter().all(|layers| layers.len() == LAYERS && layers.iter().any(|s| s != &Shape::new())), "a patch came out empty");
        assert_ne!(shapes[0], shapes[1]);
    }

    #[test]
    fn the_last_patch_finishes_at_the_last_stage() {
        assert_eq!(STAGES, PATCHES.iter().map(|p| p.start + LAYERS).max().unwrap_or(0));
    }

    #[test]
    fn the_rust_speeds_up_and_is_done_in_seconds() {
        assert!((0..STAGES).all(|n| gap(n + 1) < gap(n)));
        let total: f64 = FIRST_DELAY + (0..STAGES).map(gap).sum::<f64>();
        assert!(total < 8.0, "{total} s");
    }

    #[test]
    fn slots_are_on_the_grid_and_unique() {
        assert!(PATCHES.iter().all(|p| p.slot < 9));
        assert!(PATCHES.iter().enumerate().all(|(i, p)| PATCHES[..i].iter().all(|q| q.slot != p.slot)));
    }

    #[test]
    fn every_palette_colour_parses() {
        assert!(DARK.iter().chain(&LIGHT).all(|c| hex(c).is_some()));
    }

    #[test]
    fn hash_is_in_range_and_stable() {
        assert_eq!(hash(3, 4), hash(3, 4));
        assert!((0..100).all(|i| (0.0..1.0).contains(&hash(i, 7))));
    }
}
