//! What holds an app together: the sidebar, the toolbars, tabs, breadcrumbs, the tree.
//! Each starts from the reading side and is driven by the keyboard.

mod breadcrumbs;
mod inspector;
mod menubar;
mod sidebar;
mod tabs;
mod toolbar;
mod tree;

pub use breadcrumbs::Breadcrumbs;
pub use inspector::{Inspector, InspectorResponse};
pub use menubar::MenuBar;
pub use sidebar::Sidebar;
pub use tabs::Tabs;
pub use toolbar::{ToolButton, ToolSeparator, Toolbar, ToolbarLook};
pub use tree::{Tree, TreeNode, TreeState};
