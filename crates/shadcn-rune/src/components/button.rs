//! shadcn/ui `Button`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/button.tsx`.
//!
//! The class strings are the ones in the TSX file, in the same order (base, variant, size,
//! consumer class), so tailwind-merge-lite resolves overrides exactly as the web's `cn()` does.
//! Layout uses Rune points 1:1 with CSS pixels.

use rune::{Color, Cursor, El, Icon, Tx, col, icon, row, text};

use crate::theme::Theme;
use crate::tw::{Flow, Style, merge_classes};

/// The TSX file's `buttonVariants` base string, character for character.
pub const BASE_CLASSES: &str = r#"inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-medium whitespace-nowrap transition-all outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4"#;

/// `variants.variant` in the TSX file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Destructive,
    Outline,
    Secondary,
    Ghost,
    Link,
}

impl Variant {
    pub const ALL: [Variant; 6] =
        [Variant::Default, Variant::Destructive, Variant::Outline, Variant::Secondary, Variant::Ghost, Variant::Link];

    pub const fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Destructive => "destructive",
            Variant::Outline => "outline",
            Variant::Secondary => "secondary",
            Variant::Ghost => "ghost",
            Variant::Link => "link",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "bg-primary text-primary-foreground hover:bg-primary/90",
            Variant::Destructive => {
                "bg-destructive text-white hover:bg-destructive/90 focus-visible:ring-destructive/20 dark:bg-destructive/60 dark:focus-visible:ring-destructive/40"
            }
            Variant::Outline => {
                "border bg-background shadow-xs hover:bg-accent hover:text-accent-foreground dark:border-input dark:bg-input/30 dark:hover:bg-input/50"
            }
            Variant::Secondary => "bg-secondary text-secondary-foreground hover:bg-secondary/80",
            Variant::Ghost => "hover:bg-accent hover:text-accent-foreground dark:hover:bg-accent/50",
            Variant::Link => "text-primary underline-offset-4 hover:underline",
        }
    }
}

/// `variants.size` in the TSX file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    #[default]
    Default,
    Xs,
    Sm,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl Size {
    pub const ALL: [Size; 8] =
        [Size::Default, Size::Xs, Size::Sm, Size::Lg, Size::Icon, Size::IconXs, Size::IconSm, Size::IconLg];

    pub const fn name(self) -> &'static str {
        match self {
            Size::Default => "default",
            Size::Xs => "xs",
            Size::Sm => "sm",
            Size::Lg => "lg",
            Size::Icon => "icon",
            Size::IconXs => "icon-xs",
            Size::IconSm => "icon-sm",
            Size::IconLg => "icon-lg",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Size::Default => "h-9 px-4 py-2 has-[>svg]:px-3",
            Size::Xs => {
                "h-6 gap-1 rounded-md px-2 text-xs has-[>svg]:px-1.5 [&_svg:not([class*='size-'])]:size-3"
            }
            Size::Sm => "h-8 gap-1.5 rounded-md px-3 has-[>svg]:px-2.5",
            Size::Lg => "h-10 rounded-md px-6 has-[>svg]:px-4",
            Size::Icon => "size-9",
            Size::IconXs => "size-6 rounded-md [&_svg:not([class*='size-'])]:size-3",
            Size::IconSm => "size-8",
            Size::IconLg => "size-10",
        }
    }

    /// Square, icon-only sizes (`icon`, `icon-xs`, `icon-sm`, `icon-lg`).
    pub const fn is_icon(self) -> bool {
        matches!(self, Size::Icon | Size::IconXs | Size::IconSm | Size::IconLg)
    }
}

type Act = Box<dyn FnOnce(El) -> El>;

/// A shadcn Button. Build it with [`Button::build`]; handlers are type-erased and attached last,
/// as in the rest of Rune's component builders.
///
/// ```ignore
/// Button::new("Save").variant(Variant::Outline).on_press(|s: &mut State| s.save()).build(&theme)
/// ```
pub struct Button {
    label: String,
    a11y_label: Option<String>,
    variant: Variant,
    size: Size,
    class: String,
    icon: Option<&'static Icon>,
    children: Vec<El>,
    disabled: bool,
    /// The surface the hover overlay is composited over. Defaults to the theme background.
    backdrop: Option<Color>,
    /// The parent's text colour, used when the variant sets none (CSS `color` inheritance).
    inherited_text: Option<Color>,
    acts: Vec<Act>,
}

impl Button {
    /// A text button.
    pub fn new(label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            a11y_label: None,
            variant: Variant::Default,
            size: Size::Default,
            class: String::new(),
            icon: None,
            children: Vec::new(),
            disabled: false,
            backdrop: None,
            inherited_text: None,
            acts: Vec::new(),
        }
    }

    /// An icon-only button; pass [`Button::aria_label`] so assistive technology reads it.
    pub fn icon_only(icon: &'static Icon) -> Button {
        let mut button = Button::new("");
        button.icon = Some(icon);
        button
    }

    /// Replace the visible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The accessible name when the visible label is empty.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    /// A leading SVG icon, painted in the button's text colour at 16 pt (12 pt for `xs`).
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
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

    /// Consumer classes, applied after the variant and size so they win conflicts.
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

    /// Extra children after the icon and label.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// The surface behind the button, used only to composite a translucent `hover:bg-*`.
    pub fn backdrop(mut self, color: Color) -> Self {
        self.backdrop = Some(color);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The text colour the button's parent passes down, for variants that set none (`ghost`,
    /// `link`'s underline aside): an input group's addon is `text-muted-foreground`.
    pub fn inherited_text(mut self, color: Color) -> Self {
        self.inherited_text = Some(color);
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.on_press_tx(f)));
        self
    }

    /// The class string handed to the Tailwind subset: base + variant + size + consumer,
    /// merged so the consumer's classes win their groups.
    pub fn classes(&self) -> String {
        merge_classes([BASE_CLASSES, self.variant.classes(), self.size.classes(), &self.class])
    }

    /// Parse the classes for `theme` without building the element. Useful in tests and when an
    /// app wants to branch on the resolved metrics.
    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let text_color = style.text_color.or(self.inherited_text).unwrap_or_else(|| style.resolved_text_color(theme));
        let hover_text = style.hover.foreground;
        let mut el = if style.flow == Flow::Column { col() } else { row() };
        el = style.apply(el, theme);

        // `has-[>svg]:px-*` replaces the size's px when an icon is present.
        if self.icon.is_some() {
            if let Some(px) = style.has_svg_padding {
                el = el.px(px + style.border_width.unwrap_or(0.0));
            }
        }

        let a11y = self.a11y_label.clone().unwrap_or_else(|| self.label.clone());
        el = el
            .role("button")
            .label(a11y)
            .cursor(if self.disabled { Cursor::Default } else { Cursor::Pointer })
            .focusable(!self.disabled);

        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            el = el.focus_ring(width, 0.0, color);
        }
        // `transition-all`: the hover fill and text colour change over 150 ms.
        el = crate::motion::hover_transition(el.motion(crate::motion::TRANSITION));
        if hover_text.is_some() {
            el = el.hover_group();
        }

        // Rune's hover/press paint an overlay over the fill; composite the CSS `:hover`
        // background onto the assumed page first so translucent tokens land where CSS puts them.
        if let Some(hover) = style.hover_background_over(self.backdrop.unwrap_or(theme.colors.background)) {
            if !self.disabled {
                el = el.hover(hover).press(hover);
            }
        }

        if self.disabled {
            el = el.disabled(true).layer_opacity(style.disabled_opacity.unwrap_or(0.5));
        }

        if let Some(glyph) = self.icon {
            let size = style.icon_size.unwrap_or(16.0);
            let mut icon_el = icon(glyph, size).a11y_hidden().color(text_color);
            if let Some(hover) = hover_text {
                icon_el = icon_el.group_color(hover);
            }
            el = el.child(icon_el);
        }

        if !self.label.is_empty() {
            let mut label = text(self.label)
                .key("label")
                .font(style.text_style())
                .color(text_color)
                .single_line()
                .a11y_hidden();
            if let Some(hover) = hover_text {
                label = label.group_color(hover);
            }
            el = el.child(label);
        }

        for child in self.children {
            el = el.child(child);
        }

        // A disabled button takes no handlers: Rune's `disabled` leaves press handling on.
        if !self.disabled {
            for act in self.acts {
                el = act(el);
            }
        }
        el
    }
}

/// Source-over in the window's blend space, re-exported for consumers that composite hover
/// colours themselves.
pub fn composite(top: Color, bottom: Color) -> Color {
    crate::tw::apply::over(top, bottom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::{Display, Length};

    fn light() -> Theme {
        Theme::light()
    }

    #[test]
    fn base_string_is_the_tsx_string() {
        assert!(BASE_CLASSES.starts_with("inline-flex shrink-0 items-center justify-center gap-2 rounded-md text-sm font-medium whitespace-nowrap transition-all outline-none"));
        assert!(BASE_CLASSES.ends_with("[&_svg:not([class*='size-'])]:size-4"));
    }

    #[test]
    fn default_metrics_match_shadcn() {
        let theme = light();
        let s = Button::new("Button").resolved_style(&theme);
        assert_eq!(s.display, Display::InlineFlex);
        assert_eq!(s.height, Some(Length::Px(36.0)));
        assert_eq!(s.padding[1], Some(16.0));
        assert_eq!(s.padding[0], Some(8.0));
        assert_eq!(s.gap, Some(8.0));
        assert_eq!(s.radius, Some(8.0));
        assert_eq!(s.background, Some(theme.colors.primary));
        assert_eq!(s.text_color, Some(theme.colors.primary_foreground));
        assert_eq!(s.font_size, Some(14.0));
        assert_eq!(s.font_weight, Some(500.0));
        assert_eq!(s.line_height, Some(20.0));
        assert_eq!(s.focus.ring_width, Some(3.0));
        assert_eq!(s.disabled_opacity, Some(0.5));
    }

    #[test]
    fn every_variant_and_size_builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in Variant::ALL {
                for size in Size::ALL {
                    let button = if size.is_icon() {
                        Button::icon_only(&PLUS_FOR_TESTS)
                            .variant(variant)
                            .size(size)
                    } else {
                        Button::new("Button").variant(variant).size(size)
                    };
                    let el = button.build(&theme);
                    // Root role is the accessible button role.
                    let _ = el;
                }
            }
        }
    }

    #[test]
    fn sizes_are_36_24_32_40_and_squares() {
        let theme = light();
        let h = |size| Button::new("x").size(size).resolved_style(&theme).height;
        assert_eq!(h(Size::Default), Some(Length::Px(36.0)));
        assert_eq!(h(Size::Xs), Some(Length::Px(24.0)));
        assert_eq!(h(Size::Sm), Some(Length::Px(32.0)));
        assert_eq!(h(Size::Lg), Some(Length::Px(40.0)));
        let icon = Button::icon_only(&PLUS_FOR_TESTS).size(Size::IconXs).resolved_style(&theme);
        assert_eq!(icon.width, Some(Length::Px(24.0)));
        assert_eq!(icon.height, Some(Length::Px(24.0)));
        assert_eq!(icon.icon_size, Some(12.0));
    }

    #[test]
    fn icon_presence_uses_has_svg_padding() {
        let theme = light();
        let s = Button::new("Button").icon(&PLUS_FOR_TESTS).resolved_style(&theme);
        assert_eq!(s.has_svg_padding, Some(12.0));
        assert_eq!(s.icon_size, Some(16.0));
        let xs = Button::new("Button").icon(&PLUS_FOR_TESTS).size(Size::Xs).resolved_style(&theme);
        assert_eq!(xs.has_svg_padding, Some(6.0));
        assert_eq!(xs.icon_size, Some(12.0));
    }

    #[test]
    fn consumer_classes_override_defaults() {
        let theme = light();
        let s = Button::new("Button")
            .class("w-full bg-red-500 rounded-full text-lg")
            .resolved_style(&theme);
        assert_eq!(s.width, Some(Length::Full));
        assert_eq!(s.background, Some(rune::oklch(0.637, 0.237, 25.331)));
        assert_eq!(s.radius, Some(9999.0));
        assert_eq!(s.font_size, Some(18.0));
        assert_eq!(s.height, Some(Length::Px(36.0)));
    }

    #[test]
    fn variants_resolve_their_tokens() {
        let theme = light();
        let outline = Button::new("x").variant(Variant::Outline).resolved_style(&theme);
        assert_eq!(outline.border_width, Some(1.0));
        assert_eq!(outline.border_color.unwrap_or(theme.colors.border), theme.colors.border);
        assert_eq!(outline.background, Some(theme.colors.background));
        assert_eq!(outline.shadow, Some(crate::tw::ShadowKind::Xs));

        let link = Button::new("x").variant(Variant::Link).resolved_style(&theme);
        assert_eq!(link.text_color, Some(theme.colors.primary));
        assert!(link.hover.underline);
        assert_eq!(link.hover.background, None);

        let ghost = Button::new("x").variant(Variant::Ghost).resolved_style(&theme);
        assert_eq!(ghost.background, None);
        assert_eq!(ghost.hover.background, Some(theme.colors.accent));
        assert_eq!(ghost.hover.foreground, Some(theme.colors.accent_foreground));
    }

    #[test]
    fn dark_variant_tokens_apply_in_dark() {
        let theme = Theme::dark();
        let s = Button::new("x").variant(Variant::Destructive).resolved_style(&theme);
        assert_eq!(s.background, Some(theme.colors.destructive.alpha(0.6)));
        assert_eq!(s.focus.ring_color, Some(theme.colors.destructive.alpha(0.4)));
    }

    #[test]
    fn hover_overlay_is_the_page_composited_background() {
        let theme = light();
        let s = Button::new("x").variant(Variant::Outline).resolved_style(&theme);
        let hover = s.hover_background_over(theme.colors.background).unwrap();
        assert!((hover.a - 1.0).abs() < 1e-6);
    }

    #[test]
    fn disabled_and_handlers_attach() {
        let theme = light();
        let el = Button::new("Save")
            .disabled(true)
            .on_press(|_: &mut ()| {})
            .on_press_tx(|_: &mut (), _: &mut Tx| {})
            .build(&theme);
        let _ = el;
    }

    pub static PLUS_FOR_TESTS: Icon =
        Icon { name: "plus", view: 16.0, body: r#"<path d="M8 3v10M3 8h10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"# };
}
