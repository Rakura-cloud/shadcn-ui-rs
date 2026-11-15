# Button Group

A container that groups related buttons together with consistent styling.

Rust port of the shadcn/ui Button Group. Source: [`button_group.rs`](../../crates/shadcn-rune/src/components/button_group.rs).

![Button Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::{Button, ButtonGroup, Variant};

ButtonGroup::new()
    .child(Button::new("Archive").variant(Variant::Outline).build(theme))
    .child(Button::new("Report").variant(Variant::Outline).build(theme))
    .child(Button::new("Snooze").variant(Variant::Outline).build(theme))
    .build(theme)
```

## Examples

### Vertical

```rust
use shadcn_rune::components::{Button, ButtonGroup, ButtonGroupOrientation, Variant};

ButtonGroup::new()
    .orientation(ButtonGroupOrientation::Vertical)
    .child(Button::new("Top").variant(Variant::Outline).build(theme))
    .child(Button::new("Bottom").variant(Variant::Outline).build(theme))
    .build(theme)
```

### Separator

Use `button_group_separator` between buttons that don't have borders, such as secondary buttons.

```rust
use shadcn_rune::components::{Button, ButtonGroup, ButtonGroupOrientation, Variant, button_group_separator};

ButtonGroup::new()
    .child(Button::new("Copy").variant(Variant::Secondary).build(theme))
    .child(button_group_separator(theme, ButtonGroupOrientation::Horizontal))
    .child(Button::new("Paste").variant(Variant::Secondary).build(theme))
    .build(theme)
```

## Differences from React

Children are built elements (buttons, `ButtonGroupText`, separators). The group squares the
corners the neighbours share, as `[&>*:not(:first-child)]:rounded-l-none` does, and, with
`overlap_borders` (the default, for outline buttons), lets each button overlap the previous by
its 1 pt border where the TSX drops it with `border-l-0`. Turn that off for borderless buttons.

## API reference

### `ButtonGroup`

| Method | Description |
|---|---|
| `new() -> ButtonGroup` | Creates it with shadcn's defaults. |
| `orientation(orientation: Orientation) -> Self` | `horizontal` or `vertical`. |
| `overlap_borders(overlap: bool) -> Self` | Sets `overlap_borders`. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ButtonGroupText`

Base classes: `flex items-center gap-2 rounded-md border bg-muted px-4 text-sm font-medium shadow-xs [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Orientation`

Variants: `Horizontal`, `Vertical`.

### Functions

| Function | Description |
|---|---|
| `button_group_separator(theme: &Theme, orientation: Orientation) -> El` | `ButtonGroupSeparator`: a 1 pt rule in the input colour, stretching the group's cross axis. |
