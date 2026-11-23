Displays a menu to the user, such as a set of actions or functions, triggered by a button.

## Usage

Whether it is open is your state. The menu itself is a [`Menu`](menu.md). It is pushed into the overlay `layer`.

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuItem, Variant};

DropdownMenu::new("account")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
    .menu(
        Menu::new()
            .label("My Account")
            .separator()
            .item(MenuItem::new("Profile").shortcut("⇧⌘P"))
            .item(MenuItem::new("Settings").shortcut("⌘,")),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Many items

A menu taller than 384 pt scrolls.

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuItem, Variant};

DropdownMenu::new("long")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
    .menu(
        Menu::new()
            .label("Actions")
            .separator()
            .item(MenuItem::new("Action 1"))
            .item(MenuItem::new("Action 2"))
            .item(MenuItem::new("Action 3"))
            .item(MenuItem::new("Action 4"))
            .item(MenuItem::new("Action 5"))
            .item(MenuItem::new("Action 6"))
            .item(MenuItem::new("Action 7"))
            .item(MenuItem::new("Action 8"))
            .item(MenuItem::new("Action 9"))
            .item(MenuItem::new("Action 10"))
            .item(MenuItem::new("Action 11"))
            .item(MenuItem::new("Action 12"))
            .item(MenuItem::new("Action 13"))
            .item(MenuItem::new("Action 14"))
            .item(MenuItem::new("Action 15"))
            .item(MenuItem::new("Action 16"))
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Checkboxes

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuCheckboxItem, Variant};

DropdownMenu::new("checks")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
    .menu(
        Menu::new()
            .label("Appearance")
            .separator()
            .checkbox(MenuCheckboxItem::new("Status Bar", state.on).on_press(|s: &mut State| s.on = !s.on))
            .checkbox(MenuCheckboxItem::new("Activity Bar", false).disabled(true)),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Radio group

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuRadioItem, Variant};

DropdownMenu::new("radio")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
    .menu(
        Menu::new()
            .label("Panel Position")
            .separator()
            .radio(MenuRadioItem::new("Top", state.index == 0).on_press(|s: &mut State| s.index = 0))
            .radio(MenuRadioItem::new("Bottom", state.index == 1).on_press(|s: &mut State| s.index = 1))
            .radio(MenuRadioItem::new("Right", state.index == 2).on_press(|s: &mut State| s.index = 2)),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Submenu

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuItem, MenuSub, Variant};

DropdownMenu::new("sub")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
    .menu(
        Menu::new().item(MenuItem::new("Team")).sub(
            MenuSub::new("Invite users", Menu::new().item(MenuItem::new("Email")).item(MenuItem::new("Message")))
                .open(state.on)
                .on_open_change(|s: &mut State, open: bool| s.on = open),
        ),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```
