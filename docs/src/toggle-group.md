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

`spacing` separates the items instead of joining them. Whether one or several can be on is up to your handler: here it is one.

```rust
use shadcn_ui_rs::components::{Toggle, ToggleGroup, ToggleVariant};

let mut group = ToggleGroup::new().variant(ToggleVariant::Outline).spacing(2.0);
for (i, label) in ["Day", "Week", "Month"].into_iter().enumerate() {
    group = group.item(Toggle::new(label).pressed(state.index == i).on_toggle(move |s: &mut State, _| s.index = i));
}
group.build(theme)
```
