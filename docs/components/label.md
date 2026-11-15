# Label

Port of the shadcn/ui [Label](https://ui.shadcn.com/docs/components/label) component. Source: [`label.rs`](../../crates/shadcn-rune/src/components/label.rs).

![Label](../screenshots/scenes/forms.png)

_Shown in the `forms` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Label};
```

## Usage

From the gallery (`examples/gallery/src/forms.rs`):

```rust
Label::new("Toggle me").on_press(|s: &mut App| toggle_checkbox(s, false)).build(theme)
```

## Notes

Association with a control (clicking the label toggles/focuses it) is left to the app: Rune
has no implicit label-control pairing, and wiring one up here would require a control handle
this component does not own. Pass `htmlFor`-equivalent via the app's own press handler if needed.

## API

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
