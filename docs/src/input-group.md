Display additional information or actions to an input or textarea.

## Usage

An `InputGroup` wraps one control and any number of addons. Build the control with `input_group_input().aria_label("Search")` so it drops its own border.

```rust
use shadcn_ui_rs::{components::{InputGroup, InputGroupAddon, input_group_input}, icons};

InputGroup::new()
    .control(input_group_input().value(&state.query).placeholder("Search...").on_edit(|s: &mut State| &mut s.query).build(theme))
    .addon(InputGroupAddon::new().icon(&icons::SEARCH, theme))
    .build(theme)
```

## Examples

### Addon at the end

```rust
use shadcn_ui_rs::{components::{InputGroup, InputGroupAddon, InputGroupAlign, input_group_input}, icons};

let valid = state.email.text.contains('@');
InputGroup::new()
    .control(input_group_input().aria_label("Email").value(&state.email).placeholder("Enter your email").on_edit(|s: &mut State| &mut s.email).build(theme))
    .addon(InputGroupAddon::new().align(InputGroupAlign::InlineEnd).icon(if valid { &icons::CIRCLE_CHECK } else { &icons::INFO }, theme))
    .build(theme)
```

### Invalid

```rust
use shadcn_ui_rs::components::{InputGroup, input_group_input};

// Invalid while it is empty.
InputGroup::new()
    .invalid(state.name.text.is_empty())
    .control(input_group_input().aria_label("Name").placeholder("Required").value(&state.name).on_edit(|s: &mut State| &mut s.name).build(theme))
    .build(theme)
```

### With a button

```rust
use rune::TextEdit;
use shadcn_ui_rs::components::{InputGroup, InputGroupAddon, InputGroupAlign, InputGroupButtonSize, input_group_button, input_group_input};

InputGroup::new()
    .control(input_group_input().aria_label("Tag").placeholder("Type something").value(&state.text).on_edit(|s: &mut State| &mut s.text).build(theme))
    .addon(
        InputGroupAddon::new().align(InputGroupAlign::InlineEnd).button(
            input_group_button("Clear", InputGroupButtonSize::Xs, theme).disabled(state.text.text.is_empty()).on_press(|s: &mut State| s.text = TextEdit::new("")).build(theme),
        ),
    )
    .build(theme)
```
