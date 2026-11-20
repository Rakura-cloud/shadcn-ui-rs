# Tabs

A set of layered sections of content, known as tab panels, that are displayed one at a time.

Rust port of the shadcn/ui Tabs. Source: [`tabs.rs`](../../crates/shadcn-rune/src/components/tabs.rs).

![Tabs](../screenshots/scenes/layout.png)

_Shown in the `layout` gallery scene (full page, click to open)._

## Usage

`Tabs::new(value)` takes the active tab. Report changes in `on_change`.

```rust
use shadcn_rune::components::Tabs;

Tabs::new(if state.tab.is_empty() { "account" } else { state.tab.as_str() })
    .class("w-full max-w-sm")
    .trigger("account", "Account")
    .trigger("password", "Password")
    .content("account", text("Make changes to your account here."))
    .content("password", text("Change your password here."))
    .on_change(|s: &mut State, value: &str, _tx| s.tab = value.to_string())
    .build(theme)
```

## Examples

### Line variant

```rust
use shadcn_rune::components::{Tabs, TabsVariant};

Tabs::new(if state.tab.is_empty() { "a" } else { state.tab.as_str() })
    .variant(TabsVariant::Line)
    .trigger("a", "Overview")
    .trigger("b", "Analytics")
    .content("a", text("Overview"))
    .content("b", text("Analytics"))
    .on_change(|s: &mut State, value: &str, _tx| s.tab = value.to_string())
    .build(theme)
```

### Vertical

```rust
use shadcn_rune::components::{Tabs, TabsOrientation};

Tabs::new(if state.tab.is_empty() { "a" } else { state.tab.as_str() })
    .orientation(TabsOrientation::Vertical)
    .trigger("a", "One")
    .trigger("b", "Two")
    .content("a", text("First"))
    .content("b", text("Second"))
    .on_change(|s: &mut State, value: &str, _tx| s.tab = value.to_string())
    .build(theme)
```

### Disabled tab

```rust
use shadcn_rune::components::Tabs;

Tabs::new("a").trigger("a", "Active").disabled_trigger("b", "Billing").content("a", text("Content")).build(theme)
```

## Differences from React

The active value is the caller's state. The TSX styles through `group-data-[...]` and
`data-[state=active]` variants that `crate::tw` doesn't read, so this file applies the same
classes by hand for the active / variant / orientation it is building.

## API reference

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
