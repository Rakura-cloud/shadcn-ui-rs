# Slider

An input where the user selects a value from within a given range.

Rust port of the shadcn/ui Slider. Source: [`slider.rs`](../../crates/shadcn-rune/src/components/slider.rs).

![Slider](../screenshots/scenes/inputs.png)

_Shown in the `inputs` gallery scene (full page, click to open)._

## Usage

The value is your state. `min`, `max` and `step` default to 0, 100 and 1.

```rust
use shadcn_rune::components::Slider;

Slider::new().aria_label("Volume").value(state.num).class("w-[60%]").on_change(|s: &mut State, v: f32| s.num = v).build(theme)
```

## Examples

### Range and step

```rust
use shadcn_rune::components::Slider;

Slider::new().min(0.0).max(10.0).step(0.5).value(2.5).build(theme)
```

### Disabled

```rust
use shadcn_rune::components::Slider;

Slider::new().value(state.num).disabled(true).build(theme)
```

## API reference

### `Slider`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `value(value: f32) -> Self` | The current value. The caller owns this state. |
| `min(min: f32) -> Self` | Sets `min`. |
| `max(max: f32) -> Self` | Sets `max`. |
| `step(step: f32) -> Self` | Sets `step`. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_change<S: 'static>(f: impl Fn(&mut S, f32) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### Functions

| Function | Description |
|---|---|
| `snap_value(raw: f32, min: f32, max: f32, step: f32) -> f32` | Sets `snap_value`. |
| `value_from_pointer(x: f32, width: f32, min: f32, max: f32, step: f32) -> f32` | Sets `value_from_pointer`. |
