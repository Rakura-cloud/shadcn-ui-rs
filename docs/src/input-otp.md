Accessible one-time password component with copy-paste functionality.

## Usage

`InputOTP::new(length)` takes the number of slots. The code is a `TextEdit` in your state, as for an [Input](input.md): `on_edit` reaches it, and `on_change` runs after each edit.

```rust
use shadcn_ui_rs::components::InputOTP;

InputOTP::new(6).aria_label("One-time password").groups([3, 3]).value(&state.code).on_edit(|s: &mut State| &mut s.code).build(theme)
```

## Examples

### Invalid

Here any code but 1234 is wrong.

```rust
use shadcn_ui_rs::components::InputOTP;

let code = state.code.text.as_str();
let wrong = code.len() == 4 && code != "1234";
let said = match code.len() {
    4 if wrong => "Wrong code",
    4 => "Welcome back",
    _ => "Enter your code",
};
col()
    .items_center()
    .gap(12.0)
    .child(InputOTP::new(4).key("otp-invalid").aria_label("Code").value(&state.code).invalid(wrong).on_edit(|s: &mut State| &mut s.code).build(theme))
    .child(text(said).color(if wrong { theme.colors.destructive } else { theme.colors.muted_foreground }))
```

### Disabled

```rust
use shadcn_ui_rs::components::InputOTP;

InputOTP::new(4).key("otp-disabled").aria_label("Code").disabled(true).build(theme)
```
