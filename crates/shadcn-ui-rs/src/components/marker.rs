//! shadcn/ui `Marker`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/marker.tsx`.
//!
//! `MarkerContent` is the marker's own text, `MarkerIcon` is [`Marker::icon`] or [`Marker::icon_child`], and
//! `<MarkerContent className="shimmer">` is [`Marker::shimmer`]. A marker with [`Marker::on_press`] is the
//! `asChild` link or button. Its text is not underlined, which on the web only an `<a>` is.

use rune::{Cursor, El, Icon, LiveRegion, icon, row, text};

use crate::motion;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's `markerVariants` base string.
pub const BASE_CLASSES: &str = "group/marker relative flex min-h-4 w-full items-center gap-2 text-left text-sm text-muted-foreground [&_svg:not([class*='size-'])]:size-4 [a]:underline [a]:underline-offset-3 [a]:hover:text-foreground";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    /// The text between two rules.
    Separator,
    /// A rule under the marker.
    Border,
}

impl Variant {
    pub const ALL: [Variant; 3] = [Variant::Default, Variant::Separator, Variant::Border];

    pub const fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Separator => "separator",
            Variant::Border => "border",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "",
            Variant::Separator => {
                "before:mr-1 before:h-px before:min-w-0 before:flex-1 before:bg-border after:ml-1 after:h-px after:min-w-0 after:flex-1 after:bg-border"
            }
            // `border-b` is drawn in `build`: the subset has no one-sided borders.
            Variant::Border => "border-border pb-2",
        }
    }
}

/// An inline note in a conversation: a status, a date, a system message.
pub struct Marker {
    label: String,
    variant: Variant,
    class: String,
    icon: Option<&'static Icon>,
    icon_child: Option<El>,
    shimmer: bool,
    status: bool,
    press: Option<Box<dyn FnOnce(El) -> El>>,
}

impl Marker {
    pub fn new(label: impl Into<String>) -> Marker {
        Marker {
            label: label.into(),
            variant: Variant::Default,
            class: String::new(),
            icon: None,
            icon_child: None,
            shimmer: false,
            status: false,
            press: None,
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// `MarkerIcon` with a Lucide icon.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `MarkerIcon` with something else in it, such as a [`super::Spinner`].
    pub fn icon_child(mut self, icon: El) -> Self {
        self.icon_child = Some(icon);
        self
    }

    /// Sweeps a highlight over the text while something is going on.
    pub fn shimmer(mut self, shimmer: bool) -> Self {
        self.shimmer = shimmer;
        self
    }

    /// `role="status"`: a screen reader says the text when it changes.
    pub fn status(mut self, status: bool) -> Self {
        self.status = status;
        self
    }

    /// Makes the whole marker a button.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&merge_classes([BASE_CLASSES, self.variant.classes(), &self.class]), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let color = style.resolved_text_color(theme);
        let mut el = style.apply(row(), theme);
        // `before:h-px before:flex-1 before:bg-border before:mr-1`, and the same after the text.
        let rule = || rune::el().h(1.0).grow(1.0).fill(theme.colors.border);
        let separator = self.variant == Variant::Separator;
        if separator {
            el = el.child(rule().mr(4.0));
        }
        let pressable = self.press.is_some();
        if let Some(glyph) = self.icon {
            let mut glyph = icon(glyph, style.icon_size.unwrap_or(16.0)).a11y_hidden().color(color);
            if pressable {
                glyph = glyph.group_color(theme.colors.foreground);
            }
            el = el.child(glyph);
        }
        if let Some(child) = self.icon_child {
            el = el.child(child);
        }
        let leaf = |color| {
            let mut leaf = text(self.label.clone()).font(style.text_style()).color(color).wrap();
            if pressable {
                leaf = leaf.group_color(theme.colors.foreground);
            }
            leaf
        };
        let content = if self.shimmer { motion::shimmer(theme, color, leaf) } else { leaf(color) };
        // `min-w-0`, and `flex-none` between two rules.
        el = el.child(if separator {
            content.min_w(0.0)
        } else if self.shimmer {
            content.shrink()
        } else {
            // As wide as the row allows: at its own width a rounding error can push the last word down.
            content.shrink().grow(1.0)
        });
        if separator {
            el = el.child(rule().ml(4.0));
        }
        if self.variant == Variant::Border {
            // `border-b`: 1 pt under the padding.
            el = el.pb(style.padding[2].unwrap_or(0.0) + 1.0).border_sides([0.0, 0.0, 1.0, 0.0], theme.colors.border);
        }
        if self.status {
            el = el.role("status").label(self.label.clone()).live_region(LiveRegion::Polite);
        }
        if let Some(press) = self.press {
            el = press(el.role("button").label(self.label).focusable(true).cursor(Cursor::Pointer).hover_group())
                .focus_ring(3.0, 0.0, theme.colors.ring.alpha(0.5))
                .radius(4.0);
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let s = Marker::new("Today").variant(Variant::Border).resolved_style(&theme);
        assert_eq!((s.gap, s.padding[2], s.font_size, s.icon_size), (Some(8.0), Some(8.0), Some(14.0), Some(16.0)));
        assert_eq!(s.text_color, Some(theme.colors.muted_foreground));
    }

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in Variant::ALL {
                for shimmer in [false, true] {
                    let marker = Marker::new("Thinking").variant(variant).shimmer(shimmer).status(true).icon(&crate::icons::CHECK);
                    let _ = marker.on_press(|_: &mut ()| {}).build(&theme);
                }
            }
        }
    }
}
