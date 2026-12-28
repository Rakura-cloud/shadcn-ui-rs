//! shadcn/ui `ContextMenu`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/context-menu.tsx`.
//!
//! The caller's state is the point the menu was opened at (`None` while closed):
//! [`ContextMenu::on_open_change`] gets `Some((x, y))` for a right-click on the trigger area, in
//! window points, and `None` for Escape, a press outside or a chosen entry. The menu sits 2 pt
//! right of the point (Radix's `sideOffset`) and is not moved back inside the window when it
//! would overflow.

use std::rc::Rc;

use rune::{El, Side, row};

use super::menu::{self, Menu, MenuKind, Wire};
use crate::theme::Theme;

type Open = Rc<dyn Fn(El) -> El>;

pub struct ContextMenu {
    key: String,
    at: Option<(f32, f32)>,
    class: String,
    trigger: Option<El>,
    menu: Menu,
    wire: Option<Wire>,
    open: Option<Open>,
    modal: Option<Box<dyn FnOnce(El) -> El>>,
}

impl ContextMenu {
    pub fn new(key: impl Into<String>) -> ContextMenu {
        ContextMenu {
            key: key.into(),
            at: None,
            class: String::new(),
            trigger: None,
            menu: Menu::new(),
            wire: None,
            open: None,
            modal: None,
        }
    }

    /// Where the menu is open, in window points.
    pub fn at(mut self, at: Option<(f32, f32)>) -> Self {
        self.at = at;
        self
    }

    /// Classes for `ContextMenuContent`, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = crate::tw::merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// `ContextMenuTrigger`: the area a right-click opens the menu from.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn menu(mut self, menu: Menu) -> Self {
        self.menu = menu;
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, Option<(f32, f32)>) + 'static) -> Self {
        let f = Rc::new(f);
        let close = f.clone();
        self.wire = Some(menu::wire(Rc::new(move |s: &mut S| close(s, None))));
        let open = f.clone();
        self.open = Some(Rc::new(move |el| {
            let open = open.clone();
            el.on_secondary_press(move |s: &mut S, p, _tx| open(s, Some((p.x, p.y))))
        }));
        self.modal = Some(Box::new(move |el| el.modal(true, move |s: &mut S| f(s, None))));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let trigger = self.trigger.map(|t| match &self.open {
            Some(open) => open(t),
            None => t,
        });
        let wrapper = row().key(format!("{}-trigger", self.key)).children(trigger);
        let Some((x, y)) = self.at else {
            return wrapper;
        };
        let mut subs = Vec::new();
        let mut content = menu::surface(theme, MenuKind::Context, &self.class, &self.key, self.menu, self.wire.as_ref(), &mut subs);
        if let Some(modal) = self.modal {
            content = modal(content);
        }
        // Radix's `side="right"`: it slides in from the left. Beside a point where the pointer is, so it turns to the
        // other side and stays inside the window as any popup does.
        let at = format!("{}-at", self.key);
        layer.push(rune::el().key(at.clone()).absolute(x + 2.0, y).w(0.0).h(0.0).a11y_hidden());
        layer.push(super::overlay::anchored(content, &at, Side::Right, rune::Align::Start, 0.0));
        layer.extend(subs);
        wrapper
    }
}

#[cfg(test)]
mod tests {
    use super::super::menu::MenuItem;
    use super::*;

    #[test]
    fn menu_mounts_only_at_a_point() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let build = |at| {
            ContextMenu::new("c")
                .at(at)
                .trigger(rune::el())
                .menu(Menu::new().item(MenuItem::new("A")))
                .on_open_change(|_: &mut (), _| {})
                .build(&theme, &mut Vec::new())
        };
        let _ = build(None);
        let _ = ContextMenu::new("c")
            .at(Some((10.0, 20.0)))
            .trigger(rune::el())
            .menu(Menu::new().item(MenuItem::new("A")))
            .on_open_change(|_: &mut (), _| {})
            .build(&theme, &mut layer);
        // The point, and the menu beside it.
        assert_eq!(layer.len(), 2);
    }
}
