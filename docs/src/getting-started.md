# Getting started

shadcn-ui-rs is shadcn/ui for [Rune](https://github.com/anomalyco/rune), a Rust UI framework (not the scripting language of the same name) that draws native windows and browser canvases with wgpu.

## Installation

Neither crate is on crates.io yet. Add both from git, with Rune at this revision, and copy the patches: Cargo ignores a dependency's own `[patch]` section.

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
shadcn-ui-rs = { git = "https://github.com/Rakura-cloud/shadcn-ui-rs", branch = "main" }

[patch.crates-io]
wgpu-hal = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
winit = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
parley_engine = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
accesskit_windows = { git = "https://github.com/anomalyco/rune", rev = "09ab92a" }
```

## A first app

`build(&theme)` turns a component into a Rune `El`. Handlers get your app state.

```rust
use rune::{AppSpec, Cx, El, col};
use shadcn_ui_rs::{Theme, components::Button};

struct State {
    count: u32,
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    cx.web_focus();
    let theme = if cx.system_dark() { Theme::dark() } else { Theme::light() };
    col().w_full().h_full().padding(32.0).fill(theme.colors.background).child(
        Button::new(format!("Clicked {} times", state.count))
            .on_press(|s: &mut State| s.count += 1)
            .build(&theme),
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

`cx.web_focus()` makes the keyboard work as it does on a web page: a button takes focus when clicked and Enter presses it. Without it, Rune follows native apps, where only Space does. `fonts` and `families` load Geist, the typeface shadcn uses. In the snippets below, `theme` is a `&Theme`.

## State

Components keep no state, like controlled components in React. An open dialog, the active tab and the text in an input are all fields of yours: pass them in, change them in a handler.

```rust
use shadcn_ui_rs::components::Switch;

Switch::new().aria_label("Airplane mode").checked(state.on).on_toggle(|s: &mut State, on: bool| s.on = on).build(theme)
```

A text field's text is a `rune::TextEdit` in your state. Pass it to `value`, and have `on_edit` return a mutable reference to it.

## Popups

Dialogs, sheets, menus, popovers, selects and toasts draw above the page. Their `build` pushes into `layer`, a `Vec<El>`. Add its elements to your view after the page's content, so they draw on top.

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

`Theme::light()` and `Theme::dark()` hold the colors and radius of shadcn's `globals.css`. Change one with the method of the same name, or make a whole theme on the Create page.

```rust
use rune::oklch;
use shadcn_ui_rs::Theme;

Theme::light().primary(oklch(0.55, 0.2, 260.0)).primary_foreground(oklch(0.985, 0.0, 0.0)).radius(12.0)
```

Each `build` takes a theme, so one part of a page can be dark while the rest is light.

Most components also take Tailwind classes. They win over the component's own, as with `className` in React.

```rust
use shadcn_ui_rs::components::Button;

Button::new(format!("Full width, pressed {} times", state.count)).class("w-full rounded-full").on_press(|s: &mut State| s.count += 1).build(theme)
```
