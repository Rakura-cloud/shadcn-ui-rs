# Sheet

Port of the shadcn/ui [Sheet](https://ui.shadcn.com/docs/components/sheet) component. Source: [`sheet.rs`](../../crates/shadcn-rune/src/components/sheet.rs).

![Sheet](../screenshots/scenes/sheet-right.png)

_The `sheet-right` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Sheet, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle};
```

## Usage

From the gallery (`examples/gallery/src/sheets.rs`):

```rust
Sheet::new(format!("sheet-{side:?}"))
    .open(state.sheet == Some(side))
    .side(side)
    .on_close(close)
    .child(
        SheetHeader::new()
            .child(SheetTitle::new("Edit profile").build(theme))
            .child(SheetDescription::new("Make changes to your profile here. Click save when you're done.").build(theme))
            .build(theme),
    )
    .child(
        col().w_full().grow(1.0).gap(24.0).px(16.0)
            .child(field(theme, "Name", &app.name, name))
            .child(field(theme, "Username", &app.username, username)),
    )
    .child(
        SheetFooter::new()
            .child(Button::new("Save changes").on_press(close).build(theme))
            .child(Button::new("Close").variant(Variant::Outline).on_press(close).build(theme))
            .build(theme),
    )
    .build(theme, layer)
```

## Notes

A `super::Dialog`-style modal panel docked to a window edge. `open` is the caller's state;
`Sheet::on_close` runs for Escape, a press on the scrim and the close button. The edge border
(`border-l` …) is a one-sided Rune border. `sm:max-w-sm` is taken as met (desktop widths), and
the slide uses Rune's move-from-edge transition.

## API

### `Sheet`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Sheet` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `side(side: SheetSide) -> Self` | Which side of the trigger or window it appears on. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `show_close_button(show: bool) -> Self` | Shows or hides the close (x) button. |
| `child(child: El) -> Self` | Adds one child element. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |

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
