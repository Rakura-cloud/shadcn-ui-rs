The menu content shared by the dropdown menu, the context menu and the menubar.

## Usage

Build a `Menu` once, then hand it to [`DropdownMenu`](dropdown-menu.md), [`ContextMenu`](context-menu.md) or [`MenubarMenu`](menubar.md).

```rust
use shadcn_ui_rs::{components::{Menu, MenuItem}, icons};

Menu::new()
    .label("My Account")
    .separator()
    .item(MenuItem::new("Profile").icon(&icons::USER).shortcut("⇧⌘P").on_press(|s: &mut State| s.count += 1))
    .item(MenuItem::new("Settings").icon(&icons::SETTINGS))
    .separator()
    .item(MenuItem::new("Log out").destructive())
```

## Examples

### Disabled and inset items

`inset` lines an item up with items that have an icon.

```rust
use shadcn_ui_rs::components::{Menu, MenuItem};

Menu::new().item(MenuItem::new("Disabled").disabled(true)).item(MenuItem::new("Inset").inset())
```
