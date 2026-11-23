A container that groups related buttons together with consistent styling.

## Usage

```rust
use shadcn_ui_rs::components::{Button, ButtonGroup, Variant};

ButtonGroup::new()
    .child(Button::new("Archive").variant(Variant::Outline).build(theme))
    .child(Button::new("Report").variant(Variant::Outline).build(theme))
    .child(Button::new("Snooze").variant(Variant::Outline).build(theme))
    .build(theme)
```

## Examples

### Vertical

```rust
use shadcn_ui_rs::components::{Button, ButtonGroup, ButtonGroupOrientation, Variant};

ButtonGroup::new()
    .orientation(ButtonGroupOrientation::Vertical)
    .child(Button::new("Top").variant(Variant::Outline).build(theme))
    .child(Button::new("Bottom").variant(Variant::Outline).build(theme))
    .build(theme)
```

### Separator

Use `button_group_separator` between buttons that don't have borders, such as secondary buttons.

```rust
use shadcn_ui_rs::components::{Button, ButtonGroup, ButtonGroupOrientation, Variant, button_group_separator};

ButtonGroup::new()
    .child(Button::new("Copy").variant(Variant::Secondary).build(theme))
    .child(button_group_separator(theme, ButtonGroupOrientation::Horizontal))
    .child(Button::new("Paste").variant(Variant::Secondary).build(theme))
    .build(theme)
```
