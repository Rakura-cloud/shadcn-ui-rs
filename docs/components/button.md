# Button

Port of the shadcn/ui [Button](https://ui.shadcn.com/docs/components/button) component. Source: [`button.rs`](../../crates/shadcn-rune/src/components/button.rs).

![Button](../screenshots/scenes/buttons.png)

_Shown in the `buttons` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Button, Size, Variant};
```

## Usage

From the gallery (`examples/gallery/src/buttons.rs`):

```rust
Button::new("New").icon(&PLUS).on_press(click).build(theme)
```

## Notes

The class strings are the ones in the TSX file, in the same order (base, variant, size,
consumer class), so tailwind-merge-lite resolves overrides exactly as the web's `cn()` does.
Layout uses Rune points 1:1 with CSS pixels.

## API

### `Button`

A shadcn Button. Build it with `Button::build`; handlers are type-erased and attached last,
as in the rest of Rune's component builders.

```ignore
Button::new("Save").variant(Variant::Outline).on_press(|s: &mut State| s.save()).build(&theme)
```

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Button` | Creates it with the given arguments. |
| `icon_only(icon: &'static Icon) -> Button` | Shows only the icon. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `size(size: Size) -> Self` | The `size` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `backdrop(color: Color) -> Self` | Sets `backdrop`. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `inherited_text(color: Color) -> Self` | Sets `inherited_text`. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |
| `on_press_tx<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Self` | Like `on_press`, with a `Tx` for scheduling work. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Variant`

`variants.variant` in the TSX file.

Variants: `Default`, `Destructive`, `Outline`, `Secondary`, `Ghost`, `Link`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `Size`

`variants.size` in the TSX file.

Variants: `Default`, `Xs`, `Sm`, `Lg`, `Icon`, `IconXs`, `IconSm`, `IconLg`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |
| `is_icon() -> bool` | Sets `is_icon`. |

### Functions

| Function | Description |
|---|---|
| `composite(top: Color, bottom: Color) -> Color` | Source-over in the window's blend space, re-exported for consumers that composite hover colours themselves. |
