# Item

A versatile component for displaying content with media, title, description, and actions.

Rust port of the shadcn/ui Item. Source: [`item.rs`](../../crates/shadcn-rune/src/components/item.rs).

![Item](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::{components::{Button, Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemMediaVariant, ItemTitle, ItemVariant}, icons};

Item::new()
    .variant(ItemVariant::Outline)
    .child(ItemMedia::new().variant(ItemMediaVariant::Icon).icon(&icons::INFO).build(theme))
    .child(
        ItemContent::new()
            .child(ItemTitle::new("Security Alert").build(theme))
            .child(ItemDescription::new("New login detected from unknown device.").build(theme))
            .build(theme),
    )
    .child(ItemActions::new().child(Button::new("Review").build(theme)).build(theme))
    .build(theme)
```

## Examples

### Variants

```rust
use shadcn_rune::components::{Item, ItemContent, ItemTitle, ItemVariant};

col()
    .gap(8.0)
    .child(Item::new().child(ItemContent::new().child(ItemTitle::new("Default").build(theme)).build(theme)).build(theme))
    .child(Item::new().variant(ItemVariant::Outline).child(ItemContent::new().child(ItemTitle::new("Outline").build(theme)).build(theme)).build(theme))
    .child(Item::new().variant(ItemVariant::Muted).child(ItemContent::new().child(ItemTitle::new("Muted").build(theme)).build(theme)).build(theme))
```

### Link

An item with `on_press` is the link item: it takes focus, shows a pointer and fills with `bg-accent/50` on hover over 100 ms.

```rust
use shadcn_rune::components::{Item, ItemContent, ItemDescription, ItemTitle, ItemVariant};

Item::new()
    .variant(ItemVariant::Outline)
    .on_press(|s: &mut State| s.count += 1)
    .child(ItemContent::new().child(ItemTitle::new("Open the settings").build(theme)).child(ItemDescription::new("Pressed: a link item.").build(theme)).build(theme))
    .build(theme)
```

### Small

```rust
use shadcn_rune::components::{Item, ItemContent, ItemSize, ItemTitle};

Item::new().size(ItemSize::Sm).child(ItemContent::new().child(ItemTitle::new("Compact item").build(theme)).build(theme)).build(theme)
```

### Group with separators

```rust
use shadcn_rune::components::{Item, ItemContent, ItemGroup, ItemTitle, item_separator};

ItemGroup::new()
    .child(Item::new().child(ItemContent::new().child(ItemTitle::new("One").build(theme)).build(theme)).build(theme))
    .child(item_separator(theme))
    .child(Item::new().child(ItemContent::new().child(ItemTitle::new("Two").build(theme)).build(theme)).build(theme))
    .build(theme)
```

## Differences from React

The TSX's `group-has-[[data-slot=item-description]]/item:` classes top-align the media when the
item has a description; Rune can't see a sibling, so call `ItemMedia::top` in that case.
`[a]:hover:bg-accent/50` is `Item::on_press`: an item with a handler is the link item, with the hover fill on
`duration-100`.

## API reference

### `Item`

| Method | Description |
|---|---|
| `new() -> Item` | Creates it with shadcn's defaults. |
| `on_press<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Handler run when pressed. Receives the app state. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `size(size: Size) -> Self` | The `size` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ItemGroup`

Base classes: `group/item-group flex flex-col`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ItemContent`

Base classes: `flex flex-1 flex-col gap-1`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ItemTitle`

Base classes: `flex w-fit items-center gap-2 text-sm leading-snug font-medium`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ItemDescription`

Base classes: `text-sm leading-normal font-normal text-balance text-muted-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ItemActions`

Base classes: `flex items-center gap-2`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ItemHeader`

Base classes: `flex basis-full items-center justify-between gap-2`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `ItemFooter`

Base classes: `flex basis-full items-center justify-between gap-2`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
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
