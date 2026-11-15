A date field component that allows users to enter and edit a date.

## Usage

`Calendar::new(month)` shows the month that holds this date. The shown month and the selected day are your state.

```rust
use shadcn_rune::components::{Calendar, Date};

Calendar::new(Date::new(2026, 11, 1))
    .today(Date::new(2026, 11, 15))
    .selected(Some(Date::new(2026, 11, 20)))
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.count = day.weekday())
    .on_month_change(|s: &mut State, month: Date| s.count = month.weekday())
    .build(theme)
```

## Examples

### Range

Hold a `DateRange` in your state and let it work out what a pressed day does to it.

```rust
use shadcn_rune::components::{Calendar, Date, DateRange};

Calendar::new(Date::new(2026, 11, 1))
    .range(DateRange { from: Some(Date::new(2026, 11, 10)), to: Some(Date::new(2026, 11, 14)) })
    .on_select(|s: &mut State, day: Date| { let _ = DateRange { from: None, to: None }.pick(day); })
    .build(theme)
```

### Outside days

```rust
use shadcn_rune::components::{Calendar, Date};

Calendar::new(Date::new(2026, 11, 1)).show_outside_days(false).build(theme)
```
