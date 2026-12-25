//! shadcn/ui `Select`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/select.tsx`.
//!
//! The value and `open` are the caller's state. The list is `item-aligned` like the TSX's default:
//! it opens over the trigger with the selected item (or the first) on the trigger's text. Arrow keys, Home/End and typeahead come from Rune's focus group. Gaps:
//! a list taller than `MAX_H` scrolls (from the top: it does not start at the selected item).

use std::rc::Rc;

use rune::{Align, Cursor, El, Side, col, el, icon, row, text};

use super::overlay;
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Flow, Style, merge_classes, with_invalid};

pub const TRIGGER_CLASSES: &str = "flex w-fit items-center justify-between gap-2 rounded-md border border-input bg-transparent px-3 py-2 text-sm whitespace-nowrap shadow-xs transition-[color,box-shadow] outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:bg-input/30 dark:hover:bg-input/50 dark:aria-invalid:ring-destructive/40";
/// `NativeSelect`'s `<select>`: a plain box with `pr-9` for the chevron, which sits `right-3.5`.
pub const NATIVE_CLASSES: &str = "h-9 w-full min-w-0 rounded-md border border-input bg-transparent px-3 py-2 pr-9 text-sm shadow-xs transition-[color,box-shadow] outline-none disabled:pointer-events-none disabled:cursor-not-allowed focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 dark:bg-input/30 dark:hover:bg-input/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40";
pub const CONTENT_CLASSES: &str =
    "relative z-50 min-w-[8rem] overflow-x-hidden overflow-y-auto rounded-md border bg-popover text-popover-foreground shadow-md";
pub const VIEWPORT_CLASSES: &str = "p-1";
/// The tallest the list grows before it scrolls, in points.
const MAX_H: f32 = 320.0;
pub const LABEL_CLASSES: &str = "px-2 py-1.5 text-xs text-muted-foreground";
pub const ITEM_CLASSES: &str = "relative flex w-full cursor-default items-center gap-2 rounded-sm py-1.5 pr-8 pl-2 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground";
pub const SEPARATOR_CLASSES: &str = "pointer-events-none -mx-1 my-1 h-px bg-border";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    #[default]
    Default,
    Sm,
}

impl SelectSize {
    pub const ALL: [SelectSize; 2] = [SelectSize::Default, SelectSize::Sm];

    pub const fn name(self) -> &'static str {
        match self {
            SelectSize::Default => "default",
            SelectSize::Sm => "sm",
        }
    }

    /// `data-[size=default]:h-9` / `data-[size=sm]:h-8`.
    const fn classes(self) -> &'static str {
        match self {
            SelectSize::Default => "h-9",
            SelectSize::Sm => "h-8",
        }
    }
}

enum Entry {
    Label(String),
    Item { value: String, label: String, disabled: bool },
    Separator,
}

/// Wires a pressed item (its value) or the trigger / outside press (open or not).
type Pick = Rc<dyn Fn(El, &str) -> El>;
type Toggle = Rc<dyn Fn(El, bool) -> El>;

pub struct Select {
    key: String,
    value: Option<String>,
    placeholder: String,
    open: bool,
    size: SelectSize,
    disabled: bool,
    invalid: bool,
    native: bool,
    class: String,
    content_class: String,
    entries: Vec<Entry>,
    pick: Option<Pick>,
    toggle: Option<Toggle>,
    modal: Option<Box<dyn FnOnce(El) -> El>>,
}

impl Select {
    pub fn new(key: impl Into<String>) -> Select {
        Select {
            key: key.into(),
            value: None,
            placeholder: String::new(),
            open: false,
            size: SelectSize::Default,
            disabled: false,
            invalid: false,
            native: false,
            class: String::new(),
            content_class: String::new(),
            entries: Vec::new(),
            pick: None,
            toggle: None,
            modal: None,
        }
    }

    pub fn value(mut self, value: Option<&str>) -> Self {
        self.value = value.map(str::to_string);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `aria-invalid`: the destructive border.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// `NativeSelect`'s look: the trigger is the `<select>` box (`pr-9`, the chevron `right-3.5`).
    /// The list stays this component's: there is no system popup to open from a canvas.
    pub fn native(mut self, native: bool) -> Self {
        self.native = native;
        self
    }

    /// Classes for `SelectTrigger`, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Classes for `SelectContent`, applied after its own.
    pub fn content_class(mut self, class: impl AsRef<str>) -> Self {
        self.content_class = merge_classes([self.content_class.as_str(), class.as_ref()]);
        self
    }

    /// `SelectLabel`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }

    /// `SelectItem`.
    pub fn item(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Item { value: value.into(), label: label.into(), disabled: false });
        self
    }

    pub fn disabled_item(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Item { value: value.into(), label: label.into(), disabled: true });
        self
    }

    /// `SelectSeparator`.
    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// `on_change` gets the chosen item's value; `on_open_change` is called when a press on the
    /// trigger, Escape or a press outside asks to open or close, and with `false` after a choice.
    pub fn on_change<S: 'static>(
        mut self,
        on_change: impl Fn(&mut S, &str) + 'static,
        on_open_change: impl Fn(&mut S, bool) + 'static,
    ) -> Self {
        let (change, f) = (Rc::new(on_change), Rc::new(on_open_change));
        let close = f.clone();
        self.pick = Some(Rc::new(move |el, value| {
            let (change, close, value) = (change.clone(), close.clone(), value.to_string());
            el.on_press(move |s: &mut S| {
                change(s, &value);
                close(s, false);
            })
        }));
        let toggle = f.clone();
        let key = self.key.clone();
        self.toggle = Some(Rc::new(move |el, open| {
            let (toggle, key) = (toggle.clone(), key.clone());
            el.on_press_tx(move |s: &mut S, tx| {
                toggle(s, open);
                // A list too long to show whole opens with the selected item in sight, as Radix's does.
                if open {
                    tx.scroll_center_in_instant(format!("{key}-list"), format!("{key}-first"));
                }
            })
        }));
        // A press outside the open list closes it: Rune dismisses the modal before anything else sees the press.
        self.modal = Some(Box::new(move |el| el.modal(true, move |s: &mut S| f(s, false))));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let base = if self.native { NATIVE_CLASSES } else { TRIGGER_CLASSES };
        // `data-[size=sm]:h-8 data-[size=sm]:py-1` on the native box.
        let size = match (self.native, self.size) {
            (true, SelectSize::Sm) => "h-8 py-1",
            (true, _) => "",
            _ => self.size.classes(),
        };
        let trigger_style = Style::parse(&with_invalid(&merge_classes([base, size, &self.class]), self.invalid), theme);
        let selected = self.value.as_ref().and_then(|v| {
            self.entries.iter().find_map(|e| match e {
                Entry::Item { value, label, .. } if value == v => Some(label.clone()),
                _ => None,
            })
        });
        let trigger_h = match trigger_style.height {
            Some(crate::tw::Length::Px(h)) => h,
            _ => 36.0,
        };
        let anchor = format!("{}-trigger", self.key);
        let mut trigger = build_trigger(&trigger_style, &selected, &self.placeholder, self.disabled, self.open, self.native, theme)
            .key(anchor.clone())
            .invalid(self.invalid);
        if !self.disabled
            && let Some(toggle) = &self.toggle
        {
            trigger = toggle(trigger, !self.open);
        }
        if !self.open {
            return trigger;
        }
        let content_style = Style::parse(&merge_classes([CONTENT_CLASSES, &self.content_class]), theme);
        let viewport = Style::parse(VIEWPORT_CLASSES, theme);
        let label_style = Style::parse(LABEL_CLASSES, theme);
        let item_style = Style::parse(ITEM_CLASSES, theme);
        let separator = Style::parse(SEPARATOR_CLASSES, theme);

        // Item-aligned: the list's top is its selected item's offset above the trigger's centre.
        // Rows have fixed heights (item 32, label 28, separator 9), so the offset is a sum.
        let item_h = item_style.padding[0].unwrap_or(6.0) + item_style.padding[2].unwrap_or(6.0) + item_style.text_style().line_height;
        let label_h = label_style.padding[0].unwrap_or(6.0) + label_style.padding[2].unwrap_or(6.0) + label_style.text_style().line_height;
        let rule_h = 1.0 + 2.0 * separator.margin[0].unwrap_or(4.0);
        let row_h = |e: &Entry| match e {
            Entry::Label(_) => label_h,
            Entry::Separator => rule_h,
            Entry::Item { .. } => item_h,
        };
        // The row lined up with the trigger: the selected item, else the first item.
        let is_selected = |e: &Entry| matches!(e, Entry::Item { value, .. } if self.value.as_deref() == Some(value.as_str()));
        let target = (self.entries.iter().position(is_selected))
            .or_else(|| self.entries.iter().position(|e| matches!(e, Entry::Item { .. })))
            .unwrap_or(0);
        let offset: f32 = self.entries[..target].iter().map(row_h).sum();
        let border = content_style.border_width.unwrap_or(1.0);
        let pad = viewport.padding[0].unwrap_or(4.0);
        // Radix caps the content at the room the window leaves (`max-h-(--radix-select-content-available-height)`);
        // Rune has no such variable, so a list past `MAX_H` scrolls, and sits just under the trigger instead of aligned.
        let total: f32 = self.entries.iter().map(row_h).sum::<f32>() + 2.0 * (pad + border);
        let scrolls = total > MAX_H;
        let gap = if scrolls { 4.0 } else { -(trigger_h / 2.0) - border - pad - offset - item_h / 2.0 };

        // The item focus opens on: the selected one, else the first that can be chosen.
        let enabled = |e: &Entry| matches!(e, Entry::Item { disabled: false, .. });
        let first = self.entries.iter().position(|e| is_selected(e) && enabled(e)).or_else(|| self.entries.iter().position(enabled));

        let mut list = viewport.apply(col(), theme).key(format!("{}-list", self.key)).w_full();
        if scrolls {
            list = list.max_h(MAX_H - 2.0 * border).scroll(rune::ScrollSpec { stick_bottom: false });
        }
        for (i, entry) in self.entries.into_iter().enumerate() {
            list = list.child(match entry {
                Entry::Label(label) => {
                    let color = label_style.resolved_text_color(theme);
                    label_style.apply(row(), theme).w_full().child(text(label).font(label_style.text_style()).color(color).single_line())
                }
                Entry::Separator => separator.apply(el(), theme).h(1.0).mx(-4.0).fill(theme.colors.border),
                Entry::Item { value, label, disabled } => {
                    let checked = self.value.as_deref() == Some(value.as_str());
                    let mut item = build_item(&item_style, &label, checked, disabled, theme);
                    if !disabled && let Some(pick) = &self.pick {
                        item = pick(item, &value);
                    }
                    if Some(i) == first {
                        item = item.key(format!("{}-first", self.key)).autofocus();
                    }
                    item
                }
            });
        }
        let mut content = content_style.apply(col(), theme).key(format!("{}-content", self.key)).role("listbox").focus_group().child(list);
        // `min-w-[trigger width]`: Radix sizes an item-aligned list at least as wide as its trigger.
        if let Some(crate::tw::Length::Px(w)) = trigger_style.width {
            let own = match content_style.min_width {
                Some(crate::tw::Length::Px(px)) => px,
                _ => 0.0,
            };
            content = content.min_w(w.max(own));
        }
        if let Some(modal) = self.modal {
            content = modal(content);
        }
        // `position="item-aligned"` (the default): Radix sets no side or origin, so the slide classes never apply and
        // the zoom is about the centre.
        layer.push(
            overlay::anchored(content, &anchor, Side::Bottom, Align::Start, gap)
                .transition(rune::Transition::scale_anchor(0.95, rune::Vec2::new(0.5, 0.5)).springs(crate::motion::ANIMATE)),
        );
        trigger
    }
}

fn build_trigger(
    style: &Style,
    selected: &Option<String>,
    placeholder: &str,
    disabled: bool,
    open: bool,
    native: bool,
    theme: &Theme,
) -> El {
    let color = style.resolved_text_color(theme);
    let mut el = style.apply(if style.flow == Flow::Column { col() } else { row() }, theme);
    el = el
        .role("combobox")
        .label(
            selected
                .clone()
                .filter(|l| !l.is_empty())
                .or_else(|| Some(placeholder.to_string()).filter(|p| !p.is_empty()))
                .unwrap_or_else(|| "Select".to_string()),
        )
        .expanded(open)
        .cursor(if disabled { Cursor::Default } else { Cursor::Pointer })
        .focusable(!disabled);
    if let (Some(width), Some(ring)) = (style.focus.ring_width, style.focus.ring_color) {
        el = el.focus_ring(width, 0.0, ring);
    }
    if let Some(hover) = style.hover_background_over(theme.colors.background)
        && !disabled
    {
        el = crate::motion::hover_transition(el.hover(hover));
    }
    // `data-[placeholder]:text-muted-foreground`.
    let (label, label_color) = match selected {
        Some(label) => (label.clone(), color),
        None => (placeholder.to_string(), theme.colors.muted_foreground),
    };
    // `line-clamp-1`
    el = el.child(text(label).font(style.text_style()).color(label_color).truncate().a11y_hidden());
    // `size-4 opacity-50`, over a muted-foreground stroke.
    let chevron = icon(&icons::CHEVRON_DOWN, 16.0).a11y_hidden().color(theme.colors.muted_foreground).layer_opacity(0.5);
    el = if native {
        // `pointer-events-none absolute top-1/2 right-3.5 -translate-y-1/2`.
        el.child(row().absolute(0.0, 0.0).w_full().h_full().pr(14.0).justify_end().items_center().child(chevron))
    } else {
        el.child(chevron)
    };
    if disabled {
        el = el.disabled(true).layer_opacity(style.disabled_opacity.unwrap_or(0.5));
    }
    el
}

fn build_item(style: &Style, label: &str, checked: bool, disabled: bool, theme: &Theme) -> El {
    let color = style.resolved_text_color(theme);
    let mut el = style.apply(row(), theme).role("option").label(label.to_string()).checked(checked).focus_selected(checked).w_full();
    // `focus:bg-accent focus:text-accent-foreground`, shown for the pointer's hover as Radix does.
    if !disabled {
        el = el.focusable(true).focus_highlight(theme.colors.accent).cursor(Cursor::Default);
    }
    el = el.child(text(label.to_string()).font(style.text_style()).color(color).single_line().a11y_hidden());
    if checked {
        // `absolute right-2 size-3.5`: the 16 pt check, centred in a 14 pt box 8 pt from the edge.
        el = el.child(
            row().absolute(0.0, 0.0).w_full().h_full().pr(8.0).justify_end().items_center().transition(rune::Transition::none()).child(
                icon(&icons::CHECK, 16.0).a11y_hidden().color(theme.colors.muted_foreground).mr(-1.0).transition(rune::Transition::none()),
            ),
        );
    }
    if disabled {
        el = el.disabled(true).layer_opacity(0.5);
    }
    el
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fruits(select: Select) -> Select {
        select.label("Fruits").item("apple", "Apple").item("banana", "Banana").separator().item("carrot", "Carrot")
    }

    #[test]
    fn open_select_mounts_its_list() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let _ = fruits(Select::new("s").value(Some("banana")).class("w-[180px]")).build(&theme, &mut layer);
        assert!(layer.is_empty());
        let _ = fruits(Select::new("s").value(Some("banana")).open(true).class("w-[180px]"))
            .on_change(|_: &mut (), _| {}, |_: &mut (), _| {})
            .build(&theme, &mut layer);
        assert_eq!(layer.len(), 1);
    }

    #[test]
    fn heights_the_list_alignment_relies_on() {
        let theme = Theme::light();
        let item = Style::parse(ITEM_CLASSES, &theme);
        assert_eq!(item.padding[0].unwrap() + item.padding[2].unwrap() + item.text_style().line_height, 32.0);
        let label = Style::parse(LABEL_CLASSES, &theme);
        assert_eq!(label.padding[0].unwrap() + label.padding[2].unwrap() + label.text_style().line_height, 28.0);
    }
}
