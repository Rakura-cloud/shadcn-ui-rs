A composable, themeable and customizable sidebar component.

## Usage

A sidebar is a column of groups of menu buttons. `collapsed` shrinks it to icons only. Pass the same flag to every part that takes it.

```rust
use shadcn_ui_rs::{components::{Sidebar, SidebarGroup, SidebarMenuButton, sidebar_content, sidebar_menu, sidebar_menu_item, sidebar_trigger}, icons};

let collapsed = state.on;
let pages = [("Home", &icons::HOUSE), ("Inbox", &icons::INBOX), ("Calendar", &icons::CALENDAR), ("Settings", &icons::SETTINGS)];
let items = pages.into_iter().enumerate().map(|(i, (label, icon))| {
    let button = SidebarMenuButton::new().icon(icon).label(label).aria_label(label).active(state.index == i).collapsed(collapsed);
    sidebar_menu_item(theme, button.on_press(move |s: &mut State| s.index = i).build(theme), None, None)
});
let sidebar = Sidebar::new()
    .collapsed(collapsed)
    .child(sidebar_content(
        collapsed,
        [SidebarGroup::new().label("Application").collapsed(collapsed).child(sidebar_menu(items)).build(theme)],
    ))
    .build(theme);
col()
    .w(256.0)
    .h_full()
    .gap(8.0)
    .child(row().items_center().gap(8.0).child(sidebar_trigger(theme, |s: &mut State| s.on = !s.on)).child(text(pages[state.index].0)))
    .child(row().h(0.0).grow(1.0).child(sidebar))
```

## Examples

### Floating and inset

`SidebarVariant::Floating` draws a bordered, rounded card; `Inset` puts the page in a card next to the sidebar (build the page with `sidebar_inset_card`).

```rust
use shadcn_ui_rs::{components::{Sidebar, SidebarGroup, SidebarMenuButton, SidebarVariant, sidebar_content, sidebar_menu, sidebar_menu_item}, icons};

let items = [("Drafts", &icons::INBOX), ("Archive", &icons::FOLDER_KANBAN)].into_iter().enumerate().map(|(i, (label, icon))| {
    let button = SidebarMenuButton::new().icon(icon).label(label).active(state.index == i);
    sidebar_menu_item(theme, button.on_press(move |s: &mut State| s.index = i).build(theme), None, None)
});
let sidebar = Sidebar::new()
    .variant(SidebarVariant::Floating)
    .child(sidebar_content(false, [SidebarGroup::new().label("Mail").child(sidebar_menu(items)).build(theme)]))
    .build(theme);
col().items_center().gap(12.0).child(row().h(180.0).child(sidebar)).child(text(["3 drafts", "The archive is empty"][state.index]))
```

### On a phone

On narrow screens shadcn shows the sidebar in a sheet. `build_sheet` does the same: it pushes it into the overlay `layer`.

```rust
use shadcn_ui_rs::{components::{Button, Sidebar, SidebarGroup, SidebarMenuButton, Variant, sidebar_content, sidebar_menu, sidebar_menu_item}, icons};

let pages = [("Home", &icons::HOUSE), ("Inbox", &icons::INBOX), ("Settings", &icons::SETTINGS)];
let items = pages.into_iter().enumerate().map(|(i, (label, icon))| {
    let button = SidebarMenuButton::new().icon(icon).label(label).active(state.index == i).on_press(move |s: &mut State| {
        s.index = i;
        s.open = false;
    });
    sidebar_menu_item(theme, button.build(theme), None, None)
});
Sidebar::new()
    .child(sidebar_content(false, [SidebarGroup::new().label("Application").child(sidebar_menu(items)).build(theme)]))
    .build_sheet(theme, "sidebar", state.open, |s: &mut State| s.open = false, layer);

Button::new(format!("Menu: {}", pages[state.index].0)).variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
