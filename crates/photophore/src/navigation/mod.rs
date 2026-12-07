//! What holds an app together: the sidebar, the toolbars, tabs, breadcrumbs, the tree.
//! Each starts from the reading side and is driven by the keyboard.

mod sidebar;
mod toolbar;

pub use sidebar::Sidebar;
pub use toolbar::{ToolButton, ToolSeparator, Toolbar};
