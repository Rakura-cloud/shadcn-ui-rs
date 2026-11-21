//! shadcn/ui `Carousel` (Embla), ported from `ref/ui/apps/v4/registry/new-york-v4/ui/carousel.tsx`.
//!
//! The shown slide is the caller's state ([`Carousel::index`], reported by [`Carousel::on_change`]
//! for the previous / next buttons, the arrow keys and a swipe). Each slide fills the viewport and
//! the track slides on Rune's offset spring. Rune has no container queries, so the slide length
//! along the axis ([`Carousel::length`], 320 for `max-w-xs`) is passed in. Gaps: slides are always
//! full width (no `basis-1/2`), no finger-following drag, no looping, no autoplay.

use std::rc::Rc;

use rune::{Key, Phase, col, row, El};

use super::button::{Button, Size, Variant};
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// `-ml-4` / `pl-4`: the gap between slides.
const GAP: f32 = 16.0;
/// A swipe past this share of a slide moves one slide.
const SWIPE: f32 = 0.2;

type Change = Rc<dyn Fn(El, usize) -> El>;
type Keys = Rc<dyn Fn(El, usize, usize, bool) -> El>;
type Swipe = Rc<dyn Fn(El, usize, usize, f32, bool) -> El>;

pub struct Carousel {
    vertical: bool,
    class: String,
    length: f32,
    index: usize,
    items: Vec<El>,
    press: Option<Change>,
    keys: Option<Keys>,
    swipe: Option<Swipe>,
}

impl Carousel {
    pub fn new() -> Carousel {
        Carousel { vertical: false, class: String::new(), length: 320.0, index: 0, items: Vec::new(), press: None, keys: None, swipe: None }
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
        self.keys = Some(Rc::new(move |el, index, count, vertical| {
            let key = key.clone();
            let (back, forth) = if vertical { (Key::Up, Key::Down) } else { (Key::Left, Key::Right) };
            el.on_key(move |s: &mut S, ev, _| {
                if ev.key == back && index > 0 {
                    key(s, index - 1);
                    true
                } else if ev.key == forth && index + 1 < count {
                    key(s, index + 1);
                    true
                } else {
                    false
                }
            })
        }));
        self.swipe = Some(Rc::new(move |el, index, count, step, vertical| {
            let f = f.clone();
            el.on_drag(move |s: &mut S, d, _| {
                if d.phase != Phase::Up || d.cancelled() {
                    return;
                }
                let along = if vertical { d.dy } else { d.dx };
                if along < -step * SWIPE && index + 1 < count {
                    f(s, index + 1);
                } else if along > step * SWIPE && index > 0 {
                    f(s, index - 1);
                }
            })
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let count = self.items.len();
        let index = self.index.min(count.saturating_sub(1));
        let step = self.length + GAP;
        let root_style = Style::parse(&merge_classes(["relative", &self.class]), theme);

        // `CarouselContent`: the track, shifted a slide at a time under an `overflow-hidden` viewport.
        let mut track = if self.vertical { col() } else { row() };
        for item in self.items {
            let slot = if self.vertical { col().h(self.length).mb(GAP) } else { row().w(self.length).mr(GAP) };
            track = track.child(slot.role("group").child(item));
        }
        let shift = -(index as f32) * step;
        track = if self.vertical { track.offset(0.0, shift) } else { track.offset(shift, 0.0) };
        // Embla's default `duration: 25` passes 50 and 90 % of a slide at 167 and 383 ms, as a 0.62 s spring does.
        track = track.offset_motion(rune::Curve::Spring(crate::motion::css(0.62)));
        let mut viewport = if self.vertical { col().w_full().h(self.length) } else { row().w_full() };
        viewport = viewport.clip_rounded(0.0).child(track);
        if let Some(swipe) = &self.swipe {
            viewport = swipe(viewport, index, count, step, self.vertical);
        }

        // `CarouselPrevious` / `CarouselNext`: `size-8 rounded-full`, 48 pt outside the viewport.
        let button = |glyph, name: &str, to: Option<usize>| {
            let mut el = Button::icon_only(glyph).variant(Variant::Outline).size(Size::Icon).class("size-8 rounded-full").aria_label(name).disabled(to.is_none()).build(theme);
            if let (Some(to), Some(press)) = (to, &self.press) {
                el = press(el, to);
            }
            el
        };
        // Vertical: `rotate-90` on the arrows, which turns left into up and right into down; swapped icons need no turned layer.
        let (back, forward) = if self.vertical { (&icons::ARROW_UP, &icons::ARROW_DOWN) } else { (&icons::ARROW_LEFT, &icons::ARROW_RIGHT) };
        let prev = button(back, "Previous slide", index.checked_sub(1));
        let next = button(forward, "Next slide", (index + 1 < count).then_some(index + 1));
        let buttons = if self.vertical {
            col().absolute(0.0, 0.0).w_full().h_full().items_center().justify_between().child(prev.mt(-48.0)).child(next.mb(-48.0))
        } else {
            row().absolute(0.0, 0.0).w_full().h_full().items_center().justify_between().child(prev.ml(-48.0)).child(next.mr(-48.0))
        };

        let root = root_style.apply(col(), theme).role("region").child(viewport).child(buttons);
        match &self.keys {
            Some(keys) => keys(root, index, count, self.vertical),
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
    fn builds_both_orientations_with_an_out_of_range_index() {
        for theme in [Theme::light(), Theme::dark()] {
            for vertical in [false, true] {
                let _ = Carousel::new().vertical(vertical).index(9).item(rune::el()).item(rune::el()).on_change(|_: &mut (), _| {}).build(&theme);
            }
        }
    }
}
