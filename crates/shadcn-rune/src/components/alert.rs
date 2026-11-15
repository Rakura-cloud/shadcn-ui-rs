//! shadcn/ui `Alert`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/alert.tsx`.
//!
//! The web alert is a two-column CSS grid: an icon column (0 wide without an icon, 16 pt with one)
//! and the title/description column. This port uses a row for the icon case and a column without,
//! with the same 12 pt icon gap. The destructive variant's description colour comes from a `*:`
//! selector on the web; here [`AlertDescription::color`] sets it.

use rune::{Color, El, Icon, col, icon, row, text};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's `alertVariants` base string, character for character.
pub const BASE_CLASSES: &str = r#"relative grid w-full grid-cols-[0_1fr] items-start gap-y-0.5 rounded-lg border px-4 py-3 text-sm has-[>svg]:grid-cols-[calc(var(--spacing)*4)_1fr] has-[>svg]:gap-x-3 [&>svg]:size-4 [&>svg]:translate-y-0.5 [&>svg]:text-current"#;
/// `AlertTitle`'s class string.
pub const TITLE_CLASSES: &str = "col-start-2 line-clamp-1 min-h-4 font-medium tracking-tight";
/// `AlertDescription`'s class string.
pub const DESCRIPTION_CLASSES: &str =
    "col-start-2 grid justify-items-start gap-1 text-sm text-muted-foreground [&_p]:leading-relaxed";

/// `variants.variant` in the TSX file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Destructive,
}

impl Variant {
    pub const ALL: [Variant; 2] = [Variant::Default, Variant::Destructive];

    pub const fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Destructive => "destructive",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "bg-card text-card-foreground",
            Variant::Destructive => {
                "bg-card text-destructive *:data-[slot=alert-description]:text-destructive/90 [&>svg]:text-current"
            }
        }
    }
}

/// A shadcn Alert. Add [`AlertTitle`] and [`AlertDescription`] children, optionally with a leading
/// icon.
pub struct Alert {
    variant: Variant,
    class: String,
    icon: Option<&'static Icon>,
    children: Vec<El>,
}

impl Alert {
    pub fn new() -> Alert {
        Alert { variant: Variant::Default, class: String::new(), icon: None, children: Vec::new() }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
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

    /// A leading 16 pt icon, painted in the alert's text colour.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn classes(&self) -> String {
        merge_classes([BASE_CLASSES, self.variant.classes(), &self.class])
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let text_color = style.resolved_text_color(theme);
        let mut content = col().gap(2.0).items_start();
        for child in self.children {
            content = content.child(child);
        }
        let mut el = if let Some(glyph) = self.icon {
            let icon_el = icon(glyph, style.icon_size.unwrap_or(16.0)).a11y_hidden().color(text_color).mt(2.0);
            row().items_start().gap(12.0).child(icon_el).child(content.grow(1.0).min_w(0.0))
        } else {
            content
        };
        el = style.apply(el, theme);
        el.role("alert")
    }
}

impl Default for Alert {
    fn default() -> Self {
        Self::new()
    }
}

/// The alert's title: one clamped line, medium weight, tight tracking.
pub struct AlertTitle {
    label: String,
    class: String,
    color: Option<Color>,
}

impl AlertTitle {
    pub fn new(label: impl Into<String>) -> AlertTitle {
        AlertTitle { label: label.into(), class: String::new(), color: None }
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

    /// The title colour. Defaults to the theme foreground; the destructive alert passes
    /// `theme.colors.destructive`.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        // `text-sm` is inherited from the Alert root.
        let style = Style::parse(&merge_classes(["text-sm", TITLE_CLASSES, &self.class]), theme);
        let color = self.color.unwrap_or_else(|| style.resolved_text_color(theme));
        let mut el =
            text(self.label).key("title").font(style.text_style()).color(color).single_line();
        el = style.apply(el, theme);
        el
    }
}

/// The alert's description: 14 pt muted text, wrapping.
pub struct AlertDescription {
    label: Option<String>,
    class: String,
    color: Option<Color>,
    children: Vec<El>,
}

impl AlertDescription {
    pub fn new(label: impl Into<String>) -> AlertDescription {
        AlertDescription { label: Some(label.into()), class: String::new(), color: None, children: Vec::new() }
    }

    pub fn empty() -> AlertDescription {
        AlertDescription { label: None, class: String::new(), color: None, children: Vec::new() }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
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

    /// The description colour. Defaults to `muted-foreground`; the destructive alert passes
    /// `theme.colors.destructive` at 90%.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([DESCRIPTION_CLASSES, &self.class]), theme);
        let color = self.color.unwrap_or_else(|| style.resolved_text_color(theme));
        let mut el = col().gap(4.0).items_start();
        if let Some(label) = self.label {
            el = el.child(text(label).key("description").font(style.text_style()).color(color).wrap().w_full());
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
        assert!(BASE_CLASSES.starts_with("relative grid w-full grid-cols-[0_1fr] items-start gap-y-0.5"));
        assert!(BASE_CLASSES.ends_with("[&>svg]:text-current"));
    }

    #[test]
    fn alert_metrics_match_shadcn() {
        let theme = light();
        let s = Alert::new().resolved_style(&theme);
        assert_eq!(s.width, Some(crate::tw::Length::Full));
        assert_eq!(s.radius, Some(10.0));
        assert_eq!(s.border_width, Some(1.0));
        assert_eq!(s.padding[1], Some(16.0));
        assert_eq!(s.padding[0], Some(12.0));
        assert_eq!(s.background, Some(theme.colors.card));
        assert_eq!(s.text_color, Some(theme.colors.card_foreground));
        assert_eq!(s.font_size, Some(14.0));
    }

    #[test]
    fn destructive_paints_the_text_and_keeps_the_card_fill() {
        let theme = light();
        let s = Alert::new().variant(Variant::Destructive).resolved_style(&theme);
        assert_eq!(s.background, Some(theme.colors.card));
        assert_eq!(s.text_color, Some(theme.colors.destructive));
    }

    #[test]
    fn title_is_medium_and_clamped_to_one_line() {
        let theme = light();
        let style = Style::parse(&merge_classes(["text-sm", TITLE_CLASSES]), &theme);
        let t = style.text_style();
        assert_eq!((t.size, t.weight, t.line_height), (14.0, 500.0, 20.0));
        assert_eq!(style.min_height, Some(crate::tw::Length::Px(16.0)));
        assert_eq!(style.tracking, Some(-0.025));
        let _ = AlertTitle::new("Title").build(&theme);
    }

    #[test]
    fn description_is_muted() {
        let theme = light();
        let style = Style::parse(&merge_classes([DESCRIPTION_CLASSES, ""]), &theme);
        assert_eq!(style.font_size, Some(14.0));
        assert_eq!(style.text_color, Some(theme.colors.muted_foreground));
        let _ = AlertDescription::new("Description").build(&theme);
    }

    #[test]
    fn every_variant_builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in Variant::ALL {
                let _ = Alert::new()
                    .variant(variant)
                    .child(AlertTitle::new("Title").build(&theme))
                    .child(AlertDescription::new("Description").build(&theme))
                    .build(&theme);
            }
        }
    }
}
