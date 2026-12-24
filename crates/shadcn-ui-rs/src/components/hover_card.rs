//! shadcn/ui `HoverCard`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/hover-card.tsx`.
//!
//! `open` is the caller's state and [`HoverCard::on_open_change`] reports the pointer entering or
//! leaving the trigger or the card. The trigger opens it after Radix's 700 ms; closing is at once
//! rather than after 300 ms, since the trigger and the card are two hover areas and a delayed close
//! from one would race the other's enter. The card's area includes the gap to the trigger, so
//! crossing it does not close the card. A touch screen (`Theme::touch`) has no hover, and as with Radix nothing opens
//! the card there but your own trigger.

use std::rc::Rc;
use std::time::Duration;

use rune::{Align, El, Side, col, row};

use super::overlay;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const CONTENT_CLASSES: &str = "z-50 w-64 rounded-md border bg-popover p-4 text-popover-foreground shadow-md outline-hidden";

type Hover = Rc<dyn Fn(El) -> El>;

pub struct HoverCard {
    key: String,
    open: bool,
    side: Side,
    align: Align,
    side_offset: f32,
    class: String,
    trigger: Option<El>,
    content: Vec<El>,
    hover: Option<Hover>,
}

impl HoverCard {
    pub fn new(key: impl Into<String>) -> HoverCard {
        HoverCard {
            key: key.into(),
            open: false,
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 4.0,
            class: String::new(),
            trigger: None,
            content: Vec::new(),
            hover: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn side_offset(mut self, side_offset: f32) -> Self {
        self.side_offset = side_offset;
        self
    }

    /// Classes for `HoverCardContent`, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let f = Rc::new(f);
        self.hover = Some(Rc::new(move |el| {
            let f = f.clone();
            el.on_hover_change(move |s: &mut S, hovered, _tx| f(s, hovered))
        }));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let anchor = format!("{}-trigger", self.key);
        let mut wrapper = row().key(anchor.clone()).children(self.trigger);
        let hover = self.hover.as_ref().filter(|_| !theme.touch);
        if let Some(hover) = hover {
            wrapper = hover(wrapper).hover_delays(Duration::from_millis(700), Duration::ZERO);
        }
        if !self.open {
            return wrapper;
        }
        let style = Style::parse(&merge_classes([CONTENT_CLASSES, &self.class]), theme);
        let card = style.apply(col(), theme).key(format!("{}-content", self.key)).children(self.content);
        // The gap to the trigger belongs to the card's hover area: pad the card by it, on the
        // trigger's side.
        let gap = self.side_offset;
        let area = match self.side {
            Side::Bottom => col().pt(gap),
            Side::Top => col().pb(gap),
            Side::Right => col().pl(gap),
            Side::Left => col().pr(gap),
        }
        .child(card);
        let area = match hover {
            Some(hover) => hover(area),
            None => area,
        };
        layer.push(overlay::anchored(area, &anchor, self.side, self.align, 0.0));
        wrapper
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_mounts_only_while_open() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let _ = HoverCard::new("h").trigger(rune::el()).on_open_change(|_: &mut (), _| {}).build(&theme, &mut layer);
        assert!(layer.is_empty());
        let _ = HoverCard::new("h").open(true).trigger(rune::el()).on_open_change(|_: &mut (), _| {}).build(&theme, &mut layer);
        assert_eq!(layer.len(), 1);
    }
}
