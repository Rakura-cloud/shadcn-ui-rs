//! The shadcn-ui-rs gallery: every component in both appearances. Native by default; on wasm it
//! is the `gallery` cdylib's start function, ready for `scripts/web-build.sh`.
//!
//! One file per section (`buttons.rs`, `forms.rs`, `display.rs`, `popups.rs`, …), each with its own `State`
//! and a `section(&Theme, &State) -> El` (popups also take the overlay `layer`). Handlers take the root [`State`] and reach their section's
//! state through the matching field, e.g. `|s: &mut State| s.forms.agree = !s.forms.agree`.
//!
//! ```sh
//! cargo run -p gallery
//! cargo run -p gallery -- --snap /tmp/forms.png --scene forms --theme light --size 420x1800
//! cargo run -p gallery -- --list-scenes
//! ```

use rune::{AppSpec, Cx, El, ScrollSpec, TextStyle, col, el, text};
use shadcn_ui_rs::theme::Theme;

mod blocks;
mod buttons;
mod chat;
mod controls;
mod data;
mod display;
mod extras;
mod forms;
mod inputs;
mod layout;
mod menus;
mod pickers;
mod popups;
mod sheets;
mod typography;

/// Root state: one field per gallery section, plus which single section a snapshot scene shows.
#[derive(Default)]
pub struct State {
    pub buttons: buttons::State,
    pub chat: chat::State,
    pub controls: controls::State,
    pub data: data::State,
    pub display: display::State,
    pub extras: extras::State,
    pub forms: forms::State,
    pub inputs: inputs::State,
    pub layout: layout::State,
    pub menus: menus::State,
    pub pickers: pickers::State,
    pub popups: popups::State,
    pub sheets: sheets::State,
    only: Option<&'static str>,
}

pub(crate) fn caption(value: impl Into<String>, theme: &Theme) -> El {
    text(value).font(TextStyle::new(11.0, 500.0).lh(16.0)).color(theme.colors.muted_foreground)
}

pub(crate) fn section_title(value: impl Into<String>, theme: &Theme) -> El {
    text(value).font(TextStyle::new(12.0, 600.0).lh(16.0)).color(theme.colors.foreground)
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    cx.web_focus();
    let theme = if cx.system_dark() { Theme::dark() } else { Theme::light() };
    let show = |name: &str| state.only.is_none() || state.only == Some(name);
    if state.only.is_some_and(|o| o.starts_with("sidebar")) {
        let mut layer = Vec::new();
        let page = extras::sidebar_page(&theme, &state.extras, state.only.unwrap_or_default(), &mut layer);
        return el().w_full().h_full().fill(theme.colors.background).child(page).children(layer);
    }
    let mut content = col().w_full().gap(40.0).padding(32.0);
    let mut layer = Vec::new();
    if show("buttons") {
        content = content.child(buttons::section(&theme, &state.buttons));
    }
    if show("forms") {
        content = content.child(forms::section(&theme, &state.forms));
    }
    if show("inputs") {
        content = content.child(inputs::section(&theme, &state.inputs));
    }
    if show("display") {
        content = content.child(display::section(&theme, &state.display));
    }
    if show("controls") {
        content = content.child(controls::section(&theme, &state.controls));
    }
    if show("layout") {
        content = content.child(layout::section(&theme, &state.layout));
    }
    if show("dialogs") {
        content = content.child(popups::dialog_section(&theme, &state.popups, &mut layer));
    }
    let starts = |p: &str| state.only.is_none_or(|o| o.starts_with(p));
    if starts("alert") {
        content = content.child(sheets::alert_section(&theme, &state.sheets, state.only.is_none(), &mut layer));
    }
    if starts("sheet") {
        content = content.child(sheets::sheet_section(&theme, &state.sheets, &state.popups, state.only.is_none(), &mut layer));
    }
    if starts("hovercard") {
        content = content.child(menus::hover_section(&theme, &state.menus, &mut layer));
    }
    if starts("drawer") {
        content = content.child(menus::drawer_section(&theme, &state.menus, state.only.is_none(), &mut layer));
    }
    if starts("dropdown") {
        content = content.child(menus::dropdown_section(&theme, &state.menus, state.only == Some("dropdown-checks"), &mut layer));
    }
    if starts("context") {
        content = content.child(menus::context_section(&theme, &state.menus, &mut layer));
    }
    if starts("menubar") {
        content = content.child(menus::menubar_section(&theme, &state.menus, &mut layer));
    }
    if starts("navmenu") {
        content = content.child(menus::nav_section(&theme, &state.menus, &mut layer));
    }
    if starts("command") {
        content = content.child(pickers::command_section(&theme, &state.pickers));
    }
    if starts("combobox") {
        content = content.child(pickers::combobox_section(&theme, &state.pickers, &mut layer));
    }
    if starts("calendar") {
        content = content.child(pickers::calendar_section(&theme, &state.pickers, state.only == Some("calendar-range")));
    }
    if starts("data-table") {
        content = content.child(data::section(&theme, &state.data, state.only == Some("data-table-pages"), &mut layer));
    }
    if starts("date-picker") {
        content = content.child(pickers::date_picker_section(&theme, &state.pickers, state.only, &mut layer));
    }
    if starts("chart") {
        content = content.child(extras::chart_section(
            &theme,
            &state.extras,
            match state.only {
                Some("chart-line") => shadcn_ui_rs::components::ChartKind::Line,
                Some("chart-area") => shadcn_ui_rs::components::ChartKind::Area,
                _ => shadcn_ui_rs::components::ChartKind::Bar,
            },
        ));
    }
    if starts("sonner") {
        content = content.child(extras::sonner_section(&theme, &state.extras, state.only.is_none(), &mut layer));
    }
    if starts("nativeselect") {
        content = content.child(extras::native_select_section(&theme, &state.extras, &mut layer));
    }
    if starts("scrollarea") {
        content = content.child(extras::scroll_area_section(&theme));
    }
    if starts("resizable") {
        content = content.child(extras::resizable_section(&theme, &state.extras));
    }
    if starts("carousel") {
        content = content.child(extras::carousel_section(&theme, &state.extras));
    }
    if show("popups") {
        content = content.child(popups::section(&theme, &state.popups, &mut layer));
    }
    if show("chat") {
        content = content.child(chat::chat_section(&theme));
    }
    if show("agent") {
        content = content.child(chat::agent_section(&theme, &state.chat));
    }
    if show("message-scroller") {
        content = content.child(chat::scroller_section(&theme, &state.chat));
    }
    if show("blocks") {
        content = content.child(blocks::section(&theme));
    }
    if show("typography") {
        content = content.child(typography::section(&theme));
    }
    let page = col().w_full().h_full().fill(theme.colors.background).scroll(ScrollSpec { stick_bottom: false }).child(content);
    // Popups mount above the page, in window coordinates.
    el().w_full().h_full().child(page).children(layer)
}

fn scene_blocks(s: &mut State) {
    s.only = Some("blocks");
}
fn scene_data_table(s: &mut State) {
    s.only = Some("data-table");
}
fn scene_data_table_pages(s: &mut State) {
    s.only = Some("data-table-pages");
}
fn scene_date_picker(s: &mut State) {
    s.only = Some("date-picker");
    s.pickers.picker = Some("day");
}
fn scene_date_picker_range(s: &mut State) {
    s.only = Some("date-picker-range");
    s.pickers.picker = Some("range");
}
fn scene_date_picker_presets(s: &mut State) {
    s.only = Some("date-picker-presets");
    s.pickers.picker = Some("presets");
}
fn scene_typography(s: &mut State) {
    s.only = Some("typography");
}
fn scene_chat(s: &mut State) {
    s.only = Some("chat");
}
fn scene_agent(s: &mut State) {
    s.only = Some("agent");
}
fn scene_message_scroller(s: &mut State) {
    s.only = Some("message-scroller");
}
fn scene_controls(s: &mut State) {
    s.only = Some("controls");
}
fn scene_buttons(s: &mut State) {
    s.only = Some("buttons");
}
fn scene_display(s: &mut State) {
    s.only = Some("display");
}
fn scene_forms(s: &mut State) {
    s.only = Some("forms");
}
fn scene_layout(s: &mut State) {
    s.only = Some("layout");
}
fn scene_popups(s: &mut State) {
    s.only = Some("popups");
    s.popups.open_all();
    s.popups.dialog = false;
}
fn scene_dialogs(s: &mut State) {
    s.only = Some("dialogs");
    s.popups.dialog = true;
}
fn scene_alert(s: &mut State) {
    s.only = Some("alert");
    s.sheets.alert = true;
}
fn scene_alert_sm(s: &mut State) {
    s.only = Some("alert-sm");
    s.sheets.alert_sm = true;
}
fn scene_sheet_right(s: &mut State) {
    s.only = Some("sheet-right");
    s.sheets.sheet = Some(shadcn_ui_rs::components::SheetSide::Right);
}
fn scene_sheet_left(s: &mut State) {
    s.only = Some("sheet-left");
    s.sheets.sheet = Some(shadcn_ui_rs::components::SheetSide::Left);
}
fn scene_sheet_top(s: &mut State) {
    s.only = Some("sheet-top");
    s.sheets.sheet = Some(shadcn_ui_rs::components::SheetSide::Top);
}
fn scene_sheet_bottom(s: &mut State) {
    s.only = Some("sheet-bottom");
    s.sheets.sheet = Some(shadcn_ui_rs::components::SheetSide::Bottom);
}
fn scene_hovercard(s: &mut State) {
    s.only = Some("hovercard");
    s.menus.hover = true;
}
fn scene_drawer_bottom(s: &mut State) {
    s.only = Some("drawer-bottom");
    s.menus.drawer = Some(shadcn_ui_rs::components::DrawerSide::Bottom);
}
fn scene_drawer_right(s: &mut State) {
    s.only = Some("drawer-right");
    s.menus.drawer = Some(shadcn_ui_rs::components::DrawerSide::Right);
}
fn scene_drawer_left(s: &mut State) {
    s.only = Some("drawer-left");
    s.menus.drawer = Some(shadcn_ui_rs::components::DrawerSide::Left);
}
fn scene_drawer_top(s: &mut State) {
    s.only = Some("drawer-top");
    s.menus.drawer = Some(shadcn_ui_rs::components::DrawerSide::Top);
}
fn scene_dropdown(s: &mut State) {
    s.only = Some("dropdown");
    s.menus.dropdown = true;
    s.menus.dropdown_sub = true;
}
fn scene_dropdown_checks(s: &mut State) {
    s.only = Some("dropdown-checks");
    s.menus.dropdown = true;
}
fn scene_context(s: &mut State) {
    s.only = Some("context");
    s.menus.context = Some((120.0, 160.0));
    s.menus.context_sub = true;
}
fn scene_menubar(s: &mut State) {
    s.only = Some("menubar");
    s.menus.menubar = Some("file".into());
    s.menus.menubar_sub = true;
}
fn scene_navmenu(s: &mut State) {
    s.only = Some("navmenu");
    s.menus.nav = Some("components".into());
}
fn scene_command(s: &mut State) {
    s.only = Some("command");
}
fn scene_combobox(s: &mut State) {
    s.only = Some("combobox");
    s.pickers.combo_open = true;
    s.pickers.combo_value = Some("next.js".into());
}
fn scene_combobox_search(s: &mut State) {
    s.only = Some("combobox-search");
    s.pickers.combo_open = true;
    s.pickers.combo_value = Some("next.js".into());
    s.pickers.combo_query = rune::TextEdit::new("re");
}
fn scene_calendar(s: &mut State) {
    s.only = Some("calendar");
}
fn scene_calendar_range(s: &mut State) {
    s.only = Some("calendar-range");
}
fn scene_sonner(s: &mut State) {
    use extras::ToastData;
    use shadcn_ui_rs::components::ToastKind;
    s.only = Some("sonner");
    s.extras.toasts = vec![ToastData {
        id: 0,
        kind: ToastKind::Default,
        title: "Event has been created",
        description: Some("Sunday, December 03, 2023 at 9:00 AM"),
        undo: true,
        due: f64::INFINITY,
    }];
}
fn scene_sonner_types(s: &mut State) {
    use extras::ToastData;
    use shadcn_ui_rs::components::ToastKind;
    s.only = Some("sonner-types");
    let toast = |id, kind, title| ToastData { id, kind, title, description: None, undo: false, due: f64::INFINITY };
    s.extras.toasts = vec![
        toast(0, ToastKind::Success, "Event has been created"),
        toast(1, ToastKind::Info, "Be at the area 10 minutes before the event time"),
        toast(2, ToastKind::Warning, "Event start time cannot be earlier than 8am"),
        toast(3, ToastKind::Error, "Event has not been created"),
    ];
}
fn scene_chart(s: &mut State) {
    s.only = Some("chart");
}
fn scene_chart_line(s: &mut State) {
    s.only = Some("chart-line");
}
fn scene_chart_area(s: &mut State) {
    s.only = Some("chart-area");
}
fn scene_sidebar(s: &mut State) {
    s.only = Some("sidebar");
}
fn scene_sidebar_icon(s: &mut State) {
    s.only = Some("sidebar-icon");
    s.extras.sidebar_collapsed = true;
}
fn scene_sidebar_floating(s: &mut State) {
    s.only = Some("sidebar-floating");
}
fn scene_sidebar_inset(s: &mut State) {
    s.only = Some("sidebar-inset");
}
fn scene_sidebar_mobile(s: &mut State) {
    s.only = Some("sidebar-mobile");
    s.extras.sidebar_mobile = true;
}
fn scene_nativeselect(s: &mut State) {
    s.only = Some("nativeselect");
}
fn scene_scrollarea(s: &mut State) {
    s.only = Some("scrollarea");
}
fn scene_resizable(s: &mut State) {
    s.only = Some("resizable");
}
fn scene_carousel(s: &mut State) {
    s.only = Some("carousel");
}
fn scene_inputs(s: &mut State) {
    s.only = Some("inputs");
}

/// Drops toasts past their deadline (sonner's 4 s, stamped when pushed) and wakes for the next.
fn poll(s: &mut State, clock: f64, tx: &mut rune::Tx) -> bool {
    let toasts = &mut s.extras.toasts;
    let before = toasts.len();
    toasts.retain(|t| t.due > clock);
    if let Some(next) = toasts.iter().map(|t| t.due).filter(|d| d.is_finite()).reduce(f64::min) {
        tx.wake_at(next);
    }
    toasts.len() != before
}

/// The application, native and wasm.
pub fn spec() -> AppSpec<State> {
    AppSpec {
        poll: Some(poll),
        fonts: shadcn_ui_rs::fonts::GEIST,
        families: shadcn_ui_rs::fonts::FAMILIES,
        scenes: &[
            ("buttons", scene_buttons),
            ("forms", scene_forms),
            ("inputs", scene_inputs),
            ("display", scene_display),
            ("blocks", scene_blocks),
            ("typography", scene_typography),
            ("chat", scene_chat),
            ("agent", scene_agent),
            ("message-scroller", scene_message_scroller),
            ("controls", scene_controls),
            ("layout", scene_layout),
            ("popups", scene_popups),
            ("dialogs", scene_dialogs),
            ("alert", scene_alert),
            ("alert-sm", scene_alert_sm),
            ("sheet-right", scene_sheet_right),
            ("sheet-left", scene_sheet_left),
            ("sheet-top", scene_sheet_top),
            ("sheet-bottom", scene_sheet_bottom),
            ("hovercard", scene_hovercard),
            ("drawer-bottom", scene_drawer_bottom),
            ("drawer-right", scene_drawer_right),
            ("drawer-left", scene_drawer_left),
            ("drawer-top", scene_drawer_top),
            ("dropdown", scene_dropdown),
            ("dropdown-checks", scene_dropdown_checks),
            ("context", scene_context),
            ("menubar", scene_menubar),
            ("navmenu", scene_navmenu),
            ("command", scene_command),
            ("combobox", scene_combobox),
            ("combobox-search", scene_combobox_search),
            ("calendar", scene_calendar),
            ("calendar-range", scene_calendar_range),
            ("sonner", scene_sonner),
            ("sonner-types", scene_sonner_types),
            ("chart", scene_chart),
            ("chart-line", scene_chart_line),
            ("chart-area", scene_chart_area),
            ("sidebar", scene_sidebar),
            ("sidebar-icon", scene_sidebar_icon),
            ("sidebar-floating", scene_sidebar_floating),
            ("sidebar-inset", scene_sidebar_inset),
            ("sidebar-mobile", scene_sidebar_mobile),
            ("data-table", scene_data_table),
            ("data-table-pages", scene_data_table_pages),
            ("date-picker", scene_date_picker),
            ("date-picker-range", scene_date_picker_range),
            ("date-picker-presets", scene_date_picker_presets),
            ("nativeselect", scene_nativeselect),
            ("scrollarea", scene_scrollarea),
            ("resizable", scene_resizable),
            ("carousel", scene_carousel),
        ],
        ..AppSpec::new("shadcn-ui-rs gallery", (980.0, 900.0), State::default, view)
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    rune::run(spec());
}
