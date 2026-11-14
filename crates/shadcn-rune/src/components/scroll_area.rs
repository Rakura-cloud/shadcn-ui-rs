//! shadcn/ui `ScrollArea`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/scroll-area.tsx`.
//!
//! The area is a clipped box (its classes) around a Rune scroll viewport whose scroll bar is drawn
//! in the TSX's look: a `bg-border` pill in a 10 pt gutter. Radix's default `type="hover"` is what
//! Rune's overlay bar does (it appears while scrolling or while the pointer is near the edge and
//! fades at rest). Gaps: vertical or horizontal, not both at once, and no `type="always"`.

use rune::{El, ScrollSpec, col};
use rune_kit::{ScrollBar, ScrollBarStyle};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const ROOT_CLASSES: &str = "relative";
/// The scroll bar's gutter and padding: `w-2.5 p-px` (`border-l border-l-transparent` is the clear 1 pt on the left).
const GUTTER: f32 = 10.0;
const THUMB_BORDER: f32 = 1.5;

pub struct ScrollArea {
    class: String,
    horizontal: bool,
    children: Vec<El>,
}

impl ScrollArea {
    pub fn new() -> ScrollArea {
        ScrollArea { class: String::new(), horizontal: false, children: Vec::new() }
    }

    /// Classes for the root, applied after its own (`h-72 w-48 rounded-md border`).
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// `<ScrollBar orientation="horizontal" />`: scroll sideways instead of down.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([ROOT_CLASSES, &self.class]), theme);
        let radius = style.radius.unwrap_or(0.0);
        let mut viewport = col().w_full().h_full().children(self.children);
        viewport = if self.horizontal { viewport.scroll_x() } else { viewport.scroll(ScrollSpec { stick_bottom: false }) };
        let mut bar = ScrollBarStyle::native(theme.colors.border, theme.colors.border).webkit_parts(GUTTER, THUMB_BORDER, 0.0).inside();
        if self.horizontal {
            bar = bar.horizontal();
        }
        let viewport = viewport.clip_rounded(radius).scroll_bar_styled(bar);
        style.apply(col(), theme).role("group").child(viewport)
    }
}

impl Default for ScrollArea {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_both_axes_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for horizontal in [false, true] {
                let _ = ScrollArea::new().class("h-72 w-48 rounded-md border").horizontal(horizontal).child(rune::el()).build(&theme);
            }
        }
    }
}
