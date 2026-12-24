A collection of links for navigating websites.

## Usage

Each item is either a `trigger` (a label that opens a panel of content) or a plain `link`. The open item's value is your state. A trigger opens on hover and on a press; on a touch screen (`theme.touch`, set from `Cx::hover_none`) only on a tap, and a tap outside the content closes it.

```rust
use rune::TextStyle;
use shadcn_ui_rs::components::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};

let entry = |title: &'static str, description: &str| {
    NavigationMenuLink::new()
        .child(text(title.to_string()).font(TextStyle::new(14.0, 500.0).lh(14.0)).color(theme.colors.foreground).single_line())
        .child(text(description.to_string()).wrap().w_full().font(TextStyle::new(14.0, 400.0).lh(18.9)).color(theme.colors.muted_foreground))
        .on_press(move |s: &mut State| {
            s.value = title.to_string();
            s.pick = None;
        })
        .build(theme)
};
let components = col()
    .w(300.0)
    .gap(4.0)
    .child(entry("Alert Dialog", "Interrupts with important content."))
    .child(entry("Hover Card", "Previews what is behind a link."))
    .child(entry("Progress", "Shows how far a task is."));
let home = col().w(300.0).child(entry("Introduction", "What this is, and how to add it to your app."));
let menu = NavigationMenu::new("nav")
    .value(state.pick.as_deref())
    .item(NavigationMenuItem::trigger("home", "Home", home))
    .item(NavigationMenuItem::trigger("components", "Components", components))
    .item(NavigationMenuItem::link(NavigationMenuLink::new().trigger_style().child(text("Docs")).on_press(|s: &mut State| s.value = "Docs".to_string()).build(theme)))
    .on_change(|s: &mut State, value: Option<&str>| s.pick = value.map(str::to_string))
    .build(theme, layer);
let here = if state.value.is_empty() { "Nothing opened yet".to_string() } else { format!("{} opened", state.value) };
col().items_center().gap(12.0).child(menu).child(text(here).color(theme.colors.muted_foreground))
```

## Examples

### Link with a handler

```rust
use shadcn_ui_rs::components::NavigationMenuLink;

NavigationMenuLink::new().active(state.on).child(text(if state.on { "Introduction, open" } else { "Introduction" })).on_press(|s: &mut State| s.on = !s.on).build(theme)
```
