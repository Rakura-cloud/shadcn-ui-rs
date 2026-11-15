# Tabs

Port of the shadcn/ui [Tabs](https://ui.shadcn.com/docs/components/tabs) component. Source: [`tabs.rs`](../../crates/shadcn-rune/src/components/tabs.rs).

![Tabs](../screenshots/scenes/layout.png)

_Shown in the `layout` gallery scene (full page, click to open)._

## Import

```rust
use shadcn_rune::components::{Tabs, TabsOrientation, TabsVariant};
```

## Usage

From the gallery (`examples/gallery/src/layout.rs`):

```rust
Tabs::new(&state.tab)
    .class("w-full")
    .trigger("account", "Account")
    .trigger("password", "Password")
    .disabled_trigger("billing", "Billing")
    .content("account", note(theme, "Make changes to your account here."))
    .content("password", note(theme, "Change your password here."))
    .on_change(|s: &mut App, value, _| s.layout.tab = value.to_string())
    .build(theme)
```

## Notes

The active value is the caller's state. The TSX styles through `group-data-[...]` and
`data-[state=active]` variants that `crate::tw` doesn't read, so this file applies the same
classes by hand for the active / variant / orientation it is building.

## API

### `Tabs`

| Method | Description |
|---|---|
| `new(value: impl Into<String>) -> Tabs` | Creates it with the given arguments. |
| `variant(variant: TabsVariant) -> Self` | The `variant` prop. |
| `orientation(orientation: TabsOrientation) -> Self` | `horizontal` or `vertical`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `list_class(class: impl AsRef<str>) -> Self` | Sets `list_class`. |
| `trigger(value: impl Into<String>, label: impl Into<String>) -> Self` | The element that opens it. |
| `disabled_trigger(value: impl Into<String>, label: impl Into<String>) -> Self` | Sets `disabled_trigger`. |
| `content(value: impl Into<String>, content: El) -> Self` | The content element. |
| `on_change<S: 'static>(f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self` | Called when the value changes. Receives the app state and the new value. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `TabsVariant`

Variants: `Default`, `Line`.

| Method | Description |
|---|---|
| `name() -> &'static str` | The name as written in shadcn (for example `"outline"`). |

### `TabsOrientation`

Variants: `Horizontal`, `Vertical`.
