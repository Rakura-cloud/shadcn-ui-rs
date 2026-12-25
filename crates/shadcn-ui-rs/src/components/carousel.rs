//! shadcn/ui `Carousel` (Embla), ported from `ref/ui/apps/v4/registry/new-york-v4/ui/carousel.tsx`.
//!
//! The shown slide is the caller's state ([`Carousel::index`], reported by [`Carousel::on_change`]
//! for the previous / next buttons, the arrow keys and a swipe). Each slide fills the viewport (or `1/n` of it, see [`Carousel::per_view`]) and
//! the track slides on Rune's offset spring. Rune has no container queries, so the slide length
//! along the axis ([`Carousel::length`], 320 for `max-w-xs`) is passed in. `opts={{ loop: true }}` is
//! [`Carousel::wrap`]: past the last slide the track runs back to the first (Embla keeps cloned
//! slides, so it keeps moving forward). [`Carousel::per_view`] is `basis-1/n`: several slides show at once and the last
//! position leaves the final slides in view. Autoplay is the caller's timer (`AppSpec::poll`), which calls
//! [`next_slide`] and its own handler. Gap: no finger-following drag.

use std::rc::Rc;

use rune::{El, Key, Phase, col, row};

use super::button::{Button, Size, Variant};
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// `-ml-4` / `pl-4`: the gap between slides.
const GAP: f32 = 16.0;
/// A swipe past this share of a slide moves one slide.
const SWIPE: f32 = 0.2;

type Change = Rc<dyn Fn(El, usize) -> El>;
type Keys = Rc<dyn Fn(El, Moves) -> El>;
/// `(viewport, moves, one slide's step in points)`.
type Swipe = Rc<dyn Fn(El, Moves, f32) -> El>;

/// Where the controls can go from the shown position, worked out once in `build`.
#[derive(Clone, Copy)]
struct Moves {
    /// The position "previous" goes to: none at the start unless the carousel wraps.
    prev: Option<usize>,
    next: Option<usize>,
    vertical: bool,
}

/// The last position: with `per_view` slides showing, the one that ends on the last slide.
fn last(count: usize, per_view: usize) -> usize {
    count.saturating_sub(per_view.max(1))
}

/// The position before `index`: none at the start unless the carousel wraps.
fn before(index: usize, count: usize, per_view: usize, wrap: bool) -> Option<usize> {
    let end = last(count, per_view);
    if index > 0 {
        Some(index - 1)
    } else if wrap && end > 0 {
        Some(end)
    } else {
        None
    }
}

/// The position after `index`: none at the end unless the carousel wraps.
fn after(index: usize, count: usize, per_view: usize, wrap: bool) -> Option<usize> {
    let end = last(count, per_view);
    if index < end {
        Some(index + 1)
    } else if wrap && end > 0 {
        Some(0)
    } else {
        None
    }
}

/// Embla Autoplay's step for a timer the caller runs: the next position, back to the first after the last.
pub fn next_slide(index: usize, count: usize, per_view: usize) -> usize {
    after(index, count, per_view, true).unwrap_or(0)
}

pub struct Carousel {
    vertical: bool,
    class: String,
    length: f32,
    index: usize,
    wrap: bool,
    per_view: usize,
    items: Vec<El>,
    press: Option<Change>,
    keys: Option<Keys>,
    swipe: Option<Swipe>,
}

impl Carousel {
    pub fn new() -> Carousel {
        Carousel {
            vertical: false,
            class: String::new(),
            length: 320.0,
            index: 0,
            wrap: false,
            per_view: 1,
            items: Vec::new(),
            press: None,
            keys: None,
            swipe: None,
        }
    }

    /// `orientation="vertical"`.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Classes for the root, applied after `relative` (`w-full max-w-xs`).
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// The viewport's length along the axis in points.
    pub fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    /// `opts={{ loop: true }}`: the arrows, keys and swipes wrap around, and neither button is ever disabled.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// `basis-1/n` on every item: `n` slides show at once. The length is the whole viewport's.
    pub fn per_view(mut self, n: usize) -> Self {
        self.per_view = n.max(1);
        self
    }

    /// `CarouselItem`'s content.
    pub fn item(mut self, item: El) -> Self {
        self.items.push(item);
        self
    }

    /// Called with the slide a button, arrow key or swipe moves to.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        let f = Rc::new(f);
        let press = f.clone();
        self.press = Some(Rc::new(move |el, to| {
            let press = press.clone();
            el.on_press(move |s: &mut S| press(s, to))
        }));
        let key = f.clone();
        self.keys = Some(Rc::new(move |el, moves: Moves| {
            let key = key.clone();
            let (back, forth) = if moves.vertical { (Key::Up, Key::Down) } else { (Key::Left, Key::Right) };
            el.on_key(move |s: &mut S, ev, _| {
                let to = if ev.key == back {
                    moves.prev
                } else if ev.key == forth {
                    moves.next
                } else {
                    None
                };
                match to {
                    Some(to) => {
                        key(s, to);
                        true
                    }
                    None => false,
                }
            })
        }));
        self.swipe = Some(Rc::new(move |el, moves: Moves, step| {
            let f = f.clone();
            el.on_drag(move |s: &mut S, d, _| {
                if d.phase != Phase::Up || d.cancelled() {
                    return;
                }
                let along = if moves.vertical { d.dy } else { d.dx };
                let to = if along < -step * SWIPE {
                    moves.next
                } else if along > step * SWIPE {
                    moves.prev
                } else {
                    None
                };
                if let Some(to) = to {
                    f(s, to);
                }
            })
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let count = self.items.len();
        let view = self.per_view;
        let index = self.index.min(last(count, view));
        let moves =
            Moves { prev: before(index, count, view, self.wrap), next: after(index, count, view, self.wrap), vertical: self.vertical };
        // `basis-1/n` of the content, which is `-ml-4` wider than the viewport, minus each item's `pl-4`.
        let step = (self.length + GAP) / view as f32;
        let slide = step - GAP;
        let root_style = Style::parse(&merge_classes(["relative", &self.class]), theme);

        // `CarouselContent`: the track, shifted a slide at a time under an `overflow-hidden` viewport.
        let mut track = if self.vertical { col() } else { row() };
        for item in self.items {
            let slot = if self.vertical { col().h(slide).mb(GAP) } else { row().w(slide).mr(GAP) };
            track = track.child(slot.role("group").child(item));
        }
        let shift = -(index as f32) * step;
        track = if self.vertical { track.offset(0.0, shift) } else { track.offset(shift, 0.0) };
        // Embla's default `duration: 25` passes 50 and 90 % of a slide at 167 and 383 ms, as a 0.62 s spring does.
        track = track.offset_motion(rune::Curve::Spring(crate::motion::css(0.62)));
        let mut viewport = if self.vertical { col().w_full().h(self.length) } else { row().w_full() };
        viewport = viewport.clip_rounded(0.0).child(track);
        if let Some(swipe) = &self.swipe {
            viewport = swipe(viewport, moves, step);
        }

        // `CarouselPrevious` / `CarouselNext`: `size-8 rounded-full`, 48 pt outside the viewport.
        let button = |glyph, name: &str, to: Option<usize>| {
            let mut el = Button::icon_only(glyph)
                .variant(Variant::Outline)
                .size(Size::Icon)
                .class("size-8 rounded-full")
                .aria_label(name)
                .build(theme);
            match (to, &self.press) {
                (Some(to), Some(press)) => el = press(el, to),
                (Some(_), None) => {}
                // At its end the button reads as disabled but keeps focus: losing it would take the arrow keys away.
                (None, _) => {
                    let none = rune::Color::TRANSPARENT;
                    el = el.disabled(true).focusable(true).cursor(rune::Cursor::Default).hover(none).press(none).layer_opacity(0.5);
                }
            }
            el
        };
        // Vertical: `rotate-90` on the arrows, which turns left into up and right into down; swapped icons need no turned layer.
        let (back, forward) =
            if self.vertical { (&icons::ARROW_UP, &icons::ARROW_DOWN) } else { (&icons::ARROW_LEFT, &icons::ARROW_RIGHT) };
        let prev = button(back, "Previous slide", moves.prev);
        let next = button(forward, "Next slide", moves.next);
        let buttons = if self.vertical {
            col().absolute(0.0, 0.0).w_full().h_full().items_center().justify_between().child(prev.mt(-48.0)).child(next.mb(-48.0))
        } else {
            row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_between().child(prev.ml(-48.0)).child(next.mr(-48.0))
        };

        let root = root_style.apply(col(), theme).role("region").child(viewport).child(buttons);
        match &self.keys {
            Some(keys) => keys(root, moves),
            None => root,
        }
    }
}

impl Default for Carousel {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_wrap_only_when_asked() {
        assert_eq!((before(0, 3, 1, false), after(2, 3, 1, false)), (None, None));
        assert_eq!((before(0, 3, 1, true), after(2, 3, 1, true)), (Some(2), Some(0)));
        assert_eq!((before(1, 3, 1, true), after(1, 3, 1, true)), (Some(0), Some(2)));
        // A single slide has nowhere to go.
        assert_eq!((before(0, 1, 1, true), after(0, 1, 1, true)), (None, None));
    }

    #[test]
    fn several_slides_in_view_stop_at_the_last_full_view() {
        // 5 slides, 2 showing: positions 0 to 3.
        assert_eq!(after(2, 5, 2, false), Some(3));
        assert_eq!(after(3, 5, 2, false), None);
        assert_eq!(after(3, 5, 2, true), Some(0));
        assert_eq!(before(0, 5, 2, true), Some(3));
        // As many slides as show at once: nothing to move.
        assert_eq!((before(0, 2, 2, true), after(0, 2, 2, true)), (None, None));
        assert_eq!((next_slide(0, 5, 2), next_slide(3, 5, 2)), (1, 0));
    }

    #[test]
    fn builds_both_orientations_with_an_out_of_range_index() {
        for theme in [Theme::light(), Theme::dark()] {
            for vertical in [false, true] {
                let _ = Carousel::new()
                    .vertical(vertical)
                    .per_view(2)
                    .index(9)
                    .item(rune::el())
                    .item(rune::el())
                    .on_change(|_: &mut (), _| {})
                    .build(&theme);
            }
        }
    }
}
