# Drawer

A panel that slides in from the edge of the screen.

Rust port of the shadcn/ui Drawer. Source: [`drawer.rs`](../../crates/shadcn-rune/src/components/drawer.rs).

![Drawer](../screenshots/scenes/drawer-right.png)

_The `drawer-right` gallery scene, light theme._

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`. `side` picks the edge; the title and description take the same `side`.

```rust
use shadcn_rune::components::{Button, Drawer, DrawerDescription, DrawerFooter, DrawerHeader, DrawerSide, DrawerTitle, Variant};

Drawer::new("goal")
    .aria_label("Move Goal")
    .open(state.open)
    .side(DrawerSide::Bottom)
    .on_close(|s: &mut State| s.open = false)
    .child(
        DrawerHeader::new()
            .child(DrawerTitle::new("Move Goal").side(DrawerSide::Bottom).build(theme))
            .child(DrawerDescription::new("Set your daily activity goal.").side(DrawerSide::Bottom).build(theme))
            .build(theme),
    )
    .child(
        DrawerFooter::new()
            .child(Button::new("Submit").on_press(|s: &mut State| s.open = false).build(theme))
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .build(theme),
    )
    .build(theme, layer);

Button::new("Open Drawer").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Examples

### Right side

```rust
use shadcn_rune::components::{Drawer, DrawerHeader, DrawerSide, DrawerTitle, Button, Variant};

Drawer::new("right")
    .aria_label("Settings")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .side(DrawerSide::Right)
    .child(DrawerHeader::new().child(DrawerTitle::new("Settings").side(DrawerSide::Right).build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Drawer").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Differences from React

The same modal edge panel as `super::Sheet`, with rounded inner corners, a `border` on the side
facing the page and, from the bottom, a grab handle. Dragging the panel toward its edge past a
quarter of its size closes it, otherwise it springs back (vaul's gesture, minus the velocity
flick). Gap: no `max-h-[80vh]` (Rune has no viewport units). `md:` classes are taken as met.

## API reference

### `Drawer`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Drawer` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: DrawerSide) -> Self` | Which side of the trigger or window it appears on. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `DrawerHeader`

Base classes: `flex flex-col gap-1.5 p-4`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `DrawerTitle`

Base classes: `font-semibold text-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
| `side(side: DrawerSide) -> Self` | Which side of the trigger or window it appears on. |

### `DrawerDescription`

Base classes: `text-sm text-muted-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
| `side(side: DrawerSide) -> Self` | Which side of the trigger or window it appears on. |

### `DrawerFooter`

`mt-auto flex flex-col gap-2 p-4`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `DrawerSide`

Variants: `Top`, `Right`, `Bottom`, `Left`.
