A panel that slides in from the edge of the screen.

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`. `side` picks the edge; the title and description take the same `side`.

```rust
use rune::TextStyle;
use shadcn_ui_rs::{components::{Button, Drawer, DrawerDescription, DrawerFooter, DrawerHeader, DrawerSide, DrawerTitle, Size, Variant}, icons};

// `num` starts at 50.
let step = |icon: &'static rune::Icon, label: &str, by: f32| {
    Button::icon_only(icon).variant(Variant::Outline).size(Size::Icon).aria_label(label).on_press(move |s: &mut State| s.num = (s.num + by).clamp(10.0, 400.0)).build(theme)
};
Drawer::new("goal")
    .aria_label("Move Goal")
    .open(state.open)
    .side(DrawerSide::Bottom)
    .on_close(|s: &mut State| s.open = false)
    .child(
        DrawerHeader::new()
            .child(DrawerTitle::new("Move Goal").side(DrawerSide::Bottom).build(theme))
            .child(DrawerDescription::new("Set your daily activity goal.").side(DrawerSide::Bottom).build(theme))
            .build(theme),
    )
    .child(
        row()
            .w_full()
            .justify_center()
            .items_center()
            .gap(24.0)
            .child(step(&icons::MINUS, "Decrease", -10.0))
            .child(text(format!("{}", state.num)).font(TextStyle::new(48.0, 700.0).lh(56.0)).color(theme.colors.foreground))
            .child(step(&icons::PLUS, "Increase", 10.0)),
    )
    .child(DrawerFooter::new().child(Button::new("Done").on_press(|s: &mut State| s.open = false).build(theme)).build(theme))
    .build(theme, layer);

Button::new(format!("Goal: {} calories a day", state.num)).variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Examples

### Right side

```rust
use shadcn_ui_rs::components::{Drawer, DrawerHeader, DrawerSide, DrawerTitle, Button, Label, Switch, Variant};

Drawer::new("right")
    .aria_label("Settings")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .side(DrawerSide::Right)
    .child(DrawerHeader::new().child(DrawerTitle::new("Settings").side(DrawerSide::Right).build(theme)).build(theme))
    .child(
        row()
            .w_full()
            .px(16.0)
            .items_center()
            .justify_between()
            .child(Label::new("Notifications").on_press(|s: &mut State| s.on = !s.on).build(theme))
            .child(Switch::new().aria_label("Notifications").checked(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)),
    )
    .build(theme, layer);

Button::new("Open Drawer").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```
