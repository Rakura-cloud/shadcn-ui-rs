Displays a file or image attachment with media, metadata, upload state, and actions.

## Usage

`state` is where the file is on its way up: the title shimmers while it is uploading or processed, and the card turns red on an error. `attachment_action` makes the small buttons at its end.

```rust
use shadcn_ui_rs::{components::{Attachment, AttachmentMedia, AttachmentState, Spinner, attachment_action}, icons};

let (upload, about) = match state.index % 4 {
    0 => (AttachmentState::Idle, "Ready to upload"),
    1 => (AttachmentState::Uploading, "Uploading"),
    2 => (AttachmentState::Error, "Upload failed"),
    _ => (AttachmentState::Done, "PDF · 2.4 MB"),
};
let media = if upload == AttachmentState::Uploading {
    AttachmentMedia::child(Spinner::new().build(theme))
} else {
    AttachmentMedia::icon(&icons::FILE_TEXT)
};
let next = attachment_action(&icons::REFRESH_CW, "Next state").on_press(|s: &mut State| s.index += 1);
Attachment::new("quarterly-report.pdf")
    .description(about)
    .state(upload)
    .media(media)
    .action(next)
    .build(theme)
```

## Examples

### Sizes

```rust
use shadcn_ui_rs::{components::{Attachment, AttachmentMedia, AttachmentSize, attachment_action}, icons};

let mut list = col().gap(12.0).items_start();
for (i, size) in AttachmentSize::ALL.into_iter().enumerate() {
    let about = if state.pick == Some(i.to_string()) { "Removed, or it would be" } else { "Text · 2 KB" };
    let remove = attachment_action(&icons::X, format!("Remove {}", size.name()));
    let file = Attachment::new(format!("{}.txt", size.name())).size(size).description(about);
    let file = file.media(AttachmentMedia::icon(&icons::FILE_TEXT));
    list = list.child(file.action(remove.on_press(move |s: &mut State| s.pick = Some(i.to_string()))).build(theme));
}
list
```

### A row of files

`AttachmentGroup` scrolls sideways when the files don't fit. `on_press` makes the whole card open something, beside its own actions.

```rust
use shadcn_ui_rs::{components::{Attachment, AttachmentGroup, AttachmentMedia, AttachmentOrientation}, icons};

let mut group = AttachmentGroup::new().class("w-full max-w-xs");
for name in ["notes.md", "plan.md", "main.rs", "todo.md"] {
    let about = if state.value == name { "Open" } else { "Press to open" };
    let file = Attachment::new(name).description(about).orientation(AttachmentOrientation::Vertical);
    let file = file.media(AttachmentMedia::icon(&icons::FILE_TEXT));
    group = group.child(file.on_press(format!("Open {name}"), move |s: &mut State| s.value = name.to_string()).build(theme));
}
group.build(theme)
```
