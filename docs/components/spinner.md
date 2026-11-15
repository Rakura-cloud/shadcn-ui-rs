# Spinner

Port of the shadcn/ui [Spinner](https://ui.shadcn.com/docs/components/spinner) component. Source: [`spinner.rs`](../../crates/shadcn-rune/src/components/spinner.rs).

![Spinner](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Spinner};
```

## Usage

From the gallery (`examples/gallery/src/blocks.rs`):

```rust
Spinner::new().build(theme)
```

## Notes

`animate-spin` is Tailwind's linear one-second turn; Rune's rotation loop does the same and
only requests frames while the spinner is on screen. Under the OS's reduced-motion setting
Rune holds it still, where the CSS keeps spinning.

## API

### `Spinner`

| Method | Description |
|---|---|
| `new() -> Spinner` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
