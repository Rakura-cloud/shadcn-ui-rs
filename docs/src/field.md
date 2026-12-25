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

Give the label the same handler, as a press on a `<label>` reaches its control.

```rust
use shadcn_ui_rs::components::{Checkbox, Field, FieldOrientation, field_label};

Field::new()
    .orientation(FieldOrientation::Horizontal)
    .child(Checkbox::new().aria_label("Accept terms").checked(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme))
    .child(field_label("Accept terms").on_press(|s: &mut State| s.on = !s.on).build(theme))
    .build(theme)
```

### Error

Check the text as it is typed: the error goes away with the first valid address.

```rust
use shadcn_ui_rs::components::{Field, FieldError, Input, field_label};

let valid = state.email.text.split_once('@').is_some_and(|(name, host)| !name.is_empty() && host.contains('.'));
let field = Field::new()
    .child(field_label("Email").build(theme))
    .child(Input::new().aria_label("Email").placeholder("name@example.com").value(&state.email).invalid(!valid).on_edit(|s: &mut State| &mut s.email).build(theme));
if valid { field } else { field.child(FieldError::new("Enter a valid email address.").build(theme)) }.build(theme)
```

### Field set

```rust
use shadcn_ui_rs::components::{Field, FieldGroup, FieldSet, Input, field_label, field_legend_label};

FieldSet::new()
    .legend(field_legend_label("Address").build(theme))
    .child(
        FieldGroup::new()
            .child(
                Field::new()
                    .child(field_label("Street").build(theme))
                    .child(Input::new().aria_label("Street").value(&state.text).on_edit(|s: &mut State| &mut s.text).build(theme))
                    .build(theme),
            )
            .child(
                Field::new()
                    .child(field_label("City").build(theme))
                    .child(Input::new().aria_label("City").value(&state.name).on_edit(|s: &mut State| &mut s.name).build(theme))
                    .build(theme),
            )
            .build(theme),
    )
    .build(theme)
```
