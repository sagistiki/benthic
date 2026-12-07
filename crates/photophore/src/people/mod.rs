//! People: Disc avatars (row 39) with initials or a blob character (row 41), and groups.

mod avatar;
mod blob;

pub use avatar::{Avatar, AvatarGroup, initials_of, seed_of};
pub use blob::{blob_rgba, blob_svg};
