//! shadcn/ui `Progress`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/progress.tsx`.
//!
//! The web indicator is a full-width bar translated left by the remaining percentage; Rune has no
//! relative transform on a layout box, so the indicator takes the value's fraction of the track
//! instead. The width change lands on Rune's layout spring, which is what `transition-all` does on
//! the web.

use rune::{El, el};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX `ProgressPrimitive.Root` class string.
pub const TRACK_CLASSES: &str = "relative h-2 w-full overflow-hidden rounded-full bg-primary/20";
/// The TSX `ProgressPrimitive.Indicator` class string.
pub const INDICATOR_CLASSES: &str = "h-full w-full flex-1 bg-primary transition-all";

/// A progress bar. `value` is 0–100; it is clamped.
pub struct Progress {
    value: f32,
    class: String,
}

impl Progress {
    pub fn new() -> Progress {
        Progress { value: 0.0, class: String::new() }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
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

    pub fn classes(&self) -> String {
        merge_classes([TRACK_CLASSES, &self.class])
    }

    /// The indicator's width as a fraction of the track.
    pub fn fraction(&self) -> f32 {
        (self.value.clamp(0.0, 100.0) / 100.0).clamp(0.0, 1.0)
    }

    pub fn build(self, theme: &Theme) -> El {
        let track_style = Style::parse(&self.classes(), theme);
        let indicator_style = Style::parse(INDICATOR_CLASSES, theme);
        let radius = track_style.radius.unwrap_or(9999.0);
        let track_color = track_style.background.unwrap_or_else(|| theme.colors.primary.alpha(0.2));
        let indicator_color = indicator_style.background.unwrap_or(theme.colors.primary);

        // `transition-all`: the width follows the value over 150 ms.
        let indicator = el().h_full().w_frac(self.fraction()).fill(indicator_color).motion(crate::motion::TRANSITION);
        let mut track = el().clip_rounded(radius);
        track = track_style.apply(track, theme);
        track = track.fill(track_color);
        track.child(indicator)
    }
}

impl Default for Progress {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_metrics_match_shadcn() {
        let theme = Theme::light();
        let s = Style::parse(&Progress::new().classes(), &theme);
        assert_eq!(s.height, Some(crate::tw::Length::Px(8.0)));
        assert_eq!(s.width, Some(crate::tw::Length::Full));
        assert_eq!(s.radius, Some(9999.0));
        assert_eq!(s.background, Some(theme.colors.primary.alpha(0.2)));
    }

    #[test]
    fn fraction_is_clamped_to_the_track() {
        assert_eq!(Progress::new().fraction(), 0.0);
        assert_eq!(Progress::new().value(50.0).fraction(), 0.5);
        assert_eq!(Progress::new().value(100.0).fraction(), 1.0);
        assert_eq!(Progress::new().value(140.0).fraction(), 1.0);
        assert_eq!(Progress::new().value(-20.0).fraction(), 0.0);
    }

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Progress::new().value(35.0).build(&theme);
        }
    }
}
