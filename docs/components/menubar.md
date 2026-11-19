# Menubar

A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands.

Rust port of the shadcn/ui Menubar. Source: [`menubar.rs`](../../crates/shadcn-rune/src/components/menubar.rs).

![Menubar](../screenshots/scenes/menubar.png)

_The `menubar` gallery scene, light theme._

## Usage

The open menu's value (`None` when all are closed) is your state. Each `MenubarMenu` takes a value, its label and a [`Menu`](menu.md).

```rust
use shadcn_rune::components::{Menu, MenuItem, Menubar, MenubarMenu};

Menubar::new("menubar")
    .value(state.pick.as_deref())
    .menu(MenubarMenu::new("file", "File", Menu::new().item(MenuItem::new("New Tab").shortcut("⌘T")).separator().item(MenuItem::new("Print..."))))
    .menu(MenubarMenu::new("edit", "Edit", Menu::new().item(MenuItem::new("Undo").shortcut("⌘Z"))))
    .on_change(|s: &mut State, value: Option<&str>| s.pick = value.map(str::to_string))
    .build(theme, layer)
```

## Differences from React

The caller's state is which menu is open (`Some(value)`). `Menubar::on_change` reports a press
on a trigger (it opens; pressing the open one keeps it open, as in Radix), hovering another trigger while a menu is
open (switch), and Escape, a press outside or a chosen entry (`None`). The bar is the modal
while a menu is open, so its triggers stay live. The entries are a `Menu`.

## API reference

### `Menubar`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Menubar` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `value(value: Option<&str>) -> Self` | The current value. The caller owns this state. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `menu(menu: MenubarMenu) -> Self` | Sets `menu`. |
| `on_change<S: 'static>(f: impl Fn(&mut S, Option<&str>) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme, _layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `MenubarMenu`

One `MenubarMenu`: its value, its trigger's label and the entries.

| Method | Description |
|---|---|
| `new(value: impl Into<String>, label: impl Into<String>, menu: Menu) -> Self` | Creates it with the given arguments. |
