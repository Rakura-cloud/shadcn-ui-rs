//! What the popup components share: where a surface goes next to its trigger and how it enters.
//! A press outside an open popup is the popup's `El::modal` dismiss. Overlays are pushed into the `layer` vector the
//! app mounts above its page (see the gallery's `view`).

use rune::{Align, Color, Edge, El, Side, Transition, Vec2, col, el};

use crate::theme::Theme;
use crate::tw::Style;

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

/// What opens a menu from its trigger: a press, or the pointer entering it (Menubar while another
/// menu is open, NavigationMenu always).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpenOn {
    Press,
    Hover,
}

/// Mounts `content` `gap` points from the element keyed `anchor`, flipping when it does not fit,
/// and enters and leaves as the TSX's `animate-in fade-in-0 zoom-in-95 slide-in-from-…-2` does ([`motion::popup`]).
pub(crate) fn anchored(content: El, anchor: &str, side: Side, align: Align, gap: f32) -> El {
    content.anchored(anchor, side, align, gap).transition(motion::popup(side, origin(side, align)))
}

/// The `fixed inset-0 bg-black/50` backdrop (shadcn's `DialogOverlay`) under a Dialog, Sheet or Drawer,
/// keyed `{key}-scrim`. It only paints: the press outside is the panel's `El::modal` dismiss.
pub(crate) fn backdrop(key: &str, theme: &Theme) -> El {
    let fill = Style::parse(super::dialog::OVERLAY_CLASSES, theme).background.unwrap_or(Color::BLACK.alpha(0.5));
    el().key(format!("{key}-scrim")).absolute(0.0, 0.0).w_full().h_full().fill(fill).a11y_hidden().transition(motion::backdrop())
}

/// A Sheet or Drawer panel docked to `edge` of the window, sliding in from it over `enter` seconds
/// and out over `leave`. Returns what goes into the layer.
///
/// Left and right: the panel is what the layer holds, pinned to its edge, so the node that leaves is
/// the one that slides and its exit plays. A top or bottom panel has no height to pin by, so a
/// full-window holder (keyed `{key}-layer`) carries it and slides out in its place (further than
/// the panel is tall, over the same time).
pub(crate) fn docked(panel: El, key: &str, edge: Edge, enter: f32, leave: f32) -> El {
    let slide = || Transition::move_edge(edge).springs(motion::pair(enter, leave));
    let hold = || motion::holder(enter, leave);
    let panel = panel.transition(slide());
    let holder = |inner: El| {
        el().key(format!("{key}-layer"))
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .transition(Transition::asymmetric(hold(), slide()))
            .child(inner)
    };
    match edge {
        Edge::Trailing => panel.pin(None, Some(0.0), Some(0.0), Some(0.0)),
        Edge::Leading => panel.pin(Some(0.0), Some(0.0), None, Some(0.0)),
        Edge::Top => holder(col().w_full().h_full().transition(hold()).child(panel)),
        Edge::Bottom => holder(col().w_full().h_full().transition(hold()).justify_end().child(panel)),
    }
}
