# Accessibility

Rune draws to a canvas, so a screen reader can't see the pixels. It reads a tree Rune builds on the side: roles, names, states, focus and actions for every element. How much of that tree reaches the reader depends on where the app runs.

## Where it works

| Platform | Reader | What it gets |
|---|---|---|
| Windows | Narrator, NVDA, JAWS | The full tree (UI Automation), including headings and landmarks |
| macOS | VoiceOver | The full tree (NSAccessibility) |
| Linux | Orca | The full tree (AT-SPI) |
| Browser (wasm) | Any | A hidden HTML copy of the page, with fewer details (see below) |

## Name your controls

A `Label` beside a control is not linked to it. Give the control its own name:

```rust
Checkbox::new().aria_label("Accept terms").checked(true).build(theme)
Switch::new().aria_label("Airplane Mode").build(theme)
Slider::new().aria_label("Volume").value(50.0).build(theme)
Dialog::new("profile").aria_label("Edit profile").open(true).build(theme, layer)
Button::icon_only(&icons::PLUS).aria_label("Add").build(theme)
```

`aria_label` exists on `Checkbox`, `Switch`, `RadioGroupItem`, `Slider`, `Input`, `Textarea`, `InputOTP`, `SidebarMenuButton`, and on the popups (`Dialog`, `AlertDialog`, `Sheet`, `Drawer`, `Popover`). An `Input` or `Textarea` with a placeholder is named by it when you give nothing else. Buttons, tabs, accordion triggers, selects, menu items and toasts take their name from their text.

For a page of your own, mark the structure: `.role("main")`, `.role("navigation").label("Docs")`, `.role("banner")`, and `.role("heading").level(1)` for titles. Give a link an address with `.href("#/page")`.

## Check it

`cargo xtask a11y-audit` renders scenes headlessly and reads the tree. It fails when a control or dialog has no name, or a checked or selected state sits on something that isn't a control.

```sh
cargo build -p gallery -p site
cargo xtask a11y-audit target/debug/gallery $(target/debug/gallery --list-scenes)
cargo xtask a11y-audit target/debug/site $(target/debug/site --list-scenes)
```

All gallery and site scenes pass. `--tree out.json` on any Rune app writes the whole tree to read by hand.

## In the browser

What the hidden copy carries today, tested on the docs site: landmarks (`header`, `nav`, `main`), headings with their level, paragraphs, real links (`<a href>`), images, buttons with their names, and `aria-expanded`. The site's pages are links such as `#/button`, so they open in a new tab and the back button works.

What it does not carry yet:

- **Roles and states of controls.** A checkbox, a switch and a tab all reach the browser as a plain button with a name. There is no checked, selected, pressed, disabled or invalid state, no slider value, and no dialog role.
- **Controls that are disabled or have no handler** are left out of the copy.
- **Live announcements.** The status line the site uses for page changes is not exposed.

These live in Rune's browser shell (`crates/rune/src/platform/web/bridge.js` and `crates/rune/src/runtime/web/a11y.rs`), not in these components. Until it is extended there, a state-heavy app is best tested on desktop with a real reader.

## Try it with a real reader

Desktop: turn on Narrator (Windows, Win+Ctrl+Enter), VoiceOver (macOS, Cmd+F5) or Orca (Linux), run `cargo run -p site`, and move with Tab and the reader's heading and landmark keys. Browser: open the site with the reader on and try the same.
