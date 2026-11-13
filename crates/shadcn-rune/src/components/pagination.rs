//! shadcn/ui `Pagination`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/pagination.tsx`.
//!
//! `PaginationLink` is a [`Button`] (ghost, or outline when active), as in the TSX, so the links
//! are functions returning the builder: give them `on_press` and `build`.

use rune::{El, col, icon};

use super::button::{Button, Size, Variant};
use super::part::part;
use crate::icons::{CHEVRON_LEFT, CHEVRON_RIGHT, ELLIPSIS};
use crate::theme::Theme;

part!(box Pagination, "mx-auto flex w-full justify-center");
part!(box PaginationContent, "flex flex-row items-center gap-1");
part!(box PaginationItem, "");

/// A page number: `outline` when active, `ghost` otherwise, at `icon` size.
pub fn pagination_link(label: impl Into<String>, active: bool) -> Button {
    Button::new(label).variant(if active { Variant::Outline } else { Variant::Ghost }).size(Size::Icon)
}

/// "Previous": a left chevron before the label.
pub fn pagination_previous() -> Button {
    Button::new("Previous").variant(Variant::Ghost).icon(&CHEVRON_LEFT).class("gap-1 px-2.5 sm:pl-2.5")
}

/// "Next": the label, then a right chevron (an icon child, which Button lays out last).
pub fn pagination_next(theme: &Theme) -> Button {
    Button::new("Next")
        .variant(Variant::Ghost)
        .class("gap-1 px-2.5 sm:pr-2.5")
        .child(icon(&CHEVRON_RIGHT, 16.0).a11y_hidden().color(theme.colors.foreground))
}

/// `PaginationEllipsis`: a `size-9` box with a 16 pt "more" glyph.
pub fn pagination_ellipsis(theme: &Theme) -> El {
    col().size(36.0, 36.0).items_center().justify_center().child(
        icon(&ELLIPSIS, 16.0).a11y_hidden().color(theme.colors.foreground),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_pager() {
        let theme = Theme::light();
        let content = PaginationContent::new()
            .child(PaginationItem::new().child(pagination_previous().build(&theme)).build(&theme))
            .child(PaginationItem::new().child(pagination_link("1", true).build(&theme)).build(&theme))
            .child(PaginationItem::new().child(pagination_ellipsis(&theme)).build(&theme))
            .child(PaginationItem::new().child(pagination_next(&theme).build(&theme)).build(&theme))
            .build(&theme);
        let _ = Pagination::new().child(content).build(&theme);
    }
}
