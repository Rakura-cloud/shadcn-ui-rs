Displays a message in a conversation, with optional avatar, header, footer, and alignment.

## Usage

`align(MessageAlign::End)` puts the reader's own messages on the other side, with everything in them.

```rust
use shadcn_ui_rs::components::{Avatar, AvatarFallback, Bubble, BubbleContent, BubbleVariant, Button, Message, MessageAlign, MessageGroup, Size, Variant};

let avatar = |name: &str| Avatar::new().child(AvatarFallback::new(name).build(theme)).build(theme);
let bubble = |variant, label: &str| Bubble::new().variant(variant).content(BubbleContent::new(label));
let mut group = MessageGroup::new().class("w-full max-w-sm").child(
    Message::new()
        .avatar(avatar("OD"))
        .header("Olivia")
        .bubble(bubble(BubbleVariant::Muted, "Can you review my change today?"))
        .build(theme),
);
if state.on {
    group = group.child(
        Message::new()
            .align(MessageAlign::End)
            .avatar(avatar("ME"))
            .bubble(bubble(BubbleVariant::Default, "Yes, after lunch."))
            .footer("Delivered")
            .build(theme),
    );
}
let send = Button::new(if state.on { "Take it back" } else { "Reply" }).variant(Variant::Outline).size(Size::Sm);
group.child(send.on_press(|s: &mut State| s.on = !s.on).build(theme).self_start()).build(theme)
```

## Examples

### Actions under a message

`footer_child` puts buttons in the footer.

```rust
use shadcn_ui_rs::{components::{Bubble, BubbleContent, BubbleVariant, Button, Message, Size, Variant}, icons};

let answers = ["Forty-two.", "It depends.", "Ask me again tomorrow."];
let action = |icon, label: &str| Button::icon_only(icon).aria_label(label).variant(Variant::Ghost).size(Size::IconXs);
Message::new()
    .class("max-w-sm")
    .bubble(Bubble::new().variant(BubbleVariant::Ghost).content(BubbleContent::new(answers[state.index % answers.len()])))
    .footer(if state.on { "You liked this" } else { "Was this helpful?" })
    .footer_child(action(if state.on { &icons::CHECK } else { &icons::THUMBS_UP }, "Good answer").on_press(|s: &mut State| s.on = !s.on).build(theme))
    .footer_child(action(&icons::REFRESH_CW, "Try again").on_press(|s: &mut State| s.index += 1).build(theme))
    .build(theme)
```

### With an attachment

```rust
use shadcn_ui_rs::{components::{Attachment, AttachmentMedia, Bubble, BubbleContent, Message, MessageAlign}, icons};

let file = Attachment::new("quarterly-report.pdf")
    .description(if state.on { "Opened" } else { "PDF · 2.4 MB" })
    .media(AttachmentMedia::icon(&icons::FILE_TEXT))
    .on_press("Open quarterly-report.pdf", |s: &mut State| s.on = !s.on);
Message::new()
    .class("max-w-sm")
    .align(MessageAlign::End)
    .child(file.build(theme))
    .bubble(Bubble::new().content(BubbleContent::new("Here are the numbers.")))
    .build(theme)
```
