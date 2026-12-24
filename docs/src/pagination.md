Pagination with page navigation, next and previous links.

## Usage

```rust
use shadcn_ui_rs::components::{
    Pagination, PaginationContent, PaginationItem, pagination_ellipsis, pagination_link, pagination_next, pagination_previous,
};

const LAST: usize = 10;
let here = state.index;
let item = |content| PaginationItem::new().child(content).build(theme);
let page = |i: usize| item(pagination_link((i + 1).to_string(), i == here).on_press(move |s: &mut State| s.index = i).build(theme));
// Three pages around this one, and the last.
let from = here.saturating_sub(1).min(LAST - 3);
let mut pages = PaginationContent::new()
    .class("w-full flex-wrap justify-center")
    .child(item(pagination_previous().disabled(here == 0).on_press(|s: &mut State| s.index -= 1).build(theme)))
    .children((from..from + 3).map(page));
if from + 3 < LAST {
    pages = pages.child(item(pagination_ellipsis(theme))).child(page(LAST - 1));
}
let pages = pages.child(item(pagination_next(theme).disabled(here == LAST - 1).on_press(|s: &mut State| s.index += 1).build(theme)));
col()
    .w_full()
    .items_center()
    .gap(12.0)
    .child(Pagination::new().child(pages.build(theme)).build(theme))
    .child(text(format!("Page {} of {LAST}", here + 1)).color(theme.colors.muted_foreground))
```
