Combine labels, controls, and help text to compose accessible form fields and grouped inputs.

## Usage

```rust
use shadcn_ui_rs::components::{Field, FieldDescription, Input, field_label};

Field::new()
    .child(field_label("Full name").build(theme))
    .child(Input::new().value(&state.name).placeholder("Evil Rabbit").on_edit(|s: &mut State| &mut s.name).build(theme))
    .child(FieldDescription::new("Use your legal name.").build(theme))
    .build(theme)
```

## Examples

### Horizontal

```rust
use shadcn_ui_rs::components::{Checkbox, Field, FieldOrientation, field_label};

Field::new()
    .orientation(FieldOrientation::Horizontal)
    .child(Checkbox::new().aria_label("Accept terms").build(theme))
    .child(field_label("Accept terms").build(theme))
    .build(theme)
```

### Error

```rust
use shadcn_ui_rs::components::{Field, FieldError, Input, field_label};

Field::new()
    .child(field_label("Email").build(theme))
    .child(Input::new().aria_label("Email").value(&state.email).invalid(true).on_edit(|s: &mut State| &mut s.email).build(theme))
    .child(FieldError::new("Enter a valid email address.").build(theme))
    .build(theme)
```

### Field set

```rust
use shadcn_ui_rs::components::{FieldGroup, FieldSet, field_legend_label};

FieldSet::new().legend(field_legend_label("Address").build(theme)).child(FieldGroup::new().build(theme)).build(theme)
```
