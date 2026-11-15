//! shadcn/ui `Label`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/label.tsx`.
//!
//! Association with a control (clicking the label toggles/focuses it) is left to the app: Rune
//! has no implicit label-control pairing, and wiring one up here would require a control handle
//! this component does not own. Pass `htmlFor`-equivalent via the app's own press handler if needed.

use rune::{El, col, row, text};

use crate::theme::Theme;
use crate::tw::{Flow, Style, merge_classes};

/// The TSX file's `Label` class string, character for character.
pub const BASE_CLASSES: &str = "flex items-center gap-2 text-sm leading-none font-medium select-none group-data-[disabled=true]:pointer-events-none group-data-[disabled=true]:opacity-50 peer-disabled:cursor-not-allowed peer-disabled:opacity-50";

type Act = Box<dyn FnOnce(El) -> El>;

pub struct Label {
    label: String,
    class: String,
    disabled: bool,
    acts: Vec<Act>,
}

impl Label {
    pub fn new(label: impl Into<String>) -> Label {
        Label { label: label.into(), class: String::new(), disabled: false, acts: Vec::new() }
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn classes(&self) -> String {
        merge_classes([BASE_CLASSES, &self.class])
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let text_color = style.resolved_text_color(theme);
        let mut el = if style.flow == Flow::Column { col() } else { row() };
        el = style.apply(el, theme);
        if self.disabled {
            el = el.disabled(true).layer_opacity(0.5);
        }
        if !self.label.is_empty() {
            // The text is hidden from the tree (it would be read twice), so the element carries it.
            el = el.label(self.label.clone());
            el = el.child(
                text(self.label)
                    .key("label")
                    .font(style.text_style())
                    .color(text_color)
                    .single_line()
                    .a11y_hidden(),
            );
        }
        for act in self.acts {
            el = act(el);
        }
        el
    }
}

impl Default for Label {
    fn default() -> Self {
        Self::new(String::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light() -> Theme {
        Theme::light()
    }

    #[test]
    fn base_string_is_the_tsx_string() {
        assert!(BASE_CLASSES.starts_with("flex items-center gap-2 text-sm leading-none font-medium select-none"));
        assert!(BASE_CLASSES.ends_with("peer-disabled:opacity-50"));
    }

    #[test]
    fn metrics_match_shadcn() {
        let theme = light();
        let s = Label::new("Label").resolved_style(&theme);
        assert_eq!(s.font_size, Some(14.0));
        assert_eq!(s.font_weight, Some(500.0));
        assert_eq!(s.gap, Some(8.0));
    }

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Label::new("Label").disabled(true).build(&theme);
        }
    }
}