Displays conversational content in a message bubble. Supports variants, alignment, grouping, and reactions.

## Usage

A bubble is as wide as its text, up to 80% of the row. `on_press` on its content makes it a button.

```rust
use shadcn_ui_rs::components::{Bubble, BubbleContent, BubbleGroup, BubbleVariant, MessageAlign};

let question = Bubble::new().variant(BubbleVariant::Muted).content(BubbleContent::new("Tea or coffee?"));
let answer = |label: &'static str| {
    Bubble::new()
        .align(MessageAlign::End)
        .variant(if state.value == label { BubbleVariant::Default } else { BubbleVariant::Outline })
        .content(BubbleContent::new(label).on_press(move |s: &mut State| s.value = label.to_string()))
        .build(theme)
};
let mut group = BubbleGroup::new()
    .class("w-full max-w-sm")
    .child(question.build(theme))
    .child(answer("Tea, please"))
    .child(answer("Coffee, black"));
if !state.value.is_empty() {
    let reply = BubbleContent::new(format!("“{}” it is.", state.value));
    group = group.child(Bubble::new().variant(BubbleVariant::Muted).content(reply).build(theme));
}
group.build(theme)
```

## Examples

### Variants

```rust
use shadcn_ui_rs::components::{Bubble, BubbleContent, BubbleGroup, BubbleVariant};

let variants = [
    (BubbleVariant::Default, "Default"),
    (BubbleVariant::Secondary, "Secondary"),
    (BubbleVariant::Muted, "Muted"),
    (BubbleVariant::Tinted, "Tinted"),
    (BubbleVariant::Outline, "Outline"),
    (BubbleVariant::Ghost, "Ghost: as wide as the row, for a long answer"),
    (BubbleVariant::Destructive, "Destructive"),
];
let mut group = BubbleGroup::new().class("w-full max-w-sm");
for (i, (variant, label)) in variants.into_iter().enumerate() {
    let label = if state.pick.as_deref() == Some(label) { format!("{label}, pressed") } else { label.to_string() };
    let content = BubbleContent::new(label).on_press(move |s: &mut State| s.pick = Some(variants[i].1.to_string()));
    group = group.child(Bubble::new().variant(variant).content(content).build(theme));
}
group.build(theme)
```

### Reactions

`BubbleReactions` sits on the bubble's edge. Give it plain children, or `button`s 24 points high (`Size::Xs`).

```rust
use shadcn_ui_rs::{components::{Bubble, BubbleContent, BubbleReactions, BubbleVariant, Button, Size, Variant}, icons};

let like = Button::new(state.count.to_string())
    .icon(&icons::THUMBS_UP)
    .aria_label(format!("Like, {} so far", state.count))
    .variant(Variant::Ghost)
    .size(Size::Xs)
    .class("rounded-full")
    .on_press(|s: &mut State| s.count += 1);
Bubble::new()
    .variant(BubbleVariant::Muted)
    .content(BubbleContent::new("The build is green again. Press the thumb."))
    .reactions(BubbleReactions::new("Reactions").button(like.build(theme)))
    .build(theme)
```

### Show more

```rust
use shadcn_ui_rs::components::{Bubble, BubbleContent, BubbleVariant, Button, Size, Variant};

let long = "Every component is drawn by Rune on the graphics card, from the same class strings the web version uses, so a theme made for one fits the other.";
let shown = if state.open { long.to_string() } else { format!("{}…", &long[..61]) };
let toggle = Button::new(if state.open { "Show less" } else { "Show more" })
    .variant(Variant::Link)
    .size(Size::Sm)
    .class("h-auto p-0")
    .on_press(|s: &mut State| s.open = !s.open);
Bubble::new()
    .variant(BubbleVariant::Muted)
    .content(BubbleContent::new(shown).child(row().child(toggle.build(theme))))
    .build(theme)
    .max_w(320.0)
```
