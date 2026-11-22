# Checkbox

A control that allows the user to toggle between checked and not checked.

Rust port of the shadcn/ui Checkbox. Source: [`checkbox.rs`](../../crates/shadcn-rune/src/components/checkbox.rs).

![Checkbox](../screenshots/scenes/forms.png)

_Shown in the `forms` gallery scene (full page, click to open)._

## Usage

The checked state is yours. `on_toggle` reports the state a press flipped to.

```rust
use shadcn_rune::components::Checkbox;

Checkbox::new().aria_label("Accept terms").checked(state.on).on_toggle(|s: &mut State, checked: bool| s.on = checked).build(theme)
```

## Examples

### Indeterminate

```rust
use shadcn_rune::components::Checkbox;

Checkbox::new().aria_label("Accept terms").indeterminate(true).build(theme)
```

### Disabled

```rust
use shadcn_rune::components::Checkbox;

Checkbox::new().aria_label("Accept terms").disabled(true).build(theme)
```

### Invalid

```rust
use shadcn_rune::components::Checkbox;

Checkbox::new().aria_label("Accept terms").invalid(true).build(theme)
```

### With a label

```rust
use shadcn_rune::components::{Checkbox, Label};

row()
    .gap(8.0)
    .items_center()
    .child(Checkbox::new().aria_label("Accept terms and conditions").checked(state.on).on_toggle(|s: &mut State, c: bool| s.on = c).build(theme))
    .child(Label::new("Accept terms and conditions").build(theme))
```

## Differences from React

The class strings are the TSX file's, in the same order (base, checked, consumer), so
tailwind-merge-lite resolves overrides exactly as the web's `cn()` does. Layout uses Rune
points 1:1 with CSS pixels.

## API reference

### `Checkbox`

A shadcn Checkbox. Build it with `Checkbox::build`; the checked state lives in the builder,
and `on_toggle` reports the state a press flipped to.

```ignore
Checkbox::new().checked(s.forms.agree).on_toggle(|s: &mut State, checked| s.forms.agree = checked).build(&theme)
```

| Method | Description |
|---|---|
| `new() -> Checkbox` | Creates it with shadcn's defaults. |
| `checked(checked: bool) -> Self` | Whether it is checked. The caller owns this state. |
| `indeterminate(indeterminate: bool) -> Self` | Sets `indeterminate`. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_toggle<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when toggled, with the app state and the new state. |
| `on_toggle_tx<S: 'static>(f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self` | Like `on_toggle`, with a `Tx` for scheduling work. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
