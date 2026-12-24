Displays a menu to the user, such as a set of actions or functions, triggered by a right click.

## Usage

The menu position (`Some((x, y))` while open, `None` when closed) is your state. The menu itself is a [`Menu`](menu.md).

```rust
use shadcn_ui_rs::components::{ContextMenu, Menu, MenuItem};

let entry = |label: &'static str| MenuItem::new(label).on_press(move |s: &mut State| s.value = label.to_string());
let last = if state.value.is_empty() { if theme.touch { "Press and hold here" } else { "Right click here" }.to_string() } else { format!("{} chosen", state.value) };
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
            .child(text(last).color(theme.colors.muted_foreground)),
    )
    .menu(Menu::new().item(entry("Back").shortcut("⌘[")).item(entry("Reload").shortcut("⌘R")).separator().item(entry("Delete").destructive()))
    .on_open_change(|s: &mut State, at: Option<(f32, f32)>| s.at = at)
    .build(theme, layer)
```
