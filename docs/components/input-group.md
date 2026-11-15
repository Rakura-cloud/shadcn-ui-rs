# Input Group

Port of the shadcn/ui [Input Group](https://ui.shadcn.com/docs/components/input-group) component. Source: [`input_group.rs`](../../crates/shadcn-rune/src/components/input_group.rs).

![Input Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{InputGroup, InputGroupAddon, InputGroupAlign, InputGroupButtonSize, InputGroupText, input_group_button, input_group_input, input_group_textarea};
```

## Usage

From the gallery (`examples/gallery/src/controls.rs`):

```rust
InputGroup::new()
    .control(input_group_input().value(&state.search).placeholder("Search...").on_edit(|s: &mut App| &mut s.controls.search).build(theme))
    .addon(InputGroupAddon::new().icon(&INFO, theme))
```

## Notes

The TSX styles the field from the group with `has-[…]` selectors; Rune has no parent
selectors, so the group is told what it holds: `InputGroup::control` takes the field (built
with `input_group_input` or `input_group_textarea`), `InputGroup::addon` the addons, and
the group lays them out by `align`, pulls the field's padding in beside inline addons, and
draws the focus ring when focus is anywhere inside (`focus_within_ring`). The ring colour
changes, the border colour does not. `ml-auto` on an addon's child has no equivalent: give the
addon `justify-between`. `has-[>button]:ml-[-0.45rem]` is left out: pass the margin as a class.

## API

### `InputGroup`

| Method | Description |
|---|---|
| `new() -> InputGroup` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `invalid(invalid: bool) -> Self` | Marks it `aria-invalid`: destructive border and ring. |
| `control(control: El) -> Self` | Sets `control`. |
| `addon(addon: InputGroupAddon) -> Self` | Sets `addon`. |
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
| `icon(glyph: &'static Icon, theme: &Theme) -> Self` | Adds an icon. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |

### Functions

| Function | Description |
|---|---|
| `input_group_input() -> Input` | The borderless field for a group: `flex-1 rounded-none border-0 bg-transparent shadow-none`. |
| `input_group_textarea() -> Textarea` | The borderless multi-line field for a group. |
| `input_group_button(label: impl Into<String>, size: ButtonSizeKind, theme: &Theme) -> Button` | `InputGroupButton`: a ghost [`Button`] with the group's sizes (`xs` by default). |
