A control that allows the user to toggle between checked and not checked.

## Usage

The checked state is yours. `on_toggle` reports the state a press flipped to.

```rust
use shadcn_rune::components::Switch;

Switch::new().checked(true).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

## Examples

### Small

```rust
use shadcn_rune::components::{Switch, SwitchSize};

Switch::new().size(SwitchSize::Sm).build(theme)
```

### Disabled

```rust
use shadcn_rune::components::Switch;

Switch::new().checked(true).disabled(true).build(theme)
```

### With a label

```rust
use shadcn_rune::components::{Label, Switch};

row().gap(8.0).items_center().child(Switch::new().build(theme)).child(Label::new("Airplane Mode").build(theme))
```
