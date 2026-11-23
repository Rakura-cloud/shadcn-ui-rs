# Getting started

shadcn-ui-rs is the shadcn/ui component set for [Rune](https://github.com/anomalyco/rune), a Rust UI framework that draws with wgpu on desktop and in a browser canvas. The components are plain Rust builders. You keep the state; they draw it.

## Installation

Neither crate is on crates.io yet, so both come from git. Pin Rune to the revision shadcn-ui-rs is built against, and repeat Rune's patched dependencies (Cargo applies a dependency's `[patch]` only in its own workspace):

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
shadcn-ui-rs = { git = "https://github.com/Rakura-cloud/shadcn-ui-rs", tag = "v0.1.0" }

[patch.crates-io]
wgpu-hal = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
winit = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
parley_engine = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
accesskit_windows = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
```

## A first app

Every component has `build(&theme)`, which returns a Rune `El`. Handlers such as `on_press` receive your app state. This is the whole program:

```rust
use rune::{AppSpec, Cx, El, col};
use shadcn_ui_rs::{Theme, components::Button};

struct State {
    count: u32,
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    let theme = if cx.system_dark() { Theme::dark() } else { Theme::light() };
    col().w_full().h_full().padding(32.0).fill(theme.colors.background).child(
        Button::new(format!("Clicked {} times", state.count)).on_press(|s: &mut State| s.count += 1).build(&theme),
    )
}

fn main() {
    rune::run(AppSpec {
        fonts: shadcn_ui_rs::fonts::GEIST,
        families: shadcn_ui_rs::fonts::FAMILIES,
        ..AppSpec::new("My app", (480.0, 320.0), || State { count: 0 }, view)
    });
}
```

`fonts` and `families` load Geist, the typeface shadcn uses.

## State

A component never keeps state of its own. Whether a dialog is open, which tab is active and what is typed in an input are all fields in your state, passed in with a builder call and updated in a handler. It is the same idea as a controlled component in React.

```rust
use shadcn_ui_rs::components::Switch;

Switch::new().aria_label("Airplane mode").checked(true).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

Text fields keep their text in a `rune::TextEdit` held in your state. Pass it to `value`, and tell the field where to find it again with `on_edit`.

## Popups

Dialogs, sheets, menus, popovers, selects and toasts draw above the page. Their `build` takes a `layer`, a `Vec<El>` that you add after the page content:

```rust
use shadcn_ui_rs::components::{Button, Dialog, DialogHeader, DialogTitle, Variant};

Dialog::new("hello")
    .aria_label("Hello")
    .open(state.open)
    .on_close(|s: &mut State| s.open = false)
    .child(DialogHeader::new().child(DialogTitle::new("Hello").build(theme)).build(theme))
    .build(theme, layer);

Button::new("Say hello").variant(Variant::Outline).on_press(|s: &mut State| s.open = true).build(theme)
```

## Theming

`Theme` holds the same tokens as shadcn's `globals.css` (`primary`, `muted_foreground`, `ring` and so on) and the `--radius` scale. `Theme::light()` and `Theme::dark()` are shadcn's own values. Change a token with the builder of the same name.

```rust
use rune::oklch;
use shadcn_ui_rs::Theme;

Theme::light().primary(oklch(0.55, 0.2, 260.0)).primary_foreground(oklch(0.985, 0.0, 0.0)).radius(12.0)
```

Pass the theme you want to each `build`. Different parts of the page can use different themes, which is the equivalent of putting `.dark` on one element.

Every component also takes `class`, with the Tailwind classes shadcn uses. They are merged after the component's own, like `className` in React.

```rust
use shadcn_ui_rs::components::Button;

Button::new("Full width").class("w-full rounded-full").build(theme)
```

What is not themeable yet: there is no import from a CSS file, the sidebar colors and the chart colors are not tokens on `Theme`, and the font is fixed to Geist.

## Next

Pick a component from the [index](README.md). Each page shows how to use it and lists its full API.
