# Navigation Menu

A collection of links for navigating websites.

Rust port of the shadcn/ui Navigation Menu. Source: [`navigation_menu.rs`](../../crates/shadcn-rune/src/components/navigation_menu.rs).

![Navigation Menu](../screenshots/scenes/navmenu.png)

_The `navmenu` gallery scene, light theme._

## Usage

Each item is either a `trigger` (a label that opens a panel of content) or a plain `link`. The open item's value is your state.

```rust
use rune::TextStyle;
use shadcn_rune::components::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};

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
use shadcn_rune::components::NavigationMenuLink;

NavigationMenuLink::new().child(text("Introduction")).on_press(|s: &mut State| s.count += 1).build(theme)
```

## Differences from React

The caller's state is which item's content is open (`Some(value)`); `NavigationMenu::on_change`
reports a press or hover on a trigger and the pointer leaving the menu (`None`). As in Radix,
hovering a trigger opens it after 200 ms unless a menu is open already (then it switches at
once). Leaving closes at once, not after Radix's 150 ms: the root and the content are two hover
areas, and a delayed close from one would race the other's enter. The content does not slide
between items. With the default viewport the content shows in one box under the list's left edge; with
`.viewport(false)` it hangs under its own trigger.

## API reference

### `NavigationMenu`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> NavigationMenu` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `value(value: Option<&str>) -> Self` | The current value. The caller owns this state. |
| `viewport(viewport: bool) -> Self` | Sets `viewport`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `item(item: NavigationMenuItem) -> Self` | Adds one item. |
| `on_change<S: 'static>(f: impl Fn(&mut S, Option<&str>) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `NavigationMenuLink`

`NavigationMenuLink`: a pressable box of the link style.

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `trigger_style() -> Self` | Sets `trigger_style`. |
| `active(active: bool) -> Self` | Which item is active. The caller owns this state. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Handler run when pressed. Receives the app state. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `NavigationMenuItem`

One item of the list: a trigger that opens `content`, or a plain link.

| Method | Description |
|---|---|
| `trigger(value: impl Into<String>, label: impl Into<String>, content: El) -> Self` | The element that opens it. |
| `link(link: El) -> Self` | Sets `link`. |
