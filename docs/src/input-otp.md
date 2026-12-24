Accessible one-time password component with copy-paste functionality.

## Usage

`InputOTP::new(length)` takes the number of slots. The value is your state.

```rust
use shadcn_ui_rs::components::InputOTP;

InputOTP::new(6).aria_label("One-time password").groups([3, 3]).value(state.value.clone()).on_change(|s: &mut State, v: String| s.value = v).build(theme)
```

## Examples

### Invalid

Here any code but 1234 is wrong.

```rust
use shadcn_ui_rs::components::InputOTP;

let wrong = state.value.len() == 4 && state.value != "1234";
let said = match state.value.len() {
    4 if wrong => "Wrong code",
    4 => "Welcome back",
    _ => "Enter your code",
};
col()
    .items_center()
    .gap(12.0)
    .child(InputOTP::new(4).key("otp-invalid").aria_label("Code").value(state.value.clone()).invalid(wrong).on_change(|s: &mut State, v: String| s.value = v).build(theme))
    .child(text(said).color(if wrong { theme.colors.destructive } else { theme.colors.muted_foreground }))
```

### Disabled

```rust
use shadcn_ui_rs::components::InputOTP;

InputOTP::new(4).key("otp-disabled").aria_label("Code").disabled(true).build(theme)
```
