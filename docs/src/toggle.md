A two-state button that can be either on or off.

## Usage

Whether it is pressed is your state.

```rust
use shadcn_ui_rs::{components::Toggle, icons};

Toggle::new("Italic").icon(&icons::ITALIC).pressed(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

## Examples

### Outline

```rust
use shadcn_ui_rs::components::{Toggle, ToggleVariant};

Toggle::new("Outline").variant(ToggleVariant::Outline).pressed(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

### Sizes

```rust
use shadcn_ui_rs::components::{Toggle, ToggleSize};

row()
    .gap(8.0)
    .items_center()
    .child(Toggle::new("Small").size(ToggleSize::Sm).pressed(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme))
    .child(Toggle::new("Large").size(ToggleSize::Lg).pressed(state.open).on_toggle(|s: &mut State, on: bool| s.open = on).build(theme))
```

### Icon only

```rust
use shadcn_ui_rs::{components::Toggle, icons};

Toggle::icon_only(&icons::BOLD).aria_label("Toggle bold").pressed(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

### Disabled

```rust
use shadcn_ui_rs::components::Toggle;

Toggle::new("Disabled").disabled(true).build(theme)
```
