A collection of links for navigating websites.

## Usage

Each item is either a `trigger` (a label that opens a panel of content) or a plain `link`. The open item's value is your state. A trigger opens on hover and on a press; on a touch screen (`theme.touch`, set from `Cx::hover_none`) only on a tap, and a tap outside the content closes it.

```rust
use rune::TextStyle;
use shadcn_ui_rs::components::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};

let entry = |title: &str, description: &str| {
    NavigationMenuLink::new()
        .child(text(title.to_string()).font(TextStyle::new(14.0, 500.0).lh(14.0)).color(theme.colors.foreground).single_line())
        .child(text(description.to_string()).wrap().w_full().font(TextStyle::new(14.0, 400.0).lh(18.9)).color(theme.colors.muted_foreground))
        .build(theme)
};
let components = row()
    .w(500.0)
    .gap(8.0)
    .child(
        col()
            .w(246.0)
            .gap(8.0)
            .child(entry("Alert Dialog", "A modal dialog that interrupts the user with important content."))
            .child(entry("Progress", "Displays an indicator showing the completion progress of a task.")),
    )
    .child(
        col()
            .w(246.0)
            .gap(8.0)
            .child(entry("Hover Card", "For sighted users to preview content available behind a link."))
            .child(entry("Scroll Area", "Visually or semantically separates content.")),
    );
let home = row().w(200.0).padding(8.0).child(text("Welcome").font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.foreground));
NavigationMenu::new("nav")
    .value(state.pick.as_deref())
    .item(NavigationMenuItem::trigger("home", "Home", home))
    .item(NavigationMenuItem::trigger("components", "Components", components))
    .item(NavigationMenuItem::link(NavigationMenuLink::new().trigger_style().child(text("Docs")).build(theme)))
    .on_change(|s: &mut State, value: Option<&str>| s.pick = value.map(str::to_string))
    .build(theme, layer)
```

## Examples

### Link with a handler

```rust
use shadcn_ui_rs::components::NavigationMenuLink;

NavigationMenuLink::new().child(text("Introduction")).on_press(|s: &mut State| s.count += 1).build(theme)
```
