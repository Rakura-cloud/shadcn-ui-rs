# Card

Port of the shadcn/ui [Card](https://ui.shadcn.com/docs/components/card) component. Source: [`card.rs`](../../crates/shadcn-rune/src/components/card.rs).

![Card](../screenshots/scenes/carousel.png)

_The `carousel` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
```

## Usage

From the gallery (`examples/gallery/src/extras.rs`):

```rust
Card::new().child(
        CardContent::new()
            .class("flex aspect-square items-center justify-center p-6")
            .child(text(n.to_string()).font(TextStyle::new(36.0, 600.0).lh(40.0)).color(theme.colors.foreground))
            .build(theme),
    )
```

## Notes

The class strings are the TSX file's. The web header is a CSS grid; Rune has no grid container,
so `CardHeader` stacks its children in a column and parks `CardAction`s at the top right,
which is where the grid's `1fr auto` columns put them.

## API

### `Card`

A shadcn Card: a column with 24 pt gaps, 14 pt corners, a border and a small shadow.

| Method | Description |
|---|---|
| `new() -> Card` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `CardHeader`

The card's header. Children stack on the left; `CardHeader::action`s sit at the top right.

| Method | Description |
|---|---|
| `new() -> CardHeader` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `action(action: El) -> Self` | Sets `action`. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `CardTitle`

The card's title: one line, semibold, line height equal to the font size.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> CardTitle` | Creates it with the given arguments. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `CardDescription`

The card's description: 14 pt muted text, wrapping.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> CardDescription` | Creates it with the given arguments. |
| `empty() -> CardDescription` | Sets `empty`. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `CardAction`

A grid-placed action; the header parks it at the top right.

| Method | Description |
|---|---|
| `new() -> CardAction` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `CardContent`

The card's content: 24 pt horizontal padding.

| Method | Description |
|---|---|
| `new() -> CardContent` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `CardFooter`

The card's footer: a centered row with 24 pt horizontal padding.

| Method | Description |
|---|---|
| `new() -> CardFooter` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
