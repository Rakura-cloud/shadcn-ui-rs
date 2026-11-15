# Dialog

Port of the shadcn/ui [Dialog](https://ui.shadcn.com/docs/components/dialog) component. Source: [`dialog.rs`](../../crates/shadcn-rune/src/components/dialog.rs).

![Dialog](../screenshots/scenes/dialogs.png)

_The `dialogs` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle};
```

## Usage

From the gallery (`examples/gallery/src/popups.rs`):

```rust
Dialog::new("profile")
    .open(state.dialog)
    .on_close(|s: &mut App| s.popups.dialog = false)
    .child(
        DialogHeader::new()
            .child(DialogTitle::new("Edit profile").build(theme))
            .child(DialogDescription::new("Make changes to your profile here. Click save when you're done.").build(theme))
            .build(theme),
    )
    .child(col().w_full().gap(16.0).child(field(theme, "Name", &state.name, name)).child(field(theme, "Username", &state.username, username)))
    .child(
        DialogFooter::new()
            .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut App| s.popups.dialog = false).build(theme))
            .child(Button::new("Save changes").on_press(|s: &mut App| s.popups.dialog = false).build(theme))
            .build(theme),
    )
    .build(theme, layer)
```

## Notes

`open` is the caller's state and `Dialog::on_close` runs for Escape, a press on the scrim and
the close button (without a handler the dialog still shows, but nothing closes it). Rune's modal stack traps focus and makes the page inert while it is mounted.
The TSX's `sm:` breakpoints are taken as met (desktop widths).

## API

### `Dialog`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Dialog` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `open(open: bool) -> Self` | Whether it is open. The caller owns this state. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `show_close_button(show: bool) -> Self` | Shows or hides the close (x) button. |
| `child(child: El) -> Self` | Adds one child element. |
| `close_on_outside_press(close: bool) -> Self` | Sets `close_on_outside_press`. |
| `on_close<S: 'static>(f: impl Fn(&mut S) + Clone + 'static) -> Self` | Called when it is dismissed. |
| `build(theme: &Theme, layer: &mut Vec<El>)` | Pushes the popup into `layer`, the app's overlay list (drawn above the page). Nothing is added in place. |
