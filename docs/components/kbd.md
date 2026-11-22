# Kbd

Used to display textual user input from keyboard.

Rust port of the shadcn/ui Kbd. Source: [`kbd.rs`](../../crates/shadcn-rune/src/components/kbd.rs).

![Kbd](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::Kbd;

Kbd::new("⌘K").build(theme)
```

## Examples

### Group

```rust
use shadcn_rune::components::{Kbd, KbdGroup};

KbdGroup::new().child(Kbd::new("Ctrl").build(theme)).child(Kbd::new("B").build(theme)).build(theme)
```

### With an icon

Pass an empty label and put the icon in as a child.

```rust
use shadcn_rune::{components::Kbd, icons};

Kbd::new("").child(rune::icon(&icons::SEARCH, 12.0)).build(theme)
```

## Differences from React

The TSX's `[[data-slot=tooltip-content]_&]:` classes style a Kbd inside a Tooltip; Tooltip
does not restyle its children, so they are left out.

## API reference

### `Kbd`

Base classes: `pointer-events-none inline-flex h-5 w-fit min-w-5 items-center justify-center gap-1 rounded-sm bg-muted px-1 font-sans text-xs font-medium text-muted-foreground select-none [&_svg:not([class*='size-'])]:size-3`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `KbdGroup`

Base classes: `inline-flex items-center gap-1`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
