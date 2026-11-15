A text input field.

## Usage

A text field's content lives in a `TextEdit` that you keep in your state. `value` shows it and `on_edit` tells the input where to find it, so typing, selection and undo all work.

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email")
    .value(&TextEdit::new("Hello"))
    .placeholder("Email")
    .on_edit(|s: &mut State| &mut s.text)
    .build(theme)
```

## Examples

### Disabled

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email").value(&TextEdit::new("Disabled")).disabled(true).build(theme)
```

### Invalid

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email").value(&TextEdit::new("not-an-email")).invalid(true).build(theme)
```

### Reacting to changes and Enter

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email")
    .value(&TextEdit::new(""))
    .on_edit(|s: &mut State| &mut s.text)
    .on_change(|s: &mut State, _tx| s.count += 1)
    .on_submit(|s: &mut State, _tx| s.on = true)
    .build(theme)
```
