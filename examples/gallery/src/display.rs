//! Display: badge, card, separator, progress, skeleton, alert, avatar.

use rune::{El, TextStyle, col, el, row, text};
use shadcn_rune::components::{
    Alert, AlertDescription, AlertTitle, AlertVariant, Avatar, AvatarFallback, AvatarSize, Badge,
    BadgeVariant, Button, Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader,
    CardTitle, Progress, Separator, SeparatorOrientation, Skeleton, Variant as ButtonVariant,
};
use shadcn_rune::icons::{INFO, TRIANGLE_ALERT};
use shadcn_rune::theme::Theme;

use crate::{State as App, caption, section_title};

/// The interactive progress bar starts at 30%, so the gallery shows a partially filled track.
pub struct State {
    pub progress: u32,
}

impl Default for State {
    fn default() -> Self {
        State { progress: 30 }
    }
}

fn advance(s: &mut App) {
    s.display.progress = if s.display.progress >= 100 { 0 } else { (s.display.progress + 20).min(100) };
}

fn group(theme: &Theme, title: &str, content: El) -> El {
    col().w_full().gap(8.0).child(section_title(title, theme)).child(content)
}

fn badges(theme: &Theme) -> El {
    let rows = col().w_full().gap(8.0).children(BadgeVariant::ALL.into_iter().map(|variant| {
        row().items_center().gap(12.0)
            .child(caption(variant.name(), theme).w(88.0))
            .child(Badge::new(variant.name()).variant(variant).build(theme))
    }));
    group(theme, "badges", rows)
}

fn card(theme: &Theme) -> El {
    let card = Card::new()
        .child(
            CardHeader::new()
                .child(CardTitle::new("Project settings").build(theme))
                .child(
                    CardDescription::new("Configure how the gallery renders. Changes apply to every scene.")
                        .build(theme),
                )
                .action(
                    CardAction::new()
                        .child(Badge::new("Beta").variant(BadgeVariant::Secondary).build(theme))
                        .build(theme),
                )
                .build(theme),
        )
        .child(
            CardContent::new()
                .child(
                    col().w_full().gap(8.0)
                        .child(caption("Render progress", theme))
                        .child(Progress::new().value(60.0).build(theme)),
                )
                .build(theme),
        )
        .child(
            CardFooter::new()
                .class("justify-end gap-2")
                .child(Button::new("Cancel").variant(ButtonVariant::Outline).on_press(|_: &mut App| {}).build(theme))
                .child(Button::new("Save").on_press(|_: &mut App| {}).build(theme))
                .build(theme),
        )
        .build(theme);
    group(theme, "card", card)
}

fn separator(theme: &Theme) -> El {
    let horizontal = col().w_full().gap(8.0)
        .child(caption("horizontal", theme))
        .child(Separator::new().build(theme));
    let vertical = row().items_center().gap(12.0)
        .child(caption("vertical", theme))
        .child(
            row().h(40.0).items_center().child(
                Separator::new().orientation(SeparatorOrientation::Vertical).build(theme),
            ),
        );
    group(theme, "separator", col().w_full().gap(12.0).child(horizontal).child(vertical))
}

fn progress(theme: &Theme, state: &State) -> El {
    let mut rows = col().w_full().gap(10.0);
    for value in [0.0, 25.0, 50.0, 75.0, 100.0] {
        rows = rows.child(
            col().w_full().gap(4.0)
                .child(caption(format!("{value:.0}%"), theme))
                .child(Progress::new().value(value).build(theme)),
        );
    }
    let interactive = row().w_full().items_center().gap(12.0)
        .child(el().grow(1.0).child(Progress::new().value(state.progress as f32).build(theme)))
        .child(Button::new("Advance").on_press(advance).build(theme));
    rows = rows.child(interactive);
    group(theme, "progress", rows)
}

fn skeleton(theme: &Theme) -> El {
    let rows = col().w_full().gap(10.0)
        .child(Skeleton::new().class("h-5 w-full").build(theme))
        .child(Skeleton::new().class("h-5 w-3/4").build(theme))
        .child(Skeleton::new().class("h-5 w-1/2").build(theme));
    group(theme, "skeleton", rows)
}

fn alerts(theme: &Theme) -> El {
    let default = Alert::new()
        .icon(&INFO)
        .child(AlertTitle::new("Heads up").color(theme.colors.card_foreground).build(theme))
        .child(AlertDescription::new("Your trial ends in three days.").build(theme))
        .build(theme);
    let destructive = Alert::new()
        .variant(AlertVariant::Destructive)
        .icon(&TRIANGLE_ALERT)
        .child(AlertTitle::new("Something failed").color(theme.colors.destructive).build(theme))
        .child(
            AlertDescription::new("The snapshot could not be written.")
                .color(theme.colors.destructive.alpha(0.9))
                .build(theme),
        )
        .build(theme);
    group(theme, "alerts", col().w_full().gap(10.0).child(default).child(destructive))
}

fn avatars(theme: &Theme) -> El {
    let row = row().items_center().gap(12.0)
        .child(Avatar::new().child(AvatarFallback::new("JD").build(theme)).build(theme))
        .child(
            Avatar::new()
                .size(AvatarSize::Sm)
                .child(AvatarFallback::new("AK").size(AvatarSize::Sm).build(theme))
                .build(theme),
        )
        .child(
            Avatar::new()
                .size(AvatarSize::Lg)
                .child(AvatarFallback::new("MR").build(theme))
                .build(theme),
        );
    group(theme, "avatars", row)
}

pub fn section(theme: &Theme, state: &State) -> El {
    col().w_full().gap(18.0)
        .child(text("Display").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(badges(theme))
        .child(card(theme))
        .child(separator(theme))
        .child(progress(theme, state))
        .child(skeleton(theme))
        .child(alerts(theme))
        .child(avatars(theme))
}
