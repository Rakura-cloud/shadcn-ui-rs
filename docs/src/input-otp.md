Accessible one-time password component with copy-paste functionality.

## Usage

`InputOTP::new(length)` takes the number of slots. The value is your state.

```rust
use shadcn_rune::components::InputOTP;

InputOTP::new(6).groups([3, 3]).value(String::new()).on_change(|s: &mut State, v: String| s.value = v).build(theme)
```

## Examples

### Invalid

```rust
use shadcn_rune::components::InputOTP;

InputOTP::new(4).value("12").invalid(true).build(theme)
```

### Disabled

```rust
use shadcn_rune::components::InputOTP;

InputOTP::new(4).disabled(true).build(theme)
```
