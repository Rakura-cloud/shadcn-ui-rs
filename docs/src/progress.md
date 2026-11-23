Displays an indicator showing the completion progress of a task.

## Usage

`value` is a percentage from 0 to 100.

```rust
use shadcn_ui_rs::components::Progress;

Progress::new().value(60.0).class("w-[60%]").build(theme)
```
