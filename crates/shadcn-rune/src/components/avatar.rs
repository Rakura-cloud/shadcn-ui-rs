//! shadcn/ui `Avatar`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/avatar.tsx`.
//!
//! `AvatarImage` is not ported: Rune's image pipeline loads and decodes asynchronously and needs a
//! bounded, ratio-aware box, which is more than the display set needs. An avatar is the fallback
//! circle with initials, or an app's own child.

use rune::{El, col, el, text};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's `Avatar` class string, character for character.
pub const AVATAR_CLASSES: &str = r#"group/avatar relative flex size-8 shrink-0 overflow-hidden rounded-full select-none data-[size=lg]:size-10 data-[size=sm]:size-6"#;
/// The TSX file's `AvatarFallback` class string.
pub const FALLBACK_CLASSES: &str = r#"flex size-full items-center justify-center rounded-full bg-muted text-sm text-muted-foreground group-data-[size=sm]/avatar:text-xs"#;

/// `size` in the TSX file. The web writes the pixel sizes as `data-[size=…]` variants.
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

    /// `data-[size=…]:size-*` as a plain class, merged before the consumer's.
    pub const fn classes(self) -> &'static str {
        match self {
            Size::Default => "size-8",
            Size::Sm => "size-6",
            Size::Lg => "size-10",
        }
    }

    /// The avatar's side in points (`size-8`, `size-6`, `size-10`).
    pub const fn points(self) -> f32 {
        match self {
            Size::Default => 32.0,
            Size::Sm => 24.0,
            Size::Lg => 40.0,
        }
    }
}

/// A circular avatar box. Put an [`AvatarFallback`] or an app child inside.
pub struct Avatar {
    size: Size,
    class: String,
    children: Vec<El>,
}

impl Avatar {
    pub fn new() -> Avatar {
        Avatar { size: Size::Default, class: String::new(), children: Vec::new() }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn classes(&self) -> String {
        merge_classes([AVATAR_CLASSES, self.size.classes(), &self.class])
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&self.classes(), theme);
        let mut el = el().clip_rounded(style.radius.unwrap_or(9999.0));
        el = style.apply(el, theme);
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

/// The initials circle shown when no image is ready.
pub struct AvatarFallback {
    size: Size,
    initials: Option<String>,
    class: String,
    children: Vec<El>,
}

impl AvatarFallback {
    pub fn new(initials: impl Into<String>) -> AvatarFallback {
        AvatarFallback { size: Size::Default, initials: Some(initials.into()), class: String::new(), children: Vec::new() }
    }

    /// A fallback with no initials of its own, only children.
    pub fn empty() -> AvatarFallback {
        AvatarFallback { size: Size::Default, initials: None, class: String::new(), children: Vec::new() }
    }

    /// The size of the `Avatar` it sits in: `group-data-[size=sm]/avatar:text-xs`.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn initials(mut self, initials: impl Into<String>) -> Self {
        self.initials = Some(initials.into());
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let small = if self.size == Size::Sm { "text-xs" } else { "" };
        let style = Style::parse(&merge_classes([FALLBACK_CLASSES, small, &self.class]), theme);
        let color = style.resolved_text_color(theme);
        let mut el = col().items_center().justify_center();
        el = style.apply(el, theme);
        if let Some(initials) = self.initials {
            el = el.child(
                text(initials).key("fallback").font(style.text_style()).color(color).single_line(),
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

    #[test]
    fn base_string_is_the_tsx_string() {
        assert!(AVATAR_CLASSES.starts_with("group/avatar relative flex size-8 shrink-0 overflow-hidden rounded-full"));
        assert!(AVATAR_CLASSES.ends_with("data-[size=sm]:size-6"));
        assert!(FALLBACK_CLASSES.contains("bg-muted text-sm text-muted-foreground"));
    }

    #[test]
    fn sizes_are_32_24_and_40() {
        assert_eq!(Size::Default.points(), 32.0);
        assert_eq!(Size::Sm.points(), 24.0);
        assert_eq!(Size::Lg.points(), 40.0);
    }

    #[test]
    fn fallback_metrics_match_shadcn() {
        let theme = Theme::light();
        let s = Style::parse(&merge_classes([FALLBACK_CLASSES, ""]), &theme);
        assert_eq!(s.width, Some(crate::tw::Length::Full));
        assert_eq!(s.height, Some(crate::tw::Length::Full));
        assert_eq!(s.radius, Some(9999.0));
        assert_eq!(s.background, Some(theme.colors.muted));
        assert_eq!(s.text_color, Some(theme.colors.muted_foreground));
        assert_eq!(s.font_size, Some(14.0));
    }

    #[test]
    fn builds_every_size_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for size in Size::ALL {
                let _ = Avatar::new()
                    .size(size)
                    .child(AvatarFallback::new("JD").build(&theme))
                    .build(&theme);
            }
        }
    }
}
