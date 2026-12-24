A month grid to pick a day or a range from.

## Usage

`Calendar::new(month)` shows the month that holds this date. The shown month and the selected day are your state. Give each calendar on a page its own `.key(...)`: the arrow keys move focus by key.

```rust
use shadcn_ui_rs::components::{Calendar, Date};

Calendar::new(state.month)
    .today(Date::new(2026, 11, 15))
    .selected(state.day)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

## Examples

### Range

Hold a `DateRange` in your state and let it work out what a pressed day does to it.

```rust
use shadcn_ui_rs::components::{Calendar, Date, DateRange};

Calendar::new(state.month).key("range")
    .range(state.range)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.range = s.range.pick(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

### Outside days

```rust
use shadcn_ui_rs::components::{Calendar, Date};

Calendar::new(state.month).key("outside")
    .show_outside_days(false)
    .selected(state.day)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

### Disabled days

`disabled` takes a matcher: those days are dimmed and can't be picked. Here the weekends.

```rust
use shadcn_ui_rs::components::{Calendar, Date};

Calendar::new(state.month).key("disabled")
    .disabled(|d: Date| d.weekday() == 0 || d.weekday() == 6)
    .selected(state.day)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

### Multiple months

`numberOfMonths`: months side by side, or one under another where there is no room; the arrows move all of them.

```rust
use shadcn_ui_rs::components::{Calendar, Date};

Calendar::new(state.month).key("months")
    .months(2)
    .selected(state.day)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

### Dropdowns

`captionLayout="dropdown"`: month and year selects in the caption. Their lists go into the layer, so build with `build_in`.

```rust
use shadcn_ui_rs::components::{Calendar, CaptionMenu, Date};

Calendar::new(state.month).key("dropdowns")
    .caption_dropdowns(
        2015..=2035,
        match state.pick.as_deref() { Some("month") => Some(CaptionMenu::Month), Some("year") => Some(CaptionMenu::Year), _ => None },
        |s: &mut State, menu: Option<CaptionMenu>| s.pick = menu.map(|m| if m == CaptionMenu::Month { "month" } else { "year" }.to_string()),
        |s: &mut State, month: Date| s.month = month,
    )
    .selected(state.day)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build_in(theme, layer)
```
