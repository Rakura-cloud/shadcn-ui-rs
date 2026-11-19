# Alert Dialog

A modal dialog that interrupts the user with important content and expects a response.

Rust port of the shadcn/ui Alert Dialog. Source: [`alert_dialog.rs`](../../crates/shadcn-rune/src/components/alert_dialog.rs).

![Alert Dialog](../screenshots/scenes/alert.png)

_The `alert` gallery scene, light theme._

## Usage

An alert dialog is pushed into the app's overlay `layer`, which is drawn above the page. Whether it is open is your state.

```rust
use shadcn_rune::components::{AlertDialog, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, Button, Variant};

AlertDialog::new("delete-account")
    .aria_label("Are you absolutely sure?")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .child(
        AlertDialogHeader::new()
            .child(AlertDialogTitle::new("Are you absolutely sure?").build(theme))
            .child(AlertDialogDescription::new("This action cannot be undone.").build(theme))
            .build(theme),
    )
    .child(
        AlertDialogFooter::new()
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .child(Button::new("Continue").on_press(|s: &mut State| s.open = false).build(theme))
            .build(theme),
    )
    .build(theme, layer);

Button::new("Show Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Examples

### Small

The `sm` size is narrower and stacks the footer buttons in a grid.

```rust
use shadcn_rune::components::{AlertDialog, AlertDialogSize, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, Button, Variant};

AlertDialog::new("small")
    .aria_label("Allow accessory to connect?")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .size(AlertDialogSize::Sm)
    .child(AlertDialogHeader::new().size(AlertDialogSize::Sm).child(AlertDialogTitle::new("Allow accessory to connect?").build(theme)).build(theme))
    .child(AlertDialogFooter::new().size(AlertDialogSize::Sm).child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme)).build(theme))
    .build(theme, layer);

Button::new("Show Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Differences from React

A `Dialog` without the close button whose scrim does not dismiss it: the caller closes it from
its Cancel and Action buttons (`AlertDialog::on_close` runs for Escape). `sm:` classes are taken
as met (desktop widths); `group-data-[size=…]` styles are applied by hand from `AlertDialogSize`,
so pass the same size to the header, title, description and footer.

## API reference

### `AlertDialog`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> AlertDialog` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `AlertDialogSize`

Variants: `Default`, `Sm`.

### `AlertDialogHeader`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |
| `media(media: El) -> Self` | Sets `media`. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(_theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `AlertDialogFooter`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |
| `child(child: El) -> Self` | Adds one child element. |
| `build(_theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `AlertDialogTitle`

Base classes: `text-lg font-semibold`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |

### `AlertDialogDescription`

Base classes: `text-sm text-muted-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
| `size(size: AlertDialogSize) -> Self` | The `size` prop. |

### `AlertDialogMedia`

Base classes: `mb-2 inline-flex size-16 items-center justify-center rounded-md bg-muted`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
