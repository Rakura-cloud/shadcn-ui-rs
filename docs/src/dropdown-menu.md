Displays a menu to the user, such as a set of actions or functions, triggered by a button.

## Usage

Whether it is open is your state. The menu itself is a [`Menu`](menu.md). It is pushed into the overlay `layer`.

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuItem, Variant};

let entry = |label: &'static str| MenuItem::new(label).on_press(move |s: &mut State| s.value = label.to_string());
let menu = DropdownMenu::new("account")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
    .menu(Menu::new().label("My Account").separator().item(entry("Profile").shortcut("⇧⌘P")).item(entry("Settings").shortcut("⌘,")))
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer);
let picked = if state.value.is_empty() { "Nothing picked yet".to_string() } else { format!("{} picked", state.value) };
col().items_center().gap(12.0).child(menu).child(text(picked).color(theme.colors.muted_foreground))
```

## Examples

### Many items

A menu taller than 384 pt scrolls.

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuItem, Variant};

let menu = (1..=16).fold(Menu::new().label("Font size").separator(), |menu, n| {
    menu.item(MenuItem::new(format!("{} pt", n * 2 + 6)).on_press(move |s: &mut State| s.index = n))
});
let size = if state.index == 0 { "Font size".to_string() } else { format!("{} pt", state.index * 2 + 6) };
DropdownMenu::new("long")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new(size).variant(Variant::Outline).build(theme))
    .menu(menu)
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Checkboxes

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuCheckboxItem, Variant};

let shown = match (state.on, state.count % 2 == 1) {
    (true, true) => "Both bars shown",
    (true, false) => "Status Bar shown",
    (false, true) => "Activity Bar shown",
    (false, false) => "No bars shown",
};
let menu = DropdownMenu::new("checks")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("View").variant(Variant::Outline).build(theme))
    .menu(
        Menu::new()
            .label("Appearance")
            .separator()
            .checkbox(MenuCheckboxItem::new("Status Bar", state.on).on_press(|s: &mut State| s.on = !s.on))
            .checkbox(MenuCheckboxItem::new("Activity Bar", state.count % 2 == 1).on_press(|s: &mut State| s.count += 1))
            .checkbox(MenuCheckboxItem::new("Panel", false).disabled(true)),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer);
col().items_center().gap(12.0).child(menu).child(text(shown).color(theme.colors.muted_foreground))
```

### Radio group

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuRadioItem, Variant};

let places = ["Top", "Bottom", "Right"];
let menu = places.into_iter().enumerate().fold(Menu::new().label("Panel Position").separator(), |menu, (i, place)| {
    menu.radio(MenuRadioItem::new(place, state.index == i).on_press(move |s: &mut State| s.index = i))
});
DropdownMenu::new("radio")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new(format!("Panel: {}", places[state.index])).variant(Variant::Outline).build(theme))
    .menu(menu)
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Submenu

```rust
use shadcn_ui_rs::components::{Button, DropdownMenu, Menu, MenuItem, MenuSub, Variant};

let entry = |label: &'static str, done: &'static str| MenuItem::new(label).on_press(move |s: &mut State| s.value = done.to_string());
let menu = DropdownMenu::new("sub")
    .open(state.open)
    .class("w-56")
    .trigger(Button::new("Team").variant(Variant::Outline).build(theme))
    .menu(
        Menu::new().item(entry("New team", "Team created")).sub(
            MenuSub::new("Invite users", Menu::new().item(entry("Email", "Invited by email")).item(entry("Message", "Invited by message")))
                .open(state.on)
                .on_open_change(|s: &mut State, open: bool| s.on = open),
        ),
    )
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer);
let done = if state.value.is_empty() { "Nobody here yet" } else { state.value.as_str() };
col().items_center().gap(12.0).child(menu).child(text(done.to_string()).color(theme.colors.muted_foreground))
```
