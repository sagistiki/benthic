//! Materials and glass (phase 5, `docs/superpowers/specs/2026-12-08-phase-5-materials-design.md`).
//!
//! A `Material` is a living background for a page: the Mesh gradient of a colour set, with a
//! fine grain. Glass is a finish of floating surfaces (`Finish::Glass`): a lens drawn on the GPU
//! over what is really beneath it. Without the GPU (or before `install`) both fall back to
//! looks drawn on the CPU.

mod material;

pub use material::{Grain, Material};
