Shows what an agent did, line after line: its reasoning, tool calls, and sources.

## Usage

A `TraceLine` is one step. `TraceCollapsible` puts more under a line, and its open state is yours.

```rust
use shadcn_ui_rs::{components::{Trace, TraceCollapsible, TraceLine, TraceStatus}, icons};

let thought = TraceCollapsible::new(TraceLine::new("Thought for 5s").icon(&icons::BRAIN))
    .open(state.open)
    .on_open_change(|s: &mut State, open| s.open = open)
    .text("The lockfile and package.json disagree, so the install stops. I should look at the last commit.", theme);
Trace::new()
    .class("max-w-sm")
    .child(thought.build(theme))
    .child(TraceLine::new("Ran git diff --stat").icon(&icons::TERMINAL).description("0.9s").build(theme))
    .child(TraceLine::new("Failed to install").icon(&icons::CIRCLE_ALERT).status(TraceStatus::Error).build(theme))
    .child(TraceLine::new("Write the answer").icon(&icons::PENCIL).status(TraceStatus::Pending).build(theme))
    .build(theme)
```

## Examples

### Running

The title of a running line shimmers.

```rust
use shadcn_ui_rs::{components::{Button, Size, Spinner, Trace, TraceLine, TraceStatus, Variant}, icons};

let line = if state.on {
    TraceLine::new("Searched the web").icon(&icons::GLOBE).description("3 results")
} else {
    TraceLine::new("Searching the web").icon_child(Spinner::new().build(theme)).status(TraceStatus::Running)
};
let toggle = Button::new(if state.on { "Again" } else { "Finish" }).variant(Variant::Outline).size(Size::Sm);
Trace::new()
    .class("max-w-sm")
    .child(line.build(theme))
    .child(toggle.on_press(|s: &mut State| s.on = !s.on).build(theme).self_start())
    .build(theme)
```

### Tool output

Put a small `CodeBlock` in the content.

```rust
use shadcn_ui_rs::{components::{CodeBlock, CodeBlockContent, CodeBlockSize, CodeBlockVariant, Trace, TraceCollapsible, TraceLine, TraceStatus}, icons};

let output = CodeBlock::new(CodeBlockContent::new("error: the lockfile needs to be updated but --locked was passed").wrap(true))
    .size(CodeBlockSize::Sm)
    .variant(CodeBlockVariant::Destructive);
let line = TraceLine::new("Failed to run cargo build").icon(&icons::CIRCLE_ALERT).status(TraceStatus::Error);
let failed = TraceCollapsible::new(line)
    .open(!state.on)
    .on_open_change(|s: &mut State, open| s.on = !open)
    .child(output.build(theme));
Trace::new().class("max-w-sm").child(failed.build(theme)).build(theme)
```

### Sources

`on_press` makes a line a button, and `end_icon` puts an arrow after its title.

```rust
use shadcn_ui_rs::{components::{Trace, TraceLine}, icons};

let mut trace = Trace::new().class("max-w-sm");
for title in ["Getting started", "Theming", "Components"] {
    let line = TraceLine::new(title).icon(&icons::GLOBE).end_icon(&icons::ARROW_RIGHT);
    let line = if state.value == title { line.description("opened") } else { line };
    trace = trace.child(line.on_press(move |s: &mut State| s.value = title.to_string()).build(theme));
}
trace.build(theme)
```
