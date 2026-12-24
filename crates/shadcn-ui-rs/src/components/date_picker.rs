//! shadcn/ui's Date Picker, ported from `ref/ui/apps/v4/registry/new-york-v4/examples/date-picker-demo.tsx`,
//! `date-picker-with-range.tsx` and `date-picker-with-presets.tsx`, and `ref/ui/apps/v4/examples/base/date-picker-dob.tsx`:
//! a [`Popover`] opened by an outline [`Button`], holding a [`Calendar`]. In shadcn it is a recipe, not a component.
//!
//! The [`Calendar`] comes configured (a day or a range, months, disabled days, caption dropdowns, handlers), so its
//! options are not repeated here. `open` is the caller's state, and closing on a pick is the caller's choice: set it to
//! false in the calendar's `on_select`. So is the month shown: set it to the value's in [`DatePicker::on_open_change`]
//! to open on it.
//! Gaps: no typed dates and no time (the web's examples use an `<input>` for them).

use rune::{Align, El, icon, row};

use super::button::{Button, Variant};
use super::calendar::Calendar;
use super::popover::Popover;
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

type Act = Box<dyn FnOnce(Popover) -> Popover>;
/// Builds what sits above the calendar, given the theme and the layer its own open lists go into.
type Header<'a> = Box<dyn FnOnce(&Theme, &mut Vec<El>) -> El + 'a>;

pub struct DatePicker<'a> {
    key: String,
    calendar: Calendar,
    value: Option<String>,
    placeholder: String,
    open: bool,
    icon: bool,
    class: String,
    disabled: bool,
    header: Option<Header<'a>>,
    acts: Vec<Act>,
}

impl<'a> DatePicker<'a> {
    /// `calendar` is the configured [`Calendar`] shown in the popover (single, range, `months`, `caption_dropdowns`, …).
    pub fn new(key: impl Into<String>, calendar: Calendar) -> DatePicker<'a> {
        DatePicker {
            key: key.into(),
            calendar,
            value: None,
            placeholder: "Pick a date".into(),
            open: false,
            icon: true,
            class: String::new(),
            disabled: false,
            header: None,
            acts: Vec::new(),
        }
    }

    /// The trigger's text for the chosen date: `day.map(|d| d.long())`, or a range's `label()`.
    pub fn value(mut self, value: Option<impl Into<String>>) -> Self {
        self.value = value.map(Into::into);
        self
    }

    /// The trigger's text while nothing is chosen (default `"Pick a date"`).
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The leading calendar icon (default). `false` drops it and puts a chevron-down at the trailing end instead
    /// (`justify-between`), as in the date-of-birth example's trigger.
    pub fn icon(mut self, icon: bool) -> Self {
        self.icon = icon;
        self
    }

    /// Classes for the trigger button, applied after `w-[240px] justify-start text-left font-normal`
    /// (`justify-between` without the calendar icon).
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// A disabled trigger takes no press, so it cannot open (or close) the popover.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Something above the calendar, as the presets' `Select`; the calendar gets a border of its own then. The closure
    /// gets the layer for the lists it opens, which this puts over the popover.
    pub fn header(mut self, header: impl FnOnce(&Theme, &mut Vec<El>) -> El + 'a) -> Self {
        self.header = Some(Box::new(header));
        self
    }

    /// Called on the trigger's press, Escape, and a press outside: the caller's `open` to set.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.acts.push(Box::new(move |popover| popover.on_open_change(f)));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let open = self.open && !self.disabled;
        let empty = self.value.is_none();
        let color = if empty { theme.colors.muted_foreground } else { theme.colors.foreground };
        let justify = if self.icon { "justify-start" } else { "justify-between" };
        let button = Button::new(self.value.unwrap_or(self.placeholder))
            .variant(Variant::Outline)
            .class(merge_classes([
                "w-[240px] text-left font-normal",
                justify,
                if empty { "text-muted-foreground" } else { "" },
                &self.class,
            ]))
            .disabled(self.disabled);
        let button = if self.icon {
            button.icon(&icons::CALENDAR)
        } else {
            button.child(icon(&icons::CHEVRON_DOWN, 16.0).a11y_hidden().color(color))
        };
        let popover = Popover::new(self.key).aria_label("Calendar").open(open).align(Align::Start).trigger(button.build(theme));
        let mut popover = if self.disabled { popover } else { self.acts.into_iter().fold(popover, |p, act| act(p)) };
        if !open {
            return popover.build(theme, layer);
        }
        // The lists of the calendar's caption and of the header hang from elements inside the popover, so they go into
        // the layer after it.
        let mut lists = Vec::new();
        // `[[data-slot=popover-content]_&]:bg-transparent`: or its fill would hide the border around it.
        let calendar = self.calendar.class("bg-transparent");
        popover = match self.header {
            Some(header) => {
                let header = header(theme, &mut lists);
                let calendar = calendar.build_in(theme, &mut lists);
                let boxed = Style::parse("rounded-md border", theme).apply(row(), theme).child(calendar);
                popover.class("flex w-auto flex-col gap-2 p-2").child(header).child(boxed)
            }
            None => popover.class("w-auto p-0").child(calendar.build_in(theme, &mut lists)),
        };
        let trigger = popover.build(theme, layer);
        layer.extend(lists);
        trigger
    }
}

#[cfg(test)]
mod tests {
    use rune::col;

    use super::*;
    use crate::components::{CaptionMenu, Date, DateRange, Select};

    fn picker(calendar: Calendar) -> DatePicker<'static> {
        DatePicker::new("dp", calendar)
    }

    #[test]
    fn long_names_every_ordinal_suffix() {
        let cases = [
            (1, "January 1st, 2026"),
            (2, "January 2nd, 2026"),
            (3, "January 3rd, 2026"),
            (4, "January 4th, 2026"),
            (11, "January 11th, 2026"),
            (12, "January 12th, 2026"),
            (13, "January 13th, 2026"),
            (21, "January 21st, 2026"),
            (22, "January 22nd, 2026"),
            (23, "January 23rd, 2026"),
            (31, "January 31st, 2026"),
        ];
        for (day, want) in cases {
            assert_eq!(Date::new(2026, 1, day).long(), want);
        }
        assert_eq!(Date::new(2026, 11, 14).long(), "November 14th, 2026");
    }

    #[test]
    fn short_pads_the_day() {
        assert_eq!(Date::new(2026, 11, 4).short(), "Nov 04, 2026");
        assert_eq!(Date::new(2026, 11, 14).short(), "Nov 14, 2026");
    }

    #[test]
    fn add_days_crosses_months_leaps_and_years() {
        assert_eq!(Date::new(2026, 1, 31).add_days(1), Date::new(2026, 2, 1), "a month end");
        assert_eq!(Date::new(2024, 2, 28).add_days(1), Date::new(2024, 2, 29), "into a leap day");
        assert_eq!(Date::new(2024, 2, 29).add_days(1), Date::new(2024, 3, 1), "out of a leap day");
        assert_eq!(Date::new(2026, 12, 31).add_days(1), Date::new(2027, 1, 1), "a year end");
        assert_eq!(Date::new(2026, 1, 1).add_days(-1), Date::new(2025, 12, 31), "backwards over a year end");
    }

    #[test]
    fn a_range_labels_its_three_states() {
        let (from, to) = (Date::new(2026, 11, 10), Date::new(2026, 11, 17));
        assert_eq!(DateRange::default().label(), None);
        assert_eq!(DateRange { from: Some(from), to: None }.label().as_deref(), Some("Nov 10, 2026"));
        assert_eq!(DateRange { from: Some(from), to: Some(to) }.label().as_deref(), Some("Nov 10, 2026 - Nov 17, 2026"));
    }

    #[test]
    fn closed_puts_nothing_in_the_layer_and_open_the_surface() {
        let theme = Theme::light();
        let build = |open: bool, layer: &mut Vec<El>| {
            let _ = picker(Calendar::new(Date::new(2026, 11, 1))).open(open).on_open_change(|_: &mut (), _| {}).build(&theme, layer);
        };
        let mut layer = Vec::new();
        build(false, &mut layer);
        assert!(layer.is_empty());
        build(true, &mut layer);
        assert_eq!(layer.len(), 1);
    }

    #[test]
    fn an_open_caption_list_follows_the_surface_in_the_layer() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let calendar = Calendar::new(Date::new(2026, 11, 1)).caption_dropdowns(
            2020..=2030,
            Some(CaptionMenu::Month),
            |_: &mut (), _| {},
            |_: &mut (), _| {},
        );
        let _ = picker(calendar).open(true).on_open_change(|_: &mut (), _| {}).build(&theme, &mut layer);
        assert_eq!(layer.len(), 2, "the popover surface, then the month list anchored inside it");
        let _ = picker(Calendar::new(Date::new(2026, 11, 1))).build(&theme, &mut layer);
        assert_eq!(layer.len(), 2, "a closed picker adds nothing, lists included");
    }

    struct App {
        open: bool,
        day: Option<Date>,
        month: Date,
        menu: Option<CaptionMenu>,
        dropdowns: bool,
        /// A `Select` above the calendar.
        presets: bool,
        preset_open: bool,
    }

    impl Default for App {
        fn default() -> App {
            App { open: false, day: None, month: Date::new(2026, 11, 1), menu: None, dropdowns: false, presets: false, preset_open: false }
        }
    }

    fn view(app: &App, _: &mut rune::Cx<App>) -> El {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let mut calendar = Calendar::new(app.month)
            .key("cal")
            .selected(app.day)
            .on_select(|s: &mut App, day: Date| {
                s.day = Some(day);
                s.month = day;
            })
            .on_month_change(|s: &mut App, month: Date| s.month = month);
        if app.dropdowns {
            calendar = calendar.caption_dropdowns(
                2020..=2030,
                app.menu,
                |s: &mut App, menu: Option<CaptionMenu>| s.menu = menu,
                |s: &mut App, month: Date| s.month = month,
            );
        }
        let mut picker = DatePicker::new("dp", calendar)
            .value(app.day.map(|d| d.long()))
            .open(app.open)
            .on_open_change(|s: &mut App, open: bool| s.open = open);
        if app.presets {
            picker = picker.header(|theme, layer| {
                Select::new("preset")
                    .open(app.preset_open)
                    .item("0", "Today")
                    .item("7", "In a week")
                    .on_change(
                        |s: &mut App, days: &str| s.day = days.parse().ok().map(|n| Date::new(2026, 11, 28).add_days(n)),
                        |s: &mut App, open: bool| s.preset_open = open,
                    )
                    .build(theme, layer)
            });
        }
        let trigger = picker.build(&theme, &mut layer);
        col().w_full().child(trigger).children(layer)
    }

    fn settle(rt: &mut rune::Runtime<App>) {
        for _ in 0..4 {
            rt.frame(0.5);
        }
    }

    /// The centre of the node with this `key` (or, with `key` empty, this `name` and a role containing `role`).
    fn centre(rt: &rune::Runtime<App>, key: &str, name: &str, role: &str) -> Option<(f32, f32)> {
        let mut stack = vec![rt.accessibility_json()];
        while let Some(v) = stack.pop() {
            let hit = if key.is_empty() {
                v["name"].as_str() == Some(name) && v["role"].as_str().is_some_and(|r| r.contains(role))
            } else {
                v["key"].as_str() == Some(key)
            };
            if hit && let Some(b) = v["bounds"].as_array() {
                let at = |i: usize| b[i].as_f64().unwrap_or(0.0) as f32;
                return Some((at(0) + at(2) / 2.0, at(1) + at(3) / 2.0));
            }
            if let Some(children) = v["children"].as_array() {
                stack.extend(children.iter().cloned());
            }
        }
        None
    }

    fn press_at(rt: &mut rune::Runtime<App>, at: (f32, f32)) {
        rt.pointer_move(at.0, at.1);
        settle(rt);
        rt.pointer_down(at.0, at.1);
        rt.pointer_up(at.0, at.1);
        settle(rt);
    }

    fn press_key(rt: &mut rune::Runtime<App>, key: &str) {
        let at = centre(rt, key, "", "").unwrap_or_else(|| panic!("no node keyed {key}; state: {:?}", (rt.state.open, rt.state.day)));
        press_at(rt, at);
    }

    fn press_name(rt: &mut rune::Runtime<App>, name: &str, role: &str) {
        let at = centre(rt, "", name, role).unwrap_or_else(|| panic!("no {role} named {name}"));
        press_at(rt, at);
    }

    /// The popover's anchor row is the page's width, so the trigger is pressed by its button name, not its key.
    fn press_trigger(rt: &mut rune::Runtime<App>) {
        let at = centre(rt, "", "Pick a date", "button").unwrap_or_else(|| panic!("no trigger"));
        press_at(rt, at);
    }

    /// The accessible name of the focused node, if any.
    fn focused_name(rt: &rune::Runtime<App>) -> Option<String> {
        let mut stack = vec![rt.accessibility_json()];
        while let Some(v) = stack.pop() {
            let focused = v["states"].as_array().is_some_and(|s| s.iter().any(|s| s.as_str() == Some("focused")));
            if focused {
                return v["name"].as_str().map(str::to_string);
            }
            if let Some(children) = v["children"].as_array() {
                stack.extend(children.iter().cloned());
            }
        }
        None
    }

    #[test]
    fn pressing_a_day_through_the_runtime_changes_the_state() {
        let mut rt = rune::Runtime::new(App::default(), view, (800.0, 900.0), rune::Env::new(false, 1.0));
        settle(&mut rt);
        assert!(centre(&rt, "cal-day-2026-11-14", "", "").is_none(), "closed: no calendar in sight");
        press_trigger(&mut rt);
        assert!(rt.state.open, "the trigger opens the popover");
        press_key(&mut rt, "cal-day-2026-11-14");
        assert_eq!(rt.state.day, Some(Date::new(2026, 11, 14)));
        // Escape closes it again and focus is back on the trigger, whose name is now the chosen date.
        rt.key(rune::KeyEvent { key: rune::Key::Escape, mods: rune::Mods::default() });
        settle(&mut rt);
        assert!(!rt.state.open, "Escape closes the popover");
        assert_eq!(focused_name(&rt).as_deref(), Some("November 14th, 2026"));
    }

    #[test]
    fn a_caption_month_can_be_picked_without_closing_the_picker() {
        let mut rt = rune::Runtime::new(App::default(), view, (800.0, 900.0), rune::Env::new(false, 1.0));
        settle(&mut rt);
        rt.update(|s, _| s.dropdowns = true);
        settle(&mut rt);
        press_trigger(&mut rt);
        assert!(rt.state.open);
        press_key(&mut rt, "cal-month-trigger");
        assert_eq!(rt.state.menu, Some(CaptionMenu::Month), "the month list opens");
        assert!(rt.state.open);
        // February, not December: the list scrolls, and December's row sits below its visible part.
        press_name(&mut rt, "Feb", "option");
        assert_eq!(rt.state.month, Date::new(2026, 2, 1), "picking Feb shows February");
        assert_eq!(rt.state.menu, None, "the list closes over its pick");
        assert!(rt.state.open, "the popover stays open");
        assert!(centre(&rt, "cal-day-2026-2-14", "", "").is_some(), "and now shows February's days");
    }

    #[test]
    fn a_preset_can_be_picked_from_the_list_over_the_popover() {
        let mut rt = rune::Runtime::new(App { presets: true, ..App::default() }, view, (800.0, 900.0), rune::Env::new(false, 1.0));
        settle(&mut rt);
        press_trigger(&mut rt);
        press_key(&mut rt, "preset-trigger");
        assert!(rt.state.preset_open && rt.state.open);
        press_name(&mut rt, "In a week", "option");
        assert_eq!(rt.state.day, Some(Date::new(2026, 12, 5)));
        assert!(rt.state.open && !rt.state.preset_open, "only the list closes");
    }

    #[test]
    fn a_disabled_picker_never_opens() {
        let mut layer = Vec::new();
        let _ = picker(Calendar::new(Date::new(2026, 11, 1))).open(true).disabled(true).build(&Theme::dark(), &mut layer);
        assert!(layer.is_empty());
    }
}
