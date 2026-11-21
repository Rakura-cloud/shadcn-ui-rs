//! shadcn/ui `RadioGroup`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/radio-group.tsx`.
//!
//! The group is its `grid gap-3` box; the selected value lives in the caller's state, and each
//! [`RadioGroupItem`] is told whether it is the selected one and what selecting it does, as
//! [`super::Checkbox`] is told its state. The indicator is Lucide's `CircleIcon` at `size-2`.

use rune::{El, Icon, Tx, el, icon};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// `grid gap-3`; its items take arrow keys (Rune's focus group selects as it moves).
pub struct RadioGroup(super::part::Part);

impl RadioGroup {
    pub fn new() -> Self {
        Self(super::part::Part::new("grid gap-3", false))
    }

    pub fn class(self, class: impl AsRef<str>) -> Self {
        Self(self.0.class(class))
    }

    pub fn child(self, child: El) -> Self {
        Self(self.0.child(child))
    }

    pub fn style(&self, theme: &Theme) -> Style {
        self.0.style(theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        self.0.build(theme).role("radiogroup").focus_group()
    }
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self::new()
    }
}

/// The TSX file's item class string.
pub const ITEM_CLASSES: &str = "aspect-square size-4 shrink-0 rounded-full border border-input text-primary shadow-xs transition-[color,box-shadow] outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:bg-input/30 dark:aria-invalid:ring-destructive/40";

/// `CircleIcon` with `fill-primary`.
const DOT: Icon = Icon {
    name: "circle",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="10" fill="currentColor" stroke="currentColor" stroke-width="2"/>"#,
};

type Act = Box<dyn FnOnce(El) -> El>;

pub struct RadioGroupItem {
    checked: bool,
    disabled: bool,
    invalid: bool,
    aria_label: Option<String>,
    class: String,
    acts: Vec<Act>,
}

impl RadioGroupItem {
    pub fn new() -> RadioGroupItem {
        RadioGroupItem { checked: false, disabled: false, invalid: false, aria_label: None, class: String::new(), acts: Vec::new() }
    }

    /// The accessible name, for a screen reader: the text of a `Label` beside it is not linked to
    /// it, so name the control here.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        let class = class.as_ref();
        if !class.is_empty() {
            if !self.class.is_empty() {
                self.class.push(' ');
            }
            self.class.push_str(class);
        }
        self
    }

    /// Called when the item is pressed: select this value.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_press_tx(f)));
        self
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        // The tw parser drops `aria-invalid:` classes; the border utility comes last and wins.
        let mut classes = merge_classes([ITEM_CLASSES, &self.class]);
        if self.invalid {
            classes.push_str(" border-destructive");
        }
        Style::parse(&classes, theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let mut el = el().key("radio").size(16.0, 16.0).center();
        el = style.apply(el, theme);
        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            el = el.focus_ring(width, 0.0, color);
        }
        if self.disabled {
            el = el.disabled(true).layer_opacity(style.disabled_opacity.unwrap_or(0.5));
        } else {
            el = el.focusable(true);
        }
        el = el.role("radio").checked(self.checked).focus_selected(self.checked).invalid(self.invalid);
        if let Some(label) = &self.aria_label {
            el = el.label(label.clone());
        }
        if self.checked {
            // The Radix indicator mounts with no animation class.
            el = el.child(icon(&DOT, 8.0).key("dot").a11y_hidden().color(theme.colors.primary).transition(rune::Transition::none()));
        }
        // A disabled control takes no handlers: Rune's `disabled` leaves press handling on.
        if !self.disabled {
            for act in self.acts {
                el = act(el);
            }
        }
        el
    }
}

impl Default for RadioGroupItem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::Length;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let s = RadioGroupItem::new().resolved_style(&theme);
        assert_eq!((s.width, s.height), (Some(Length::Px(16.0)), Some(Length::Px(16.0))));
        assert_eq!(s.radius, Some(9999.0));
        assert_eq!(s.border_color, Some(theme.colors.input));
        assert_eq!(RadioGroup::new().style(&theme).gap, Some(12.0));
        for theme in [Theme::light(), Theme::dark()] {
            let _ = RadioGroupItem::new().checked(true).on_select(|_: &mut ()| {}).build(&theme);
            let _ = RadioGroupItem::new().disabled(true).invalid(true).build(&theme);
        }
    }
}
