Displays code, terminal output and diffs with an optional header, line numbers and a copy button.

## Usage

`CodeBlockCopyButton` puts the code on the clipboard, then calls you: whether it says "Copied" is your state. Here it goes back after 2 seconds, through the app's `poll`.

```rust
use shadcn_ui_rs::{components::{CodeBlock, CodeBlockContent, CodeBlockCopyButton}, icons};

let code = "fn main() {\n    println!(\"Hello, Rune!\");\n}";
let copy = CodeBlockCopyButton::new(code, state.open, |s: &mut State, tx| {
    s.open = true;
    s.due = (tx.clock() + 2.0) as f32;
    tx.wake_at(tx.clock() + 2.0);
});
CodeBlock::new(CodeBlockContent::new(code).line_numbers(true))
    .class("max-w-md")
    .title("src/main.rs")
    .icon(&icons::FILE_CODE)
    .copy_button(copy)
    .build(theme)
```

## Examples

### Without a header

The copy button floats over the code.

```rust
use shadcn_ui_rs::components::{CodeBlock, CodeBlockContent, CodeBlockCopyButton, CodeBlockSize};

let copy = CodeBlockCopyButton::new("cargo test --workspace", state.on, |s: &mut State, _| s.on = true);
CodeBlock::new(CodeBlockContent::new("cargo test --workspace"))
    .class("max-w-md")
    .size(CodeBlockSize::Sm)
    .copy_button(copy)
    .build(theme)
```

### Changed lines

Build the lines yourself to mark them as added, removed or highlighted. `start_line` is the number of the first.

```rust
use shadcn_ui_rs::components::{Button, CodeBlock, CodeBlockContent, CodeBlockLine, CodeBlockLineVariant, Size, Variant};

let lines = if state.on {
    vec![CodeBlockLine::new("let theme = Theme::light();"), CodeBlockLine::new("card.build(&theme)")]
} else {
    vec![
        CodeBlockLine::new("let theme = Theme::dark();").variant(CodeBlockLineVariant::Removed),
        CodeBlockLine::new("let theme = Theme::light();").variant(CodeBlockLineVariant::Added),
        CodeBlockLine::new("card.build(&theme)"),
    ]
};
let accept = Button::new(if state.on { "Undo" } else { "Accept" }).variant(Variant::Outline).size(Size::Xs);
CodeBlock::new(CodeBlockContent::lines(lines).line_numbers(true).start_line(12))
    .class("max-w-md")
    .title("src/view.rs")
    .action(accept.on_press(|s: &mut State| s.on = !s.on).build(theme))
    .build(theme)
```

### Long lines

Long lines scroll sideways, or break with `wrap(true)`. A `max-h-*` class on the content scrolls a long block.

```rust
use shadcn_ui_rs::components::{Button, CodeBlock, CodeBlockContent, Size, Variant};

let code = "error[E0308]: mismatched types, expected a reference to the theme but found the theme itself\n  --> src/main.rs:4:12";
let wrap = Button::new(if state.on { "Don't wrap" } else { "Wrap" }).variant(Variant::Ghost).size(Size::Xs);
CodeBlock::new(CodeBlockContent::new(code).wrap(state.on))
    .class("max-w-md")
    .title("cargo build")
    .action(wrap.on_press(|s: &mut State| s.on = !s.on).build(theme))
    .build(theme)
```

### Syntax colours

There is no highlighter inside: give each line the `Span`s of the one you use.

```rust
use rune::{Span, oklch};
use shadcn_ui_rs::components::{Button, CodeBlock, CodeBlockContent, CodeBlockLine, Size, Variant};

let keyword = oklch(0.6, 0.2, 300.0);
let string = oklch(0.6, 0.15, 150.0);
let spans = if state.on { Vec::new() } else { vec![Span::new(0, 3).color(keyword), Span::new(11, 19).color(string)] };
let toggle = Button::new(if state.on { "Colour" } else { "Plain" }).variant(Variant::Ghost).size(Size::Xs);
CodeBlock::new(CodeBlockContent::lines([CodeBlockLine::new("let name = \"shadcn\";").spans(spans)]))
    .class("max-w-md")
    .title("Rust")
    .action(toggle.on_press(|s: &mut State| s.on = !s.on).build(theme))
    .build(theme)
```
