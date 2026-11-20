# Label

Renders an accessible label associated with controls.

Rust port of the shadcn/ui Label. Source: [`label.rs`](../../crates/shadcn-rune/src/components/label.rs).

![Label](../screenshots/scenes/forms.png)

_Shown in the `forms` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::Label;

Label::new("Your email address").build(theme)
```

## Examples

### Press to toggle a control

`on_press` lets a label forward a press to its control, as clicking a `<label>` does.

```rust
use shadcn_rune::components::{Checkbox, Label};

row()
    .gap(8.0)
    .items_center()
    .child(Checkbox::new().aria_label("Accept terms").checked(state.on).on_toggle(|s: &mut State, c: bool| s.on = c).build(theme))
    .child(Label::new("Accept terms").on_press(|s: &mut State| s.on = !s.on).build(theme))
```

### Disabled

```rust
use shadcn_rune::components::Label;

Label::new("Disabled").disabled(true).build(theme)
```

## Differences from React

Association with a control (clicking the label toggles/focuses it) is left to the app: Rune
has no implicit label-control pairing, and wiring one up here would require a control handle
this component does not own. Pass `htmlFor`-equivalent via the app's own press handler if needed.

## API reference

### `Label`

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Label` | Creates it with the given arguments. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
