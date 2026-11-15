# Slider

Port of the shadcn/ui [Slider](https://ui.shadcn.com/docs/components/slider) component. Source: [`slider.rs`](../../crates/shadcn-rune/src/components/slider.rs).

![Slider](../screenshots/scenes/inputs.png)

_Shown in the `inputs` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Slider};
```

## Usage

From the gallery (`examples/gallery/src/inputs.rs`):

```rust
Slider::new().value(state.slider_value).on_change(|s: &mut App, v| set_slider(s, "default", v)).build(theme)
```

## API

### `Slider`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `value(value: f32) -> Self { self.value = value; self } pub fn min(min: f32) -> Self { self.min = min; self } pub fn max(max: f32) -> Self { self.max = max; self } pub fn step(step: f32) -> Self { self.step = step; self } pub fn disabled(disabled: bool) -> Self { self.disabled = disabled; self } pub fn class(class: impl AsRef<str>) -> Self` | The current value. The caller owns this state. |
| `on_change<S: 'static>(f: impl Fn(&mut S, f32) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### Functions

| Function | Description |
|---|---|
| `snap_value(raw: f32, min: f32, max: f32, step: f32) -> f32` | Sets `snap_value`. |
| `value_from_pointer(x: f32, width: f32, min: f32, max: f32, step: f32) -> f32` | Sets `value_from_pointer`. |
