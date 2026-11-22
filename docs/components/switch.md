# Switch

A control that allows the user to toggle between checked and not checked.

Rust port of the shadcn/ui Switch. Source: [`switch.rs`](../../crates/shadcn-rune/src/components/switch.rs).

![Switch](../screenshots/scenes/forms.png)

_Shown in the `forms` gallery scene (full page, click to open)._

## Usage

The checked state is yours. `on_toggle` reports the state a press flipped to.

```rust
use shadcn_rune::components::Switch;

Switch::new().aria_label("Airplane Mode").checked(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

## Examples

### Small

```rust
use shadcn_rune::components::{Switch, SwitchSize};

Switch::new().aria_label("Airplane Mode").size(SwitchSize::Sm).build(theme)
```

### Disabled

```rust
use shadcn_rune::components::Switch;

Switch::new().aria_label("Airplane Mode").checked(true).disabled(true).build(theme)
```

### With a label

```rust
use shadcn_rune::components::{Label, Switch};

row().gap(8.0).items_center().child(Switch::new().aria_label("Airplane Mode").build(theme)).child(Label::new("Airplane Mode").build(theme))
```

## Differences from React

The class strings are the TSX file's, in the same order (base, checked, consumer). The track
and thumb geometry (18.4 x 32 default, 14 x 24 small; thumb 16 pt, translating `calc(100% - 2px)`)
is Rune points 1:1 with CSS pixels, and the thumb springs on `Spring::SNAPPY`.

## API reference

### `Switch`

A shadcn Switch. Build it with `Switch::build`; the checked state lives in the builder, and
`on_toggle` reports the state a press flipped to.

```ignore
Switch::new().checked(s.forms.dark_mode).on_toggle(|s: &mut State, checked: bool| s.forms.dark_mode = checked).build(&theme)
```

| Method | Description |
|---|---|
| `new() -> Switch` | Creates it with shadcn's defaults. |
| `checked(checked: bool) -> Self` | Whether it is checked. The caller owns this state. |
| `size(size: Size) -> Self` | The `size` prop. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_toggle<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when toggled, with the app state and the new state. |
| `on_toggle_tx<S: 'static>(f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self` | Like `on_toggle`, with a `Tx` for scheduling work. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Size`

`sm` / `default`, the TSX `size` prop.

Variants: `Default`, `Sm`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
