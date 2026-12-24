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

This one is invalid until it holds an `@`.

```rust
use shadcn_ui_rs::components::Input;

Input::new().aria_label("Email")
    .placeholder("name@example.com")
    .value(&state.name)
    .invalid(!state.name.text.contains('@'))
    .on_edit(|s: &mut State| &mut s.name)
    .build(theme)
```

### Reacting to changes and Enter

```rust
use shadcn_ui_rs::components::Input;

let said = if state.value.is_empty() { format!("{} changes, press Enter to send", state.count) } else { format!("Sent: {}", state.value) };
col()
    .w_full()
    .gap(8.0)
    .child(
        Input::new().aria_label("Message")
            .placeholder("Say something")
            .value(&state.message)
            .on_edit(|s: &mut State| &mut s.message)
            .on_change(|s: &mut State, _tx| {
                s.count += 1;
                s.value.clear();
            })
            .on_submit(|s: &mut State, _tx| s.value = s.message.text.to_string())
            .build(theme),
    )
    .child(text(said).color(theme.colors.muted_foreground))
```
