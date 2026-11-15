# Dropdown Menu

Port of the shadcn/ui [Dropdown Menu](https://ui.shadcn.com/docs/components/dropdown-menu) component. Source: [`dropdown_menu.rs`](../../crates/shadcn-rune/src/components/dropdown_menu.rs).

![Dropdown Menu](../screenshots/scenes/dropdown.png)

_The `dropdown` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{DropdownMenu};
```

## Usage

From the gallery (`examples/gallery/src/menus.rs`):

```rust
DropdownMenu::new(if checks { "dropdown-checks" } else { "dropdown" })
    .open(state.dropdown)
    .align(rune::Align::Start)
    .class("w-56")
    .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
    .menu(if checks { checks_menu(state) } else { account_menu(state) })
    .on_open_change(|s: &mut App, open| {
        s.menus.dropdown = open;
        if !open {
            s.menus.dropdown_sub = false;
        }
    })
    .build(theme, layer)
```

## Notes

`open` is the caller's state and `DropdownMenu::on_open_change` reports the trigger's press,
Escape, a press outside (the modal's, which also makes the page inert) and a chosen entry. The entries are a `Menu`; see `super::menu`.

## API

### `DropdownMenu`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> DropdownMenu` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: Side) -> Self` | Which side of the trigger or window it appears on. |
| `align(align: Align) -> Self` | Alignment against the trigger (`start`, `center`, `end`). |
| `side_offset(side_offset: f32) -> Self` | Gap between the trigger and the popup, in points. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `trigger(trigger: El) -> Self` | The element that opens it. |
| `menu(menu: Menu) -> Self` | Sets `menu`. |
| `on_open_change<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when it opens or closes (trigger press, Escape, outside press). |
| `build(theme: &Theme, layer: &mut Vec<El>) -> El` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
