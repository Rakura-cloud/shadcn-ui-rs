# Collapsible

Port of the shadcn/ui [Collapsible](https://ui.shadcn.com/docs/components/collapsible) component. Source: [`collapsible.rs`](../../crates/shadcn-rune/src/components/collapsible.rs).

![Collapsible](../screenshots/scenes/layout.png)

_Shown in the `layout` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Collapsible};
```

## Usage

From the gallery (`examples/gallery/src/layout.rs`):

```rust
Collapsible::new(state.repos)
    .class("flex w-[350px] flex-col gap-2")
    .child(header)
    .child(repo("@radix-ui/primitives"))
    .content(repo("@radix-ui/colors"))
    .content(repo("@stitches/react"))
    .build(theme)
```

## Notes

The TSX is three unstyled Radix wrappers. Here the open state is the caller's: pass `open`, put
the always-visible children (the trigger among them, wired by the caller) in `Collapsible::child`
and what `CollapsibleContent` holds in `Collapsible::content`, which exists only while open.

## API

### `Collapsible`

| Method | Description |
|---|---|
| `new(open: bool) -> Collapsible` | Creates it with the given arguments. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `content(child: El) -> Self` | The content element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
