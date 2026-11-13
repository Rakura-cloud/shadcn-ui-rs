//! shadcn/ui `Skeleton`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/skeleton.tsx`.
//!
//! `animate-pulse` is Tailwind's 2 s opacity keyframes (1 → 0.5 → 1). The parser drops the class and
//! the component runs the same cycle through Rune's loop engine, which only requests frames while
//! the skeleton is visible.

use rune::{Cycle, El, LoopSpec, el};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's class string.
pub const BASE_CLASSES: &str = "animate-pulse rounded-md bg-accent";

/// Tailwind v4's `pulse`: opacity 1 at the ends, 0.5 halfway, over 2 s.
const PULSE: Cycle = Cycle {
    period: 2.0,
    phase: 0.0,
    stops: &[(0.0, 1.0), (0.5, 0.5), (1.0, 1.0)],
    still: 1.0,
    fps: 30.0,
};

/// A placeholder box in the theme's accent colour.
pub struct Skeleton {
    class: String,
}

impl Skeleton {
    pub fn new() -> Skeleton {
        Skeleton { class: String::new() }
    }

    /// Consumer classes; `w-*` and `h-*` size the box, as on the web.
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

    pub fn classes(&self) -> String {
        merge_classes([BASE_CLASSES, &self.class])
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&self.classes(), theme);
        let mut el = el();
        el = style.apply(el, theme);
        el.looping(LoopSpec::cycle(PULSE))
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_string_is_the_tsx_string() {
        assert_eq!(BASE_CLASSES, "animate-pulse rounded-md bg-accent");
    }

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let s = Style::parse(&Skeleton::new().classes(), &theme);
        assert_eq!(s.radius, Some(theme.radius_md()));
        assert_eq!(s.background, Some(theme.colors.accent));
        let sized = Style::parse(&Skeleton::new().class("h-5 w-1/2").classes(), &theme);
        assert_eq!(sized.height, Some(crate::tw::Length::Px(20.0)));
        assert_eq!(sized.width, Some(crate::tw::Length::Fraction(0.5)));
    }

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Skeleton::new().class("h-4 w-full").build(&theme);
        }
    }
}
