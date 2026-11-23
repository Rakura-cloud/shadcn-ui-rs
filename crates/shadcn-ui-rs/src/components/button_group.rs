//! shadcn/ui `ButtonGroup`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/button-group.tsx`.
//!
//! Children are built elements (buttons, [`ButtonGroupText`], separators). The group squares the
//! corners the neighbours share, as `[&>*:not(:first-child)]:rounded-l-none` does, and, with
//! `overlap_borders` (the default, for outline buttons), lets each button overlap the previous by
//! its 1 pt border where the TSX drops it with `border-l-0`. Turn that off for borderless buttons.

use rune::{El, col, row};

use super::part::part;
use crate::theme::Theme;

part!(
    /// `ButtonGroupText`: a bordered label cell that sits in a group like a button.
    line ButtonGroupText,
    "flex items-center gap-2 rounded-md border bg-muted px-4 text-sm font-medium shadow-xs [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4"
);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// `ButtonGroupSeparator`: a 1 pt rule in the input colour, stretching the group's cross axis.
pub fn button_group_separator(theme: &Theme, orientation: Orientation) -> El {
    match orientation {
        Orientation::Horizontal => rune::el().w(1.0).fill(theme.colors.input),
        Orientation::Vertical => rune::el().h(1.0).fill(theme.colors.input),
    }
}

pub struct ButtonGroup {
    orientation: Orientation,
    overlap: bool,
    children: Vec<El>,
}

impl ButtonGroup {
    pub fn new() -> ButtonGroup {
        ButtonGroup { orientation: Orientation::Horizontal, overlap: true, children: Vec::new() }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn overlap_borders(mut self, overlap: bool) -> Self {
        self.overlap = overlap;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let radius = theme.radius_md();
        let vertical = self.orientation == Orientation::Vertical;
        let mut group = if vertical { col() } else { row() }.items_stretch();
        let last = self.children.len().saturating_sub(1);
        for (i, child) in self.children.into_iter().enumerate() {
            let (first, end) = (i == 0, i == last);
            // top-left, top-right, bottom-right, bottom-left.
            let corners = if vertical {
                let (top, bottom) = (if first { radius } else { 0.0 }, if end { radius } else { 0.0 });
                [top, top, bottom, bottom]
            } else {
                let (left, right) = (if first { radius } else { 0.0 }, if end { radius } else { 0.0 });
                [left, right, right, left]
            };
            let mut child = child.corners(corners);
            if self.overlap && !first {
                child = if vertical { child.mt(-1.0) } else { child.ml(-1.0) };
            }
            group = group.child(child);
        }
        group
    }
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Button, Variant};

    #[test]
    fn builds_a_group() {
        let theme = Theme::light();
        for orientation in [Orientation::Horizontal, Orientation::Vertical] {
            let _ = ButtonGroup::new()
                .orientation(orientation)
                .child(Button::new("A").variant(Variant::Outline).build(&theme))
                .child(ButtonGroupText::new("Mid").build(&theme))
                .child(button_group_separator(&theme, orientation))
                .child(Button::new("B").variant(Variant::Outline).build(&theme))
                .build(&theme);
        }
    }
}
