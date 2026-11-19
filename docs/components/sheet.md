# Sheet

Extends the Dialog component to display content that complements the main content of the screen.

Rust port of the shadcn/ui Sheet. Source: [`sheet.rs`](../../crates/shadcn-rune/src/components/sheet.rs).

![Sheet](../screenshots/scenes/sheet-right.png)

_The `sheet-right` gallery scene, light theme._

## Usage

Whether it is open is your state. It is pushed into the overlay `layer`.

```rust
use shadcn_rune::components::{Button, Sheet, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle, Variant};

Sheet::new("profile")
    .aria_label("Edit profile")
    .open(state.open)
    .side(SheetSide::Right)
    .on_close(|s: &mut State| s.open = false)
    .child(
        SheetHeader::new()
            .child(SheetTitle::new("Edit profile").build(theme))
            .child(SheetDescription::new("Make changes to your profile here.").build(theme))
            .build(theme),
    )
    .child(SheetFooter::new().child(Button::new("Save changes").on_press(|s: &mut State| s.open = false).build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Examples

### Sides

`SheetSide::Top`, `Right`, `Bottom` and `Left`.

```rust
use shadcn_rune::components::{Sheet, SheetHeader, SheetSide, SheetTitle, Button, Variant};

Sheet::new("left")
    .aria_label("Navigation")
    .open(state.open).on_close(|s: &mut State| s.open = false)
    .side(SheetSide::Left)
    .child(SheetHeader::new().child(SheetTitle::new("Navigation").build(theme)).build(theme))
    .build(theme, layer);

Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

### Without a close button

```rust
use shadcn_rune::components::{Sheet, Button, Variant};

Sheet::new("plain").aria_label("Plain sheet").open(state.open).on_close(|s: &mut State| s.open = false).show_close_button(false).build(theme, layer);

Button::new("Open Sheet").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Differences from React

A `super::Dialog`-style modal panel docked to a window edge. `open` is the caller's state;
`Sheet::on_close` runs for Escape, a press on the scrim and the close button. The edge border
(`border-l` …) is a one-sided Rune border. `sm:max-w-sm` is taken as met (desktop widths), and
the slide uses Rune's move-from-edge transition.

## API reference

### `Sheet`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Sheet` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `aria_label(label: impl Into<String>) -> Self` | The accessible name. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: SheetSide) -> Self` | Which side of the trigger or window it appears on. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `show_close_button(show: bool) -> Self` | Shows or hides the close (x) button. |
| `child(child: El) -> Self` | Adds one child element. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

### `SheetHeader`

Base classes: `flex flex-col gap-1.5 p-4`.

| Method | Description |
|---|---|
| `new() -> Self` | Creates the container. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `SheetTitle`

Base classes: `font-semibold text-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `SheetDescription`

Base classes: `text-sm text-muted-foreground`.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates the text with this label. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `children(children: impl IntoIterator<Item = El>) -> Self` | Adds several child elements. |
| `style(&self, theme: &Theme) -> Style` | The base classes parsed into a `Style`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `SheetFooter`

`mt-auto flex flex-col gap-2 p-4`: pushed to the bottom of a tall sheet.

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `child(child: El) -> Self` | Adds one child element. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `SheetSide`

Variants: `Top`, `Right`, `Bottom`, `Left`.
