//! shadcn/ui `ToggleGroup`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/toggle-group.tsx`.
//!
//! The group gives every item its `variant` and `size` (the TSX's context) and, at `spacing` 0,
//! joins them: inner corners square, shadow off, and for `outline` the shared border drawn once
//! (an item overlaps its neighbour by the 1 pt border, as `border-l-0` leaves it). Which items are
//! on is the caller's state: pass each [`Toggle`] its `pressed`, and let `on_toggle` pick the
//! single or multiple rule.

use rune::{El, row};

use super::toggle::{Size, Toggle, Variant};
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX group's class string.
pub const GROUP_CLASSES: &str = "group/toggle-group flex w-fit items-center rounded-md";
/// What every item adds on top of the toggle.
pub const ITEM_CLASSES: &str = "w-auto min-w-0 shrink-0 px-3";

pub struct ToggleGroup {
    variant: Variant,
    size: Size,
    spacing: f32,
    class: String,
    items: Vec<Toggle>,
}

impl ToggleGroup {
    pub fn new() -> ToggleGroup {
        ToggleGroup { variant: Variant::Default, size: Size::Default, spacing: 0.0, class: String::new(), items: Vec::new() }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// The gap between items in `0.25rem` steps; `0` joins them.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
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

    pub fn item(mut self, item: Toggle) -> Self {
        self.items.push(item);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([GROUP_CLASSES, &self.class]), theme);
        let mut group = style.apply(row(), theme).gap(self.spacing * 4.0).focus_group();
        let radius = theme.radius_md();
        let joined = self.spacing == 0.0;
        let last = self.items.len().saturating_sub(1);
        for (i, item) in self.items.into_iter().enumerate() {
            let mut item = item.variant(self.variant).size(self.size).group_class(ITEM_CLASSES);
            if joined {
                let left = if i == 0 { radius } else { 0.0 };
                let right = if i == last { radius } else { 0.0 };
                item = item.corners([left, right, right, left]).group_class("shadow-none");
            }
            let mut el = item.build(theme);
            if joined && self.variant == Variant::Outline && i > 0 {
                el = el.ml(-1.0);
            }
            group = group.child(el);
        }
        group
    }
}

impl Default for ToggleGroup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_callers_item_class_wins_over_the_groups() {
        let classes = Toggle::new("A").class("px-1").group_class(ITEM_CLASSES).classes();
        assert!(classes.ends_with("px-1"), "{classes}");
    }

    #[test]
    fn builds_joined_and_spaced() {
        for theme in [Theme::light(), Theme::dark()] {
            for spacing in [0.0, 2.0] {
                let _ = ToggleGroup::new()
                    .variant(Variant::Outline)
                    .spacing(spacing)
                    .item(Toggle::new("A").pressed(true))
                    .item(Toggle::new("B"))
                    .item(Toggle::new("C"))
                    .build(&theme);
            }
        }
    }
}
