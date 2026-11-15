# Checkbox

Port of the shadcn/ui [Checkbox](https://ui.shadcn.com/docs/components/checkbox) component. Source: [`checkbox.rs`](../../crates/shadcn-rune/src/components/checkbox.rs).

![Checkbox](../screenshots/scenes/forms.png)

_Shown in the `forms` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Checkbox};
```

## Usage

From the gallery (`examples/gallery/src/forms.rs`):

```rust
Checkbox::new().checked(state.checkbox).on_toggle(toggle_checkbox).build(theme)
```

## Notes

The class strings are the TSX file's, in the same order (base, checked, consumer), so
tailwind-merge-lite resolves overrides exactly as the web's `cn()` does. Layout uses Rune
points 1:1 with CSS pixels.

## API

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
| `on_toggle_tx<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Self` | Like `on_toggle`, with a `Tx` for scheduling work. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
