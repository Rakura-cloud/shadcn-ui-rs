# Toggle Group

A set of two-state buttons that can be toggled on or off.

Rust port of the shadcn/ui Toggle Group. Source: [`toggle_group.rs`](../../crates/shadcn-rune/src/components/toggle_group.rs).

![Toggle Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

Each item is a [`Toggle`](toggle.md); pass them unbuilt.

```rust
use shadcn_rune::{components::{Toggle, ToggleGroup, ToggleVariant}, icons};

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
use shadcn_rune::components::{Toggle, ToggleGroup, ToggleVariant};

ToggleGroup::new().variant(ToggleVariant::Outline).spacing(8.0).item(Toggle::new("A")).item(Toggle::new("B")).build(theme)
```

## Differences from React

The group gives every item its `variant` and `size` (the TSX's context) and, at `spacing` 0,
joins them: inner corners square, shadow off, and for `outline` the shared border drawn once
(an item overlaps its neighbour by the 1 pt border, as `border-l-0` leaves it). Which items are
on is the caller's state: pass each `Toggle` its `pressed`, and let `on_toggle` pick the
single or multiple rule.

## API reference

### `ToggleGroup`

| Method | Description |
|---|---|
| `new() -> ToggleGroup` | Creates it with shadcn's defaults. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `size(size: Size) -> Self` | The `size` prop. |
| `spacing(spacing: f32) -> Self` | Sets `spacing`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `item(item: Toggle) -> Self` | Adds one item. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
