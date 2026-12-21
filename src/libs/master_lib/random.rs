//! Ports of random.asm and rand[data].asm.

pub static mut random_seed: u32 = 1;

/// `irand_init(seed)` macro from master.hpp.
pub fn irand_init(seed: u32) {
    unsafe { random_seed = seed };
}

/// random.asm: IRAND. A 32-bit LCG (multiplier 0x015A4E35, increment 1)
/// that returns bits 16..30 of the new seed.
pub fn irand() -> i16 {
    unsafe {
        random_seed = random_seed.wrapping_mul(0x015A_4E35).wrapping_add(1);
        ((random_seed >> 16) & 0x7FFF) as i16
    }
}
