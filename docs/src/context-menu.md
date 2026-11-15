Displays a menu to the user, such as a set of actions or functions, triggered by a right click.

## Usage

The menu position (`Some((x, y))` while open, `None` when closed) is your state. The menu itself is a [`Menu`](menu.md).

```rust
use shadcn_rune::components::{ContextMenu, Menu, MenuItem};

ContextMenu::new("context")
    .at(None)
    .class("w-52")
    .trigger(text("Right click here"))
    .menu(
        Menu::new()
            .item(MenuItem::new("Back").shortcut("⌘["))
            .item(MenuItem::new("Reload").shortcut("⌘R"))
            .separator()
            .item(MenuItem::new("Delete").destructive()),
    )
    .on_open_change(|s: &mut State, at: Option<(f32, f32)>| s.open = at.is_some())
    .build(theme, layer)
```
