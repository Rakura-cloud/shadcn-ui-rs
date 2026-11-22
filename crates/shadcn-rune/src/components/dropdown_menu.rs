//! shadcn/ui `DropdownMenu`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/dropdown-menu.tsx`.
//!
//! `open` is the caller's state and [`DropdownMenu::on_open_change`] reports the trigger's press,
//! Escape, a press outside (the modal's, which also makes the page inert) and a chosen entry. The entries are a [`Menu`]; see [`super::menu`].

use std::rc::Rc;

use rune::{Align, El, Side, row};

use super::menu::{self, Menu, MenuKind, Wire};
use super::overlay;
use crate::theme::Theme;

type Toggle = Rc<dyn Fn(El, bool) -> El>;

pub struct DropdownMenu {
    key: String,
    open: bool,
    side: Side,
    align: Align,
    side_offset: f32,
    class: String,
    trigger: Option<El>,
    menu: Menu,
    wire: Option<Wire>,
    toggle: Option<Toggle>,
    modal: Option<Box<dyn FnOnce(El) -> El>>,
}

impl DropdownMenu {
    pub fn new(key: impl Into<String>) -> DropdownMenu {
        DropdownMenu {
            key: key.into(),
            open: false,
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 4.0,
            class: String::new(),
            trigger: None,
            menu: Menu::new(),
            wire: None,
            toggle: None,
            modal: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn side_offset(mut self, side_offset: f32) -> Self {
        self.side_offset = side_offset;
        self
    }

    /// Classes for `DropdownMenuContent`, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = crate::tw::merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn menu(mut self, menu: Menu) -> Self {
        self.menu = menu;
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let f = Rc::new(f);
        let close = f.clone();
        self.wire = Some(menu::wire(Rc::new(move |s: &mut S| close(s, false))));
        let toggle = f.clone();
        self.toggle = Some(Rc::new(move |el, open| {
            let toggle = toggle.clone();
            el.on_press(move |s: &mut S| toggle(s, open))
        }));
        self.modal = Some(Box::new(move |el| el.modal(true, move |s: &mut S| f(s, false))));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let anchor = format!("{}-trigger", self.key);
        let trigger = self.trigger.map(|t| {
            let t = t.expanded(self.open);
            match &self.toggle {
                Some(toggle) => toggle(t, !self.open),
                None => t,
            }
        });
        let wrapper = row().key(anchor.clone()).children(trigger);
        if !self.open {
            return wrapper;
        }
        let mut subs = Vec::new();
        let mut content = menu::surface(theme, MenuKind::Dropdown, &self.class, &self.key, self.menu, self.wire.as_ref(), &mut subs);
        if let Some(modal) = self.modal {
            content = modal(content);
        }
        layer.push(overlay::anchored(content, &anchor, self.side, self.align, self.side_offset));
        layer.extend(subs);
        wrapper
    }
}

#[cfg(test)]
mod tests {
    use super::super::menu::{MenuItem, MenuSub};
    use super::*;

    #[test]
    fn open_menu_mounts_its_surface_and_an_open_sub_menu() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let menu = || Menu::new().item(MenuItem::new("A")).sub(MenuSub::new("More", Menu::new().item(MenuItem::new("B"))).open(true));
        let _ = DropdownMenu::new("m").trigger(rune::el()).menu(menu()).build(&theme, &mut layer);
        assert!(layer.is_empty());
        let _ =
            DropdownMenu::new("m").open(true).trigger(rune::el()).menu(menu()).on_open_change(|_: &mut (), _| {}).build(&theme, &mut layer);
        // menu, then its sub menu
        assert_eq!(layer.len(), 2);
    }
}
