# Item

Port of the shadcn/ui [Item](https://ui.shadcn.com/docs/components/item) component. Source: [`item.rs`](../../crates/shadcn-rune/src/components/item.rs).

![Item](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Item, ItemActions, ItemContent, ItemDescription, ItemFooter, ItemGroup, ItemHeader, ItemMedia, ItemMediaVariant, ItemSize, ItemTitle, ItemVariant, item_separator};
```

## Usage

From the gallery (`examples/gallery/src/blocks.rs`):

```rust
Item::new()
    .variant(ItemVariant::Outline)
    .child(ItemMedia::new().variant(ItemMediaVariant::Icon).icon(&SHIELD_ALERT).top(true).build(theme))
    .child(
        ItemContent::new()
            .child(ItemTitle::new("Security Alert").build(theme))
            .child(ItemDescription::new("New login detected from unknown device.").build(theme))
            .build(theme),
    )
    .child(
        ItemActions::new()
            .child(Button::new("Review").size(Size::Sm).variant(shadcn_rune::components::Variant::Outline).on_press(|_: &mut App| {}).build(theme))
            .build(theme),
    )
    .build(theme)
```

## Notes

The TSX's `group-has-[[data-slot=item-description]]/item:` classes top-align the media when the
item has a description; Rune can't see a sibling, so call `ItemMedia::top` in that case.
`[a]:hover:bg-accent/50` (a link item) is left out.

## API

### `Item`

| Method | Description |
|---|---|
| `new() -> Item` | Creates it with shadcn's defaults. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `size(size: Size) -> Self` | The `size` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Variant`

Variants: `Default`, `Outline`, `Muted`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `Size`

Variants: `Default`, `Sm`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `MediaVariant`

Variants: `Default`, `Icon`, `Image`.

| Method | Description |
|---|---|
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `ItemMedia`

| Method | Description |
|---|---|
| `new() -> ItemMedia` | Creates it with shadcn's defaults. |
| `variant(variant: MediaVariant) -> Self` | The `variant` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `top(top: bool) -> Self` | Sets `top`. |
| `child(child: El) -> Self` | Adds one child element. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### Functions

| Function | Description |
|---|---|
| `item_separator(theme: &Theme) -> El` | `ItemSeparator`: a horizontal [`Separator`] with no margin. |
