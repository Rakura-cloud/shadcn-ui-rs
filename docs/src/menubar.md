A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands.

## Usage

The open menu's value (`None` when all are closed) is your state. Each `MenubarMenu` takes a value, its label and a [`Menu`](menu.md).

```rust
use shadcn_ui_rs::components::{Menu, MenuItem, Menubar, MenubarMenu};

Menubar::new("menubar")
    .value(state.pick.as_deref())
    .menu(MenubarMenu::new("file", "File", Menu::new().item(MenuItem::new("New Tab").shortcut("⌘T")).separator().item(MenuItem::new("Print..."))))
    .menu(MenubarMenu::new("edit", "Edit", Menu::new().item(MenuItem::new("Undo").shortcut("⌘Z"))))
    .on_change(|s: &mut State, value: Option<&str>| s.pick = value.map(str::to_string))
    .build(theme, layer)
```
