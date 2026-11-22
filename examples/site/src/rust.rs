//! Rust-coloured grain in the four corners of the page, drawn as a grid of small `+` signs.
//!
//! It is the site's mark that this is shadcn/ui for Rune, not the React original. Each corner is
//! one canvas of fixed size, laid out by pinning to the edge, so it needs no window size. The
//! pattern is computed once; every cell comes from a hash of its position, so it never changes.
//!
//! Look: blotchy patches with ragged edges in dull brown, red-brown and tan, a few dark pits. No
//! glow, no gradient, no bright orange (that reads as fire, not rust).

use std::sync::OnceLock;

use rune::color::hex;
use rune::{Color, El, LineCap, Path, Shape, canvas, el};

/// Width and height of one corner, in points.
const SIZE: f32 = 180.0;
/// Distance between two `+`.
const STEP: f32 = 5.0;
/// How far from the corner the grain reaches before it fades out.
const REACH: f32 = 175.0;
/// Stroke width of one `+` arm.
const ARM: f32 = 0.9;

/// Palette as (hex, used for): index 0..4 rust, 4..6 tan, 6 pit.
const COLORS: [&str; 7] = ["#5c281a", "#702f1e", "#843e24", "#944828", "#a0643a", "#b0764a", "#2c1812"];

/// The four corners, to sit behind the page's content. On a light page the grain is toned down:
/// the same colours are much louder on white than on black.
pub fn corners(dark: bool) -> El {
    static SHAPES: OnceLock<[Shape; 4]> = OnceLock::new();
    let shapes = SHAPES.get_or_init(|| [0, 1, 2, 3].map(shape));
    let corner = |i: usize, left: bool, top: bool| {
        let pin = (left.then_some(0.0), top.then_some(0.0), (!left).then_some(0.0), (!top).then_some(0.0));
        canvas(shapes[i].clone().view_box(SIZE, SIZE)).pin(pin.0, pin.1, pin.2, pin.3).w(SIZE).h(SIZE)
    };
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .opacity(if dark { 1.0 } else { 0.45 })
        .child(corner(0, true, true))
        .child(corner(1, false, true))
        .child(corner(2, true, false))
        .child(corner(3, false, false))
}

/// One corner as seen from its own origin; `corner` 1..3 mirror it and change the seed so the
/// four are not copies of each other.
fn shape(corner: u32) -> Shape {
    let colors: Vec<Color> = COLORS.iter().map(|c| hex(c).unwrap_or(Color::TRANSPARENT)).collect();
    let mut paths = vec![Path::new(); colors.len()];
    let cells = (SIZE / STEP) as i32;
    let seed = corner * 7919;
    for j in 0..cells {
        for i in 0..cells {
            let (x, y) = ((i as f32 + 0.5) * STEP, (j as f32 + 0.5) * STEP);
            let reach = 1.0 - x.hypot(y) / REACH;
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
            let arm = radius * STEP * 0.5 * 0.95;
            // Mirror to the corner this one is for: 1 right, 2 bottom, 3 both.
            let at = |px: f32, py: f32| [if corner & 1 == 1 { SIZE - px } else { px }, if corner & 2 == 2 { SIZE - py } else { py }];
            let path = std::mem::take(&mut paths[color]);
            paths[color] = path.move_to(at(x - arm, y)).line_to(at(x + arm, y)).move_to(at(x, y - arm)).line_to(at(x, y + arm));
        }
    }
    paths.iter().zip(&colors).fold(Shape::new(), |shape, (path, color)| shape.stroke_path(path, ARM, LineCap::Butt, *color))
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
    fn the_four_corners_have_grain_and_differ() {
        let shapes: Vec<Shape> = (0..4).map(shape).collect();
        assert!(shapes.iter().all(|s| s != &Shape::new()), "a corner came out empty");
        assert_ne!(shapes[0], shapes[1]);
    }

    #[test]
    fn every_palette_colour_parses() {
        assert!(COLORS.iter().all(|c| hex(c).is_some()));
    }

    #[test]
    fn hash_is_in_range_and_stable() {
        assert_eq!(hash(3, 4), hash(3, 4));
        assert!((0..100).all(|i| (0.0..1.0).contains(&hash(i, 7))));
    }
}
