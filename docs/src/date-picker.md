A button that opens a calendar to pick a day or a range from.

## Usage

Give it a [Calendar](calendar.md) set up as you like, and the text of what is chosen: `long` writes a date out, `short` is for tight places. Opening and closing is your state, so close it in the calendar's `on_select` if a pick should.

```rust
use shadcn_ui_rs::components::{Calendar, Date, DatePicker};

let calendar = Calendar::new(state.month)
    .key("day")
    .selected(state.day)
    .on_select(|s: &mut State, day: Date| {
        s.day = Some(day);
        s.open = false;
    })
    .on_month_change(|s: &mut State, month: Date| s.month = month);
DatePicker::new("date", calendar)
    .value(state.day.map(Date::long))
    .open(state.open)
    .on_open_change(|s: &mut State, open: bool| {
        s.open = open;
        // Opens on the month of the chosen day.
        s.month = s.day.unwrap_or(s.month);
    })
    .build(theme, layer)
```

## Examples

### Range

Two months side by side. `DateRange::label` writes both ends.

```rust
use shadcn_ui_rs::components::{Calendar, Date, DatePicker};

let calendar = Calendar::new(state.month)
    .key("range")
    .months(2)
    .range(state.range)
    .on_select(|s: &mut State, day: Date| s.range = s.range.pick(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month);
DatePicker::new("dates", calendar)
    .class("w-[300px]")
    .value(state.range.label())
    .open(state.open)
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Date of birth

Month and year lists in the calendar's caption, for dates far away. `icon(false)` leaves the calendar out of the button.

```rust
use shadcn_ui_rs::components::{Calendar, CaptionMenu, Date, DatePicker};

let calendar = Calendar::new(state.month)
    .key("birth")
    .caption_dropdowns(
        1930..=2026,
        match state.pick.as_deref() { Some("month") => Some(CaptionMenu::Month), Some("year") => Some(CaptionMenu::Year), _ => None },
        |s: &mut State, menu: Option<CaptionMenu>| s.pick = menu.map(|m| if m == CaptionMenu::Month { "month" } else { "year" }.to_string()),
        |s: &mut State, month: Date| s.month = month,
    )
    .selected(state.day)
    .on_select(|s: &mut State, day: Date| {
        s.day = Some(day);
        s.open = false;
    })
    .on_month_change(|s: &mut State, month: Date| s.month = month);
DatePicker::new("date-of-birth", calendar)
    .icon(false)
    .class("w-[180px]")
    .placeholder("Select date")
    .value(state.day.map(Date::short))
    .open(state.open)
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Presets

`header` puts something above the calendar. The list it opens goes into the `layer` it is given.

```rust
use shadcn_ui_rs::components::{Calendar, Date, DatePicker, Select};

let calendar = Calendar::new(state.month)
    .key("preset-day")
    .selected(state.day)
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month);
DatePicker::new("preset-date", calendar)
    .value(state.day.map(Date::long))
    .open(state.open)
    .on_open_change(|s: &mut State, open: bool| s.open = open)
    .header(|theme, layer| {
        Select::new("preset")
            .class("w-full")
            .placeholder("Select")
            .value(state.pick.as_deref())
            .open(state.on)
            .item("0", "Today")
            .item("1", "Tomorrow")
            .item("3", "In 3 days")
            .item("7", "In a week")
            .on_change(
                |s: &mut State, days: &str| {
                    let day = Date::new(2026, 11, 15).add_days(days.parse().unwrap_or(0));
                    s.pick = Some(days.to_string());
                    s.day = Some(day);
                    s.month = day;
                },
                |s: &mut State, open: bool| s.on = open,
            )
            .build(theme, layer)
    })
    .build(theme, layer)
```

### Disabled

```rust
use shadcn_ui_rs::components::{Calendar, Date, DatePicker};

let calendar = Calendar::new(Date::new(2026, 11, 1)).key("off");
DatePicker::new("off-date", calendar).disabled(true).build(theme, layer)
```
