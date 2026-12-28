//! shadcn/ui `Calendar` (react-day-picker), ported from `ref/ui/apps/v4/registry/new-york-v4/ui/calendar.tsx`.
//!
//! Weeks start on Sunday and outside days show (one month by default, [`Calendar::months`] for several): `mode="single"` through
//! [`Calendar::selected`] and `mode="range"` through [`Calendar::range`] (with [`Range::pick`]
//! applying react-day-picker's rules to a pressed day). The shown month, the selection and `today`
//! are the caller's state: Rune has no clock on every target, so `today` is passed in.
//! [`Calendar::disabled`] is react-day-picker's `disabled` matcher: those days are dimmed and take no press.
//! `captionLayout="dropdown"` is [`Calendar::caption_dropdowns`]: month and year [`super::Select`]s
//! in place of the label, which push their lists into the layer, so build with [`Calendar::build_in`].
//! Gap: week numbers.

use std::any::Any;
use std::ops::RangeInclusive;
use std::rc::Rc;

use rune::{Color, Cursor, El, TextStyle, Transition, col, el, row, text};

use super::button::{Button, Size, Variant};
use super::select::{Select, SelectSize};
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const ROOT_CLASSES: &str = "w-fit bg-background p-3";
/// `--cell-size: --spacing(8)`.
const CELL: f32 = 32.0;
const MONTHS: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// A calendar day (proleptic Gregorian).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    /// 1 to 31.
    pub day: u32,
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> Date {
        debug_assert!((1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month), "not a date: {year}-{month}-{day}");
        Date { year, month, day }
    }

    /// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
    fn ordinal(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    fn from_ordinal(z: i64) -> Date {
        let z = z + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Date { year, month, day }
    }

    /// 0 for Sunday.
    pub fn weekday(self) -> u32 {
        (self.ordinal() + 4).rem_euclid(7) as u32
    }

    pub fn first_of_month(self) -> Date {
        Date { day: 1, ..self }
    }

    /// The first day of the month `delta` months away.
    pub fn add_months(self, delta: i32) -> Date {
        let index = self.year * 12 + self.month as i32 - 1 + delta;
        Date { year: index.div_euclid(12), month: index.rem_euclid(12) as u32 + 1, day: 1 }
    }

    /// The day `days` later, or earlier.
    pub fn add_days(self, days: i64) -> Date {
        Date::from_ordinal(self.ordinal() + days)
    }

    /// date-fns `PPP` (`"November 14th, 2026"`).
    pub fn long(self) -> String {
        let suffix = if (11..=13).contains(&self.day) {
            "th"
        } else {
            match self.day % 10 {
                1 => "st",
                2 => "nd",
                3 => "rd",
                _ => "th",
            }
        };
        format!("{} {}{}, {}", MONTHS[self.month as usize - 1], self.day, suffix, self.year)
    }

    /// date-fns `LLL dd, y` (`"Nov 04, 2026"`).
    pub fn short(self) -> String {
        format!("{} {:02}, {}", &MONTHS[self.month as usize - 1][..3], self.day, self.year)
    }
}

/// Rows in the month's grid: weeks are not padded to six, as in react-day-picker.
fn week_count(month: Date) -> u32 {
    (month.weekday() + days_in_month(month.year, month.month)).div_ceil(7)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// A `mode="range"` selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Range {
    pub from: Option<Date>,
    pub to: Option<Date>,
}

impl Range {
    /// react-day-picker's `addToRange` (with its defaults): what the range becomes when `day` is pressed.
    pub fn pick(self, day: Date) -> Range {
        let one = Range { from: Some(day), to: Some(day) };
        match (self.from, self.to) {
            (None, None) | (None, Some(_)) => one,
            (Some(from), None) if from == day => one,
            (Some(from), None) if day < from => Range { from: Some(day), to: Some(from) },
            (Some(from), None) => Range { from: Some(from), to: Some(day) },
            (Some(from), Some(to)) if from == day && to == day => Range::default(),
            (Some(_), Some(to)) if day == to || self.from == Some(day) => one,
            (Some(from), Some(to)) if day < from => Range { from: Some(day), to: Some(to) },
            (Some(from), Some(_)) => Range { from: Some(from), to: Some(day) },
        }
    }

    /// The trigger text of `date-picker-with-range.tsx`: both ends with `LLL dd, y`, else the one end there is.
    pub fn label(self) -> Option<String> {
        match (self.from, self.to) {
            (Some(from), Some(to)) => Some(format!("{} - {}", from.short(), to.short())),
            (Some(from), None) => Some(from.short()),
            (None, _) => None,
        }
    }
}

enum Selection {
    Single(Option<Date>),
    Range(Range),
}

/// The caption's two selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionMenu {
    Month,
    Year,
}

/// Builds the caption's selects for the shown month, given which list is open.
/// `(theme, layer, shown month, open menu, calendar key)` -> the caption row.
type Dropdowns = Rc<dyn Fn(&Theme, &mut Vec<El>, Date, Option<CaptionMenu>, &str) -> El>;
/// `(day button, day, where its keys can go)` -> the button, wired.
type Press = Rc<dyn Fn(El, Date, Keys) -> El>;
type Off = Rc<dyn Fn(Date) -> bool>;
/// Reports a month the arrow keys moved into; the state is the app's, as in `on_month_change`.
type GoTo = Rc<dyn Fn(&mut dyn Any, Date)>;

/// What a day's keys need to know of the calendar around it.
#[derive(Clone)]
struct Keys {
    calendar: String,
    /// The shown month and how many of them.
    month: Date,
    months: u32,
    off: Option<Off>,
    go: Option<GoTo>,
}

impl Keys {
    /// The day `key` moves to from `day`, over the disabled ones, as react-day-picker does: the arrows by a day or a
    /// week, Home and End to the week's ends, Page Up and Page Down by a month (a year with Shift).
    fn target(&self, day: Date, key: &rune::KeyEvent) -> Option<Date> {
        let months = if key.mods.shift { 12 } else { 1 };
        let weekday = i64::from(day.weekday());
        let (mut to, step) = match key.key {
            rune::Key::Left => (day.add_days(-1), -1),
            rune::Key::Right => (day.add_days(1), 1),
            rune::Key::Up => (day.add_days(-7), -7),
            rune::Key::Down => (day.add_days(7), 7),
            rune::Key::Home => (day.add_days(-weekday), 1),
            rune::Key::End => (day.add_days(6 - weekday), -1),
            rune::Key::PageUp => (same_day(day, -months), -1),
            rune::Key::PageDown => (same_day(day, months), 1),
            _ => return None,
        };
        // A year of tries: a calendar with everything past a date disabled keeps focus where it is.
        for _ in 0..366 {
            if !self.off.as_ref().is_some_and(|off| off(to)) {
                return Some(to);
            }
            to = to.add_days(step);
        }
        Some(day)
    }

    fn shows(&self, day: Date) -> bool {
        let first = Date::new(self.month.year, self.month.month, 1);
        day >= first && day < first.add_months(self.months as i32)
    }
}

/// `day` in the month `delta` months away, or that month's last day when it is shorter.
fn same_day(day: Date, delta: i32) -> Date {
    let first = day.add_months(delta);
    Date::new(first.year, first.month, day.day.min(days_in_month(first.year, first.month)))
}

/// The key of `day`'s button: the arrow keys focus a day by it.
fn day_key(calendar: &str, day: Date) -> String {
    format!("{calendar}-day-{}-{}-{}", day.year, day.month, day.day)
}

type Nav = Rc<dyn Fn(El, Date) -> El>;

pub struct Calendar {
    key: String,
    month: Date,
    today: Option<Date>,
    selection: Selection,
    show_outside_days: bool,
    tab_stop: Option<Date>,
    class: String,
    press: Option<Press>,
    nav: Option<Nav>,
    go: Option<GoTo>,
    off: Option<Off>,
    dropdowns: Option<Dropdowns>,
    open_menu: Option<CaptionMenu>,
    months: u32,
}

impl Calendar {
    /// Shows the month containing `month`.
    pub fn new(month: Date) -> Calendar {
        Calendar {
            key: "calendar".to_string(),
            month: month.first_of_month(),
            today: None,
            selection: Selection::Single(None),
            show_outside_days: true,
            tab_stop: None,
            class: String::new(),
            press: None,
            nav: None,
            go: None,
            off: None,
            dropdowns: None,
            open_menu: None,
            months: 1,
        }
    }

    /// `captionLayout="dropdown"` over `years`: `open` is the list that is showing (the caller's state), `on_open` asks to
    /// open or close one, `on_month` takes the month a pick moves to (the first of it).
    pub fn caption_dropdowns<S: 'static>(
        mut self,
        years: RangeInclusive<i32>,
        open: Option<CaptionMenu>,
        on_open: impl Fn(&mut S, Option<CaptionMenu>) + 'static,
        on_month: impl Fn(&mut S, Date) + 'static,
    ) -> Self {
        let (on_open, on_month) = (Rc::new(on_open), Rc::new(on_month));
        self.open_menu = open;
        self.dropdowns = Some(Rc::new(move |theme, layer, month, open, key| {
            // `h-8 rounded-md border border-input pr-1 pl-2 text-sm shadow-xs`, the chevron at `size-3.5`.
            let select = |which: CaptionMenu, key: String, value: String, items: Vec<(String, String)>, layer: &mut Vec<El>| {
                let mut select = Select::new(key)
                    .size(SelectSize::Sm)
                    .class("w-fit gap-1 pl-2 pr-1 shadow-xs")
                    .value(Some(&value))
                    .open(open == Some(which));
                for (v, label) in items {
                    select = select.item(v, label);
                }
                let (pick, open_to, month_of) = (on_month.clone(), on_open.clone(), month);
                select
                    .on_change(
                        move |s: &mut S, v: &str| {
                            let n: i32 = v.parse().unwrap_or(1);
                            pick(
                                s,
                                match which {
                                    CaptionMenu::Month => Date::new(month_of.year, n as u32, 1),
                                    CaptionMenu::Year => Date::new(n, month_of.month, 1),
                                },
                            );
                        },
                        move |s: &mut S, now: bool| open_to(s, now.then_some(which)),
                    )
                    .build(theme, layer)
            };
            let months = (1..=12).map(|m| (m.to_string(), MONTHS[m as usize - 1][..3].to_string())).collect();
            // The arrows can leave `years`; the shown year stays in the list so the select never goes blank.
            let all_years =
                (*years.start().min(&month.year)..=*years.end().max(&month.year)).map(|y| (y.to_string(), y.to_string())).collect();
            row()
                .w_full()
                .h(CELL)
                .items_center()
                .justify_center()
                .gap(6.0)
                .child(select(CaptionMenu::Month, format!("{key}-month"), month.month.to_string(), months, layer))
                .child(select(CaptionMenu::Year, format!("{key}-year"), month.year.to_string(), all_years, layer))
        }));
        self
    }

    /// Names this calendar; its day and dropdown keys start with it (default `calendar`). Give each
    /// calendar on a page its own, or the arrow keys move focus into whichever was built first.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// `numberOfMonths`: this many months side by side from the shown one (outside days are hidden, and the
    /// caption dropdowns only show on a single month). The arrows move all of them by one month.
    pub fn months(mut self, months: u32) -> Self {
        self.months = months.max(1);
        self
    }

    /// `disabled={matcher}`: days it returns true for can't be picked.
    pub fn disabled(mut self, off: impl Fn(Date) -> bool + 'static) -> Self {
        self.off = Some(Rc::new(off));
        self
    }

    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// `mode="single"`.
    pub fn selected(mut self, selected: Option<Date>) -> Self {
        self.tab_stop = selected;
        self.selection = Selection::Single(selected);
        self
    }

    /// `mode="range"`.
    pub fn range(mut self, range: Range) -> Self {
        self.tab_stop = range.from;
        self.selection = Selection::Range(range);
        self
    }

    pub fn show_outside_days(mut self, show: bool) -> Self {
        self.show_outside_days = show;
        self
    }

    /// Classes for the root, applied after its own (`rounded-md border shadow-sm`).
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Called with the pressed day.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, Date) + 'static) -> Self {
        let f = Rc::new(f);
        self.press = Some(Rc::new(move |el, day, keys| {
            let f = f.clone();
            el.on_press(move |s: &mut S| f(s, day)).on_key(move |s: &mut S, key, tx| {
                let Some(to) = keys.target(day, key) else { return false };
                if !keys.shows(to) {
                    // Without `on_month_change` there is no way to show it, so focus stays.
                    let Some(go) = &keys.go else { return true };
                    go(s, Date::new(to.year, to.month, 1));
                }
                tx.focus(day_key(&keys.calendar, to), true);
                true
            })
        }));
        self
    }

    /// Called with the first day of the month the previous / next button moves to.
    pub fn on_month_change<S: 'static>(mut self, f: impl Fn(&mut S, Date) + 'static) -> Self {
        let f = Rc::new(f);
        let go = f.clone();
        self.go = Some(Rc::new(move |any, month| {
            let s = any.downcast_mut::<S>();
            debug_assert!(s.is_some(), "a calendar's on_month_change takes the state type of its on_select");
            if let Some(s) = s {
                go(s, month)
            }
        }));
        self.nav = Some(Rc::new(move |el, month| {
            let f = f.clone();
            el.on_press(move |s: &mut S| f(s, month))
        }));
        self
    }

    /// [`Calendar::build`] for a calendar with [`Calendar::caption_dropdowns`]: the open list goes into `layer`.
    pub fn build_in(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        self.build_with(theme, layer)
    }

    pub fn build(self, theme: &Theme) -> El {
        debug_assert!(
            self.dropdowns.is_none(),
            "a Calendar with caption_dropdowns needs build_in(theme, layer): build() has nowhere to put the open list"
        );
        self.build_with(theme, &mut Vec::new())
    }

    fn build_with(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let root_style = Style::parse(&merge_classes([ROOT_CLASSES, &self.class]), theme);
        let mut root = root_style.apply(col(), theme).key(self.key.clone()).role("group");

        let step = |delta: i32, glyph, name: &str| {
            let button =
                Button::icon_only(glyph).variant(Variant::Ghost).size(Size::Icon).class("size-8 p-0").aria_label(name).build(theme);
            match &self.nav {
                Some(nav) => nav(button, self.month.add_months(delta)),
                None => button,
            }
        };
        let nav = row()
            .absolute(0.0, 0.0)
            .w_full()
            .items_center()
            .justify_between()
            .child(step(-1, &icons::CHEVRON_LEFT, "Go to the Previous Month"))
            .child(step(1, &icons::CHEVRON_RIGHT, "Go to the Next Month"));

        // `months`: `flex flex-col gap-4 md:flex-row`: side by side while there is room, else one under another.
        let many = self.months > 1;
        let mut months = row().flex_wrap().justify_center().gap(16.0);
        for i in 0..self.months as i32 {
            months = months.child(self.month_panel(theme, layer, self.month.add_months(i), many));
        }
        // The nav comes first in the tree so Tab reaches it before the days, as in react-day-picker.
        if many {
            root = root.shrink();
        }
        root.child(col().w_full().gap(16.0).child(nav).child(months))
    }

    /// One month: its caption, the weekday row and the weeks.
    fn month_panel(&self, theme: &Theme, layer: &mut Vec<El>, month: Date, many: bool) -> El {
        // `month_caption`: `h-8 px-8` around the centred label.
        let label = format!("{} {}", MONTHS[month.month as usize - 1], month.year);
        let caption = match (&self.dropdowns, many) {
            (Some(dropdowns), false) => dropdowns(theme, layer, month, self.open_menu, &self.key),
            _ => row()
                .w_full()
                .h(CELL)
                .items_center()
                .justify_center()
                .child(text(label).font(TextStyle::new(14.0, 500.0).lh(21.0)).color(theme.colors.foreground).single_line()),
        };

        // `weekday`: `flex-1 text-[0.8rem] font-normal text-muted-foreground` at a 1.5 line height.
        let mut weekdays = row().w_full();
        for name in WEEKDAYS {
            weekdays = weekdays.child(row().w(CELL).justify_center().child(
                text(name).font(TextStyle::new(12.8, 400.0).lh(19.2)).color(theme.colors.muted_foreground).single_line().a11y_hidden(),
            ));
        }

        let lead = month.weekday();
        let weeks = week_count(month);
        let start = month.add_days(-i64::from(lead));
        let mut grid = col().role("grid").focus_group();
        for w in 0..weeks {
            let mut week = row().mt(8.0);
            for d in 0..7 {
                let day = start.add_days(i64::from(w * 7 + d));
                week = week.child(if day.month == month.month || (self.show_outside_days && !many) {
                    self.cell(theme, day, d, month)
                } else {
                    el().w(CELL).h(CELL)
                });
            }
            grid = grid.child(week);
        }
        col().gap(16.0).child(caption).child(col().child(weekdays).child(grid))
    }

    fn cell(&self, theme: &Theme, day: Date, column: u32, month: Date) -> El {
        let outside = day.month != month.month;
        let today = self.today == Some(day);
        let (single, start, end, middle) = match &self.selection {
            Selection::Single(selected) => (*selected == Some(day), false, false, false),
            Selection::Range(r) => {
                let (start, end) = (r.from == Some(day), r.to == Some(day) || (r.to.is_none() && r.from == Some(day)));
                (false, start, end, matches!((r.from, r.to), (Some(a), Some(b)) if a < day && day < b))
            }
        };
        let selected = single || start || end || middle;
        let off = self.off.as_ref().is_some_and(|f| f(day));
        let radius = theme.radius_md();
        let c = &theme.colors;

        // The `td`: `range_start` / `range_end` bands and `today`'s fill, behind the button.
        let corners = match (start, end) {
            (true, true) => [radius; 4],
            (true, false) => [radius, 0.0, 0.0, radius],
            (false, true) => [0.0, radius, radius, 0.0],
            _ => [0.0; 4],
        };
        // The `td` has no transition: another month, or a new selection, fills it in the frame.
        let mut td = row().w(CELL).h(CELL).motion(rune::Spring::NONE);
        if start || end {
            td = td.fill(c.accent).corners(corners);
        } else if middle {
            td = td.fill(c.accent);
        } else if today {
            td = td.fill(c.accent).radius(if selected { 0.0 } else { radius });
        }

        // The button: primary for a single day and the range's ends, accent inside the range.
        let (fill, color, button_radius): (Option<Color>, Color, f32) = if single || start || end {
            (Some(c.primary), c.primary_foreground, radius)
        } else if middle {
            (None, c.accent_foreground, 0.0)
        } else if today {
            (None, c.accent_foreground, radius)
        } else if outside {
            (None, c.muted_foreground, radius)
        } else {
            (None, c.foreground, radius)
        };
        // `[&:first-child[data-selected=true]_button]:rounded-l-md` and `last-child … rounded-r-md`.
        let edge_corners = match (middle, column) {
            (true, 0) => Some([radius, 0.0, 0.0, radius]),
            (true, 6) => Some([0.0, radius, radius, 0.0]),
            _ => None,
        };
        let mut button = row()
            .transition(Transition::none())
            .key(day_key(&self.key, day))
            .role("gridcell")
            .label(format!("{} {}", MONTHS[day.month as usize - 1], day.day))
            .w(CELL)
            .h(CELL)
            .items_center()
            .justify_center()
            .radius(button_radius)
            .cursor(if off { Cursor::Default } else { Cursor::Pointer })
            .focusable(true)
            .focus_ring(3.0, 0.0, c.ring.alpha(0.5))
            .checked(selected)
            .focus_selected(self.tab_stop == Some(day));
        if let Some(corners) = edge_corners {
            button = button.corners(corners);
        }
        match fill {
            Some(fill) => button = button.fill(fill),
            None if !middle && !off => {
                button = button.hover(if theme.dark { super::button::composite(c.accent.alpha(0.5), c.background) } else { c.accent })
            }
            None => {}
        }
        // The day is a ghost `Button`: `transition-all`.
        button = crate::motion::hover_transition(button.motion(crate::motion::TRANSITION));
        // react-day-picker swaps the month in the frame: no fade between the old days and the new.
        button = button.child(
            text(day.day.to_string())
                .font(TextStyle::new(14.0, 400.0).lh(14.0))
                .color(color)
                .single_line()
                .a11y_hidden()
                .transition(Transition::none()),
        );
        if off {
            // `disabled: text-muted-foreground opacity-50`, and the ghost Button's `disabled:pointer-events-none`.
            button = button.disabled(true).layer_opacity(0.5);
        } else if let Some(press) = &self.press {
            let keys =
                Keys { calendar: self.key.clone(), month: self.month, months: self.months, off: self.off.clone(), go: self.go.clone() };
            button = press(button, day, keys);
        }
        td.child(button)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_dropdowns_push_the_open_list_into_the_layer() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let build = |open, layer: &mut Vec<El>| {
            Calendar::new(Date::new(2026, 11, 1))
                .caption_dropdowns(2020..=2030, open, |_: &mut (), _| {}, |_: &mut (), _| {})
                .build_in(&theme, layer)
        };
        build(None, &mut layer);
        assert!(layer.is_empty());
        build(Some(CaptionMenu::Year), &mut layer);
        assert!(!layer.is_empty());
    }

    #[test]
    fn disabled_days_build_without_a_press_handler() {
        let theme = Theme::light();
        let _ = Calendar::new(Date::new(2026, 11, 1))
            .disabled(|d| d.weekday() == 0 || d.weekday() == 6)
            .on_select(|_: &mut (), _| {})
            .build(&theme);
    }

    #[test]
    fn dates_round_trip_and_know_their_weekday() {
        let d = Date::new(2026, 11, 1);
        assert_eq!(d.weekday(), 0, "2026-11-01 is a Sunday");
        assert_eq!(Date::new(1970, 1, 1).weekday(), 4);
        assert_eq!(Date::new(2024, 2, 29).weekday(), 4);
        for z in [-800_000, -1, 0, 1, 20_000, 60_000] {
            assert_eq!(Date::from_ordinal(z).ordinal(), z);
        }
        assert_eq!(d.add_days(30), Date::new(2026, 12, 1));
        assert_eq!(days_in_month(2100, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
    }

    #[test]
    fn months_step_across_years() {
        assert_eq!(Date::new(2026, 12, 9).add_months(1), Date::new(2027, 1, 1));
        assert_eq!(Date::new(2026, 1, 9).add_months(-1), Date::new(2025, 12, 1));
        assert_eq!(Date::new(2026, 11, 9).add_months(-23), Date::new(2024, 12, 1));
    }

    #[test]
    fn range_picks_follow_react_day_picker() {
        let (a, b, c) = (Date::new(2026, 11, 10), Date::new(2026, 11, 17), Date::new(2026, 11, 12));
        let one = |d| Range { from: Some(d), to: Some(d) };
        assert_eq!(Range::default().pick(a), one(a), "an empty range takes the day as both ends");
        let full = Range { from: Some(a), to: Some(b) };
        assert_eq!(full.pick(c), Range { from: Some(a), to: Some(c) });
        assert_eq!(full.pick(a), one(a));
        assert_eq!(full.pick(b), one(b));
        assert_eq!(one(a).pick(a), Range::default());
        assert_eq!(one(a).pick(b), full);
        assert_eq!(one(b).pick(a), full);
        assert_eq!(full.pick(Date::new(2026, 11, 3)), Range { from: Some(Date::new(2026, 11, 3)), to: Some(b) });
    }

    #[test]
    fn weeks_are_not_padded() {
        assert_eq!(week_count(Date::new(2026, 11, 1)), 5);
        assert_eq!(week_count(Date::new(2026, 2, 1)), 4);
        assert_eq!(week_count(Date::new(2027, 1, 1)), 6);
    }

    #[test]
    fn builds_every_mode_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let month = Date::new(2026, 11, 14);
            let _ = Calendar::new(month).today(month).selected(Some(month)).build(&theme);
            let _ =
                Calendar::new(month).range(Range { from: Some(month), to: Some(month.add_days(3)) }).show_outside_days(false).build(&theme);
        }
    }
}
