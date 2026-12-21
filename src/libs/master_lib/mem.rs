//! Ports of mem_assign.asm / mem_unassign.asm.
//!
//! master.lib's own heap is not needed: Rust owns all allocations.

pub fn mem_assign_all() {}
pub fn mem_unassign() {}
