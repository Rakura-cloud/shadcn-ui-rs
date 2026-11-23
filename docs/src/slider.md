An input where the user selects a value from within a given range.

## Usage

The value is your state. `min`, `max` and `step` default to 0, 100 and 1.

```rust
use shadcn_ui_rs::components::Slider;

Slider::new().aria_label("Volume").value(state.num).class("w-[60%]").on_change(|s: &mut State, v: f32| s.num = v).build(theme)
```

## Examples

### Range and step

```rust
use shadcn_ui_rs::components::Slider;

Slider::new().min(0.0).max(10.0).step(0.5).value(2.5).build(theme)
```

### Disabled

```rust
use shadcn_ui_rs::components::Slider;

Slider::new().value(state.num).disabled(true).build(theme)
```
