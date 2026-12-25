//! shadcn/ui `Attachment`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/attachment.tsx`.
//!
//! The parts read the attachment's state, size and orientation (`group-data-[state=error]/attachment:`), so
//! [`Attachment`] takes them as values: `AttachmentTitle` and `AttachmentDescription` are text,
//! `AttachmentAction` is a [`Button`] from [`attachment_action`], and `AttachmentTrigger` is
//! [`Attachment::on_press`]. Rune has no scroll snapping: an [`AttachmentGroup`] scrolls freely.

use rune::{Cursor, El, Icon, ScrollFade, col, el, icon, row, text};

use super::button::{Button, Size as ButtonSize, Variant as ButtonVariant};
use crate::motion;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes, with_state};

/// The TSX file's `attachmentVariants` base string. The `has-[>a,>button]:hover:bg-muted/50` of a pressable
/// attachment is set in `build`.
pub const BASE_CLASSES: &str = "group/attachment relative flex w-fit max-w-full min-w-0 shrink-0 flex-wrap rounded-xl border bg-card text-card-foreground transition-colors data-[state=error]:border-destructive/30 data-[state=idle]:border-dashed";
pub const MEDIA_CLASSES: &str = "relative flex aspect-square w-10 shrink-0 items-center justify-center overflow-hidden rounded-lg bg-muted text-foreground [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4";
pub const CONTENT_CLASSES: &str = "max-w-full min-w-0 flex-1 leading-tight group-data-[orientation=vertical]/attachment:px-1";
pub const TITLE_CLASSES: &str = "block max-w-full min-w-0 truncate font-medium group-data-[state=processing]/attachment:shimmer group-data-[state=uploading]/attachment:shimmer";
pub const DESCRIPTION_CLASSES: &str =
    "mt-0.5 block min-w-0 truncate text-xs text-muted-foreground group-data-[state=error]/attachment:text-destructive/80 max-w-full";
pub const GROUP_CLASSES: &str =
    "flex min-w-0 scroll-fade-x snap-x snap-mandatory scroll-px-1 scrollbar-none gap-3 overflow-x-auto overscroll-x-contain py-1";

/// Where the file is on its way up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Chosen, not sent.
    Idle,
    Uploading,
    Processing,
    Error,
    #[default]
    Done,
}

impl State {
    pub const ALL: [State; 5] = [State::Idle, State::Uploading, State::Processing, State::Error, State::Done];

    pub const fn name(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Uploading => "uploading",
            State::Processing => "processing",
            State::Error => "error",
            State::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    #[default]
    Default,
    Sm,
    Xs,
}

impl Size {
    pub const ALL: [Size; 3] = [Size::Default, Size::Sm, Size::Xs];

    pub const fn name(self) -> &'static str {
        match self {
            Size::Default => "default",
            Size::Sm => "sm",
            Size::Xs => "xs",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Size::Default => "gap-2 text-sm",
            Size::Sm => "gap-2.5 text-xs",
            Size::Xs => "gap-1.5 rounded-lg text-xs",
        }
    }

    /// `has-data-[slot=attachment-content]:` and `has-data-[slot=attachment-media]:`, the later of which wins.
    const fn padding(self, media: bool) -> &'static str {
        match (self, media) {
            (Size::Default, true) => "p-2",
            (Size::Default, false) => "px-2.5 py-2",
            (Size::Sm, true) => "p-1.5",
            (Size::Sm, false) => "px-2 py-1.5",
            (Size::Xs, true) => "p-1",
            (Size::Xs, false) => "px-1.5 py-1",
        }
    }

    /// `group-data-[size=…]/attachment:` on the media.
    const fn media_classes(self) -> &'static str {
        match self {
            Size::Default => "",
            Size::Sm => "w-8",
            Size::Xs => "w-7 rounded-md [&_svg:not([class*='size-'])]:size-3.5",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Horizontal,
    /// The media on top, as wide as the card.
    Vertical,
}

pub struct AttachmentMedia {
    icon: Option<&'static Icon>,
    child: Option<El>,
    image: bool,
    class: String,
}

impl AttachmentMedia {
    /// A Lucide icon for the kind of file.
    pub fn icon(icon: &'static Icon) -> AttachmentMedia {
        AttachmentMedia { icon: Some(icon), child: None, image: false, class: String::new() }
    }

    /// Something else in the box, such as a [`super::Spinner`].
    pub fn child(child: El) -> AttachmentMedia {
        AttachmentMedia { icon: None, child: Some(child), image: false, class: String::new() }
    }

    /// `variant="image"`: a picture that fills the box, dimmed until it is uploaded. Give an element that shows
    /// it (`el().pixels(..)`); this sizes it.
    pub fn image(image: El) -> AttachmentMedia {
        AttachmentMedia { icon: None, child: Some(image.w_full().h_full()), image: true, class: String::new() }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    fn build(self, state: State, size: Size, orientation: Orientation, theme: &Theme) -> El {
        let vertical = if orientation == Orientation::Vertical { "w-full [&_svg:not([class*='size-'])]:size-6" } else { "" };
        let error = if state == State::Error { "bg-destructive/10 text-destructive" } else { "" };
        // `opacity-60` until `done`, or while still `idle`.
        let dim = if self.image && !matches!(state, State::Done | State::Idle) { "opacity-60" } else { "" };
        let classes = merge_classes([MEDIA_CLASSES, vertical, size.media_classes(), error, dim, &self.class]);
        let style = Style::parse(&classes, theme);
        let glyph = self.icon.map(|i| icon(i, style.icon_size.unwrap_or(16.0)).a11y_hidden().color(style.resolved_text_color(theme)));
        style.apply(row(), theme).clip_rounded(style.radius.unwrap_or(0.0)).children(glyph).children(self.child)
    }
}

/// `AttachmentAction`: a ghost `icon-xs` [`Button`] for [`Attachment::action`]. Add its `on_press`.
pub fn attachment_action(icon: &'static Icon, aria_label: impl Into<String>) -> Button {
    Button::icon_only(icon).aria_label(aria_label).variant(ButtonVariant::Ghost).size(ButtonSize::IconXs)
}

/// The full-card button: its name and what a press does.
type Trigger = (String, Box<dyn FnOnce(El) -> El>);

/// A file: what it is, how its upload goes, and what can be done with it.
pub struct Attachment {
    title: Option<String>,
    description: Option<String>,
    state: State,
    size: Size,
    orientation: Orientation,
    class: String,
    media: Option<AttachmentMedia>,
    actions: Vec<Button>,
    trigger: Option<Trigger>,
}

impl Attachment {
    pub fn new(title: impl Into<String>) -> Attachment {
        Attachment { title: Some(title.into()), ..Self::bare() }
    }

    /// No text: a picture that speaks for itself. Name it with [`Attachment::on_press`].
    pub fn bare() -> Attachment {
        Attachment {
            title: None,
            description: None,
            state: State::Done,
            size: Size::Default,
            orientation: Orientation::Horizontal,
            class: String::new(),
            media: None,
            actions: Vec::new(),
            trigger: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn media(mut self, media: AttachmentMedia) -> Self {
        self.media = Some(media);
        self
    }

    /// A button at the end, or in the corner when vertical. See [`attachment_action`].
    pub fn action(mut self, action: Button) -> Self {
        self.actions.push(action);
        self
    }

    /// `AttachmentTrigger`: the whole card is a button called `aria_label`, under the actions, which keep
    /// their own presses.
    pub fn on_press<S: 'static>(mut self, aria_label: impl Into<String>, f: impl Fn(&mut S) + 'static) -> Self {
        self.trigger = Some((aria_label.into(), Box::new(move |el| el.on_press(f))));
        self
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        let content = self.title.is_some() || self.description.is_some();
        let orientation = match self.orientation {
            Orientation::Horizontal => "min-w-40 items-center",
            Orientation::Vertical if content => "flex-col w-30",
            Orientation::Vertical => "flex-col w-24",
        };
        let padding = if content || self.media.is_some() { self.size.padding(self.media.is_some()) } else { "" };
        let classes = merge_classes([BASE_CLASSES, self.size.classes(), padding, orientation, &self.class]);
        Style::parse(&with_state(&classes, self.state.name()), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let vertical = self.orientation == Orientation::Vertical;
        // `flex-wrap` is left out: nothing in an attachment is wider than its row.
        let root = Style { wrap: false, ..style.clone() }.apply(if vertical { col() } else { row() }, theme);
        // `focus-within:ring-1 focus-within:ring-ring/50`
        // `w-fit`, in a column too.
        let mut root = root.self_start().focus_within_ring(1.0, 0.0, theme.colors.ring.alpha(0.5));
        // The content's `flex-1`, which in Rune would leave its text out of the card's own width: media and content
        // to one end, actions to the other.
        let mut main = Vec::new();
        if let Some(media) = self.media {
            main.push(media.build(self.state, self.size, self.orientation, theme));
        }
        if self.title.is_some() || self.description.is_some() {
            let mut content = col().min_w(0.0);
            content = if vertical { content.w_full().px(4.0) } else { content.shrink() };
            if let Some(title) = self.title {
                // The size is the attachment's, `leading-tight` the content's.
                let font = Style { leading: Some(1.25), font_weight: Some(500.0), ..style.clone() }.text_style();
                let leaf = |color| text(title.clone()).font(font).color(color).truncate();
                let color = style.resolved_text_color(theme);
                let busy = matches!(self.state, State::Uploading | State::Processing);
                content = content.child(if busy { motion::shimmer(theme, color, leaf) } else { leaf(color) });
            }
            if let Some(description) = self.description {
                let error = if self.state == State::Error { "text-destructive/80" } else { "" };
                let style = Style::parse(&merge_classes([DESCRIPTION_CLASSES, "leading-tight", error]), theme);
                content = content.child(
                    text(description)
                        .font(style.text_style())
                        .color(style.resolved_text_color(theme))
                        .truncate()
                        .mt(style.margin[0].unwrap_or(0.0)),
                );
            }
            main.push(content);
        }
        root = if vertical {
            root.children(main)
        } else {
            root.justify_between().child(row().items_center().gap(style.gap.unwrap_or(0.0)).shrink().children(main))
        };
        if let Some((label, press)) = self.trigger {
            // `absolute inset-0 z-10`, and on the card `has-[>a,>button]:hover:bg-muted/50`.
            let fill = crate::tw::apply::over(theme.colors.muted.alpha(0.5), theme.colors.card);
            root = motion::hover_transition(root.hover(fill));
            let cover = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).role("button").label(label).focusable(true);
            root = root.child(press(cover.cursor(Cursor::Pointer)));
        }
        if !self.actions.is_empty() {
            let actions = row().items_center().children(self.actions.into_iter().map(|a| a.backdrop(theme.colors.card).build(theme)));
            // `absolute top-3 right-3 gap-1` when vertical.
            root = root.child(if vertical { actions.gap(4.0).pin(None, Some(12.0), Some(12.0), None) } else { actions });
        }
        root
    }
}

/// A row of attachments that scrolls sideways and fades where there is more.
pub struct AttachmentGroup {
    class: String,
    children: Vec<El>,
}

impl AttachmentGroup {
    pub fn new() -> AttachmentGroup {
        AttachmentGroup { class: String::new(), children: Vec::new() }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([GROUP_CLASSES, &self.class]), theme);
        let gap = style.gap.unwrap_or(0.0);
        let row = row().gap(gap).items_start().children(self.children);
        // `scroll-fade-x`: `min(12%, 40px)` at each edge that hides something.
        Style { gap: None, ..style }.apply(col().w_full(), theme).role("group").scroll_x().scroll_fade(ScrollFade::feather(40.0)).child(row)
    }
}

impl Default for AttachmentGroup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::CHECK;
    use crate::tw::Length;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let s = Attachment::new("a.pdf").media(AttachmentMedia::icon(&CHECK)).resolved_style(&theme);
        assert_eq!((s.padding, s.gap, s.min_width), ([Some(8.0); 4], Some(8.0), Some(Length::Px(160.0))));
        let s = Attachment::new("a.pdf").size(Size::Sm).resolved_style(&theme);
        assert_eq!((s.padding[0], s.padding[1], s.gap), (Some(6.0), Some(8.0), Some(10.0)));
        let s = Attachment::new("a.pdf").orientation(Orientation::Vertical).resolved_style(&theme);
        assert_eq!(s.width, Some(Length::Px(120.0)));
        assert_eq!(Attachment::bare().orientation(Orientation::Vertical).resolved_style(&theme).width, Some(Length::Px(96.0)));
    }

    #[test]
    fn the_state_sets_the_border() {
        let theme = Theme::light();
        let of = |state| Attachment::new("a.pdf").state(state).resolved_style(&theme);
        assert!(of(State::Idle).border_dashed && !of(State::Done).border_dashed);
        assert_eq!(of(State::Error).border_color, Some(theme.colors.destructive.alpha(0.3)));
    }

    #[test]
    fn builds_every_look_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for state in State::ALL {
                for size in Size::ALL {
                    for orientation in [Orientation::Horizontal, Orientation::Vertical] {
                        let attachment = Attachment::new("a.pdf").description("PDF").state(state).size(size).orientation(orientation);
                        let attachment = attachment.media(AttachmentMedia::image(el())).action(attachment_action(&CHECK, "Remove"));
                        let built = attachment.on_press("Open a.pdf", |_: &mut ()| {}).build(&theme);
                        let _ = AttachmentGroup::new().child(built).build(&theme);
                    }
                }
            }
        }
    }
}
