# Breadcrumb

Displays the path to the current resource using a hierarchy of links.

Rust port of the shadcn/ui Breadcrumb. Source: [`breadcrumb.rs`](../../crates/shadcn-rune/src/components/breadcrumb.rs).

![Breadcrumb](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

A breadcrumb is built from parts: `Breadcrumb` wraps a `BreadcrumbList`, which holds `BreadcrumbItem`s with a `breadcrumb_separator` between them.

```rust
use shadcn_rune::components::{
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
use shadcn_rune::components::{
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

## Differences from React

The list's `text-sm text-muted-foreground` is inherited by its items in CSS; here the link
and page parts carry it.

## API reference

### `Breadcrumb`

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `BreadcrumbList`

Base classes: `flex flex-wrap items-center gap-1.5 text-sm break-words text-muted-foreground sm:gap-2.5`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `BreadcrumbItem`

Base classes: `inline-flex items-center gap-1.5`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `BreadcrumbPage`

Base classes: `text-sm font-normal text-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `BreadcrumbLink`

A link in the trail; `hover:text-foreground` is wired, navigation is the caller's `on_press`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> BreadcrumbLink` | Creates it with the given arguments. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### Functions

| Function | Description |
|---|---|
| `breadcrumb_separator(theme: &Theme) -> El` | `BreadcrumbSeparator`'s default chevron: `[&>svg]:size-3.5`, in the muted text colour. |
| `breadcrumb_ellipsis(theme: &Theme) -> El` | `BreadcrumbEllipsis`: a `size-9` box with a 16 pt "more" glyph. |
