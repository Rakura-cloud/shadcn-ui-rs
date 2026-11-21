//! shadcn/ui `Input`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/input.tsx`.

use rune::{El, TextEdit, Tx, text_input};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const BASE_CLASSES: &str = "h-9 w-full min-w-0 rounded-md border border-input bg-transparent px-3 py-1 text-base shadow-xs transition-[color,box-shadow] outline-none selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 md:text-sm dark:bg-input/30 focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40";

type Act = Box<dyn FnOnce(El) -> El>;

pub struct Input {
    edit: TextEdit,
    placeholder: String,
    disabled: bool,
    invalid: bool,
    aria_label: Option<String>,
    class: String,
    acts: Vec<Act>,
}

impl Input {
    pub fn new() -> Self {
        Input { edit: TextEdit::new(""), placeholder: String::new(), disabled: false, invalid: false, aria_label: None, class: String::new(), acts: Vec::new() }
    }

    /// The accessible name, for a screen reader: the text of a `Label` beside it is not linked to
    /// it, so name the control here.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn value(mut self, edit: &TextEdit) -> Self {
        self.edit = edit.clone();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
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
            if !self.class.is_empty() { self.class.push(' '); }
            self.class.push_str(class);
        }
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_edit(f)));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_input_change(f)));
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_submit(f)));
        self
    }

    pub fn classes(&self) -> String {
        merge_classes([BASE_CLASSES, &self.class])
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        let mut classes = self.classes();
        if self.invalid {
            classes.push_str(" border-destructive");
        }
        Style::parse(&classes, theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let text_color = style.resolved_text_color(theme);
        // A CSS input centres its line in the content box; Rune's sits at the top, so the line
        // fills the content box: h-9 less py-1 and the 1pt border on each side.
        let mut text_style = style.text_style();
        if let Some(crate::tw::Length::Px(h)) = style.height {
            let inset = style.padding[0].unwrap_or(0.0) + style.padding[2].unwrap_or(0.0) + 2.0 * style.border_width.unwrap_or(0.0);
            text_style = text_style.lh(h - inset);
        }
        let mut field = text_input(&self.edit, text_style)
            .single_line()
            .key("input")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .color(text_color)
            .placeholder(self.placeholder.clone(), theme.colors.muted_foreground)
            .caret(text_color, theme.colors.primary.alpha(0.25));
        // A field's name: the one you gave it, else its placeholder (what browsers do).
        let name = self.aria_label.clone().or_else(|| (!self.placeholder.is_empty()).then(|| self.placeholder.clone()));
        if let Some(name) = name {
            field = field.label(name);
        }
        if self.disabled {
            field = field.disabled(true);
        }
        field = style.apply(field, theme);
        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            field = field.focus_within_ring(width, 0.0, color);
        }
        if self.disabled {
            field = field.layer_opacity(style.disabled_opacity.unwrap_or(0.5));
        }
        for act in self.acts {
            field = act(field);
        }
        field
    }
}

impl Default for Input {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light() -> Theme { Theme::light() }

    #[test]
    fn base_string_starts() {
        assert!(BASE_CLASSES.starts_with("h-9 w-full min-w-0 rounded-md border border-input"));
    }

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Input::new().placeholder("Email").invalid(true).build(&theme);
            let _ = Input::new().disabled(true).build(&theme);
        }
    }

    #[test]
    fn handlers_attach() {
        let theme = light();
        let edit = TextEdit::new("hi");
        let el = Input::new().value(&edit)
            .on_change(|_: &mut (), _: &mut Tx| {})
            .build(&theme);
        let _ = el;
    }
}