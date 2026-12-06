//! Small feedback: progress bars, the loading wheel, toasts.

mod loader;
mod progress;
mod sheen;
mod toast;

pub use loader::{Loader, paint_loader};
pub use progress::{Progress, ProgressKind};
pub use sheen::sheen;
pub use toast::{Toast, ToastKind, Toasts};
