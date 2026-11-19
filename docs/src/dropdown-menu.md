Displays a menu to the user, such as a set of actions or functions, triggered by a button.

## Usage

Whether it is open is your state. The menu itself is a [`Menu`](menu.md). It is pushed into the overlay `layer`.

```rust
use shadcn_rune::components::{Button, DropdownMenu, Menu, MenuItem, Variant};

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

### Checkboxes

```rust
use shadcn_rune::components::{Button, DropdownMenu, Menu, MenuCheckboxItem, Variant};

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
use shadcn_rune::components::{Button, DropdownMenu, Menu, MenuRadioItem, Variant};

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
use shadcn_rune::components::{Button, DropdownMenu, Menu, MenuItem, MenuSub, Variant};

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
