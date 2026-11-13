//! shadcn/ui components. One file per component; see `button.rs` for the template.

pub mod avatar;
pub mod badge;
pub mod card;
pub mod checkbox;
pub mod input;
pub mod kbd;
pub mod label;
mod part;
pub mod progress;
pub mod separator;
pub mod skeleton;
pub mod spinner;
pub mod switch;

pub use avatar::Avatar;
pub use avatar::AvatarFallback;
pub use avatar::Size as AvatarSize;
pub use badge::Badge;
pub use badge::Variant as BadgeVariant;
pub use card::Card;
pub use card::CardAction;
pub use card::CardContent;
pub use card::CardDescription;
pub use card::CardFooter;
pub use card::CardHeader;
pub use card::CardTitle;
pub use checkbox::Checkbox;
pub use input::Input;
pub use kbd::Kbd;
pub use kbd::KbdGroup;
pub use label::Label;
pub use progress::Progress;
pub use separator::Orientation as SeparatorOrientation;
pub use separator::Separator;
pub use skeleton::Skeleton;
pub use spinner::Spinner;
pub use switch::Switch;
