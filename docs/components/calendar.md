# Calendar

A date field component that allows users to enter and edit a date.

Rust port of the shadcn/ui Calendar. Source: [`calendar.rs`](../../crates/shadcn-rune/src/components/calendar.rs).

![Calendar](../screenshots/scenes/calendar.png)

_The `calendar` gallery scene, light theme._

## Usage

`Calendar::new(month)` shows the month that holds this date. The shown month and the selected day are your state. Give each calendar on a page its own `.key(...)`: the arrow keys move focus by key.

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

Calendar::new(state.month).key("range")
    .range(state.range)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.range = s.range.pick(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

### Outside days

```rust
use shadcn_rune::components::{Calendar, Date};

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
use shadcn_rune::components::{Calendar, Date};

Calendar::new(state.month).key("disabled")
    .disabled(|d: Date| d.weekday() == 0 || d.weekday() == 6)
    .selected(state.day)
    .class("rounded-md border shadow-sm")
    .on_select(|s: &mut State, day: Date| s.day = Some(day))
    .on_month_change(|s: &mut State, month: Date| s.month = month)
    .build(theme)
```

### Multiple months

`numberOfMonths`: months side by side; the arrows move all of them.

```rust
use shadcn_rune::components::{Calendar, Date};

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
use shadcn_rune::components::{Calendar, CaptionMenu, Date};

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

## Differences from React

Weeks start on Sunday and outside days show (one month by default, `Calendar::months` for several): `mode="single"` through
`Calendar::selected` and `mode="range"` through `Calendar::range` (with `Range::pick`
applying react-day-picker's rules to a pressed day). The shown month, the selection and `today`
are the caller's state: Rune has no clock on every target, so `today` is passed in.
`Calendar::disabled` is react-day-picker's `disabled` matcher: those days are dimmed and take no press.
`captionLayout="dropdown"` is `Calendar::caption_dropdowns`: month and year `super::Select`s
in place of the label, which push their lists into the layer, so build with `Calendar::build_in`.
Gaps: week numbers,
and keyboard movement beyond Rune's arrow-key focus group (it does not cross
months).

## API reference

### `Calendar`

| Method | Description |
|---|---|
| `new(month: Date) -> Calendar` | Creates it with the given arguments. |
| `caption_dropdowns<S: 'static>(years: RangeInclusive<i32>, open: Option<CaptionMenu>, on_open: impl Fn(&mut S, Option<CaptionMenu>) + 'static, on_month: impl Fn(&mut S, Date) + 'static) -> Self` | Sets `caption_dropdowns`. |
| `key(key: impl Into<String>) -> Self` | Sets `key`. |
| `months(months: u32) -> Self` | Sets `months`. |
| `disabled(off: impl Fn(Date) -> bool + 'static) -> Self` | Disables it: 50% opacity and no pointer events. |
| `today(today: Date) -> Self` | Sets `today`. |
| `selected(selected: Option<Date>) -> Self` | Which entry is selected. |
| `range(range: Range) -> Self` | Sets `range`. |
| `show_outside_days(show: bool) -> Self` | Sets `show_outside_days`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_select<S: 'static>(f: impl Fn(&mut S, Date) + 'static) -> Self` | Called when an entry is picked. |
| `on_month_change<S: 'static>(f: impl Fn(&mut S, Date) + 'static) -> Self` | Handler for `month change`. Receives the app state. |
| `build_in(theme: &Theme, layer: &mut Vec<El>) -> El` | Sets `build_in`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Date`

A calendar day (proleptic Gregorian).

| Method | Description |
|---|---|
| `new(year: i32, month: u32, day: u32) -> Date` | Creates it with the given arguments. |
| `weekday() -> u32` | Sets `weekday`. |
| `first_of_month() -> Date` | Sets `first_of_month`. |
| `add_months(delta: i32) -> Date` | Sets `add_months`. |

### `Range`

A `mode="range"` selection.

| Method | Description |
|---|---|
| `pick(day: Date) -> Range` | Sets `pick`. |

### `CaptionMenu`

The caption's two selects.

Variants: `Month`, `Year`.

### Functions

| Function | Description |
|---|---|
| `days_in_month(year: i32, month: u32) -> u32` | Sets `days_in_month`. |
