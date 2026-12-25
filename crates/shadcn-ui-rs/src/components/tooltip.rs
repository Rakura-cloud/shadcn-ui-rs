//! shadcn/ui `Tooltip`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/tooltip.tsx`.
//!
//! Whether it shows is the caller's state: pass `open` and report hover through
//! [`Tooltip::on_open_change`], which also reports Escape (`false`) while the trigger has focus.
//! A touch screen (`Theme::touch`) has no hover, and as with Radix nothing opens it there but your own trigger.
//! Gap: Rune has no focus-change event, so focusing the trigger does not open it. The surface goes in the app's overlay layer; `build` returns the
//! trigger to place in the page. The arrow is a 10 pt square turned 45°, as the TSX draws it.

use rune::{Align, El, Side, col, el, icon, row, text};

use super::overlay;
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const CONTENT_CLASSES: &str = "z-50 w-fit rounded-md bg-foreground px-3 py-1.5 text-xs text-balance text-background";

/// Longer text wraps at this width (`max-w-xs`), so it stays on a phone's screen.
const MAX_W: f32 = 320.0;

/// Wires the trigger's hover and Escape; the flag is whether the tooltip is open.
type Hover = Box<dyn FnOnce(El, bool) -> El>;

pub struct Tooltip {
    key: String,
    open: bool,
    side: Side,
    align: Align,
    side_offset: f32,
    class: String,
    trigger: Option<El>,
    content: Vec<El>,
    label: Option<String>,
    hover: Option<Hover>,
}

impl Tooltip {
    pub fn new(key: impl Into<String>) -> Tooltip {
        Tooltip {
            key: key.into(),
            open: false,
            side: Side::Top,
            align: Align::Center,
            side_offset: 0.0,
            class: String::new(),
            trigger: None,
            content: Vec::new(),
            label: None,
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

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Plain text content in the tooltip's own type.
    pub fn text(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    /// Called with `true` when the pointer enters the trigger and `false` when it leaves.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let f = std::rc::Rc::new(f);
        self.hover = Some(Box::new(move |el, open| {
            let esc = f.clone();
            el.on_hover_change(move |s: &mut S, inside, _| f(s, inside)).on_key(move |s: &mut S, key, _| {
                // Only while open: a closed tooltip must leave Escape to the dialog around it.
                let escape = open && key.key == rune::Key::Escape;
                if escape {
                    esc(s, false);
                }
                escape
            })
        }));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let anchor = format!("{}-trigger", self.key);
        let mut trigger = row().key(anchor.clone()).children(self.trigger);
        if let Some(hover) = self.hover.filter(|_| !theme.touch) {
            trigger = hover(trigger, self.open);
        }
        if !self.open {
            return trigger;
        }
        let style = Style::parse(&merge_classes([CONTENT_CLASSES, &self.class]), theme);
        let color = style.resolved_text_color(theme);
        let mut content = style.apply(col(), theme).key(format!("{}-content", self.key)).role("tooltip");
        if let Some(label) = self.label {
            content = content.child(text(label).font(style.text_style()).color(color).wrap().max_w(MAX_W));
        }
        content = content.children(self.content);
        // `size-2.5 rotate-45 rounded-[2px]`, centred 2 pt inside the edge it hangs from, so 5 pt
        // of the diamond shows; Radix adds the arrow's 10 pt height to `sideOffset`.
        // Drawn as a shape (TOOLTIP_ARROW): a turned element needs the GPU. The 14.14 pt diamond sits in a 10 pt box.
        let arrow = el()
            .w(10.0)
            .h(10.0)
            .child(icon(&icons::TOOLTIP_ARROW, 14.142).a11y_hidden().color(theme.colors.foreground).absolute(-2.071, -2.071));
        let overhang = match self.side {
            Side::Top => col().absolute(0.0, 0.0).w_full().h_full().justify_end().items_center().child(arrow.mb(-3.0)),
            Side::Bottom => col().absolute(0.0, 0.0).w_full().h_full().items_center().child(arrow.mt(-3.0)),
            Side::Left => row().absolute(0.0, 0.0).w_full().h_full().justify_end().items_center().child(arrow.mr(-3.0)),
            Side::Right => row().absolute(0.0, 0.0).w_full().h_full().items_center().child(arrow.ml(-3.0)),
        };
        layer.push(overlay::anchored(content.child(overhang), &anchor, self.side, self.align, self.side_offset + 10.0));
        trigger
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_gets_the_surface_only_while_open() {
        let theme = Theme::light();
        for (open, expected) in [(false, 0), (true, 1)] {
            let mut layer = Vec::new();
            let _ = Tooltip::new("t").open(open).trigger(rune::el()).text("Add").build(&theme, &mut layer);
            assert_eq!(layer.len(), expected);
        }
    }
}
