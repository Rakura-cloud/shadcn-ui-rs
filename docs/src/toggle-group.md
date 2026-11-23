A set of two-state buttons that can be toggled on or off.

## Usage

Each item is a [`Toggle`](toggle.md); pass them unbuilt.

```rust
use shadcn_ui_rs::{components::{Toggle, ToggleGroup, ToggleVariant}, icons};

ToggleGroup::new()
    .variant(ToggleVariant::Outline)
    .item(Toggle::icon_only(&icons::BOLD).aria_label("Toggle bold").pressed(state.on).on_toggle(|s: &mut State, v: bool| s.on = v))
    .item(Toggle::icon_only(&icons::UNDERLINE).aria_label("Toggle underline").pressed(state.open).on_toggle(|s: &mut State, v: bool| s.open = v))
    .build(theme)
```

## Examples

### Spacing

`spacing` separates the items instead of joining them.

```rust
use shadcn_ui_rs::components::{Toggle, ToggleGroup, ToggleVariant};

ToggleGroup::new().variant(ToggleVariant::Outline).spacing(8.0).item(Toggle::new("A")).item(Toggle::new("B")).build(theme)
```
