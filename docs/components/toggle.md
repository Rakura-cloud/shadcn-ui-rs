# Toggle

A two-state button that can be either on or off.

Rust port of the shadcn/ui Toggle. Source: [`toggle.rs`](../../crates/shadcn-rune/src/components/toggle.rs).

![Toggle](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

Whether it is pressed is your state.

```rust
use shadcn_rune::{components::Toggle, icons};

Toggle::new("Italic").icon(&icons::BOLD).pressed(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

## Examples

### Outline

```rust
use shadcn_rune::components::{Toggle, ToggleVariant};

Toggle::new("Outline").variant(ToggleVariant::Outline).build(theme)
```

### Sizes

```rust
use shadcn_rune::components::{Toggle, ToggleSize};

row().gap(8.0).child(Toggle::new("Small").size(ToggleSize::Sm).build(theme)).child(Toggle::new("Large").size(ToggleSize::Lg).build(theme))
```

### Icon only

```rust
use shadcn_rune::{components::Toggle, icons};

Toggle::icon_only(&icons::BOLD).aria_label("Toggle bold").build(theme)
```

### Disabled

```rust
use shadcn_rune::components::Toggle;

Toggle::new("Disabled").disabled(true).build(theme)
```

## Differences from React

The pressed state lives in the caller's state and comes in with `Toggle::pressed`;
`Toggle::on_toggle` reports the state a press flipped it to. `data-[state=on]:` classes are
applied as plain classes while pressed.

## API reference

### `Toggle`

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Toggle` | Creates it with the given arguments. |
| `icon_only(icon: &'static Icon) -> Toggle` | Shows only the icon. |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `size(size: Size) -> Self` | The `size` prop. |
| `pressed(pressed: bool) -> Self` | Sets `pressed`. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `corners(corners: [f32; 4]) -> Self` | Sets `corners`. |
| `on_toggle<S: 'static>(f: impl Fn(&mut S, bool) + 'static) -> Self` | Called when toggled, with the app state and the new state. |
| `on_toggle_tx<S: 'static>(f: impl Fn(&mut S, &mut Tx) + 'static) -> Self` | Like `on_toggle`, with a `Tx` for scheduling work. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Variant`

Variants: `Default`, `Outline`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `Size`

Variants: `Default`, `Sm`, `Lg`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |
