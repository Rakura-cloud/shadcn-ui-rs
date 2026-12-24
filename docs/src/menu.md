The menu content shared by the dropdown menu, the context menu and the menubar.

## Usage

Build a `Menu` once, then hand it to [`DropdownMenu`](dropdown-menu.md), [`ContextMenu`](context-menu.md) or [`MenubarMenu`](menubar.md).

```rust
use shadcn_ui_rs::{components::{Button, DropdownMenu, Menu, MenuItem, Variant}, icons};

let entry = |label: &'static str| MenuItem::new(label).on_press(move |s: &mut State| s.value = label.to_string());
let menu = Menu::new()
    .label("My Account")
    .separator()
    .item(entry("Profile").icon(&icons::USER).shortcut("⇧⌘P"))
    .item(entry("Settings").icon(&icons::SETTINGS))
    .separator()
    .item(entry("Log out").destructive());

DropdownMenu::new("menu-usage")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new(if state.value.is_empty() { "Open the menu".to_string() } else { format!("{} picked", state.value) }).variant(Variant::Outline).build(theme))
    .menu(menu)
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Disabled and inset items

`inset` lines an item up with items that have an icon. Paste is disabled until something is copied.

```rust
use shadcn_ui_rs::{components::{Button, DropdownMenu, Menu, MenuItem, Variant}, icons};

let menu = Menu::new()
    .item(MenuItem::new("Copy").icon(&icons::COPY).on_press(|s: &mut State| s.on = true))
    .item(MenuItem::new("Paste").inset().disabled(!state.on).on_press(|s: &mut State| s.count += 1));
DropdownMenu::new("menu-inset")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new(if state.on { format!("Copied, pasted {} times", state.count) } else { "Edit".to_string() }).variant(Variant::Outline).build(theme))
    .menu(menu)
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
