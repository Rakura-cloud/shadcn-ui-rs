//! The classic shadcn `Combobox` recipe (`examples/combobox-demo.tsx`): a [`Popover`] opened by an
//! outline [`Button`] that holds a [`Command`] list, with a trailing check on the chosen option.
//!
//! The value, `open`, the query and the active option are the caller's state.
//! [`Combobox::on_select`] gets the pressed option's value (the demo clears the value when it is
//! pressed again: that is the caller's `if`) and [`Combobox::on_open_change`] the trigger's toggle,
//! Escape and an outside press. The `@base-ui` `combobox.tsx` in the registry (multiple values,
//! chips, a clear button) is not ported.

use std::rc::Rc;

use rune::{El, TextEdit, icon};

use super::button::{Button, Variant};
use super::command::{Command, CommandGroup, CommandItem};
use super::popover::Popover;
use crate::icons;
use crate::theme::Theme;
use crate::tw::merge_classes;

type Select = Rc<dyn Fn(CommandItem, &str) -> CommandItem>;
type Act = Box<dyn FnOnce(Popover, Command) -> (Popover, Command)>;

pub struct Combobox {
    key: String,
    options: Vec<(String, String)>,
    value: Option<String>,
    placeholder: String,
    search_placeholder: String,
    empty: String,
    open: bool,
    query: TextEdit,
    active: Option<String>,
    class: String,
    select: Option<Select>,
    acts: Vec<Act>,
}

impl Combobox {
    pub fn new(key: impl Into<String>) -> Combobox {
        Combobox {
            key: key.into(),
            options: Vec::new(),
            value: None,
            placeholder: "Select...".into(),
            search_placeholder: "Search...".into(),
            empty: "No results found.".into(),
            open: false,
            query: TextEdit::new(""),
            active: None,
            class: String::new(),
            select: None,
            acts: Vec::new(),
        }
    }

    /// `(value, label)` pairs.
    pub fn options<V: Into<String>, L: Into<String>>(mut self, options: impl IntoIterator<Item = (V, L)>) -> Self {
        self.options = options.into_iter().map(|(v, l)| (v.into(), l.into())).collect();
        self
    }

    pub fn value(mut self, value: Option<&str>) -> Self {
        self.value = value.map(str::to_string);
        self
    }

    /// The trigger's text while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn search_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn query(mut self, query: &TextEdit) -> Self {
        self.query = query.clone();
        self
    }

    pub fn active(mut self, active: Option<&str>) -> Self {
        self.active = active.map(str::to_string);
        self
    }

    /// Classes for the trigger button, applied after `w-[200px] justify-between`.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.acts.push(Box::new(move |popover, command| (popover.on_open_change(f), command)));
        self
    }

    pub fn on_edit<S: 'static>(mut self, f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self {
        self.acts.push(Box::new(move |popover, command| (popover, command.on_edit(f))));
        self
    }

    /// Called after every edit of the search; clear the active value here (see [`Command::on_search`]).
    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.push(Box::new(move |popover, command| (popover, command.on_search(f))));
        self
    }

    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.acts.push(Box::new(move |popover, command| (popover, command.on_active(f))));
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        let f = Rc::new(f);
        self.select = Some(Rc::new(move |item, value| {
            let (f, value) = (f.clone(), value.to_string());
            item.on_select(move |s: &mut S| f(s, &value))
        }));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let label = self.value.as_ref().and_then(|v| self.options.iter().find(|(o, _)| o == v)).map(|(_, l)| l.clone());
        let trigger = Button::new(label.unwrap_or(self.placeholder))
            .variant(Variant::Outline)
            .class(merge_classes(["w-[200px] justify-between px-3", &self.class]))
            .child(icon(&icons::CHEVRONS_UP_DOWN, 16.0).a11y_hidden().color(theme.colors.foreground).layer_opacity(0.5))
            .build(theme)
            .role("combobox");
        let mut group = CommandGroup::new();
        for (value, label) in &self.options {
            let item = CommandItem::new(label.clone()).value(value.clone()).check(self.value.as_deref() == Some(value.as_str()));
            group = group.item(match &self.select {
                Some(select) => select(item, value),
                None => item,
            });
        }
        let command = Command::new(format!("{}-command", self.key))
            .query(&self.query)
            .active(self.active.as_deref())
            .placeholder(self.search_placeholder)
            .empty(self.empty)
            .group(group);
        let popover = Popover::new(self.key).aria_label("Options").open(self.open).class("w-[200px] p-0").trigger(trigger);
        let (popover, command) = self.acts.into_iter().fold((popover, command), |(p, c), act| act(p, c));
        popover.child(command.build(theme)).build(theme, layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_combobox_mounts_the_list() {
        let theme = Theme::light();
        let build = |open: bool, layer: &mut Vec<El>| {
            Combobox::new("c")
                .options([("a", "A"), ("b", "B")])
                .value(Some("b"))
                .open(open)
                .on_open_change(|_: &mut (), _| {})
                .build(&theme, layer)
        };
        let mut layer = Vec::new();
        let _ = build(false, &mut layer);
        assert!(layer.is_empty());
        let _ = build(true, &mut layer);
        assert_eq!(layer.len(), 1);
    }
}
