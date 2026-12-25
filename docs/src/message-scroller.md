A chat scroll container that opens at the end, follows new messages, and keeps its place when older ones load.

## Usage

Give the scroller a key of its own and a height, and add each message with `item`. With `auto_scroll(true)` it follows the end until the reader scrolls up. Keep what `on_at_end` reports in your state and pass it to `at_end`: the button that goes to the end shows while it is `false`.

```rust
use shadcn_ui_rs::components::{Bubble, BubbleContent, BubbleVariant, Button, Message, MessageAlign, MessageScroller, Size};

let mut scroller = MessageScroller::new("chat")
    .class("h-64 rounded-md border")
    .content_class("p-4 gap-4")
    .auto_scroll(true)
    .at_end(!state.on)
    .on_at_end(|s: &mut State, at_end| s.on = !at_end);
for i in 0..8 + state.count {
    let (align, variant) = if i % 2 == 0 { (MessageAlign::Start, BubbleVariant::Muted) } else { (MessageAlign::End, BubbleVariant::Default) };
    let bubble = Bubble::new().variant(variant).content(BubbleContent::new(format!("Message number {}", i + 1)));
    scroller = scroller.item(i.to_string(), Message::new().align(align).bubble(bubble).build(theme));
}
col()
    .w_full()
    .max_w(360.0)
    .gap(12.0)
    .child(scroller.build(theme))
    .child(Button::new("Send a message").size(Size::Sm).on_press(|s: &mut State| s.count += 1).build(theme).self_start())
```

## Examples

### Jump to a message

`scroll_to_message`, `scroll_to_start` and `scroll_to_end` work from any handler, by the scroller's key.

```rust
use shadcn_ui_rs::components::{Bubble, BubbleContent, BubbleVariant, Button, Message, MessageScroller, Size, Variant};

let mut scroller = MessageScroller::new("jump").class("h-64 rounded-md border").content_class("p-4 gap-4");
for i in 1..=20 {
    let bubble = Bubble::new().variant(BubbleVariant::Muted).content(BubbleContent::new(format!("Message number {i}")));
    scroller = scroller.item(i.to_string(), Message::new().bubble(bubble).build(theme));
}
let button = |label: &str| Button::new(label).variant(Variant::Outline).size(Size::Sm);
let buttons = row()
    .gap(8.0)
    .child(button("Start").on_press_tx(|_: &mut State, tx| MessageScroller::scroll_to_start("jump", tx)).build(theme))
    .child(button("Number 10").on_press_tx(|_: &mut State, tx| MessageScroller::scroll_to_message("jump", "10", 16.0, tx)).build(theme))
    .child(button("End").on_press_tx(|_: &mut State, tx| MessageScroller::scroll_to_end("jump", tx)).build(theme));
col().w_full().max_w(360.0).gap(12.0).child(scroller.build(theme)).child(buttons)
```

### Load older messages

Messages added above the reader leave the reader where they were.

```rust
use shadcn_ui_rs::components::{Bubble, BubbleContent, BubbleVariant, Button, Message, MessageScroller, Size, Variant};

let older = Button::new("Load older messages").variant(Variant::Outline).size(Size::Sm).on_press(|s: &mut State| s.count += 5);
let mut scroller = MessageScroller::new("history").class("h-64 rounded-md border").content_class("p-4 gap-4").auto_scroll(true);
for i in 0..8 + state.count {
    let number = 100 - state.count + i;
    let bubble = Bubble::new().variant(BubbleVariant::Muted).content(BubbleContent::new(format!("Message number {number}")));
    scroller = scroller.item(number.to_string(), Message::new().bubble(bubble).build(theme));
}
col().w_full().max_w(360.0).gap(12.0).child(older.build(theme).self_start()).child(scroller.build(theme))
```
