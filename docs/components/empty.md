# Empty

Use the Empty component to display an empty state.

Rust port of the shadcn/ui Empty. Source: [`empty.rs`](../../crates/shadcn-rune/src/components/empty.rs).

![Empty](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::{components::{EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle}, icons};

EmptyHeader::new()
    .child(EmptyMedia::new().variant(EmptyMediaVariant::Icon).icon(&icons::SEARCH).build(theme))
    .child(EmptyTitle::new("No projects yet").build(theme))
    .child(EmptyDescription::new("You haven't created any projects yet. Get started by creating your first project.").build(theme))
    .build(theme)
```

## Examples

### With actions

`EmptyContent` holds buttons under the header.

```rust
use shadcn_rune::components::{Button, EmptyContent, EmptyDescription, EmptyHeader, EmptyTitle};

col()
    .items_center()
    .gap(24.0)
    .child(EmptyHeader::new().child(EmptyTitle::new("No results").build(theme)).child(EmptyDescription::new("Try a different search.").build(theme)).build(theme))
    .child(EmptyContent::new().child(Button::new("Clear filters").build(theme)).build(theme))
```

## Differences from React

Rune has no CSS inheritance, so the parent's `text-center` is written into the title and
description. `flex-1` is left off `Empty`: Rune's flex basis is zero, which collapses it in
an auto-height column; call `.grow(1.0)` on the built element where a bounded parent should
stretch it. Add `border` for the usual dashed outline: `Empty::new().class("border")`.

## API reference

### `Empty`

Base classes: `flex min-w-0 flex-col items-center justify-center gap-6 rounded-lg border-dashed p-6 text-center text-balance md:p-12`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `EmptyHeader`

Base classes: `flex w-full max-w-sm flex-col items-center gap-2 text-center`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `EmptyTitle`

Base classes: `text-lg font-medium tracking-tight text-center`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `EmptyDescription`

Base classes: `w-full text-sm/relaxed text-muted-foreground text-center`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `EmptyContent`

Base classes: `flex w-full max-w-sm min-w-0 flex-col items-center gap-4 text-sm text-balance`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `MediaVariant`

Variants: `Default`, `Icon`.

| Method | Description |
|---|---|
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `EmptyMedia`

The picture above an empty state's title.

| Method | Description |
|---|---|
| `new() -> EmptyMedia` | Creates it with shadcn's defaults. |
| `variant(variant: MediaVariant) -> Self` | The `variant` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `child(child: El) -> Self` | Adds one child element. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
