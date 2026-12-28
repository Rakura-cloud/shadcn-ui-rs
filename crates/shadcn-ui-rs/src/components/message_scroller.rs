//! shadcn/ui `MessageScroller`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/message-scroller.tsx`
//! and the `@shadcn/react` primitive under it.
//!
//! One builder stands for the provider, the viewport, the content and the button. Rows are added with
//! [`MessageScroller::item`]; rows inserted above the reader leave the reader where they were, as
//! `preserveScrollOnPrepend` does. Whether the end is in sight is the caller's state, as everywhere in this
//! crate: [`MessageScroller::on_at_end`] reports it, and [`MessageScroller::at_end`] hides the button.
//! Gaps: `autoScroll` and `defaultScrollPosition="end"` are one switch ([`MessageScroller::auto_scroll`]),
//! `scrollAnchor` does not move a new turn to the top (call [`MessageScroller::scroll_to_message`]), and there is
//! no `useMessageScrollerVisibility`.

use rune::{El, LiveRegion, ScrollFade, ScrollSpec, Tx, col, el, row};
use rune_kit::{ScrollBar, ScrollBarStyle};

use super::button::{Button, Size as ButtonSize, Variant as ButtonVariant};
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX file's `MessageScroller` class string (`size-full`: give its parent a height, or it a `h-*` class).
pub const ROOT_CLASSES: &str = "group/message-scroller relative flex size-full min-h-0 flex-col overflow-hidden";
/// The TSX file's `MessageScrollerContent` class string without `h-max min-h-full`, which `build` sets up.
pub const CONTENT_CLASSES: &str = "flex flex-col gap-8";

fn viewport_key(key: &str) -> String {
    format!("{key}-viewport")
}

fn item_key(key: &str, id: &str) -> String {
    format!("{key}-item-{id}")
}

type Report = Box<dyn FnOnce(El) -> El>;
type Press = Box<dyn FnOnce(Button, String) -> Button>;

pub struct MessageScroller {
    key: String,
    auto_scroll: bool,
    at_end: bool,
    busy: bool,
    class: String,
    content_class: String,
    items: Vec<El>,
    /// The handlers of the viewport and of the button, which know the app's state type.
    wires: Option<(Report, Press)>,
}

impl MessageScroller {
    pub fn new(key: impl Into<String>) -> MessageScroller {
        MessageScroller {
            key: key.into(),
            auto_scroll: false,
            at_end: true,
            busy: false,
            class: String::new(),
            content_class: String::new(),
            items: Vec::new(),
            wires: None,
        }
    }

    /// Opens at the end, and follows new content for as long as the reader is there. Scrolling up stops it,
    /// coming back to the end starts it again.
    pub fn auto_scroll(mut self, auto_scroll: bool) -> Self {
        self.auto_scroll = auto_scroll;
        self
    }

    /// Whether the end is in sight, as [`MessageScroller::on_at_end`] last said. The button shows while it is not.
    pub fn at_end(mut self, at_end: bool) -> Self {
        self.at_end = at_end;
        self
    }

    /// Called when the end comes into sight (`true`) or leaves it, and once at the start. Without it there is
    /// no button.
    pub fn on_at_end<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let press = |button: Button, key: String| button.on_press_tx(move |_: &mut S, tx| MessageScroller::scroll_to_end(&key, tx));
        self.wires = Some((Box::new(move |viewport| viewport.on_at_bottom(f)), Box::new(press)));
        self
    }

    /// `aria-busy`: a reply is still being written, so a screen reader waits for all of it.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Classes for the column of messages (`p-6`).
    pub fn content_class(mut self, class: impl AsRef<str>) -> Self {
        self.content_class = merge_classes([self.content_class.as_str(), class.as_ref()]);
        self
    }

    /// One row of the conversation, which appears in the frame it is added. `id` is what
    /// [`MessageScroller::scroll_to_message`] finds it by.
    pub fn item(mut self, id: impl AsRef<str>, item: El) -> Self {
        self.items.push(col().key(item_key(&self.key, id.as_ref())).w_full().transition(crate::motion::swap()).child(item));
        self
    }

    /// Glides to the end of the scroller with this key, which then follows again.
    pub fn scroll_to_end(key: &str, tx: &mut Tx) {
        tx.scroll_to_bottom(viewport_key(key));
    }

    /// Glides to the start.
    pub fn scroll_to_start(key: &str, tx: &mut Tx) {
        tx.scroll_to(viewport_key(key), 0.0, 0.0);
    }

    /// Puts the message `margin` points under the top of the view.
    pub fn scroll_to_message(key: &str, id: &str, margin: f32, tx: &mut Tx) {
        tx.scroll_key_to(item_key(key, id), margin);
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([ROOT_CLASSES, &self.class]), theme);
        let content = Style::parse(&merge_classes([CONTENT_CLASSES, &self.content_class]), theme).apply(col().w_full(), theme);
        // `role="log" aria-relevant="additions"`
        let content = content.role("log").live_region(LiveRegion::Polite).busy(self.busy).children(self.items);
        // `scroll-fade-b`: `min(12%, 40px)` over the end that hides something; `scrollbar-thin`.
        let mut viewport = col().key(viewport_key(&self.key)).w_full().h_full().min_h(0.0).child(content);
        viewport = viewport.role("region").label("Messages");
        viewport = viewport.scroll(ScrollSpec { stick_bottom: self.auto_scroll }).scroll_anchor();
        viewport = viewport.scroll_fade(ScrollFade::feather(40.0).end_only());
        let mut button = None;
        if let Some((report, press)) = self.wires {
            viewport = report(viewport);
            button = Some(Self::button(press, self.key, !self.at_end, theme));
        }
        let bar = ScrollBarStyle::native(theme.colors.border, theme.colors.border).webkit_parts(10.0, 1.5, 0.0).inside();
        let viewport = viewport.scroll_bar_styled(bar);
        style.apply(col(), theme).clip_rounded(style.radius.unwrap_or(0.0)).child(viewport).children(button)
    }

    /// `MessageScrollerButton`: slides in over the end while there is more below.
    fn button(press: Press, key: String, shown: bool, theme: &Theme) -> El {
        let button = Button::icon_only(&icons::ARROW_DOWN)
            .aria_label("Scroll to end")
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::IconSm)
            .class("border border-border bg-background hover:bg-muted hover:text-foreground text-foreground");
        let button = press(button, key).build(theme);
        // `transition-[translate,scale,opacity] duration-200`, and `duration-400` on the way out.
        let motion = crate::motion::css(if shown { 0.2 } else { 0.4 });
        let button = el().motion(motion).offset_motion(motion).child(button);
        // `data-[active=false]:translate-y-full scale-95 opacity-0 pointer-events-none`
        let button = if shown { button } else { button.opacity(0.0).scale(0.95).offset(0.0, 32.0).inert().a11y_hidden() };
        // `absolute inset-s-1/2 -translate-x-1/2 bottom-4`, in a strip no taller than the button.
        row().pin(Some(0.0), None, Some(0.0), Some(16.0)).justify_center().child(button)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for on in [false, true] {
                let scroller = MessageScroller::new("chat").auto_scroll(on).at_end(on).busy(on).on_at_end(|_: &mut (), _| {});
                let _ = scroller.item("1", el()).build(&theme);
            }
        }
    }
}
