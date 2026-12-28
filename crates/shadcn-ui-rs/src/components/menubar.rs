//! shadcn/ui `Menubar`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/menubar.tsx`.
//!
//! The caller's state is which menu is open (`Some(value)`). [`Menubar::on_change`] reports a press
//! on a trigger (it opens; pressing the open one keeps it open, as in Radix), hovering another trigger while a menu is
//! open (switch), and Escape, a press outside or a chosen entry (`None`). The bar is the modal
//! while a menu is open, so its triggers stay live. The entries are a [`Menu`].

use std::rc::Rc;

use rune::{Align, Cursor, El, Side, Vec2, col, row, text};

use super::menu::{self, Menu, MenuKind, Wire};
use super::overlay::{self, OpenOn};
use crate::theme::Theme;
use crate::tw::Style;

pub const BAR_CLASSES: &str = "flex h-9 items-center gap-1 rounded-md border bg-background p-1 shadow-xs";
pub const TRIGGER_CLASSES: &str = "flex items-center rounded-sm px-2 py-1 text-sm font-medium outline-hidden select-none";

/// One `MenubarMenu`: its value, its trigger's label and the entries.
pub struct MenubarMenu {
    value: String,
    label: String,
    menu: Menu,
}

impl MenubarMenu {
    pub fn new(value: impl Into<String>, label: impl Into<String>, menu: Menu) -> Self {
        MenubarMenu { value: value.into(), label: label.into(), menu }
    }
}

/// Wires a trigger to open its menu, by press (which also focuses the menu) or by hover:
/// `(trigger, the menu's value, what opens it)`.
type Open = Rc<dyn Fn(El, String, OpenOn) -> El>;
/// Wires Left and Right inside the open menu: `(content, the previous menu's value, the next one's)`.
type Keys = Rc<dyn Fn(El, String, String) -> El>;

/// The key of a menu's trigger, and of its entries (their surface is `{menu_key}-content`).
fn trigger_key(bar: &str, value: &str) -> String {
    format!("{bar}-trigger-{value}")
}

fn menu_key(bar: &str, value: &str) -> String {
    format!("{bar}-{value}-menu")
}

pub struct Menubar {
    key: String,
    value: Option<String>,
    class: String,
    menus: Vec<MenubarMenu>,
    wire: Option<Wire>,
    open: Option<Open>,
    keys: Option<Keys>,
    modal: Option<Rc<dyn Fn(El) -> El>>,
}

impl Menubar {
    pub fn new(key: impl Into<String>) -> Menubar {
        Menubar { key: key.into(), value: None, class: String::new(), menus: Vec::new(), wire: None, open: None, keys: None, modal: None }
    }

    /// The open menu's value.
    pub fn value(mut self, value: Option<&str>) -> Self {
        self.value = value.map(str::to_string);
        self
    }

    /// Classes for the bar, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = crate::tw::merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn menu(mut self, menu: MenubarMenu) -> Self {
        self.menus.push(menu);
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        let f = Rc::new(f);
        let close = f.clone();
        self.wire = Some(menu::wire(Rc::new(move |s: &mut S| close(s, None))));
        let (open, bar) = (f.clone(), self.key.clone());
        self.open = Some(Rc::new(move |el, target, open_on| {
            let content = format!("{}-content", menu_key(&bar, &target));
            if open_on == OpenOn::Hover {
                let open = open.clone();
                return el.on_hover_change(move |s: &mut S, hovered, tx| {
                    if hovered {
                        open(s, Some(&target));
                        tx.focus(content.clone(), false);
                    }
                });
            }
            let (press, down) = (open.clone(), open.clone());
            let (press_target, press_content) = (target.clone(), content.clone());
            el.on_press_tx(move |s: &mut S, tx| {
                press(s, Some(&press_target));
                tx.focus(press_content.clone(), tx.focus_visible());
            })
            .on_key(move |s: &mut S, key, tx| {
                let opens = key.key == rune::Key::Down;
                if opens {
                    down(s, Some(&target));
                    tx.focus(content.clone(), true);
                }
                opens
            })
        }));
        let (go, bar) = (f.clone(), self.key.clone());
        self.keys = Some(Rc::new(move |el, previous, next| {
            let (go, bar) = (go.clone(), bar.clone());
            el.on_key(move |s: &mut S, key, tx| {
                let to = match key.key {
                    rune::Key::Left => &previous,
                    rune::Key::Right => &next,
                    _ => return false,
                };
                go(s, Some(to));
                tx.focus(format!("{}-content", menu_key(&bar, to)), true);
                true
            })
        }));
        self.modal = Some(Rc::new(move |el| {
            el.modal(true, {
                let f = f.clone();
                move |s: &mut S| f(s, None)
            })
        }));
        self
    }

    /// The bar; the open menu goes into `layer`. The bar is the modal, so its other triggers stay live, and Rune counts
    /// the menu to it because it is anchored to one of them.
    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let bar_style = Style::parse(&crate::tw::merge_classes([BAR_CLASSES, &self.class]), theme);
        let trigger_style = Style::parse(TRIGGER_CLASSES, theme);
        // Tab reaches the bar, Left and Right move between its triggers, Enter or Down opens one. Inside a menu
        // Left and Right go on to its neighbours.
        let mut bar = bar_style.apply(row(), theme).key(self.key.clone()).role("menubar").focus_group();
        let mut open_content = None;
        let none_open = !self.menus.iter().any(|m| self.value.as_deref() == Some(m.value.as_str()));
        let values: Vec<String> = self.menus.iter().map(|m| m.value.clone()).collect();
        for (i, MenubarMenu { value, label, menu }) in self.menus.into_iter().enumerate() {
            let is_open = self.value.as_deref() == Some(value.as_str());
            let anchor = trigger_key(&self.key, &value);
            let color = if is_open { theme.colors.accent_foreground } else { trigger_style.resolved_text_color(theme) };
            let mut trigger = trigger_style
                .apply(row(), theme)
                .key(anchor.clone())
                .role("menuitem")
                .label(label.clone())
                .expanded(is_open)
                .cursor(Cursor::Default)
                // `focus:bg-accent`.
                .focusable(true)
                .focus_fill(theme.colors.accent)
                .no_focus_ring()
                // No `transition-*` class: the open menu's fill lands in the frame.
                .motion(rune::Spring::NONE)
                // The group's Tab stop: the open menu's trigger, else the first.
                .focus_selected(is_open || (none_open && i == 0))
                .child(text(label).font(trigger_style.text_style()).color(color).single_line().a11y_hidden().motion(rune::Spring::NONE));
            if is_open {
                trigger = trigger.fill(theme.colors.accent);
            }
            if let Some(open) = &self.open {
                // Radix opens on pointer-down and never toggles: a press on the open menu's trigger keeps it open.
                trigger = open(trigger, value.clone(), OpenOn::Press);
                if self.value.is_some() && !is_open {
                    trigger = open(trigger, value.clone(), OpenOn::Hover);
                }
            }
            if is_open {
                open_content = Some((anchor, i, menu));
            }
            bar = bar.child(trigger);
        }
        if let Some((anchor, at, menu)) = open_content {
            let key = menu_key(&self.key, &values[at]);
            let mut subs = Vec::new();
            let mut content = menu::surface(theme, MenuKind::Menubar, "", &key, menu, self.wire.as_ref(), &mut subs);
            // The bar is the modal and stays, so closing has to say where focus goes.
            content = content.focus_return(anchor.clone());
            if let Some(keys) = &self.keys {
                let n = values.len();
                content = keys(content, values[(at + n - 1) % n].clone(), values[(at + 1) % n].clone());
            }
            // `align="start" alignOffset={-4} sideOffset={8}`.
            // `MenubarContent` has no `data-[state=closed]:animate-out`: it enters as the other menus do and leaves in the frame.
            let menu = overlay::anchored(col().child(content.ml(-4.0)), &anchor, Side::Bottom, Align::Start, 8.0);
            let mut motion = crate::motion::popup(Side::Bottom, Vec2::new(0.0, 0.0));
            motion.springs.exit = rune::Spring::NONE;
            layer.push(menu.transition(motion));
            layer.extend(subs);
            if let Some(modal) = &self.modal {
                bar = modal(bar);
            }
        }
        bar
    }
}

#[cfg(test)]
mod tests {
    use super::super::menu::MenuItem;
    use super::*;

    #[test]
    fn the_open_menu_mounts_in_the_layer() {
        let theme = Theme::light();
        let build = |value: Option<&str>, layer: &mut Vec<El>| {
            Menubar::new("b")
                .value(value)
                .menu(MenubarMenu::new("file", "File", Menu::new().item(MenuItem::new("New"))))
                .menu(MenubarMenu::new("edit", "Edit", Menu::new().item(MenuItem::new("Undo"))))
                .on_change(|_: &mut (), _| {})
                .build(&theme, layer)
        };
        let mut layer = Vec::new();
        let _ = build(None, &mut layer);
        assert!(layer.is_empty());
        let _ = build(Some("edit"), &mut layer);
        assert_eq!(layer.len(), 1);
    }
}
