# Pagination

Port of the shadcn/ui [Pagination](https://ui.shadcn.com/docs/components/pagination) component. Source: [`pagination.rs`](../../crates/shadcn-rune/src/components/pagination.rs).

## Import

```rust
use shadcn_rune::components::{Pagination, PaginationContent, PaginationItem, pagination_ellipsis, pagination_link, pagination_next, pagination_previous};
```

## Notes

`PaginationLink` is a `Button` (ghost, or outline when active), as in the TSX, so the links
are functions returning the builder: give them `on_press` and `build`.

## API

### Functions

| Function | Description |
|---|---|
| `pagination_link(label: impl Into<String>, active: bool) -> Button` | A page number: `outline` when active, `ghost` otherwise, at `icon` size. |
| `pagination_previous() -> Button` | "Previous": a left chevron before the label. |
| `pagination_next(theme: &Theme) -> Button` | "Next": the label, then a right chevron (an icon child, which Button lays out last). |
| `pagination_ellipsis(theme: &Theme) -> El` | `PaginationEllipsis`: a `size-9` box with a 16 pt "more" glyph. |
