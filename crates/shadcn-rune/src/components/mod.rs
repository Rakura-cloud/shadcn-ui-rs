//! shadcn/ui components. One file per component; see `button.rs` for the template.

pub mod avatar;
pub mod progress;
pub mod separator;
pub mod skeleton;

pub use avatar::Avatar;
pub use avatar::AvatarFallback;
pub use avatar::Size as AvatarSize;
pub use progress::Progress;
pub use separator::Orientation as SeparatorOrientation;
pub use separator::Separator;
pub use skeleton::Skeleton;
