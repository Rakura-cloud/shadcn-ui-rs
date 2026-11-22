//! Rust-coloured grain scattered down the page, drawn as a grid of small `+` signs.
//!
//! It is the site's mark that this is shadcn/ui for Rune, not the React original. The page is a
//! stack of rows, each with a left, a centre and a right patch; [`TOP`], [`MIDDLE`] and [`BOTTOM`]
//! say which patches exist, where each one's heart is and how far it reaches, so patches differ in
//! weight and some places stay clear. A taller page gets more rows. Each patch is one canvas of
//! fixed size; a patch is computed once and every cell comes from a hash of its position, so it
//! never changes.
//!
//! The page starts clean and rusts later: each patch is built in [`LAYERS`] layers, from its heart
//! outward. After a pause (`poll` in `lib.rs`) every layer mounts at once and each fades in after its
//! own delay, at an accelerating pace ([`gap`]), all patches together. The runtime plays the delays
//! and fades frame by frame; the view is not rebuilt per step.
//!
//! Look: blotchy patches with ragged edges in dull brown, red-brown and tan, a few dark pits. No
//! glow, no gradient, no bright orange (that reads as fire, not rust).

use std::sync::OnceLock;

use rune::color::hex;
use rune::{Color, El, LineCap, Path, Shape, Transition, canvas, col, el, row};
use shadcn_rune::motion::pair;

/// Width and height of one patch, in points. Two of them and a gap fit a 390 pt phone.
const SIZE: f32 = 190.0;
/// Distance between two `+`.
const STEP: f32 = 5.0;
/// Stroke width of one `+` arm.
const ARM: f32 = 0.9;
/// Most rows, however tall the page is (each row is up to three canvases per layer).
const MAX_ROWS: usize = 7;

/// Palette as (hex, used for): index 0..4 rust, 4..6 tan, 6 pit. Dull browns read as rust on black;
/// on white they turn to mud, so the light page gets the orange-brown of fresh rust instead.
const DARK: [&str; 7] = ["#5c281a", "#702f1e", "#843e24", "#944828", "#a0643a", "#b0764a", "#4a2418"];
const LIGHT: [&str; 7] = ["#a8420f", "#b7410e", "#c4501a", "#cf6a2a", "#dd9a5c", "#e8b57e", "#7c3112"];

/// Layers a patch is built in. Layer 0 is the densest part around its heart; the last is the thin edge.
pub const LAYERS: usize = 24;
/// Stages in all: 0 is clean, 1 mounts every layer, each held back by its own delay.
pub const STAGES: usize = 1;
/// Seconds clean after the page loads.
pub const FIRST_DELAY: f64 = 1.0;
/// Seconds before the second stage; each gap after it is [`DECAY`] times the one before, so the
/// rust starts slowly and then takes over, as it does.
const FIRST_GAP: f64 = 0.5;
const DECAY: f64 = 0.9;
/// Seconds a layer takes to fade in. Layers are small and overlap, so the growth has no visible steps.
const FADE: f32 = 0.45;

/// Seconds between layer `layer` appearing and the next one.
pub fn gap(layer: usize) -> f64 {
    FIRST_GAP * DECAY.powi(layer as i32)
}

/// Seconds after the rust starts that layer `layer` begins to fade in.
fn delay(layer: usize) -> f32 {
    (0..layer).map(gap).sum::<f64>() as f32
}

/// One patch of grain.
#[derive(Clone, Copy)]
struct Patch {
    /// The patch's heart as a share of its box (0, 0 is its top left corner).
    focus: (f32, f32),
    /// How far from the heart the grain reaches, in points. Keep it under what the box holds on
    /// the sides that are not the page edge (half of [`SIZE`] for a middle one), or it is cut off.
    reach: f32,
}

const fn patch(x: f32, y: f32, reach: f32) -> Option<Patch> {
    Some(Patch { focus: (x, y), reach })
}

/// A row of patches: left, centre, right.
type Row = [Option<Patch>; 3];
/// The layers of each patch of a row, for each of the six row designs, in one palette.
type Shapes = Vec<[Option<Vec<Shape>>; 3]>;

/// The first row: heavy top left, lighter top right.
const TOP: Row = [patch(0.0, 0.0, 175.0), None, patch(1.0, 0.0, 115.0)];
/// Rows between, repeated down the page.
const MIDDLE: [Row; 4] = [
    [patch(0.0, 0.5, 90.0), patch(0.5, 0.5, 70.0), None],
    [None, None, patch(1.0, 0.5, 90.0)],
    [patch(0.0, 0.5, 70.0), None, patch(1.0, 0.5, 80.0)],
    [None, patch(0.5, 0.5, 88.0), None],
];
/// The last row: heavy bottom right, medium bottom left, a little in the middle.
const BOTTOM: Row = [patch(0.0, 1.0, 150.0), patch(0.5, 1.0, 90.0), patch(1.0, 1.0, 175.0)];

/// The patches of row `id`: 0 is [`TOP`], 1..=4 the [`MIDDLE`] rows, 5 [`BOTTOM`].
fn row_patches(id: usize) -> &'static Row {
    match id {
        0 => &TOP,
        5 => &BOTTOM,
        n => &MIDDLE[n - 1],
    }
}

/// Which row design row number `r` of `rows` uses: the first and last are fixed, the rest cycle.
fn row_id(r: usize, rows: usize) -> usize {
    if r == 0 {
        0
    } else if r == rows - 1 {
        5
    } else {
        1 + (r - 1) % MIDDLE.len()
    }
}

/// The patches, to sit behind the page's content, as far along as `stage` (0 is clean, [`STAGES`] is
/// done), for a page `height` points tall (a taller page has more rows). A layer that is not there
/// yet is not in the tree, so it is added when its stage comes. On a light page the grain has its
/// own palette.
pub fn corners(dark: bool, stage: usize, height: f32) -> El {
    static SHAPES: OnceLock<[Shapes; 2]> = OnceLock::new();
    let both = SHAPES.get_or_init(|| {
        [LIGHT, DARK].map(|colors| (0..6).map(|id| row_patches(id).each_ref().map(|p| p.map(|p| shape(p, id, &colors)))).collect())
    });
    let shapes = &both[usize::from(dark)];
    let rows = ((height / (SIZE * 1.1)) as usize).clamp(2, MAX_ROWS);
    let patch_at = |r: usize, c: usize| {
        let id = row_id(r, rows);
        // The centre cell has no width, so the left and right ones sit at the edges whatever the width; its
        // canvases hang half a patch to the left.
        let mut cell = if c == 1 { el().w(0.0).h(SIZE) } else { el().w(SIZE).h(SIZE) };
        if let Some(layers) = &shapes[id][c] {
            let left = if c == 1 { -SIZE / 2.0 } else { 0.0 };
            // Stage 0 is clean. At stage 1 every layer mounts at once and the runtime plays each one's delayed
            // fade-in frame by frame, with no view rebuild in between (a rebuild per step was choppy on a phone).
            for (layer, shape) in layers.iter().enumerate().take(if stage == 0 { 0 } else { LAYERS }) {
                cell = cell.child(
                    canvas(shape.clone().view_box(SIZE, SIZE))
                        .key(format!("rust-{r}-{c}-{layer}"))
                        .absolute(left, 0.0)
                        .w(SIZE)
                        .h(SIZE)
                        .transition(Transition::opacity().springs(pair(FADE, FADE)))
                        .enter_delay(delay(layer)),
                );
            }
        }
        cell
    };
    let band = |r: usize| row().w_full().justify_between().children((0..3).map(|c| patch_at(r, c)));
    col().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).justify_between().children((0..rows).map(band))
}

/// One patch as [`LAYERS`] shapes; its row and place seed the noise so no two are copies of each other.
fn shape(patch: Patch, row_id: usize, palette: &[&str; 7]) -> Vec<Shape> {
    let colors: Vec<Color> = palette.iter().map(|c| hex(c).unwrap_or(Color::TRANSPARENT)).collect();
    let mut paths = vec![vec![Path::new(); colors.len()]; LAYERS];
    let cells = (SIZE / STEP) as i32;
    let seed = (row_id as u32 * 3 + (patch.focus.0 * 2.0) as u32) * 7919 + 1;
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
            let layer = (((0.7 - v) / 0.5 + (q - 0.5) * 0.06) * LAYERS as f32).clamp(0.0, (LAYERS - 1) as f32) as usize;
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
        let all: Vec<Vec<Shape>> = (0..6).flat_map(|id| row_patches(id).iter().flatten().map(move |p| shape(*p, id, &DARK))).collect();
        assert!(all.iter().all(|layers| layers.len() == LAYERS && layers.iter().any(|s| s != &Shape::new())), "a patch came out empty");
        assert_ne!(all[0], all[1]);
    }

    #[test]
    fn every_palette_colour_parses() {
        assert!(DARK.iter().chain(&LIGHT).all(|c| hex(c).is_some()));
    }

    #[test]
    fn the_rust_speeds_up_and_is_done_in_seconds() {
        assert!((0..LAYERS).all(|n| gap(n + 1) < gap(n)));
        assert!(delay(LAYERS - 1) > delay(1));
        let total: f64 = FIRST_DELAY + (0..LAYERS).map(gap).sum::<f64>() + f64::from(FADE);
        assert!(total < 8.0, "{total} s");
    }

    #[test]
    fn row_ids_run_top_middle_bottom() {
        assert_eq!((0..2).map(|r| row_id(r, 2)).collect::<Vec<_>>(), [0, 5]);
        assert_eq!((0..7).map(|r| row_id(r, 7)).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 1, 5]);
    }

    #[test]
    fn a_middle_patch_fits_its_box() {
        // Reach past half a box on a side that is not the page edge is cut off flat.
        for row in &MIDDLE {
            for p in row.iter().flatten() {
                assert!(p.reach <= SIZE / 2.0, "{}", p.reach);
            }
        }
    }

    #[test]
    fn hash_is_in_range_and_stable() {
        assert_eq!(hash(3, 4), hash(3, 4));
        assert!((0..100).all(|i| (0.0..1.0).contains(&hash(i, 7))));
    }
}
