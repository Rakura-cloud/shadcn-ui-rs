//! Command, Combobox, Calendar and Date Picker: each scene shows one over the page, like the reference.

use rune::{El, TextEdit, row};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons;
use shadcn_ui_rs::theme::Theme;

use crate::State as App;
use crate::menus::page;

const FRAMEWORKS: [(&str, &str); 5] =
    [("next.js", "Next.js"), ("sveltekit", "SvelteKit"), ("nuxt.js", "Nuxt.js"), ("remix", "Remix"), ("astro", "Astro")];

pub struct State {
    pub command_query: TextEdit,
    pub command_active: Option<String>,
    pub combo_open: bool,
    pub combo_value: Option<String>,
    pub combo_query: TextEdit,
    pub combo_active: Option<String>,
    pub month: Date,
    pub selected: Option<Date>,
    pub range: DateRange,
    /// The date picker that is open: `day`, `range` or `presets`.
    pub picker: Option<&'static str>,
    pub preset_open: bool,
}

/// The screenshots pin the clock: today is 14 November 2026.
pub fn today() -> Date {
    Date::new(2026, 11, 14)
}

impl Default for State {
    fn default() -> Self {
        State {
            command_query: TextEdit::new(""),
            command_active: None,
            combo_open: false,
            combo_value: None,
            combo_query: TextEdit::new(""),
            combo_active: None,
            month: today(),
            selected: Some(Date::new(2026, 11, 20)),
            range: DateRange { from: Some(Date::new(2026, 11, 10)), to: Some(Date::new(2026, 11, 17)) },
            picker: None,
            preset_open: false,
        }
    }
}

pub fn command_section(theme: &Theme, state: &State) -> El {
    let command = Command::new("command")
        .class("rounded-lg border shadow-md md:min-w-[450px]")
        .placeholder("Type a command or search...")
        .query(&state.command_query)
        .active(state.command_active.as_deref())
        .group(
            CommandGroup::new()
                .heading("Suggestions")
                .item(CommandItem::new("Calendar").icon(&icons::CALENDAR))
                .item(CommandItem::new("Search Emoji").icon(&icons::SMILE))
                .item(CommandItem::new("Calculator").icon(&icons::CALCULATOR).disabled(true)),
        )
        .separator()
        .group(
            CommandGroup::new()
                .heading("Settings")
                .item(CommandItem::new("Profile").icon(&icons::USER).shortcut("⌘P"))
                .item(CommandItem::new("Billing").icon(&icons::CREDIT_CARD).shortcut("⌘B"))
                .item(CommandItem::new("Settings").icon(&icons::SETTINGS).shortcut("⌘S")),
        )
        .on_edit(|s: &mut App| &mut s.pickers.command_query)
        .on_active(|s: &mut App, value| s.pickers.command_active = Some(value.to_string()))
        .on_search(|s: &mut App| s.pickers.command_active = None);
    page(theme, "Command", "The palette lists every command; the first is active.").child(command.build(theme))
}

pub fn combobox_section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    let combobox = Combobox::new("combobox")
        .options(FRAMEWORKS)
        .value(state.combo_value.as_deref())
        .placeholder("Select framework...")
        .search_placeholder("Search framework...")
        .empty("No framework found.")
        .open(state.combo_open)
        .query(&state.combo_query)
        .active(state.combo_active.as_deref())
        .on_open_change(|s: &mut App, open| {
            s.pickers.combo_open = open;
            // The popover unmounts its Command, so the search starts over.
            s.pickers.combo_query = TextEdit::new("");
            s.pickers.combo_active = None;
        })
        .on_edit(|s: &mut App| &mut s.pickers.combo_query)
        .on_active(|s: &mut App, value| s.pickers.combo_active = Some(value.to_string()))
        .on_search(|s: &mut App| s.pickers.combo_active = None)
        // The demo clears the value when the chosen option is pressed again.
        .on_select(|s: &mut App, value| {
            let p = &mut s.pickers;
            p.combo_value = if p.combo_value.as_deref() == Some(value) { None } else { Some(value.to_string()) };
            p.combo_open = false;
            p.combo_query = TextEdit::new("");
            p.combo_active = None;
        })
        .build(theme, layer);
    page(theme, "Combobox", "A popover with a searchable list.").child(row().w_full().h(320.0).items_start().child(combobox))
}

pub fn calendar_section(theme: &Theme, state: &State, range: bool) -> El {
    let calendar = Calendar::new(state.month)
        .today(today())
        .class("rounded-md border shadow-sm")
        .on_month_change(|s: &mut App, month| s.pickers.month = month);
    let (note, calendar) = if range {
        (
            "A range of days is selected.",
            calendar.range(state.range).on_select(|s: &mut App, day| s.pickers.range = s.pickers.range.pick(day)),
        )
    } else {
        (
            "One day is selected; today is marked.",
            calendar.selected(state.selected).on_select(|s: &mut App, day| s.pickers.selected = Some(day)),
        )
    };
    page(theme, "Calendar", note).child(row().w_full().items_start().child(calendar.build(theme)))
}

/// `only`: the one picker a scene shows.
pub fn date_picker_section(theme: &Theme, state: &State, only: Option<&str>, layer: &mut Vec<El>) -> El {
    let open = |name: &'static str| state.picker == Some(name);
    let toggle = |name: &'static str| move |s: &mut App, open: bool| s.pickers.picker = open.then_some(name);
    let month = |s: &mut App, month: Date| s.pickers.month = month;
    let show = |name: &str| only.is_none_or(|o| o == name);
    let mut content = page(theme, "Date picker", "A button that opens a calendar.");
    if show("date-picker") {
        let calendar = Calendar::new(state.month).key("dp-day").today(today()).selected(state.selected).on_month_change(month);
        let picker = DatePicker::new("dp-day-picker", calendar.on_select(|s: &mut App, day| s.pickers.selected = Some(day)))
            .value(state.selected.map(Date::long))
            .open(open("day"))
            .on_open_change(toggle("day"));
        content = content.child(row().child(picker.build(theme, layer)));
    }
    if show("date-picker-range") {
        let calendar = Calendar::new(state.month).key("dp-range").months(2).today(today()).range(state.range).on_month_change(month);
        let picker = DatePicker::new("dp-range-picker", calendar.on_select(|s: &mut App, day| s.pickers.range = s.pickers.range.pick(day)))
            .class("w-[300px]")
            .value(state.range.label())
            .open(open("range"))
            .on_open_change(toggle("range"));
        content = content.child(row().child(picker.build(theme, layer)));
    }
    if show("date-picker-presets") {
        let calendar = Calendar::new(state.month).key("dp-presets").today(today()).selected(state.selected).on_month_change(month);
        let picker = DatePicker::new("dp-presets-picker", calendar.on_select(|s: &mut App, day| s.pickers.selected = Some(day)))
            .value(state.selected.map(Date::long))
            .open(open("presets"))
            .on_open_change(toggle("presets"))
            .header(|theme, layer| {
                Select::new("dp-preset")
                    .class("w-full")
                    .placeholder("Select")
                    .open(state.preset_open)
                    .item("0", "Today")
                    .item("1", "Tomorrow")
                    .item("3", "In 3 days")
                    .item("7", "In a week")
                    .on_change(
                        |s: &mut App, days: &str| {
                            let day = today().add_days(days.parse().unwrap_or(0));
                            s.pickers.selected = Some(day);
                            s.pickers.month = day;
                        },
                        |s: &mut App, open| s.pickers.preset_open = open,
                    )
                    .build(theme, layer)
            });
        content = content.child(row().child(picker.build(theme, layer)));
    }
    content
}
