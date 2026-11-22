# Input OTP

Accessible one-time password component with copy-paste functionality.

Rust port of the shadcn/ui Input OTP. Source: [`input_otp.rs`](../../crates/shadcn-rune/src/components/input_otp.rs).

![Input OTP](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

`InputOTP::new(length)` takes the number of slots. The value is your state.

```rust
use shadcn_rune::components::InputOTP;

InputOTP::new(6).aria_label("One-time password").groups([3, 3]).value(state.value.clone()).on_change(|s: &mut State, v: String| s.value = v).build(theme)
```

## Examples

### Invalid

```rust
use shadcn_rune::components::InputOTP;

InputOTP::new(4).key("otp-invalid").aria_label("Code").value("12").invalid(true).build(theme)
```

### Disabled

```rust
use shadcn_rune::components::InputOTP;

InputOTP::new(4).key("otp-disabled").aria_label("Code").disabled(true).build(theme)
```

## Differences from React

The web component is one hidden `<input>` drawn as slots. Here each slot is a focusable box and
the group handles keys while focus is inside it: typed text is appended (up to the length),
Backspace removes the last character, and focus follows to the next empty slot. The value is
the caller's state. Differences: the active slot's
border keeps its colour (the 3 pt focus ring marks it); slots are Tab stops.

## API reference

### `InputOTP`

| Method | Description |
|---|---|
| `new(length: usize) -> InputOTP` | Creates it with the given arguments. |
| `key(key: impl Into<String>) -> Self` | Sets `key`. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `value(value: impl Into<String>) -> Self` | The current value. The caller owns this state. |
| `groups(groups: impl IntoIterator<Item = usize>) -> Self` | Sets `groups`. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_change<S: 'static>(f: impl Fn(&mut S, String) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
