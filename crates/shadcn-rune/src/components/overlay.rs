//! What the popup components share: where a surface goes next to its trigger, how it enters, and
//! the transparent press target that closes it. Overlays are pushed into the `layer` vector the
//! app mounts above its page (see the gallery's `view`).

use rune::{Align, El, Side, Vec2, el};

use crate::motion;

/// The point on a surface that sits against its trigger: what Radix calls
/// `--radix-popover-content-transform-origin`.
fn origin(side: Side, align: Align) -> Vec2 {
    let along = match align {
        Align::Start => 0.0,
        Align::Center => 0.5,
        Align::End => 1.0,
    };
    match side {
        Side::Top => Vec2::new(along, 1.0),
        Side::Bottom => Vec2::new(along, 0.0),
        Side::Left => Vec2::new(1.0, along),
        Side::Right => Vec2::new(0.0, along),
    }
}

/// Mounts `content` `gap` points from the element keyed `anchor`, flipping when it does not fit,
/// and enters and leaves as the TSX's `animate-in fade-in-0 zoom-in-95 slide-in-from-…-2` does ([`motion::popup`]).
pub(crate) fn anchored(content: El, anchor: &str, side: Side, align: Align, gap: f32) -> El {
    content.anchored(anchor, side, align, gap).transition(motion::popup(side, origin(side, align)))
}

/// A transparent full-window press target under an open popup: pressing outside closes it.
pub(crate) fn scrim<S: 'static>(key: String, close: impl Fn(&mut S) + 'static) -> El {
    el().key(key).role("none").absolute(0.0, 0.0).w_full().h_full().on_press(close)
}
