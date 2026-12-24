Displays the path to the current resource using a hierarchy of links.

## Usage

A breadcrumb is built from parts: `Breadcrumb` wraps a `BreadcrumbList`, which holds `BreadcrumbItem`s with a `breadcrumb_separator` between them.

```rust
use shadcn_ui_rs::components::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, breadcrumb_separator,
};

let path = ["Home", "Components", "Breadcrumb"];
// The page you are on; pressing a link goes up to it.
let here = path.len() - 1 - state.index;
let mut list = BreadcrumbList::new();
for (i, label) in path.into_iter().enumerate().take(here + 1) {
    let part = if i == here {
        BreadcrumbPage::new(label).build(theme)
    } else {
        BreadcrumbLink::new(label).on_press(move |s: &mut State| s.index = path.len() - 1 - i).build(theme)
    };
    if i > 0 {
        list = list.child(breadcrumb_separator(theme));
    }
    list = list.child(BreadcrumbItem::new().child(part).build(theme));
}
Breadcrumb::new().child(list.build(theme)).build(theme)
```

## Examples

### Collapsed

Use `breadcrumb_ellipsis` in place of the middle links. Here it opens a menu with them.

```rust
use shadcn_ui_rs::components::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, DropdownMenu, Menu, MenuItem, breadcrumb_ellipsis, breadcrumb_separator,
};

let entry = |label: &'static str| MenuItem::new(label).on_press(move |s: &mut State| s.value = label.to_string());
let hidden = DropdownMenu::new("breadcrumb-menu")
    .open(state.open)
    .trigger(breadcrumb_ellipsis(theme).focusable(true).role("button").label("More"))
    .menu(Menu::new().item(entry("Documentation")).item(entry("Themes")).item(entry("GitHub")))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer);
let page = if state.value.is_empty() { "Page" } else { state.value.as_str() };
Breadcrumb::new()
    .child(
        BreadcrumbList::new()
            .child(BreadcrumbItem::new().child(hidden).build(theme))
            .child(breadcrumb_separator(theme))
            .child(BreadcrumbItem::new().child(BreadcrumbPage::new(page).build(theme)).build(theme))
            .build(theme),
    )
    .build(theme)
```
