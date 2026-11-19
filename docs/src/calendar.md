A date field component that allows users to enter and edit a date.

## Usage

`Calendar::new(month)` shows the month that holds this date. The shown month and the selected day are your state.

```rust
use shadcn_rune::components::{Calendar, Date};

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
use shadcn_rune::components::{Calendar, Date, DateRange};

Calendar::new(state.month)
    .range(state.range)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.range = s.range.pick(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

### Outside days

```rust
use shadcn_rune::components::{Calendar, Date};

Calendar::new(state.month)
    .show_outside_days(false)
    .selected(state.day)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```
