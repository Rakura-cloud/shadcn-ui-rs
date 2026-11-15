# Breadcrumb

Port of the shadcn/ui [Breadcrumb](https://ui.shadcn.com/docs/components/breadcrumb) component. Source: [`breadcrumb.rs`](../../crates/shadcn-rune/src/components/breadcrumb.rs).

![Breadcrumb](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, breadcrumb_ellipsis, breadcrumb_separator};
```

## Usage

From the gallery (`examples/gallery/src/blocks.rs`):

```rust
BreadcrumbLink::new(label).on_press(|_: &mut App| {}).build(theme)
```

## Notes

The list's `text-sm text-muted-foreground` is inherited by its items in CSS; here the link
and page parts carry it.

## API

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
