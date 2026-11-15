# Button Group

Port of the shadcn/ui [Button Group](https://ui.shadcn.com/docs/components/button-group) component. Source: [`button_group.rs`](../../crates/shadcn-rune/src/components/button_group.rs).

![Button Group](../screenshots/scenes/controls.png)

_Shown in the `controls` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{ButtonGroup, ButtonGroupOrientation, ButtonGroupText, button_group_separator};
```

## Usage

From the gallery (`examples/gallery/src/controls.rs`):

```rust
ButtonGroup::new().child(outline("Archive", theme)).child(outline("Report", theme)).child(outline("Snooze", theme)).build(theme)
```

## Notes

Children are built elements (buttons, `ButtonGroupText`, separators). The group squares the
corners the neighbours share, as `[&>*:not(:first-child)]:rounded-l-none` does, and, with
`overlap_borders` (the default, for outline buttons), lets each button overlap the previous by
its 1 pt border where the TSX drops it with `border-l-0`. Turn that off for borderless buttons.

## API

### `ButtonGroup`

| Method | Description |
|---|---|
| `new() -> ButtonGroup` | Creates it with shadcn's defaults. |
| `orientation(orientation: Orientation) -> Self` | `horizontal` or `vertical`. |
| `overlap_borders(overlap: bool) -> Self` | Sets `overlap_borders`. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Orientation`

Variants: `Horizontal`, `Vertical`.

### Functions

| Function | Description |
|---|---|
| `button_group_separator(theme: &Theme, orientation: Orientation) -> El` | `ButtonGroupSeparator`: a 1 pt rule in the input colour, stretching the group's cross axis. |
