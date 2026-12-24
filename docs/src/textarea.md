Displays a form textarea or a component that looks like a textarea.

## Usage

Like [`Input`](input.md), the text lives in a `TextEdit` in your state.

```rust
use shadcn_ui_rs::components::Textarea;

Textarea::new().aria_label("Message")
    .value(&state.message)
    .placeholder("Type your message here.")
    .on_edit(|s: &mut State| &mut s.message)
    .build(theme)
```

## Examples

### Disabled and invalid

The second is invalid until it has ten characters.

```rust
use rune::TextEdit;
use shadcn_ui_rs::components::Textarea;

let length = state.message.text.chars().count();
col()
    .w_full()
    .gap(8.0)
    .child(Textarea::new().aria_label("Disabled").value(&TextEdit::new("Disabled")).disabled(true).build(theme).key("disabled"))
    .child(
        Textarea::new().aria_label("Bio")
            .placeholder("Tell us about yourself")
            .value(&state.message)
            .invalid(length < 10)
            .on_edit(|s: &mut State| &mut s.message)
            .build(theme)
            .key("bio"),
    )
    .child(text(format!("{length} characters")).color(theme.colors.muted_foreground))
```
