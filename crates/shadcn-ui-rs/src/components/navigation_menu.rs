//! shadcn/ui `NavigationMenu`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/navigation-menu.tsx`.
//!
//! The caller's state is which item's content is open (`Some(value)`); [`NavigationMenu::on_change`]
//! reports a press or hover on a trigger and the pointer leaving the menu (`None`). As in Radix,
//! hovering a trigger opens it after 200 ms unless a menu is open already (then it switches at
//! once). Leaving closes at once, not after Radix's 150 ms: the root and the content are two hover
//! areas, and a delayed close from one would race the other's enter. The content does not slide
//! between items. With the default viewport the content shows in one box under the list's left edge; with
//! `.viewport(false)` it hangs under its own trigger.

use std::rc::Rc;
use std::time::Duration;

use rune::{Align, Cursor, El, Side, Transition, Vec2, col, icon, row, text};

use super::overlay::{self, OpenOn};
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

// `flex-1` and `max-w-max` are dropped: the root fits its list.
pub const ROOT_CLASSES: &str = "relative flex items-center justify-center";
pub const LIST_CLASSES: &str = "group flex list-none items-center justify-center gap-1";
/// `navigationMenuTriggerStyle()`.
pub const TRIGGER_STYLE: &str = "group inline-flex h-9 w-max items-center justify-center rounded-md bg-background px-4 py-2 text-sm font-medium transition-[color,box-shadow] outline-none hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1 disabled:pointer-events-none disabled:opacity-50";
pub const LINK_CLASSES: &str = "flex flex-col gap-1 rounded-sm p-2 text-sm transition-all outline-none hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-1";
pub const CONTENT_CLASSES: &str = "p-2 pr-2.5";
const VIEWPORT_CLASSES: &str = "relative overflow-hidden rounded-md border bg-popover text-popover-foreground shadow";
/// Without a viewport, the content is its own popover.
const BARE_CONTENT_CLASSES: &str = "overflow-hidden rounded-md border bg-popover text-popover-foreground shadow";

/// `NavigationMenuLink`: a pressable box of the link style.
pub struct NavigationMenuLink {
    class: String,
    trigger_style: bool,
    active: bool,
    children: Vec<El>,
    press: Option<Rc<dyn Fn(El) -> El>>,
}

impl NavigationMenuLink {
    pub fn new() -> Self {
        NavigationMenuLink { class: String::new(), trigger_style: false, active: false, children: Vec::new(), press: None }
    }

    /// `className={navigationMenuTriggerStyle()}`: a top-level link looking like a trigger.
    pub fn trigger_style(mut self) -> Self {
        self.trigger_style = true;
        self
    }

    /// `data-active`.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        self.press = Some(Rc::new(move |el| el.on_press(f.clone())));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let base = if self.trigger_style { TRIGGER_STYLE } else { LINK_CLASSES };
        let style = Style::parse(&merge_classes([base, &self.class]), theme);
        let mut link = style.apply(col(), theme).role("link").cursor(Cursor::Pointer).focusable(true);
        let backdrop = if self.trigger_style { theme.colors.background } else { theme.colors.popover };
        // `data-[active=true]:bg-accent/50 data-[active=true]:hover:bg-accent`.
        if self.active {
            link = link.fill(super::button::composite(theme.colors.accent.alpha(0.5), backdrop));
        }
        if let Some(hover) = style.hover_background_over(backdrop) {
            link = crate::motion::hover_transition(link.hover(hover));
        }
        link = link.children(self.children);
        match self.press {
            Some(press) => press(link),
            None => link,
        }
    }
}

impl Default for NavigationMenuLink {
    fn default() -> Self {
        Self::new()
    }
}

/// One item of the list: a trigger that opens `content`, or a plain link.
pub struct NavigationMenuItem {
    value: String,
    label: String,
    content: Option<El>,
    link: Option<El>,
}

impl NavigationMenuItem {
    /// `NavigationMenuTrigger` + `NavigationMenuContent`.
    pub fn trigger(value: impl Into<String>, label: impl Into<String>, content: El) -> Self {
        NavigationMenuItem { value: value.into(), label: label.into(), content: Some(content), link: None }
    }

    /// A link in the list, usually `NavigationMenuLink::new().trigger_style()`.
    pub fn link(link: El) -> Self {
        NavigationMenuItem { value: String::new(), label: String::new(), content: None, link: Some(link) }
    }
}

/// Wires a trigger: its press (`true`) or its hover (`false`, reported after the `Duration`).
/// `(trigger, the item it opens or None to close, what opens it, hover delay)`.
type Change = Rc<dyn Fn(El, Option<String>, OpenOn, Duration) -> El>;

/// Runs when the pointer leaves the menu: `(element, the open item)`.
type Leave = Rc<dyn Fn(El, Option<String>) -> El>;

/// Makes the open content modal, so a tap outside it closes the menu (where there is no hover to leave).
type Dismiss = Rc<dyn Fn(El) -> El>;

pub struct NavigationMenu {
    key: String,
    value: Option<String>,
    viewport: bool,
    class: String,
    items: Vec<NavigationMenuItem>,
    change: Option<Change>,
    leave: Option<Leave>,
    dismiss: Option<Dismiss>,
}

impl NavigationMenu {
    pub fn new(key: impl Into<String>) -> NavigationMenu {
        NavigationMenu {
            key: key.into(),
            value: None,
            viewport: true,
            class: String::new(),
            items: Vec::new(),
            change: None,
            leave: None,
            dismiss: None,
        }
    }

    /// The open item's value.
    pub fn value(mut self, value: Option<&str>) -> Self {
        self.value = value.map(str::to_string);
        self
    }

    /// `viewport`: one shared box for the content (the default).
    pub fn viewport(mut self, viewport: bool) -> Self {
        self.viewport = viewport;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn item(mut self, item: NavigationMenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        let f = Rc::new(f);
        let on = f.clone();
        self.change = Some(Rc::new(move |el, target: Option<String>, open_on, delay| {
            let on = on.clone();
            if open_on == OpenOn::Press {
                el.on_press(move |s: &mut S| on(s, target.as_deref()))
            } else {
                el.on_hover_change(move |s: &mut S, hovered, _tx| {
                    if hovered {
                        on(s, target.as_deref())
                    }
                })
                .hover_delays(delay, Duration::ZERO)
            }
        }));
        // The menu's own area (the root and the content box): leaving it closes the menu; entering it
        // keeps `open` (the pointer may cross between trigger and content, in either order).
        let close = f.clone();
        self.dismiss = Some(Rc::new(move |el| {
            let close = close.clone();
            el.modal(true, move |s: &mut S| close(s, None))
        }));
        let menu = self.key.clone();
        self.leave = Some(Rc::new(move |el, open: Option<String>| {
            let (f, esc) = (f.clone(), f.clone());
            let trigger = open.as_ref().map(|value| format!("{menu}-trigger-{value}"));
            el.on_hover_change(move |s: &mut S, hovered, _tx| match (hovered, &open) {
                (true, Some(value)) => f(s, Some(value)),
                (true, None) => {}
                (false, _) => f(s, None),
            })
            // Escape closes it while focus is inside (only then: a closed menu leaves the key alone).
            .on_key(move |s: &mut S, key, tx| match &trigger {
                Some(trigger) if key.key == rune::Key::Escape => {
                    esc(s, None);
                    tx.return_focus(trigger.clone(), true);
                    true
                }
                _ => false,
            })
        }));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let root_style = Style::parse(&merge_classes([ROOT_CLASSES, &self.class]), theme);
        let list_style = Style::parse(LIST_CLASSES, theme);
        let trigger_style = Style::parse(TRIGGER_STYLE, theme);
        let mut list = list_style.apply(row(), theme).role("navigation");
        let mut open: Option<(String, El)> = None;
        for item in self.items {
            let is_open = self.value.as_deref() == Some(item.value.as_str());
            let anchor = format!("{}-trigger-{}", self.key, item.value);
            if let Some(link) = item.link {
                list = list.child(link);
                continue;
            }
            // `data-[state=open]:bg-accent/50 data-[state=open]:text-accent-foreground`; hover and
            // focus use the full accent.
            let color = if is_open { theme.colors.accent_foreground } else { trigger_style.resolved_text_color(theme) };
            let mut trigger = trigger_style
                .apply(row(), theme)
                .key(anchor.clone())
                .role("button")
                .label(item.label.clone())
                .expanded(is_open)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .hover(theme.colors.accent);
            trigger = crate::motion::hover_transition(trigger);
            trigger = trigger.fill(if is_open {
                super::button::composite(theme.colors.accent.alpha(0.5), theme.colors.background)
            } else {
                rune::Color::TRANSPARENT
            });
            // `ml-1 size-3 group-data-[state=open]:rotate-180`, one pt lower.
            // `transition duration-300 group-data-[state=open]:rotate-180`: the two chevrons cross-fade over 300 ms.
            let chevron = icon(if is_open { &icons::CHEVRON_UP } else { &icons::CHEVRON_DOWN }, 12.0)
                .key(if is_open { "chevron-up" } else { "chevron-down" })
                .transition(Transition::opacity().springs(crate::motion::pair(0.3, 0.3)))
                .a11y_hidden()
                .color(color)
                .ml(4.0)
                .mt(2.0);
            trigger =
                trigger.child(text(item.label).font(trigger_style.text_style()).color(color).single_line().a11y_hidden()).child(chevron);
            if let Some(change) = &self.change {
                let delay = if self.value.is_some() { Duration::ZERO } else { Duration::from_millis(200) };
                trigger = change(trigger, (!is_open).then(|| item.value.clone()), OpenOn::Press, Duration::ZERO);
                // A touch screen has no hover: it opens on the tap alone.
                if !theme.touch {
                    trigger = change(trigger, Some(item.value.clone()), OpenOn::Hover, delay);
                }
            }
            if is_open {
                open = item.content.map(|c| (anchor, c));
            }
            list = list.child(trigger);
        }
        let mut root = root_style.apply(row(), theme).key(self.key.clone()).child(list);
        if let (Some(leave), false) = (&self.leave, theme.touch) {
            root = leave(root, self.value.clone());
        }
        let Some((trigger_key, content)) = open else {
            return root;
        };
        let body = Style::parse(CONTENT_CLASSES, theme).apply(col(), theme).child(content);
        // With the viewport the content hangs from the menu's left edge, else from its trigger's.
        let (surface, anchor) = if self.viewport {
            (Style::parse(VIEWPORT_CLASSES, theme), self.key.as_str())
        } else {
            (Style::parse(BARE_CONTENT_CLASSES, theme), trigger_key.as_str())
        };
        // `mt-1.5`: the 6 pt gap belongs to the area the pointer may cross without leaving.
        let area = col().pt(6.0).child(surface.apply(col(), theme).key(format!("{}-content", self.key)).role("region").child(body));
        // Without hover the content is modal instead: a tap outside it closes the menu.
        let area = match (&self.leave, &self.dismiss, theme.touch) {
            (_, Some(dismiss), true) => dismiss(area),
            (Some(leave), _, _) => leave(area, self.value.clone()),
            _ => area,
        };
        // `data-[state=open]:animate-in zoom-in-90` and `data-[state=closed]:animate-out zoom-out-95`.
        // Tailwind v4 has no `origin-top-center`, so the viewport zooms about its centre. Without a viewport the content is
        // `duration-200 fade-in-0 zoom-in-95` and its `fade-out-0 zoom-out-95` pair.
        let motion = if self.viewport {
            crate::motion::viewport_zoom(Vec2::new(0.5, 0.5))
        } else {
            Transition::scale_anchor(0.95, Vec2::new(0.5, 0.5)).springs(crate::motion::pair(0.2, 0.2))
        };
        layer.push(overlay::anchored(area, anchor, Side::Bottom, Align::Start, 0.0).transition(motion));
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_mounts_for_the_open_item_only() {
        for theme in [Theme::light(), Theme::light().touch(true)] {
            content_mounts_for_the_open_item_only_in(theme);
        }
    }

    fn content_mounts_for_the_open_item_only_in(theme: Theme) {
        let build = |value: Option<&str>, layer: &mut Vec<El>| {
            NavigationMenu::new("n")
                .value(value)
                .item(NavigationMenuItem::trigger("a", "Getting started", rune::el()))
                .item(NavigationMenuItem::link(NavigationMenuLink::new().trigger_style().build(&theme)))
                .on_change(|_: &mut (), _| {})
                .build(&theme, layer)
        };
        let mut layer = Vec::new();
        let _ = build(None, &mut layer);
        assert!(layer.is_empty());
        let _ = build(Some("a"), &mut layer);
        assert_eq!(layer.len(), 1);
    }
}
