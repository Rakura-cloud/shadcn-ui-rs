Pagination with page navigation, next and previous links.

## Usage

```rust
use shadcn_ui_rs::components::{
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
