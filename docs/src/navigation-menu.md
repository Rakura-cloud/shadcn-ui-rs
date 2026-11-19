A collection of links for navigating websites.

## Usage

Each item is either a `trigger` (a label that opens a panel of content) or a plain `link`. The open item's value is your state.

```rust
use shadcn_rune::components::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};

NavigationMenu::new("nav")
    .value(state.pick.as_deref())
    .item(NavigationMenuItem::trigger("home", "Home", text("Getting started")))
    .item(NavigationMenuItem::trigger("components", "Components", text("Alert Dialog, Hover Card, ...")))
    .item(NavigationMenuItem::link(NavigationMenuLink::new().trigger_style().child(text("Docs")).build(theme)))
    .on_change(|s: &mut State, value: Option<&str>| s.pick = value.map(str::to_string))
    .build(theme, layer)
```

## Examples

### Link with a handler

```rust
use shadcn_rune::components::NavigationMenuLink;

NavigationMenuLink::new().child(text("Introduction")).on_press(|s: &mut State| s.count += 1).build(theme)
```
