An input where the user selects a value from within a given range.

## Usage

The value is your state. `min`, `max` and `step` default to 0, 100 and 1.

```rust
use shadcn_ui_rs::components::Slider;

row()
    .w_full()
    .items_center()
    .justify_center()
    .gap(16.0)
    .child(Slider::new().aria_label("Volume").value(state.num).class("w-[60%]").on_change(|s: &mut State, v: f32| s.num = v).build(theme))
    .child(text(format!("{}", state.num)).w(32.0))
```

## Examples

### Range and step

```rust
use shadcn_ui_rs::components::Slider;

// `num` starts at 50.
col()
    .w_full()
    .items_center()
    .gap(12.0)
    .child(Slider::new().aria_label("Size").min(10.0).max(90.0).step(20.0).value(state.num).class("w-[60%]").on_change(|s: &mut State, v: f32| s.num = v).build(theme))
    .child(text(format!("{} of 10, 30, 50, 70 or 90", state.num)).color(theme.colors.muted_foreground))
```

### Disabled

```rust
use shadcn_ui_rs::components::Slider;

Slider::new().value(state.num).disabled(true).build(theme)
```
