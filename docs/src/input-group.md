Display additional information or actions to an input or textarea.

## Usage

An `InputGroup` wraps one control and any number of addons. Build the control with `input_group_input().aria_label("Search")` so it drops its own border.

```rust
use rune::TextEdit;
use shadcn_rune::{components::{InputGroup, InputGroupAddon, input_group_input}, icons};

InputGroup::new()
    .control(input_group_input().value(&TextEdit::new("")).placeholder("Search...").on_edit(|s: &mut State| &mut s.query).build(theme))
    .addon(InputGroupAddon::new().icon(&icons::SEARCH, theme))
    .build(theme)
```

## Examples

### Addon at the end

```rust
use rune::TextEdit;
use shadcn_rune::{components::{InputGroup, InputGroupAddon, InputGroupAlign, input_group_input}, icons};

InputGroup::new()
    .control(input_group_input().value(&TextEdit::new("")).placeholder("Enter your email").build(theme))
    .addon(InputGroupAddon::new().align(InputGroupAlign::InlineEnd).icon(&icons::CIRCLE_CHECK, theme))
    .build(theme)
```

### Invalid

```rust
use rune::TextEdit;
use shadcn_rune::components::{InputGroup, input_group_input};

InputGroup::new().invalid(true).control(input_group_input().aria_label("Search").value(&TextEdit::new("oops")).build(theme)).build(theme)
```
