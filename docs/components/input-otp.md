# Input Otp

Port of the shadcn/ui [Input Otp](https://ui.shadcn.com/docs/components/input-otp) component. Source: [`input_otp.rs`](../../crates/shadcn-rune/src/components/input_otp.rs).

![Input Otp](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{InputOTP};
```

## Usage

From the gallery (`examples/gallery/src/controls.rs`):

```rust
InputOTP::new(6).groups([3, 3]).value(state.otp.clone()).on_change(|s: &mut App, v| s.controls.otp = v).build(theme)
```

## Notes

The web component is one hidden `<input>` drawn as slots. Here each slot is a focusable box and
the group handles keys while focus is inside it: typed text is appended (up to the length),
Backspace removes the last character, and focus follows to the next empty slot. The value is
the caller's state. Differences: no blinking caret in the active slot, and the active slot's
border keeps its colour (the 3 pt focus ring marks it); slots are Tab stops.

## API

### `InputOTP`

| Method | Description |
|---|---|
| `new(length: usize) -> InputOTP` | Creates it with the given arguments. |
| `value(value: impl Into<String>) -> Self` | The current value. The caller owns this state. |
| `groups(groups: impl IntoIterator<Item = usize>) -> Self` | Sets `groups`. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_change<S: 'static>(f: impl Fn(&mut S, String) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
