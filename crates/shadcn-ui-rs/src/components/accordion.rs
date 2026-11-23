//! shadcn/ui `Accordion`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/accordion.tsx`.
//!
//! Which items are open is the caller's state (pass the open values; `on_toggle` reports the value
//! pressed and whether it should now be open, so "single" or "multiple" is the caller's rule).
//! Gaps against the TSX: the trigger doesn't underline on hover, and the chevron cross-fades to its
//! up twin where the web turns it (a turned layer blanks the CPU painter).

use std::rc::Rc;

use rune::{Cursor, El, Transition, Tx, col, icon, row, text};

use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const ITEM_CLASSES: &str = "border-b last:border-b-0";
pub const TRIGGER_CLASSES: &str = "flex flex-1 items-start justify-between gap-4 rounded-md py-4 text-left text-sm font-medium transition-all outline-none hover:underline focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50";
pub const CONTENT_INNER_CLASSES: &str = "pt-0 pb-4";

pub struct AccordionItem {
    value: String,
    title: String,
    class: String,
    trigger_class: String,
    content_class: String,
    disabled: bool,
    content: Vec<El>,
}

impl AccordionItem {
    pub fn new(value: impl Into<String>, title: impl Into<String>) -> AccordionItem {
        AccordionItem {
            value: value.into(),
            title: title.into(),
            class: String::new(),
            trigger_class: String::new(),
            content_class: String::new(),
            disabled: false,
            content: Vec::new(),
        }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn trigger_class(mut self, class: impl AsRef<str>) -> Self {
        self.trigger_class = merge_classes([self.trigger_class.as_str(), class.as_ref()]);
        self
    }

    pub fn content_class(mut self, class: impl AsRef<str>) -> Self {
        self.content_class = merge_classes([self.content_class.as_str(), class.as_ref()]);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }
}

/// Wires a press on the trigger of the item with this value; `bool` is the state a press asks for.
type Toggle = Rc<dyn Fn(El, &str, bool) -> El>;

pub struct Accordion {
    class: String,
    open: Vec<String>,
    items: Vec<AccordionItem>,
    toggle: Option<Toggle>,
}

impl Accordion {
    pub fn new() -> Accordion {
        Accordion { class: String::new(), open: Vec::new(), items: Vec::new(), toggle: None }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// The values of the open items.
    pub fn open<I, V>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<String>,
    {
        self.open = values.into_iter().map(Into::into).collect();
        self
    }

    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }

    /// Called with the pressed item's value and whether a press asks for it open.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.toggle = Some(Rc::new(move |el, value, open| {
            let (f, value) = (f.clone(), value.to_string());
            el.on_press_tx(move |s: &mut S, tx: &mut Tx| f(s, &value, open, tx))
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let mut root = Style::parse(&self.class, theme).apply(col(), theme).motion(crate::motion::ACCORDION);
        let last = self.items.len().saturating_sub(1);
        for (i, item) in self.items.into_iter().enumerate() {
            let open = self.open.contains(&item.value);
            root = root.child(build_item(item, open, i == last, self.toggle.clone(), theme));
        }
        root
    }
}

impl Default for Accordion {
    fn default() -> Self {
        Self::new()
    }
}

fn build_item(item: AccordionItem, open: bool, last: bool, toggle: Option<Toggle>, theme: &Theme) -> El {
    let item_style = Style::parse(&merge_classes([ITEM_CLASSES, &item.class]), theme);
    let style = Style::parse(&merge_classes([TRIGGER_CLASSES, &item.trigger_class]), theme);
    let color = style.resolved_text_color(theme);
    let mut trigger = style.apply(row(), theme);
    trigger = trigger
        .role("button")
        .label(item.title.clone())
        .expanded(open)
        .cursor(if item.disabled { Cursor::Default } else { Cursor::Pointer })
        .focusable(!item.disabled)
        .w_full();
    if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
        trigger = trigger.focus_ring(width, 0.0, color);
    }
    // The title takes the row so the chevron sits at its right edge, as `flex-1` + `justify-between` does.
    trigger = trigger.child(text(item.title.clone()).font(style.text_style()).color(color).wrap().grow(1.0).a11y_hidden());
    // `rotate-180` when open: the up chevron is the down one turned half a circle, and a swapped icon needs no turned layer.
    // `transition-transform duration-200`: the two chevrons cross-fade over 200 ms where the web turns one.
    let chevron = icon(if open { &icons::CHEVRON_UP } else { &icons::CHEVRON_DOWN }, 16.0)
        .key(if open { "chevron-up" } else { "chevron-down" })
        .transition(Transition::opacity().springs(crate::motion::pair(0.2, 0.2)))
        .a11y_hidden()
        .color(theme.colors.muted_foreground)
        .mt(2.0);
    trigger = trigger.child(chevron);
    if item.disabled {
        trigger = trigger.disabled(true).layer_opacity(0.5);
    } else if let Some(toggle) = toggle {
        trigger = toggle(trigger, &item.value, !open);
    }
    let mut el = col().w_full().child(trigger);
    let inner = Style::parse(&merge_classes([CONTENT_INNER_CLASSES, &item.content_class]), theme);
    el = el.child(crate::motion::collapse(inner.apply(col().w_full(), theme).children(item.content), open).key("content"));
    // `border-b`: a 1 pt rule under every item but the last.
    if !last {
        el = el.child(rune::el().w_full().h(1.0).fill(theme.colors.border));
    }
    item_style.apply(el, theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_open_closed_and_disabled_items() {
        let theme = Theme::light();
        let _ = Accordion::new()
            .open(["a"])
            .item(AccordionItem::new("a", "A").child(rune::el()))
            .item(AccordionItem::new("b", "B").disabled(true))
            .on_toggle(|_: &mut (), _, _, _| {})
            .build(&theme);
    }
}
