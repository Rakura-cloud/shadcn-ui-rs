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

/// Tailwind v4's `pulse`: `2s cubic-bezier(0.4, 0, 0.6, 1) infinite` over `50% { opacity: .5 }`. The timing
/// function runs between keyframes, so each half is that curve (a Cycle interpolates its stops linearly,
/// hence 12 per half) and the 2 s loop is 1 → 0.5 → 1.
const PULSE: Cycle = Cycle {
    period: 2.0,
    phase: 0.0,
    stops: &[
        (0.0000, 1.0000),
        (0.0417, 0.9926),
        (0.0833, 0.9701),
        (0.1250, 0.9323),
        (0.1667, 0.8808),
        (0.2083, 0.8184),
        (0.2500, 0.7500),
        (0.2917, 0.6816),
        (0.3333, 0.6192),
        (0.3750, 0.5677),
        (0.4167, 0.5299),
        (0.4583, 0.5074),
        (0.5000, 0.5000),
        (0.5417, 0.5074),
        (0.5833, 0.5299),
        (0.6250, 0.5677),
        (0.6667, 0.6192),
        (0.7083, 0.6816),
        (0.7500, 0.7500),
        (0.7917, 0.8184),
        (0.8333, 0.8808),
        (0.8750, 0.9323),
        (0.9167, 0.9701),
        (0.9583, 0.9926),
        (1.0000, 1.0000),
    ],
    still: 1.0,
    fps: 60.0,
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
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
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
