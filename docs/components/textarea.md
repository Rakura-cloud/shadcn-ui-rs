# Textarea

Displays a form textarea or a component that looks like a textarea.

Rust port of the shadcn/ui Textarea. Source: [`textarea.rs`](../../crates/shadcn-rune/src/components/textarea.rs).

![Textarea](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

Like [`Input`](input.md), the text lives in a `TextEdit` in your state.

```rust
use rune::TextEdit;
use shadcn_rune::components::Textarea;

Textarea::new().aria_label("Message")
    .value(&TextEdit::new(""))
    .placeholder("Type your message here.")
    .on_edit(|s: &mut State| &mut s.text)
    .build(theme)
```

## Examples

### Disabled and invalid

```rust
use rune::TextEdit;
use shadcn_rune::components::Textarea;

col()
    .gap(8.0)
    .child(Textarea::new().aria_label("Message").value(&TextEdit::new("Disabled")).disabled(true).build(theme))
    .child(Textarea::new().aria_label("Message").value(&TextEdit::new("Invalid")).invalid(true).build(theme))
```

## Differences from React

`field-sizing-content` is what Rune's multi-line text input does: it grows with its text.

## API reference

### `Textarea`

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
