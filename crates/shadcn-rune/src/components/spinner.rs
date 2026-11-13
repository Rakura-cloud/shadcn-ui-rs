//! shadcn/ui `Spinner`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/spinner.tsx`.
//!
//! `animate-spin` is Tailwind's linear one-second turn; Rune's rotation loop does the same and
//! only requests frames while the spinner is on screen. Under the OS's reduced-motion setting
//! Rune holds it still, where the CSS keeps spinning.

use rune::{El, LoopSpec, icon};

use crate::icons::LOADER_CIRCLE;
use crate::theme::Theme;
use crate::tw::{Length, Style, merge_classes};

/// The TSX file's class string.
pub const BASE_CLASSES: &str = "size-4 animate-spin";

pub struct Spinner {
    class: String,
}

impl Spinner {
    pub fn new() -> Spinner {
        Spinner { class: String::new() }
    }

    /// Consumer classes: `size-6`, `text-muted-foreground`.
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

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&merge_classes([BASE_CLASSES, &self.class]), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let size = match style.width {
            Some(Length::Px(px)) => px,
            _ => 16.0,
        };
        icon(&LOADER_CIRCLE, size)
            .color(style.resolved_text_color(theme))
            .role("status")
            .label("Loading")
            .looping(LoopSpec::rotation(1.0))
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_comes_from_the_classes() {
        let theme = Theme::light();
        assert_eq!(Spinner::new().resolved_style(&theme).width, Some(Length::Px(16.0)));
        assert_eq!(Spinner::new().class("size-6").resolved_style(&theme).width, Some(Length::Px(24.0)));
        let _ = Spinner::new().build(&theme);
    }
}
