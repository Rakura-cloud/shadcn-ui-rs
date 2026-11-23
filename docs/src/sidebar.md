A composable, themeable and customizable sidebar component.

## Usage

A sidebar is a column of groups of menu buttons. `collapsed` shrinks it to icons only. Pass the same flag to every part that takes it.

```rust
use shadcn_ui_rs::{components::{Sidebar, SidebarGroup, SidebarMenuButton, sidebar_content, sidebar_menu, sidebar_menu_item}, icons};

let collapsed = false;
let item = |label: &str, active: bool| {
    sidebar_menu_item(
        theme,
        SidebarMenuButton::new().icon(&icons::HOUSE).label(label.to_string()).active(active).collapsed(collapsed).on_press(|s: &mut State| s.count += 1).build(theme),
        None,
        None,
    )
};
Sidebar::new()
    .collapsed(collapsed)
    .child(sidebar_content(
        collapsed,
        [SidebarGroup::new().label("Application").collapsed(collapsed).child(sidebar_menu([item("Home", true), item("Inbox", false)])).build(theme)],
    ))
    .build(theme)
```

## Examples

### Floating and inset

`SidebarVariant::Floating` draws a bordered, rounded card; `Inset` puts the page in a card next to the sidebar (build the page with `sidebar_inset_card`).

```rust
use shadcn_ui_rs::components::{Sidebar, SidebarVariant};

Sidebar::new().variant(SidebarVariant::Floating).build(theme)
```

### On a phone

On narrow screens shadcn shows the sidebar in a sheet. `build_sheet` does the same: it pushes it into the overlay `layer`.

```rust
use shadcn_ui_rs::components::{Button, Sidebar, Variant};

Sidebar::new().build_sheet(theme, "sidebar", state.open, |s: &mut State| s.open = false, layer);

Button::new("Open sidebar").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
