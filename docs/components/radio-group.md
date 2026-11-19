# Radio Group

A set of checkable buttons where no more than one can be checked at a time.

Rust port of the shadcn/ui Radio Group. Source: [`radio_group.rs`](../../crates/shadcn-rune/src/components/radio_group.rs).

![Radio Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

Which item is checked is your state. Give each item `checked` and an `on_select` that stores its value.

```rust
use shadcn_rune::components::{Label, RadioGroup, RadioGroupItem};

let item = |value: usize, label: &str| {
    row()
        .gap(12.0)
        .items_center()
        .child(RadioGroupItem::new().aria_label(label.to_string()).checked(state.index == value).on_select(move |s: &mut State| s.index = value).build(theme))
        .child(Label::new(label.to_string()).build(theme))
};
RadioGroup::new().child(item(0, "Default")).child(item(1, "Comfortable")).child(item(2, "Compact")).build(theme)
```

## Examples

### Disabled and invalid

```rust
use shadcn_rune::components::RadioGroupItem;

row().gap(12.0).child(RadioGroupItem::new().aria_label("Option").disabled(true).build(theme)).child(RadioGroupItem::new().aria_label("Option").invalid(true).build(theme))
```

## Differences from React

The group is its `grid gap-3` box; the selected value lives in the caller's state, and each
`RadioGroupItem` is told whether it is the selected one and what selecting it does, as
`super::Checkbox` is told its state. The indicator is Lucide's `CircleIcon` at `size-2`.

## API reference

### `RadioGroup`

`grid gap-3`; its items take arrow keys (Rune's focus group selects as it moves).

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `style(&self, theme: &Theme) -> Style` | Applies a `Style` directly. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `RadioGroupItem`

| Method | Description |
|---|---|
| `new() -> RadioGroupItem` | Creates it with shadcn's defaults. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `checked(checked: bool) -> Self` | Whether it is checked. The caller owns this state. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_select<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Called when an entry is picked. |
| `on_select_tx<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Self` | Handler for `select tx`. Receives the app state. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
