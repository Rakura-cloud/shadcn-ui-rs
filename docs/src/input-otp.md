Accessible one-time password component with copy-paste functionality.

## Usage

`InputOTP::new(length)` takes the number of slots. The value is your state.

```rust
use shadcn_ui_rs::components::InputOTP;

InputOTP::new(6).aria_label("One-time password").groups([3, 3]).value(state.value.clone()).on_change(|s: &mut State, v: String| s.value = v).build(theme)
```

## Examples

### Invalid

```rust
use shadcn_ui_rs::components::InputOTP;

InputOTP::new(4).key("otp-invalid").aria_label("Code").value("12").invalid(true).build(theme)
```

### Disabled

```rust
use shadcn_ui_rs::components::InputOTP;

InputOTP::new(4).key("otp-disabled").aria_label("Code").disabled(true).build(theme)
```
