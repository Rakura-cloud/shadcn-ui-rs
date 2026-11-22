//! shadcn/ui `Toggle`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/toggle.tsx`.
//!
//! The pressed state lives in the caller's state and comes in with [`Toggle::pressed`];
//! [`Toggle::on_toggle`] reports the state a press flipped it to. `data-[state=on]:` classes are
//! resolved by [`with_state`].

use rune::{Cursor, El, Icon, Tx, col, icon, row, text};

use crate::theme::Theme;
use crate::tw::{Flow, Style, merge_classes, with_state};

/// The TSX `toggleVariants` base string, character for character.
pub const BASE_CLASSES: &str = "inline-flex items-center justify-center gap-2 rounded-md text-sm font-medium whitespace-nowrap transition-[color,box-shadow] outline-none hover:bg-muted hover:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 data-[state=on]:bg-accent data-[state=on]:text-accent-foreground dark:aria-invalid:ring-destructive/40 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Outline,
}

impl Variant {
    pub const ALL: [Variant; 2] = [Variant::Default, Variant::Outline];

    pub const fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Outline => "outline",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "bg-transparent",
            Variant::Outline => {
                "border border-input bg-transparent shadow-xs hover:bg-accent hover:text-accent-foreground"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    #[default]
    Default,
    Sm,
    Lg,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Default, Size::Sm, Size::Lg];

    pub const fn name(self) -> &'static str {
        match self {
            Size::Default => "default",
            Size::Sm => "sm",
            Size::Lg => "lg",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Size::Default => "h-9 min-w-9 px-2",
            Size::Sm => "h-8 min-w-8 px-1.5",
            Size::Lg => "h-10 min-w-10 px-2.5",
        }
    }
}

type Act = Box<dyn FnOnce(El, bool) -> El>;

pub struct Toggle {
    label: String,
    a11y_label: Option<String>,
    variant: Variant,
    size: Size,
    class: String,
    icon: Option<&'static Icon>,
    pressed: bool,
    disabled: bool,
    corners: Option<[f32; 4]>,
    /// A `ToggleGroup`'s item classes: after the size, before the caller's `class`, as in the TSX `cn()`.
    group_class: String,
    acts: Vec<Act>,
}

impl Toggle {
    pub fn new(label: impl Into<String>) -> Toggle {
        Toggle {
            label: label.into(),
            a11y_label: None,
            variant: Variant::Default,
            size: Size::Default,
            class: String::new(),
            icon: None,
            pressed: false,
            disabled: false,
            corners: None,
            group_class: String::new(),
            acts: Vec::new(),
        }
    }

    /// An icon-only toggle; give it an [`aria_label`](Self::aria_label).
    pub fn icon_only(icon: &'static Icon) -> Toggle {
        let mut toggle = Toggle::new("");
        toggle.icon = Some(icon);
        toggle
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// Per-corner radii (top-left, top-right, bottom-right, bottom-left), for toggles joined in
    /// a group.
    pub fn corners(mut self, corners: [f32; 4]) -> Self {
        self.corners = Some(corners);
        self
    }

    /// Called with the state a press flipped the toggle to.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.acts.push(Box::new(move |el, pressed| el.on_press(move |s: &mut S| f(s, !pressed))));
        self
    }

    /// [`Self::on_toggle`] with the transaction: called with the new state and the `Tx`.
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.acts.push(Box::new(move |el, pressed| el.on_press_tx(move |s: &mut S, tx: &mut Tx| f(s, !pressed, tx))));
        self
    }

    /// Set by `ToggleGroup` for its items.
    pub(crate) fn group_class(mut self, class: &str) -> Self {
        self.group_class = merge_classes([self.group_class.as_str(), class]);
        self
    }

    pub fn classes(&self) -> String {
        let classes = merge_classes([BASE_CLASSES, self.variant.classes(), self.size.classes(), &self.group_class, &self.class]);
        with_state(&classes, if self.pressed { "on" } else { "off" })
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let text_color = style.resolved_text_color(theme);
        let hover_text = style.hover.foreground;
        let mut el = if style.flow == Flow::Column { col() } else { row() };
        el = style.apply(el, theme);
        if let Some(corners) = self.corners {
            el = el.corners(corners);
        }
        let a11y = self.a11y_label.clone().unwrap_or_else(|| self.label.clone());
        el = el
            .role("button")
            .label(a11y)
            .cursor(if self.disabled { Cursor::Default } else { Cursor::Pointer })
            .focusable(!self.disabled)
            .checked(self.pressed);
        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            el = el.focus_ring(width, 0.0, color);
        }
        // `transition-[color,box-shadow]`
        el = crate::motion::hover_transition(el.motion(crate::motion::TRANSITION));
        if hover_text.is_some() {
            el = el.hover_group();
        }
        if let Some(hover) = style.hover_background_over(theme.colors.background)
            && !self.disabled {
                el = el.hover(hover).press(hover);
            }
        if self.disabled {
            el = el.disabled(true).layer_opacity(style.disabled_opacity.unwrap_or(0.5));
        }
        if let Some(glyph) = self.icon {
            let mut icon_el = icon(glyph, style.icon_size.unwrap_or(16.0)).a11y_hidden().color(text_color);
            if let Some(hover) = hover_text {
                icon_el = icon_el.group_color(hover);
            }
            el = el.child(icon_el);
        }
        if !self.label.is_empty() {
            let mut label = text(self.label).key("label").font(style.text_style()).color(text_color).single_line().a11y_hidden();
            if let Some(hover) = hover_text {
                label = label.group_color(hover);
            }
            el = el.child(label);
        }
        if !self.disabled {
            for act in self.acts {
                el = act(el, self.pressed);
            }
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::Length;

    #[test]
    fn sizes_match_shadcn() {
        let theme = Theme::light();
        for (size, h, min, px) in [(Size::Default, 36.0, 36.0, 8.0), (Size::Sm, 32.0, 32.0, 6.0), (Size::Lg, 40.0, 40.0, 10.0)] {
            let s = Toggle::new("x").size(size).resolved_style(&theme);
            assert_eq!(s.height, Some(Length::Px(h)));
            assert_eq!(s.min_width, Some(Length::Px(min)));
            assert_eq!(s.padding[1], Some(px));
        }
    }

    #[test]
    fn pressed_takes_the_accent_fill_and_outline_has_a_border() {
        let theme = Theme::light();
        let on = Toggle::new("x").pressed(true).resolved_style(&theme);
        assert_eq!(on.background, Some(theme.colors.accent));
        let outline = Toggle::new("x").variant(Variant::Outline).resolved_style(&theme);
        assert_eq!(outline.border_width, Some(1.0));
        assert_eq!(outline.border_color, Some(theme.colors.input));
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Toggle::new("Bold").pressed(true).on_toggle(|_: &mut (), _| {}).build(&theme);
        }
    }
}
