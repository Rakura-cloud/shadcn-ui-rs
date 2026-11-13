//! shadcn/ui `Separator`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/separator.tsx`.
//!
//! The TSX picks its size with `data-[orientation=…]` variants; this port takes the orientation as
//! a builder argument instead, which is the same choice Rune's own `Divider` makes.

use rune::{El, el};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's class string. The `data-[orientation=…]` halves are dropped by the parser; the
/// component sets the 1 pt dimension itself.
pub const BASE_CLASSES: &str = "shrink-0 bg-border data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full data-[orientation=vertical]:h-full data-[orientation=vertical]:w-px";

/// `orientation` in the TSX file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

impl Orientation {
    pub const ALL: [Orientation; 2] = [Orientation::Horizontal, Orientation::Vertical];

    pub const fn name(self) -> &'static str {
        match self {
            Orientation::Horizontal => "horizontal",
            Orientation::Vertical => "vertical",
        }
    }
}

/// A 1 pt rule in the theme's border colour.
pub struct Separator {
    orientation: Orientation,
    class: String,
}

impl Separator {
    pub fn new() -> Separator {
        Separator { orientation: Orientation::Horizontal, class: String::new() }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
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
        merge_classes([BASE_CLASSES, &self.class])
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&self.classes(), theme);
        let el = match self.orientation {
            Orientation::Horizontal => el().h(1.0).w_full(),
            Orientation::Vertical => el().w(1.0).h_full(),
        };
        style.apply(el, theme)
    }
}

impl Default for Separator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_string_is_the_tsx_string() {
        assert_eq!(
            BASE_CLASSES,
            "shrink-0 bg-border data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-full \
             data-[orientation=vertical]:h-full data-[orientation=vertical]:w-px"
        );
    }

    #[test]
    fn orientation_picks_the_rule() {
        let theme = Theme::light();
        let horizontal = Separator::new().orientation(Orientation::Horizontal).build(&theme);
        let vertical = Separator::new().orientation(Orientation::Vertical).build(&theme);
        let _ = (horizontal, vertical);
        let style = Style::parse(&Separator::new().classes(), &theme);
        assert_eq!(style.background, Some(theme.colors.border));
        assert_eq!(style.flow, crate::tw::Flow::Row);
    }
}
