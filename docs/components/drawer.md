# Drawer

Port of the shadcn/ui [Drawer](https://ui.shadcn.com/docs/components/drawer) component. Source: [`drawer.rs`](../../crates/shadcn-rune/src/components/drawer.rs).

![Drawer](../screenshots/scenes/drawer-right.png)

_The `drawer-right` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Drawer, DrawerDescription, DrawerFooter, DrawerHeader, DrawerSide, DrawerTitle};
```

## Usage

From the gallery (`examples/gallery/src/menus.rs`):

```rust
Drawer::new(format!("drawer-{side:?}"))
    .open(state.drawer == Some(side))
    .side(side)
    .on_close(close)
    .child(
        DrawerHeader::new()
            .child(DrawerTitle::new("Move Goal").side(side).build(theme))
            .child(DrawerDescription::new("Set your daily activity goal.").side(side).build(theme))
            .build(theme),
    )
    .child(col().w_full().px(16.0).pt(16.0).child(goal))
    .child(
        DrawerFooter::new()
            .child(Button::new("Submit").on_press(close).build(theme))
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(close).build(theme))
            .build(theme),
    )
    .build(theme, layer)
```

## Notes

The same modal edge panel as `super::Sheet`, with rounded inner corners, a `border` on the side
facing the page and, from the bottom, a grab handle. Dragging the panel toward its edge past a
quarter of its size closes it, otherwise it springs back (vaul's gesture, minus the velocity
flick). Gap: no `max-h-[80vh]` (Rune has no viewport units). `md:` classes are taken as met.

## API

### `Drawer`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Drawer` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: DrawerSide) -> Self` | Which side of the trigger or window it appears on. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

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
