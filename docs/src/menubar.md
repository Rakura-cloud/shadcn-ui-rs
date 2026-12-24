A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands.

## Usage

The open menu's value (`None` when all are closed) is your state. Each `MenubarMenu` takes a value, its label and a [`Menu`](menu.md).

```rust
use shadcn_ui_rs::components::{Menu, MenuCheckboxItem, MenuItem, Menubar, MenubarMenu};

let entry = |label: &'static str| MenuItem::new(label).on_press(move |s: &mut State| s.value = label.to_string());
let bar = Menubar::new("menubar")
    .value(state.pick.as_deref())
    .menu(MenubarMenu::new("file", "File", Menu::new().item(entry("New Tab").shortcut("⌘T")).item(entry("New Window").shortcut("⌘N")).separator().item(entry("Print...").shortcut("⌘P"))))
    .menu(MenubarMenu::new("edit", "Edit", Menu::new().item(entry("Undo").shortcut("⌘Z")).item(entry("Redo").shortcut("⇧⌘Z"))))
    .menu(MenubarMenu::new("view", "View", Menu::new().checkbox(MenuCheckboxItem::new("Always Show Full URLs", state.on).on_press(|s: &mut State| {
        s.on = !s.on;
        s.value = if s.on { "Full URLs shown" } else { "Full URLs hidden" }.to_string();
    }))))
    .on_change(|s: &mut State, value: Option<&str>| s.pick = value.map(str::to_string))
    .build(theme, layer);
let last = if state.value.is_empty() { "Pick a command" } else { state.value.as_str() };
col().items_center().gap(12.0).child(bar).child(text(last.to_string()).color(theme.colors.muted_foreground))
```
