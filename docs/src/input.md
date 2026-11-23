A text input field.

## Usage

A text field's content lives in a `TextEdit` that you keep in your state. `value` shows it and `on_edit` tells the input where to find it, so typing, selection and undo all work.

```rust
use shadcn_ui_rs::components::Input;

Input::new().aria_label("Email")
    .value(&state.email)
    .placeholder("Email")
    .on_edit(|s: &mut State| &mut s.email)
    .build(theme)
```

## Examples

### Disabled

```rust
use rune::TextEdit;
use shadcn_ui_rs::components::Input;

Input::new().aria_label("Email").value(&TextEdit::new("Disabled")).disabled(true).build(theme)
```

### Invalid

```rust
use shadcn_ui_rs::components::Input;

Input::new().aria_label("Email").value(&state.name).invalid(true).on_edit(|s: &mut State| &mut s.name).build(theme)
```

### Reacting to changes and Enter

```rust
use shadcn_ui_rs::components::Input;

Input::new().aria_label("Email")
    .value(&state.message)
    .on_edit(|s: &mut State| &mut s.message)
    .on_change(|s: &mut State, _tx| s.count += 1)
    .on_submit(|s: &mut State, _tx| s.on = true)
    .build(theme)
```
