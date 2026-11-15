Displays a form textarea or a component that looks like a textarea.

## Usage

Like [`Input`](input.md), the text lives in a `TextEdit` in your state.

```rust
use rune::TextEdit;
use shadcn_rune::components::Textarea;

Textarea::new().aria_label("Message")
    .value(&TextEdit::new(""))
    .placeholder("Type your message here.")
    .on_edit(|s: &mut State| &mut s.text)
    .build(theme)
```

## Examples

### Disabled and invalid

```rust
use rune::TextEdit;
use shadcn_rune::components::Textarea;

col()
    .gap(8.0)
    .child(Textarea::new().aria_label("Message").value(&TextEdit::new("Disabled")).disabled(true).build(theme))
    .child(Textarea::new().aria_label("Message").value(&TextEdit::new("Invalid")).invalid(true).build(theme))
```
