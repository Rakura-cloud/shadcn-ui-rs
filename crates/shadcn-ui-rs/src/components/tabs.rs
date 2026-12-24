//! shadcn/ui `Tabs`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/tabs.tsx`.
//!
//! The active value is the caller's state. The TSX styles through `group-data-[...]` and
//! `data-[state=active]` variants that [`crate::tw`] doesn't read, so this file applies the same
//! classes by hand for the active / variant / orientation it is building.

use std::rc::Rc;

use rune::{Cursor, El, Transition, Tx, col, row, text};

use crate::theme::Theme;
use crate::tw::{Length, Style, merge_classes};

pub const ROOT_CLASSES: &str = "group/tabs flex gap-2";
pub const CONTENT_CLASSES: &str = "flex-1 outline-none";
const LIST_BASE: &str = "inline-flex w-fit items-center justify-center rounded-lg p-[3px] text-muted-foreground";
/// The trigger's own classes; `h-[calc(100%-1px)]` is a list's inner height less 1 pt, set below.
/// `flex-1` is left out: in a `w-fit` list there is no free space for it to share.
const TRIGGER_BASE: &str = "relative inline-flex items-center justify-center gap-1.5 rounded-md border border-transparent px-2 py-1 text-sm font-medium whitespace-nowrap text-foreground/60 transition-all hover:text-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 dark:text-muted-foreground dark:hover:text-foreground";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Default,
    Line,
}

impl TabsVariant {
    pub const ALL: [TabsVariant; 2] = [TabsVariant::Default, TabsVariant::Line];

    pub const fn name(self) -> &'static str {
        match self {
            TabsVariant::Default => "default",
            TabsVariant::Line => "line",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsOrientation {
    #[default]
    Horizontal,
    Vertical,
}

struct Trigger {
    value: String,
    label: String,
    disabled: bool,
}

/// Wires a press on the trigger of the tab with this value.
type Select = Rc<dyn Fn(El, &str) -> El>;

pub struct Tabs {
    value: String,
    variant: TabsVariant,
    orientation: TabsOrientation,
    class: String,
    list_class: String,
    triggers: Vec<Trigger>,
    contents: Vec<(String, El)>,
    select: Option<Select>,
}

impl Tabs {
    pub fn new(value: impl Into<String>) -> Tabs {
        Tabs {
            value: value.into(),
            variant: TabsVariant::Default,
            orientation: TabsOrientation::Horizontal,
            class: String::new(),
            list_class: String::new(),
            triggers: Vec::new(),
            contents: Vec::new(),
            select: None,
        }
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn list_class(mut self, class: impl AsRef<str>) -> Self {
        self.list_class = merge_classes([self.list_class.as_str(), class.as_ref()]);
        self
    }

    pub fn trigger(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
        self.triggers.push(Trigger { value: value.into(), label: label.into(), disabled: false });
        self
    }

    pub fn disabled_trigger(mut self, value: impl Into<String>, label: impl Into<String>) -> Self {
        self.triggers.push(Trigger { value: value.into(), label: label.into(), disabled: true });
        self
    }

    /// `TabsContent`: shown only while `value` is the active tab.
    pub fn content(mut self, value: impl Into<String>, content: El) -> Self {
        self.contents.push((value.into(), content));
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.select = Some(Rc::new(move |el, value| {
            let (f, value) = (f.clone(), value.to_string());
            el.on_press_tx(move |s: &mut S, tx: &mut Tx| f(s, &value, tx))
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let vertical = self.orientation == TabsOrientation::Vertical;
        let line = self.variant == TabsVariant::Line;
        let root_style = Style::parse(&merge_classes([ROOT_CLASSES, &self.class]), theme);
        // `data-[orientation=horizontal]:flex-col`.
        let mut root = root_style.apply(if vertical { row() } else { col() }, theme);

        let list_classes = merge_classes([
            LIST_BASE,
            if vertical { "h-fit flex-col" } else { "h-9" },
            if line { "gap-1 bg-transparent rounded-none" } else { "bg-muted" },
            &self.list_class,
        ]);
        let list_style = Style::parse(&list_classes, theme);
        // The trigger's `h-[calc(100%-1px)]`: the list's inner height (36 less 2 × 3 pt for `h-9 p-[3px]`) less 1 pt.
        let height = match list_style.height {
            Some(Length::Px(h)) if !vertical => Some(h - list_style.padding[0].unwrap_or(0.0) - list_style.padding[2].unwrap_or(0.0) - 1.0),
            _ => None,
        };
        let mut list = list_style.apply(if vertical { col() } else { row() }, theme).focus_group();
        // `w-fit` in a column: content width, not stretched.
        if !vertical {
            list = list.self_start();
        }
        for trigger in self.triggers {
            let active = trigger.value == self.value;
            let mut el = build_trigger(&trigger, active, line, vertical, height, theme);
            if !trigger.disabled
                && let Some(select) = &self.select
            {
                el = select(el, &trigger.value);
            }
            list = list.child(el);
        }
        root = root.child(list);

        for (value, content) in self.contents {
            if value == self.value {
                // `flex-1`, for tabs with a height to fill. Rune's `grow` takes no account of the content (`flex-basis: 0`), so
                // tabs as tall as their content would lay out as the list alone, with the panel hanging out below.
                let fills = vertical || root_style.height.is_some();
                let style = Style::parse(if fills { CONTENT_CLASSES } else { "outline-none" }, theme);
                let wrap = style.apply(if vertical { row() } else { col() }, theme);
                // TabsContent has no animation classes: the panel swaps in the frame the tab does.
                root = root.child(wrap.key(format!("panel-{value}")).transition(Transition::none()).instant_changes().child(content));
            }
        }
        root
    }
}

fn build_trigger(trigger: &Trigger, active: bool, line: bool, vertical: bool, height: Option<f32>, theme: &Theme) -> El {
    // The active classes, from the three `data-[state=active]` lines of the TSX.
    let state = match (active, line) {
        (false, _) => "",
        (true, true) => "text-foreground bg-transparent dark:border-transparent dark:bg-transparent",
        (true, false) => "bg-background text-foreground shadow-sm dark:border-input dark:bg-input/30 dark:text-foreground",
    };
    let mut classes = merge_classes([TRIGGER_BASE, state]);
    if vertical {
        classes = merge_classes([classes.as_str(), "w-full justify-start"]);
    }
    let style = Style::parse(&classes, theme);
    let color = style.resolved_text_color(theme);
    let hover_text = style.hover.foreground;
    let mut el = style.apply(row(), theme);
    if let Some(h) = height {
        el = el.h(h);
    }
    // `dark:bg-input/30` sits on the list's `bg-muted`, not on the page `apply` composites it over.
    if let (true, false, Some(fill)) = (active, line, style.background) {
        el = el.fill(super::button::composite(fill, theme.colors.muted));
    }
    el = el
        .role("tab")
        .label(trigger.label.clone())
        .checked(active)
        .focus_selected(active)
        .cursor(if trigger.disabled { Cursor::Default } else { Cursor::Pointer })
        .focusable(!trigger.disabled);
    if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
        el = el.focus_ring(width, 0.0, color);
    }
    // `transition-all`: the hover colour and the active tab's fill and shadow change over 150 ms.
    el = crate::motion::hover_transition(el.motion(crate::motion::TRANSITION));
    if hover_text.is_some() {
        el = el.hover_group();
    }
    let mut label = text(trigger.label.clone()).font(style.text_style()).color(color).single_line().a11y_hidden();
    if let Some(hover) = hover_text {
        label = label.group_color(hover);
    }
    el = el.child(label);
    if active && line {
        // `after:` underline, 2 pt: `inset-x-0 bottom-[-5px]` under a horizontal list, `inset-y-0
        // -right-1` beside a vertical one, measured inside the trigger's 1 pt border. A full-size
        // overlay places it; negative margins push it past the trigger's edge.
        // `after:opacity-0 data-[state=active]:after:opacity-100 after:transition-opacity`
        let bar = rune::el().fill(theme.colors.foreground);
        let fade = Transition::opacity().springs(crate::motion::pair(0.17, 0.17));
        el = el.child(if vertical {
            row().absolute(0.0, 0.0).w_full().h_full().justify_end().transition(fade).child(bar.w(2.0).h_full().my(1.0).mr(-3.0))
        } else {
            col().absolute(0.0, 0.0).w_full().h_full().justify_end().transition(fade).child(bar.w_full().h(2.0).mx(1.0).mb(-4.0))
        });
    }
    if trigger.disabled {
        el = el.disabled(true).layer_opacity(0.5);
    }
    el
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Centred in a row, as the docs site shows its examples.
    fn centred(_: &(), _: &mut rune::Cx<()>) -> El {
        let panel = col().child(rune::el().h(92.0)).child(text("last"));
        col().child(row().items_center().child(Tabs::new("a").trigger("a", "A").content("a", panel).build(&Theme::light())))
    }

    #[test]
    fn tabs_are_as_tall_as_their_panel() {
        let mut rt = rune::Runtime::new((), centred, (400.0, 800.0), rune::Env::new(false, 1.0));
        rt.frame(0.0);
        let tree = rt.accessibility_json();
        let panel = tree["children"].as_array().unwrap().iter().find(|c| c["key"] == "panel-a").unwrap();
        let last = &panel["children"][0];
        // The list, the gap and the panel's 92 pt: more if the tabs counted as shorter and were centred on that.
        assert_eq!(last["bounds"][1], 36.0 + 8.0 + 92.0, "{last}");
    }

    #[test]
    fn builds_every_variant_and_orientation() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in TabsVariant::ALL {
                for orientation in [TabsOrientation::Horizontal, TabsOrientation::Vertical] {
                    let _ = Tabs::new("a")
                        .variant(variant)
                        .orientation(orientation)
                        .trigger("a", "A")
                        .disabled_trigger("b", "B")
                        .content("a", rune::el())
                        .on_change(|_: &mut (), _, _| {})
                        .build(&theme);
                }
            }
        }
    }
}
