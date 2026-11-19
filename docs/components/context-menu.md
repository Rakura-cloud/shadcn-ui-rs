# Context Menu

Displays a menu to the user, such as a set of actions or functions, triggered by a right click.

Rust port of the shadcn/ui Context Menu. Source: [`context_menu.rs`](../../crates/shadcn-rune/src/components/context_menu.rs).

![Context Menu](../screenshots/scenes/context.png)

_The `context` gallery scene, light theme._

## Usage

The menu position (`Some((x, y))` while open, `None` when closed) is your state. The menu itself is a [`Menu`](menu.md).

```rust
use shadcn_rune::components::{ContextMenu, Menu, MenuItem};

ContextMenu::new("context")
    .at(state.at)
    .class("w-52")
    .trigger(
        row()
            .w(300.0)
            .h(150.0)
            .items_center()
            .justify_center()
            .border(1.0, theme.colors.border)
            .border_layout()
            .radius(theme.radius_md())
            .child(text("Right click here").color(theme.colors.muted_foreground)),
    )
    .menu(
        Menu::new()
            .item(MenuItem::new("Back").shortcut("⌘["))
            .item(MenuItem::new("Reload").shortcut("⌘R"))
            .separator()
            .item(MenuItem::new("Delete").destructive()),
    )
    .on_open_change(|s: &mut State, at: Option<(f32, f32)>| s.at = at)
    .build(theme, layer)
```

## Differences from React

The caller's state is the point the menu was opened at (`None` while closed):
`ContextMenu::on_open_change` gets `Some((x, y))` for a right-click on the trigger area, in
window points, and `None` for Escape, a press outside or a chosen entry. The menu sits 2 pt
right of the point (Radix's `sideOffset`) and is not moved back inside the window when it
would overflow.

## API reference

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
