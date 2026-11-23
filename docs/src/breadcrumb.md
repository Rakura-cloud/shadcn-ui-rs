Displays the path to the current resource using a hierarchy of links.

## Usage

A breadcrumb is built from parts: `Breadcrumb` wraps a `BreadcrumbList`, which holds `BreadcrumbItem`s with a `breadcrumb_separator` between them.

```rust
use shadcn_ui_rs::components::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, breadcrumb_separator,
};

let link = |label: &str| {
    BreadcrumbItem::new().child(BreadcrumbLink::new(label).on_press(|s: &mut State| s.count += 1).build(theme)).build(theme)
};
Breadcrumb::new()
    .child(
        BreadcrumbList::new()
            .child(link("Home"))
            .child(breadcrumb_separator(theme))
            .child(link("Components"))
            .child(breadcrumb_separator(theme))
            .child(BreadcrumbItem::new().child(BreadcrumbPage::new("Breadcrumb").build(theme)).build(theme))
            .build(theme),
    )
    .build(theme)
```

## Examples

### Collapsed

Use `breadcrumb_ellipsis` in place of the middle links.

```rust
use shadcn_ui_rs::components::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, breadcrumb_ellipsis, breadcrumb_separator,
};

Breadcrumb::new()
    .child(
        BreadcrumbList::new()
            .child(BreadcrumbItem::new().child(breadcrumb_ellipsis(theme)).build(theme))
            .child(breadcrumb_separator(theme))
            .child(BreadcrumbItem::new().child(BreadcrumbPage::new("Page").build(theme)).build(theme))
            .build(theme),
    )
    .build(theme)
```
