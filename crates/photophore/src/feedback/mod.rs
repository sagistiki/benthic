//! Small feedback: progress bars, the loading wheel, toasts, the skeleton, success and failure.

mod empty;
mod loader;
mod outcome;
mod progress;
mod sheen;
mod skeleton;
mod toast;

pub use empty::EmptyState;
pub use loader::{Loader, paint_loader};
pub(crate) use outcome::marked;
pub use outcome::{MARK_SECONDS, Outcome, mark};
pub use progress::{Progress, ProgressKind};
pub use sheen::sheen;
pub use skeleton::Skeleton;
pub use toast::{Toast, ToastKind, Toasts};
