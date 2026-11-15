# Alert

Displays a callout for user attention.

Rust port of the shadcn/ui Alert. Source: [`alert.rs`](../../crates/shadcn-rune/src/components/alert.rs).

![Alert](../screenshots/scenes/display.png)

_Shown in the `display` gallery scene (full page, click to open)._

## Usage

```rust
use shadcn_rune::{components::{Alert, AlertDescription, AlertTitle}, icons};

Alert::new()
    .icon(&icons::INFO)
    .child(AlertTitle::new("Heads up!").build(theme))
    .child(AlertDescription::new("You can add components to your app using the CLI.").build(theme))
    .build(theme)
```

## Examples

### Destructive

```rust
use shadcn_rune::{components::{Alert, AlertDescription, AlertTitle, AlertVariant}, icons};

Alert::new()
    .variant(AlertVariant::Destructive)
    .icon(&icons::OCTAGON_X)
    .child(AlertTitle::new("Unable to process your payment.").color(theme.colors.destructive).build(theme))
    .child(AlertDescription::new("Please verify your billing information and try again.").color(theme.colors.destructive).build(theme))
    .build(theme)
```

### Without an icon

```rust
use shadcn_rune::components::{Alert, AlertDescription, AlertTitle};

Alert::new()
    .child(AlertTitle::new("Your trial ends in three days").build(theme))
    .child(AlertDescription::new("Upgrade to keep your projects.").build(theme))
    .build(theme)
```

## Differences from React

The web alert is a two-column CSS grid: an icon column (0 wide without an icon, 16 pt with one)
and the title/description column. This port uses a row for the icon case and a column without,
with the same 12 pt icon gap. The destructive variant's description colour comes from a `*:`
selector on the web; here `AlertDescription::color` sets it.

## API reference

### `Alert`

A shadcn Alert. Add `AlertTitle` and `AlertDescription` children, optionally with a leading
icon.

| Method | Description |
|---|---|
| `new() -> Alert` | Creates it with shadcn's defaults. |
| `variant(variant: Variant) -> Self` | The `variant` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `classes(&self) -> String` | The merged class string the component applies: base, variant, size, then your `class`. |
| `resolved_style(&self, theme: &Theme) -> Style` | The class string parsed into a `Style` against `theme`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Variant`

`variants.variant` in the TSX file.

Variants: `Default`, `Destructive`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |
| `classes() -> &'static str` | The merged class string the component applies: base, variant, size, then your `class`. |

### `AlertTitle`

The alert's title: one clamped line, medium weight, tight tracking.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> AlertTitle` | Creates it with the given arguments. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `color(color: Color) -> Self` | Overrides the color. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `AlertDescription`

The alert's description: 14 pt muted text, wrapping.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> AlertDescription` | Creates it with the given arguments. |
| `empty() -> AlertDescription` | Sets `empty`. |
| `label(label: impl Into<String>) -> Self` | The text label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `color(color: Color) -> Self` | Overrides the color. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
