//! Layout: tabs, accordion, collapsible.

use rune::{El, TextStyle, col, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons::CHEVRONS_UP_DOWN;
use shadcn_ui_rs::theme::Theme;
use shadcn_ui_rs::tw::Style;

use crate::{State as App, caption, section_title};

pub struct State {
    pub tab: String,
    pub line: String,
    pub side: String,
    pub open: Vec<String>,
    pub repos: bool,
}

impl Default for State {
    fn default() -> Self {
        State { tab: "account".into(), line: "overview".into(), side: "general".into(), open: vec!["item-1".into()], repos: true }
    }
}

fn group(theme: &Theme, title: &str, content: El) -> El {
    col().w_full().gap(8.0).child(section_title(title, theme)).child(content)
}

/// Text with the TSX's classes (Rune has no inheritance, so each leaf carries its own).
fn prose(theme: &Theme, classes: &str, label: &str) -> El {
    let style = Style::parse(classes, theme);
    text(label).font(style.text_style()).color(style.resolved_text_color(theme)).wrap().w_full()
}

fn note(theme: &Theme, label: &str) -> El {
    prose(theme, "text-sm text-muted-foreground", label)
}

fn tabs(theme: &Theme, state: &State) -> El {
    Tabs::new(&state.tab)
        .class("w-full")
        .trigger("account", "Account")
        .trigger("password", "Password")
        .disabled_trigger("billing", "Billing")
        .content("account", note(theme, "Make changes to your account here."))
        .content("password", note(theme, "Change your password here."))
        .on_change(|s: &mut App, value, _| s.layout.tab = value.to_string())
        .build(theme)
}

fn line_tabs(theme: &Theme, state: &State) -> El {
    Tabs::new(&state.line)
        .variant(TabsVariant::Line)
        .class("w-full")
        .trigger("overview", "Overview")
        .trigger("analytics", "Analytics")
        .trigger("reports", "Reports")
        .content("overview", note(theme, "Overview of your project."))
        .content("analytics", note(theme, "Traffic and engagement."))
        .content("reports", note(theme, "Monthly reports."))
        .on_change(|s: &mut App, value, _| s.layout.line = value.to_string())
        .build(theme)
}

fn vertical_tabs(theme: &Theme, state: &State) -> El {
    Tabs::new(&state.side)
        .orientation(TabsOrientation::Vertical)
        .class("w-full")
        .trigger("general", "General")
        .trigger("security", "Security")
        .content("general", note(theme, "General settings."))
        .content("security", note(theme, "Security settings."))
        .on_change(|s: &mut App, value, _| s.layout.side = value.to_string())
        .build(theme)
}

fn accordion(theme: &Theme, state: &State) -> El {
    let item = |value: &str, title: &str, body: &str| AccordionItem::new(value, title).child(prose(theme, "text-sm", body));
    Accordion::new()
        .class("w-full")
        .open(state.open.iter().cloned())
        .item(item("item-1", "Is it accessible?", "Yes. It adheres to the WAI-ARIA design pattern."))
        .item(item("item-2", "Is it styled?", "Yes. It comes with default styles that match the other components."))
        .item(item("item-3", "Is it animated?", "Yes. It is animated by default."))
        .on_toggle(|s: &mut App, value, open, _| {
            s.layout.open.retain(|v| v != value);
            if open {
                s.layout.open.push(value.to_string());
            }
        })
        .build(theme)
}

fn collapsible(theme: &Theme, state: &State) -> El {
    let repo = |label: &str| {
        let style = Style::parse("rounded-md border px-4 py-2 font-mono text-sm", theme);
        style.apply(row(), theme).w_full().child(text(label).font(style.text_style()).color(style.resolved_text_color(theme)).single_line())
    };
    let header = Style::parse("flex items-center justify-between gap-4 px-4", theme)
        .apply(row(), theme)
        .w_full()
        .child(prose(theme, "text-sm font-semibold", "@peduarte starred 3 repositories").grow(1.0))
        .child(
            Button::icon_only(&CHEVRONS_UP_DOWN)
                .aria_label("Toggle")
                .variant(Variant::Ghost)
                .size(Size::Icon)
                .class("size-8")
                .on_press(|s: &mut App| s.layout.repos = !s.layout.repos)
                .build(theme),
        );
    Collapsible::new(state.repos)
        .class("flex w-[350px] flex-col gap-2")
        .child(header)
        .child(repo("@radix-ui/primitives"))
        .content(repo("@radix-ui/colors"))
        .content(repo("@stitches/react"))
        .build(theme)
}

pub fn section(theme: &Theme, state: &State) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(text("Layout").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(caption(
            format!(
                "tab: {}  line: {}  vertical: {}  accordion: {}",
                state.tab,
                state.line,
                state.side,
                if state.open.is_empty() { "-".to_string() } else { state.open.join(",") }
            ),
            theme,
        ))
        .child(group(theme, "tabs", tabs(theme, state)))
        .child(group(theme, "tabs · line", line_tabs(theme, state)))
        .child(group(theme, "tabs · vertical", vertical_tabs(theme, state)))
        .child(group(theme, "accordion", accordion(theme, state)))
        .child(group(theme, "collapsible", collapsible(theme, state)))
}
