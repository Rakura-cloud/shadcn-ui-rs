//! shadcn/ui `Popover`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/popover.tsx`.
//!
//! `open` is the caller's state; [`Popover::on_open_change`] reports the trigger's press, Escape and
//! a press outside. The surface is a modal: focus moves into it and goes back to the trigger on
//! close, and a press outside closes it but is swallowed, where Radix lets it through to the control
//! it landed on. `build` returns the trigger for the page and pushes the surface into `layer`.

use std::rc::Rc;

use rune::{Align, El, Side, col, row};

use super::overlay;
use super::part::part;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const CONTENT_CLASSES: &str = "z-50 w-72 rounded-md border bg-popover p-4 text-popover-foreground shadow-md outline-hidden";

part!(box PopoverHeader, "flex flex-col gap-1 text-sm");
part!(text PopoverTitle, "text-sm font-medium");
part!(text PopoverDescription, "text-sm text-muted-foreground");

type Open = Rc<dyn Fn(El, bool) -> El>;

pub struct Popover {
    key: String,
    aria_label: Option<String>,
    open: bool,
    side: Side,
    align: Align,
    side_offset: f32,
    class: String,
    trigger: Option<El>,
    content: Vec<El>,
    change: Option<Open>,
    modal: Option<Box<dyn FnOnce(El, String) -> El>>,
}

impl Popover {
    pub fn new(key: impl Into<String>) -> Popover {
        Popover {
            key: key.into(),
            aria_label: None,
            open: false,
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 4.0,
            class: String::new(),
            trigger: None,
            content: Vec::new(),
            change: None,
            modal: None,
        }
    }

    /// The accessible name a screen reader announces with the dialog: usually its title.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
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

    /// Classes for `PopoverContent`, applied after its own.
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
        let toggle = f.clone();
        self.change = Some(Rc::new(move |el, open| {
            let toggle = toggle.clone();
            el.on_press(move |s: &mut S| toggle(s, open))
        }));
        self.modal = Some(Box::new(move |el, trigger| {
            el.modal_tx(true, move |s: &mut S, tx| {
                f(s, false);
                tx.return_focus(trigger.clone(), tx.focus_visible());
            })
        }));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let anchor = format!("{}-trigger", self.key);
        let trigger = self.trigger.map(|t| {
            let t = t.expanded(self.open);
            match &self.change {
                Some(change) => change(t, !self.open),
                None => t,
            }
        });
        let wrapper = row().key(anchor.clone()).children(trigger);
        if !self.open {
            return wrapper;
        }
        let style = Style::parse(&merge_classes([CONTENT_CLASSES, &self.class]), theme);
        let content = style.apply(col(), theme).key(format!("{}-content", self.key)).role("dialog").children(self.content);
        let content = match &self.aria_label {
            Some(label) => content.label(label.clone()),
            None => content,
        };
        let content = match self.modal {
            Some(modal) => modal(content, anchor.clone()),
            None => content,
        };
        layer.push(overlay::anchored(content, &anchor, self.side, self.align, self.side_offset));
        wrapper
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_popover_with_a_handler_mounts_the_modal_surface() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let _ = Popover::new("p").trigger(rune::el()).build(&theme, &mut layer);
        assert!(layer.is_empty());
        let _ = Popover::new("p").open(true).trigger(rune::el()).on_open_change(|_: &mut (), _| {}).build(&theme, &mut layer);
        assert_eq!(layer.len(), 1);
    }
}
