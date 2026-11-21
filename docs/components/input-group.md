# Input Group

Display additional information or actions to an input or textarea.

Rust port of the shadcn/ui Input Group. Source: [`input_group.rs`](../../crates/shadcn-rune/src/components/input_group.rs).

![Input Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Usage

An `InputGroup` wraps one control and any number of addons. Build the control with `input_group_input().aria_label("Search")` so it drops its own border.

```rust
use shadcn_rune::{components::{InputGroup, InputGroupAddon, input_group_input}, icons};

InputGroup::new()
    .control(input_group_input().value(&state.query).placeholder("Search...").on_edit(|s: &mut State| &mut s.query).build(theme))
    .addon(InputGroupAddon::new().icon(&icons::SEARCH, theme))
    .build(theme)
```

## Examples

### Addon at the end

```rust
use shadcn_rune::{components::{InputGroup, InputGroupAddon, InputGroupAlign, input_group_input}, icons};

InputGroup::new()
    .control(input_group_input().value(&state.email).placeholder("Enter your email").on_edit(|s: &mut State| &mut s.email).build(theme))
    .addon(InputGroupAddon::new().align(InputGroupAlign::InlineEnd).icon(&icons::CIRCLE_CHECK, theme))
    .build(theme)
```

### Invalid

```rust
use shadcn_rune::components::{InputGroup, input_group_input};

InputGroup::new().invalid(true).control(input_group_input().aria_label("Search").value(&state.name).on_edit(|s: &mut State| &mut s.name).build(theme)).build(theme)
```

## Differences from React

The TSX styles the field from the group with `has-[…]` selectors; Rune has no parent
selectors, so the group is told what it holds: `InputGroup::control` takes the field (built
with `input_group_input` or `input_group_textarea`), `InputGroup::addon` the addons, and
the group lays them out by `align`, pulls the field's padding in beside inline addons, and
draws the focus ring when focus is anywhere inside (`focus_within_ring`). The ring colour
changes, the border colour does not. `ml-auto` on an addon's child has no equivalent: give the
addon `justify-between`. `has-[>button]:ml-[-0.45rem]` is left out: pass the margin as a class.

## API reference

### `InputGroup`

| Method | Description |
|---|---|
| `new() -> InputGroup` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `control(control: El) -> Self` | Sets `control`. |
| `addon(addon: InputGroupAddon) -> Self` | Sets `addon`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `InputGroupText`

Base classes: `flex items-center gap-2 text-sm font-medium text-muted-foreground [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Align`

Variants: `InlineStart`, `InlineEnd`, `BlockStart`, `BlockEnd`.

| Method | Description |
|---|---|
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `ButtonSizeKind`

Variants: `Xs`, `Sm`, `IconXs`, `IconSm`.

| Method | Description |
|---|---|
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `InputGroupAddon`

| Method | Description |
|---|---|
| `new() -> InputGroupAddon` | Creates it with shadcn's defaults. |
| `align(align: Align) -> Self` | Alignment against the trigger (`start`, `center`, `end`). |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `button(button: El) -> Self` | Sets `button`. |
| `icon(glyph: &'static Icon, theme: &Theme) -> Self` | Adds an icon. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |

### Functions

| Function | Description |
|---|---|
| `input_group_input() -> Input` | The borderless field for a group: `flex-1 rounded-none border-0 bg-transparent shadow-none`. |
| `input_group_textarea() -> Textarea` | The borderless multi-line field for a group. |
| `input_group_button(label: impl Into<String>, size: ButtonSizeKind, theme: &Theme) -> Button` | `InputGroupButton`: a ghost [`Button`] with the group's sizes (`xs` by default). |
