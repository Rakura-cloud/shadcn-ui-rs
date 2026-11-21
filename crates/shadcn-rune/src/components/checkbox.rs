//! shadcn/ui `Checkbox`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/checkbox.tsx`.
//!
//! The class strings are the TSX file's, in the same order (base, checked, consumer), so
//! tailwind-merge-lite resolves overrides exactly as the web's `cn()` does. Layout uses Rune
//! points 1:1 with CSS pixels.

use rune::{El, Tx, el, icon};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's `checkboxVariants` base string, character for character. The `data-[state=…]`
/// overrides ride along: a checked build merges [`CHECKED_CLASSES`] over it, and the unchecked
/// build writes the base without the checked-keyed utilities, which only apply while checked.
pub const BASE_CLASSES: &str = r#"peer size-4 shrink-0 rounded-[4px] border border-input shadow-xs transition-shadow outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 data-[state=checked]:border-primary data-[state=checked]:bg-primary data-[state=checked]:text-primary-foreground dark:bg-input/30 dark:aria-invalid:ring-destructive/40 dark:data-[state=checked]:bg-primary"#;

/// The checked state: the input border and fill swap to the primary tokens, and the mark takes
/// the primary foreground.
pub const CHECKED_CLASSES: &str = "data-[state=checked]:border-primary data-[state=checked]:bg-primary data-[state=checked]:text-primary-foreground dark:data-[state=checked]:bg-primary";


/// A handler attached at build time, given the checked state the builder ended with.
type Act = Box<dyn FnOnce(El, bool) -> El>;

/// A shadcn Checkbox. Build it with [`Checkbox::build`]; the checked state lives in the builder,
/// and `on_toggle` reports the state a press flipped to.
///
/// ```ignore
/// Checkbox::new().checked(s.forms.agree).on_toggle(|s: &mut State, checked| s.forms.agree = checked).build(&theme)
/// ```
pub struct Checkbox {
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    invalid: bool,
    aria_label: Option<String>,
    class: String,
    acts: Vec<Act>,
}

impl Checkbox {
    pub fn new() -> Checkbox {
        Checkbox { checked: false, indeterminate: false, disabled: false, invalid: false, aria_label: None, class: String::new(), acts: Vec::new() }
    }

    /// Whether the checkbox is on.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Partly on. As in shadcn (Radix renders the indicator for `indeterminate`, but the styles
    /// key on `data-state=checked`), it keeps the unchecked box and draws the mark in the text colour.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the field fails validation; the border and focus ring go red.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Consumer classes, applied after the checked overrides so they win conflicts.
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

    /// Called with the state a press flipped the checkbox to.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.acts.push(Box::new(move |el, checked| el.on_press(move |s: &mut S| f(s, !checked))));
        self
    }

    /// [`El::on_press`] with the transaction.
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.push(Box::new(move |el, _| el.on_press_tx(f)));
        self
    }

    /// The class string handed to the Tailwind subset: base, then the checked overrides when
    /// the checkbox is checked (not indeterminate: its data-state differs), then consumer.
    pub fn classes(&self) -> String {
        if self.checked && !self.indeterminate {
            merge_classes([BASE_CLASSES, CHECKED_CLASSES, self.class.as_str()])
        } else {
            // Unchecked: the base without the checked-keyed overrides, which only apply while
            // checked, so the fill and border stay at the unchecked tokens.
            let base = BASE_CLASSES
                .split_whitespace()
                .filter(|c| !c.starts_with("data-[state=checked]") && !c.starts_with("dark:data-[state=checked]"))
                .collect::<Vec<_>>()
                .join(" ");
            merge_classes([base.as_str(), self.class.as_str()])
        }
    }

    /// The accessible name, for a screen reader: the text of a `Label` beside it is not linked to
    /// it, so name the control here.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Parse the classes for `theme` without building the element.
    pub fn resolved_style(&self, theme: &Theme) -> Style {
        // The tw parser drops `aria-invalid:` classes, so an invalid checkbox takes the border
        // utility directly (it comes last, so it wins over `border-input`).
        let mut classes = self.classes();
        if self.invalid {
            classes.push_str(" border-destructive");
        }
        Style::parse(&classes, theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let mut el = el().key("checkbox").size(16.0, 16.0).center();
        el = style.apply(el, theme);
        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            el = el.focus_ring(width, 0.0, color);
        }
        if self.disabled {
            el = el.disabled(true).layer_opacity(style.disabled_opacity.unwrap_or(0.5));
        } else {
            el = el.focusable(true);
        }
        el = if self.indeterminate { el.checked_mixed() } else { el.checked(self.checked) };
        el = el.invalid(self.invalid).role("checkbox");
        if let Some(label) = &self.aria_label {
            el = el.label(label.clone());
        }
        if self.checked || self.indeterminate {
            let mark_color = style.resolved_text_color(theme);
            // `transition-none` on the indicator, and only the shadow transitions on the box: the check and the fill change in the frame.
            el = el.child(icon(&crate::icons::CHECK, 14.0).key("mark").color(mark_color).transition(rune::Transition::none()));
        }
        // A disabled control takes no handlers: Rune's `disabled` leaves press handling on.
        if !self.disabled {
            for act in self.acts {
                el = act(el, self.checked);
            }
        }
        el
    }
}

impl Default for Checkbox {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumer_class_is_kept_checked_or_not() {
        for checked in [false, true] {
            let classes = Checkbox::new().checked(checked).class("size-6").classes();
            assert!(classes.split_whitespace().any(|c| c == "size-6"), "{classes}");
        }
    }

    fn light() -> Theme {
        Theme::light()
    }

    #[test]
    fn base_string_is_the_tsx_string() {
        assert!(BASE_CLASSES.starts_with("peer size-4 shrink-0 rounded-[4px] border border-input shadow-xs transition-shadow outline-none"));
        assert!(BASE_CLASSES.ends_with("dark:data-[state=checked]:bg-primary"));
    }

    #[test]
    fn unchecked_metrics_match_shadcn() {
        let theme = light();
        let s = Checkbox::new().resolved_style(&theme);
        assert_eq!(s.width, Some(crate::tw::Length::Px(16.0)));
        assert_eq!(s.height, Some(crate::tw::Length::Px(16.0)));
        assert_eq!(s.radius, Some(4.0));
        assert_eq!(s.border_width, Some(1.0));
        assert_eq!(s.border_color, Some(theme.colors.input));
        assert_eq!(s.background, None, "an unchecked checkbox draws no fill");
        assert_eq!(s.focus.ring_width, Some(3.0));
        assert_eq!(s.disabled_opacity, Some(0.5));
    }

    #[test]
    fn checked_swaps_border_and_fill_for_primary() {
        let theme = light();
        let s = Checkbox::new().checked(true).resolved_style(&theme);
        assert_eq!(s.border_color, Some(theme.colors.primary));
        assert_eq!(s.background, Some(theme.colors.primary));
        assert_eq!(s.text_color, Some(theme.colors.primary_foreground));
        let indeterminate = Checkbox::new().indeterminate(true).resolved_style(&theme);
        assert_eq!(indeterminate.background, None, "shadcn styles indeterminate as unchecked");
    }

    #[test]
    fn invalid_builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Checkbox::new().invalid(true).build(&theme);
        }
    }

    #[test]
    fn every_state_builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for checked in [false, true] {
                for indeterminate in [false, true] {
                    for disabled in [false, true] {
                        for invalid in [false, true] {
                            let _ = Checkbox::new()
                                .checked(checked)
                                .indeterminate(indeterminate)
                                .disabled(disabled)
                                .invalid(invalid)
                                .build(&theme);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn handlers_attach() {
        let theme = light();
        let el = Checkbox::new()
            .checked(true)
            .on_toggle(|_: &mut (), checked: bool| {
                let _ = checked;
            })
            .on_toggle_tx(|_: &mut (), _: &mut Tx| {})
            .build(&theme);
        let _ = el;
    }
}
