//! Port of the parts of libs/master.lib that th01 uses.
//!
//! master.lib is written in x86 assembly with one tiny `.asm` file per
//! function, so the functions are grouped into a few modules here. Each
//! function's doc comment names the `.asm` file it was ported from.
//! Everything is re-exported flat, like the global C functions it replaces.

pub mod atan;
pub mod atan8;
pub mod clip;
pub mod edges;
pub mod file;
pub mod graph;
pub mod grcg;
pub mod key;
pub mod mem;
pub mod palette;
pub mod random;
pub mod resdata;
pub mod sin7;
pub mod sin8;
pub mod super_;
pub mod text;

pub use atan::*;
pub use clip::*;
pub use file::*;
pub use graph::*;
pub use grcg::*;
pub use key::*;
pub use mem::*;
pub use palette::*;
pub use random::*;
pub use resdata::*;
pub use sin8::*;
pub use super_::*;
pub use text::*;
