# Dialog

A window overlaid on the primary window, rendering the content underneath inert.

Rust port of the shadcn/ui Dialog. Source: [`dialog.rs`](../../crates/shadcn-rune/src/components/dialog.rs).

![Dialog](../screenshots/scenes/dialogs.png)

_The `dialogs` gallery scene, light theme._

## Usage

Whether it is open is your state. It is pushed into the overlay `layer` and draws a dimmed backdrop. Escape and a press outside call `on_close`.

```rust
use shadcn_rune::components::{Button, Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle, Variant};

Dialog::new("profile")
    .aria_label("Edit profile")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .child(
        DialogHeader::new()
            .child(DialogTitle::new("Edit profile").build(theme))
            .child(DialogDescription::new("Make changes to your profile here. Click save when you're done.").build(theme))
            .build(theme),
    )
    .child(
        DialogFooter::new()
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.open = false).build(theme))
            .child(Button::new("Save changes").on_press(|s: &mut State| s.open = false).build(theme))
            .build(theme),
    )
    .build(theme, layer);

Button::new("Open Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Examples

### Without a close button

```rust
use shadcn_rune::components::{Dialog, DialogHeader, DialogTitle, Button, Variant};

Dialog::new("plain")
    .aria_label("Plain dialog")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .show_close_button(false)
    .child(DialogHeader::new().child(DialogTitle::new("No close button").build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

### Only the buttons close it

```rust
use shadcn_rune::components::{Dialog, DialogHeader, DialogTitle, Button, Variant};

Dialog::new("sticky")
    .aria_label("Pick an option")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .close_on_outside_press(false)
    .child(DialogHeader::new().child(DialogTitle::new("Pick an option").build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Dialog").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Differences from React

`open` is the caller's state and `Dialog::on_close` runs for Escape, a press on the scrim and
the close button (without a handler the dialog still shows, but nothing closes it). Rune's modal stack traps focus and makes the page inert while it is mounted.
The TSX's `sm:` breakpoints are taken as met (desktop widths).

## API reference

### `Dialog`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Dialog` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `show_close_button(show: bool) -> Self` | Shows or hides the close (x) button. |
| `child(child: El) -> Self` | Adds one child element. |
| `close_on_outside_press(close: bool) -> Self` | Sets `close_on_outside_press`. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `DialogHeader`

Base classes: `flex flex-col gap-2 text-center sm:text-left`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `DialogFooter`

Base classes: `flex flex-col-reverse gap-2 sm:flex-row sm:justify-end`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `DialogTitle`

Base classes: `text-lg leading-none font-semibold`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `DialogDescription`

Base classes: `text-sm text-muted-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |
