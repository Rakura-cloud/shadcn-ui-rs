//! shadcn/ui `Badge`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/badge.tsx`.
//!
//! The class string is the TSX file's, in order (base, variant, consumer), so
//! [`merge_classes`] resolves overrides exactly as the web's `cn()` does. Layout uses Rune points
//! 1:1 with CSS pixels.

use rune::{El, Icon, col, icon, row, text};

use crate::theme::Theme;
use crate::tw::{Flow, Style, merge_classes};

/// The TSX file's `badgeVariants` base string, character for character.
pub const BASE_CLASSES: &str = r#"inline-flex w-fit shrink-0 items-center justify-center gap-1 overflow-hidden rounded-full border border-transparent px-2 py-0.5 text-xs font-medium whitespace-nowrap transition-[color,box-shadow] focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 [&>svg]:pointer-events-none [&>svg]:size-3"#;

/// `variants.variant` in the TSX file. The web also has `ghost` and `link`; this port covers the
/// four filled/outlined badges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl Variant {
    pub const ALL: [Variant; 6] =
        [Variant::Default, Variant::Secondary, Variant::Destructive, Variant::Outline, Variant::Ghost, Variant::Link];

    pub const fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Secondary => "secondary",
            Variant::Destructive => "destructive",
            Variant::Outline => "outline",
            Variant::Ghost => "ghost",
            Variant::Link => "link",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "bg-primary text-primary-foreground [a&]:hover:bg-primary/90",
            Variant::Secondary => "bg-secondary text-secondary-foreground [a&]:hover:bg-secondary/90",
            Variant::Destructive => {
                "bg-destructive text-white focus-visible:ring-destructive/20 dark:bg-destructive/60 dark:focus-visible:ring-destructive/40 [a&]:hover:bg-destructive/90"
            }
            Variant::Outline => {
                "border-border text-foreground [a&]:hover:bg-accent [a&]:hover:text-accent-foreground"
            }
            Variant::Ghost => "[a&]:hover:bg-accent [a&]:hover:text-accent-foreground",
            Variant::Link => "text-primary underline-offset-4 [a&]:hover:underline",
        }
    }
}

/// A shadcn Badge. Build it with [`Badge::build`].
pub struct Badge {
    label: String,
    variant: Variant,
    class: String,
    icon: Option<&'static Icon>,
    children: Vec<El>,
}

impl Badge {
    pub fn new(label: impl Into<String>) -> Badge {
        Badge { label: label.into(), variant: Variant::Default, class: String::new(), icon: None, children: Vec::new() }
    }

    /// Replace the visible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Consumer classes, applied after the variant so they win conflicts.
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

    /// A leading icon, painted in the badge's text colour at 12 pt (`[&>svg]:size-3`).
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Extra children after the label.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// The class string handed to the Tailwind subset: base + variant + consumer.
    pub fn classes(&self) -> String {
        merge_classes([BASE_CLASSES, self.variant.classes(), &self.class])
    }

    /// Parse the classes for `theme` without building the element.
    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let text_color = style.resolved_text_color(theme);
        let mut el = if style.flow == Flow::Column { col() } else { row() };
        el = style.apply(el, theme);
        el = el.role("status").label(self.label.clone());

        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            el = el.focus_ring(width, 0.0, color);
        }

        if let Some(glyph) = self.icon {
            el = el.child(icon(glyph, style.icon_size.unwrap_or(12.0)).a11y_hidden().color(text_color));
        }
        if !self.label.is_empty() {
            el = el.child(
                text(self.label)
                    .key("label")
                    .font(style.text_style())
                    .color(text_color)
                    .single_line()
                    .a11y_hidden(),
            );
        }
        for child in self.children {
            el = el.child(child);
        }
        el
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
        assert!(BASE_CLASSES.starts_with("inline-flex w-fit shrink-0 items-center justify-center gap-1"));
        assert!(BASE_CLASSES.ends_with("[&>svg]:size-3"));
    }

    #[test]
    fn default_metrics_match_shadcn() {
        let theme = light();
        let s = Badge::new("Badge").resolved_style(&theme);
        assert_eq!(s.display, crate::tw::Display::InlineFlex);
        assert_eq!(s.width, None, "w-fit is content width");
        assert_eq!(s.padding[1], Some(8.0));
        assert_eq!(s.padding[0], Some(2.0));
        assert_eq!(s.gap, Some(4.0));
        assert_eq!(s.radius, Some(9999.0));
        assert_eq!(s.border_width, Some(1.0));
        assert_eq!(s.background, Some(theme.colors.primary));
        assert_eq!(s.text_color, Some(theme.colors.primary_foreground));
        assert_eq!(s.font_size, Some(12.0));
        assert_eq!(s.font_weight, Some(500.0));
        assert_eq!(s.focus.ring_width, Some(3.0));
    }

    #[test]
    fn outline_swaps_the_border_and_foreground() {
        let theme = light();
        let s = Badge::new("Badge").variant(Variant::Outline).resolved_style(&theme);
        assert_eq!(s.border_color, Some(theme.colors.border));
        assert_eq!(s.background, None);
        assert_eq!(s.text_color, Some(theme.colors.foreground));
    }

    #[test]
    fn every_variant_builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in Variant::ALL {
                let _ = Badge::new("Badge").variant(variant).build(&theme);
            }
        }
    }

    #[test]
    fn dark_destructive_uses_the_dark_tokens() {
        let theme = Theme::dark();
        let s = Badge::new("Badge").variant(Variant::Destructive).resolved_style(&theme);
        assert_eq!(s.background, Some(theme.colors.destructive.alpha(0.6)));
        assert_eq!(s.focus.ring_color, Some(theme.colors.destructive.alpha(0.4)));
    }
}
