# Context Menu

Port of the shadcn/ui [Context Menu](https://ui.shadcn.com/docs/components/context-menu) component. Source: [`context_menu.rs`](../../crates/shadcn-rune/src/components/context_menu.rs).

![Context Menu](../screenshots/scenes/context.png)

_The `context` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{ContextMenu};
```

## Usage

From the gallery (`examples/gallery/src/menus.rs`):

```rust
ContextMenu::new("context")
    .at(state.context)
    .class("w-52")
    .trigger(area)
    .menu(menu)
    .on_open_change(|s: &mut App, at| {
        s.menus.context = at;
        if at.is_none() {
            s.menus.context_sub = false;
        }
    })
    .build(theme, layer)
```

## Notes

The caller's state is the point the menu was opened at (`None` while closed):
`ContextMenu::on_open_change` gets `Some((x, y))` for a right-click on the trigger area, in
window points, and `None` for Escape, a press outside or a chosen entry. The menu sits 2 pt
right of the point (Radix's `sideOffset`) and is not moved back inside the window when it
would overflow.

## API

### `ContextMenu`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> ContextMenu` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `at(at: Option<(f32, f32)>) -> Self` | Sets `at`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `trigger(trigger: El) -> Self` | The element that opens it. |
| `menu(menu: Menu) -> Self` | Sets `menu`. |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, Option<(f32, f32)>) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
