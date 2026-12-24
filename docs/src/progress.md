Displays an indicator showing the completion progress of a task.

## Usage

`value` is a percentage from 0 to 100.

```rust
use shadcn_ui_rs::components::Progress;

Progress::new().value(60.0).class("w-[60%]").build(theme)
```

## Examples

### Changing it

```rust
use shadcn_ui_rs::{components::{Button, Progress, Size, Variant}, icons};

// `num` starts at 50.
let step = |icon: &'static rune::Icon, label: &str, by: f32| {
    Button::icon_only(icon).variant(Variant::Outline).size(Size::Icon).aria_label(label).on_press(move |s: &mut State| s.num = (s.num + by).clamp(0.0, 100.0)).build(theme)
};
row()
    .w_full()
    .items_center()
    .gap(12.0)
    .child(step(&icons::MINUS, "Less", -10.0))
    .child(row().w(0.0).grow(1.0).child(Progress::new().value(state.num).class("w-full").build(theme)))
    .child(step(&icons::PLUS, "More", 10.0))
    .child(text(format!("{}%", state.num)))
```
