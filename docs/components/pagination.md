# Pagination

Pagination with page navigation, next and previous links.

Rust port of the shadcn/ui Pagination. Source: [`pagination.rs`](../../crates/shadcn-rune/src/components/pagination.rs).

![Pagination](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::{
    Pagination, PaginationContent, PaginationItem, pagination_ellipsis, pagination_link, pagination_next, pagination_previous,
};

let item = |content| PaginationItem::new().child(content).build(theme);
Pagination::new()
    .child(
        PaginationContent::new()
            .child(item(pagination_previous().on_press(|s: &mut State| s.index = 1).build(theme)))
            .child(item(pagination_link("1", state.index <= 1).on_press(|s: &mut State| s.index = 1).build(theme)))
            .child(item(pagination_link("2", state.index == 2).on_press(|s: &mut State| s.index = 2).build(theme)))
            .child(item(pagination_ellipsis(theme)))
            .child(item(pagination_next(theme).on_press(|s: &mut State| s.index = 2).build(theme)))
            .build(theme),
    )
    .build(theme)
```

## Differences from React

`PaginationLink` is a `Button` (ghost, or outline when active), as in the TSX, so the links
are functions returning the builder: give them `on_press` and `build`.

## API reference

### `Pagination`

Base classes: `mx-auto flex w-full justify-center`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `PaginationContent`

Base classes: `flex flex-row items-center gap-1`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `PaginationItem`

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### Functions

| Function | Description |
|---|---|
| `pagination_link(label: impl Into<String>, active: bool) -> Button` | A page number: `outline` when active, `ghost` otherwise, at `icon` size. |
| `pagination_previous() -> Button` | "Previous": a left chevron before the label. |
| `pagination_next(theme: &Theme) -> Button` | "Next": the label, then a right chevron (an icon child, which Button lays out last). |
| `pagination_ellipsis(theme: &Theme) -> El` | `PaginationEllipsis`: a `size-9` box with a 16 pt "more" glyph. |
