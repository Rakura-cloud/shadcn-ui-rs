# Button

Displays a button or a component that looks like a button.

Rust port of the shadcn/ui Button. Source: [`button.rs`](../../crates/shadcn-rune/src/components/button.rs).

![Button](../screenshots/scenes/buttons.png)

_Shown in the `buttons` gallery scene (full page, click to open)._

## Usage

`Button::new(label)` takes the text. Pass handlers with `on_press`; they receive your app state, the same one you pass to `AppSpec`.

```rust
use shadcn_rune::components::Button;

Button::new("Button").on_press(|s: &mut State| s.count += 1).build(theme)
```

## Examples

### Variants

```rust
use shadcn_rune::components::{Button, Variant};

row()
    .gap(8.0)
    .flex_wrap()
    .justify_center()
    .child(Button::new("Default").build(theme))
    .child(Button::new("Destructive").variant(Variant::Destructive).build(theme))
    .child(Button::new("Outline").variant(Variant::Outline).build(theme))
    .child(Button::new("Secondary").variant(Variant::Secondary).build(theme))
    .child(Button::new("Ghost").variant(Variant::Ghost).build(theme))
    .child(Button::new("Link").variant(Variant::Link).build(theme))
```

### Sizes

`Size::Xs`, `Sm`, `Default` and `Lg` are text sizes. `Icon`, `IconXs`, `IconSm` and `IconLg` are square, for buttons that hold only an icon.

```rust
use shadcn_rune::components::{Button, Size, Variant};

row()
    .gap(8.0)
    .child(Button::new("Small").variant(Variant::Outline).size(Size::Sm).build(theme))
    .child(Button::new("Default").variant(Variant::Outline).build(theme))
    .child(Button::new("Large").variant(Variant::Outline).size(Size::Lg).build(theme))
```

### With an icon

```rust
use shadcn_rune::{components::{Button, Variant}, icons};

Button::new("New").variant(Variant::Outline).icon(&icons::PLUS).build(theme)
```

### Icon only

`icon_only` makes a square icon button. Give it an accessible name with `aria_label`.

```rust
use shadcn_rune::{components::{Button, Size, Variant}, icons};

Button::icon_only(&icons::PLUS).variant(Variant::Outline).size(Size::Icon).aria_label("Add").build(theme)
```

### Disabled

```rust
use shadcn_rune::components::Button;

Button::new("Disabled").disabled(true).build(theme)
```

### Async work

`on_press_tx` also gives you the `Tx`, to schedule follow-up work such as a timer.

```rust
use std::time::Duration;
use shadcn_rune::components::Button;

Button::new("Save").on_press_tx(|s: &mut State, tx| { s.on = true; tx.wake_after(Duration::from_secs(2)); }).build(theme)
```

## Differences from React

The class strings are the ones in the TSX file, in the same order (base, variant, size,
consumer class), so tailwind-merge-lite resolves overrides exactly as the web's `cn()` does.
Layout uses Rune points 1:1 with CSS pixels.

## API reference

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
