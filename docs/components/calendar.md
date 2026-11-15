# Calendar

Port of the shadcn/ui [Calendar](https://ui.shadcn.com/docs/components/calendar) component. Source: [`calendar.rs`](../../crates/shadcn-rune/src/components/calendar.rs).

![Calendar](../screenshots/scenes/calendar.png)

_The `calendar` gallery scene, light theme._

## Import

```rust
use shadcn_rune::components::{Calendar, Date, DateRange};
```

## Usage

From the gallery (`examples/gallery/src/pickers.rs`):

```rust
Calendar::new(state.month)
    .today(today())
    .class("rounded-md border shadow-sm")
    .on_month_change(|s: &mut App, month| s.pickers.month = month)
```

## Notes

One month at a time, weeks starting on Sunday, outside days shown: `mode="single"` through
`Calendar::selected` and `mode="range"` through `Calendar::range` (with `Range::pick`
applying react-day-picker's rules to a pressed day). The shown month, the selection and `today`
are the caller's state: Rune has no clock on every target, so `today` is passed in.
Gaps: the `captionLayout="dropdown"` month and year selects, week numbers, multiple months,
disabled days, and keyboard movement beyond Rune's arrow-key focus group (it does not cross
months).

## API

### `Calendar`

| Method | Description |
|---|---|
| `new(month: Date) -> Calendar` | Creates it with the given arguments. |
| `today(today: Date) -> Self` | Sets `today`. |
| `selected(selected: Option<Date>) -> Self` | Which entry is selected. |
| `range(range: Range) -> Self` | Sets `range`. |
| `show_outside_days(show: bool) -> Self` | Sets `show_outside_days`. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `on_select<S: 'static>(f: impl Fn(&mut S, Date) + 'static) -> Self` | Called when an entry is picked. |
| `on_month_change<S: 'static>(f: impl Fn(&mut S, Date) + 'static) -> Self` | Handler for `month change`. Receives the app state. |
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

### Functions

| Function | Description |
|---|---|
| `days_in_month(year: i32, month: u32) -> u32` | Sets `days_in_month`. |
