# Input

A text input field.

Rust port of the shadcn/ui Input. Source: [`input.rs`](../../crates/shadcn-rune/src/components/input.rs).

![Input](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

A text field's content lives in a `TextEdit` that you keep in your state. `value` shows it and `on_edit` tells the input where to find it, so typing, selection and undo all work.

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email")
    .value(&TextEdit::new("Hello"))
    .placeholder("Email")
    .on_edit(|s: &mut State| &mut s.text)
    .build(theme)
```

## Examples

### Disabled

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email").value(&TextEdit::new("Disabled")).disabled(true).build(theme)
```

### Invalid

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email").value(&TextEdit::new("not-an-email")).invalid(true).build(theme)
```

### Reacting to changes and Enter

```rust
use rune::TextEdit;
use shadcn_rune::components::Input;

Input::new().aria_label("Email")
    .value(&TextEdit::new(""))
    .on_edit(|s: &mut State| &mut s.text)
    .on_change(|s: &mut State, _tx| s.count += 1)
    .on_submit(|s: &mut State, _tx| s.on = true)
    .build(theme)
```

## API reference

### `Input`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `value(edit: &TextEdit) -> Self` | The current value. The caller owns this state. |
| `placeholder(placeholder: impl Into<String>) -> Self` | Placeholder text shown while empty. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_edit<S: 'static>(f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self` | Called as the text is edited. |
| `on_change<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `on_submit<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Self` | Called on Enter. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
