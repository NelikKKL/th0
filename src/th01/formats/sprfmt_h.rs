//! Port of th01/formats/sprfmt_h.hpp: header shared by .GRC and .BOS files
//! (all of its fields besides `image_count` are unused).

pub const SPRITEFORMAT_HEADER_INNER_SIZE: usize = 8;
/// A 16-color palette follows the header in the file.
pub const SPRITEFORMAT_PALETTE_SIZE: usize = 48;

#[derive(Clone, Copy, Default, Debug)]
pub struct spriteformat_header_inner_t {
    pub image_count: u8,
    pub unknown: [i8; 7],
}

impl spriteformat_header_inner_t {
    pub fn from_bytes(b: &[u8]) -> Self {
        let mut unknown = [0i8; 7];
        for i in 0..7 {
            unknown[i] = b[1 + i] as i8;
        }
        spriteformat_header_inner_t { image_count: b[0], unknown }
    }
}
