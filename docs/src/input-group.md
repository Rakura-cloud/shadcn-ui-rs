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

InputGroup::new()
    .control(input_group_input().value(&state.email).placeholder("Enter your email").on_edit(|s: &mut State| &mut s.email).build(theme))
    .addon(InputGroupAddon::new().align(InputGroupAlign::InlineEnd).icon(&icons::CIRCLE_CHECK, theme))
    .build(theme)
```

### Invalid

```rust
use shadcn_ui_rs::components::{InputGroup, input_group_input};

InputGroup::new().invalid(true).control(input_group_input().aria_label("Search").value(&state.name).on_edit(|s: &mut State| &mut s.name).build(theme)).build(theme)
```
