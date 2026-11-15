# Spinner

An indicator that can be used to show a loading state.

Rust port of the shadcn/ui Spinner. Source: [`spinner.rs`](../../crates/shadcn-rune/src/components/spinner.rs).

![Spinner](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::components::Spinner;

Spinner::new().build(theme)
```

## Examples

### Size and color

```rust
use shadcn_rune::components::Spinner;

Spinner::new().class("size-8 text-primary").build(theme)
```

## Differences from React

`animate-spin` is Tailwind's linear one-second turn; Rune's rotation loop does the same and
only requests frames while the spinner is on screen. Under the OS's reduced-motion setting
Rune holds it still, where the CSS keeps spinning.

## API reference

### `Spinner`

| Method | Description |
|---|---|
| `new() -> Spinner` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
