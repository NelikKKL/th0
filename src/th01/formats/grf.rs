//! Port of th01/formats/grf.hpp: header of .GRF files.
//!
//! Run-length encoded, 16-color, image format using hardcoded sizes. TH01 has
//! no generic implementation of this format, only the specialized one for the
//! HUD, loading and blitting MASK.GRF, which is ported with that code.

pub const GRF_MAGIC: &[u8; 4] = b"HGRF";

/// On-disk size of `grf_header_t`: magic[4], unknown1, rle_run_byte, unknown2,
/// 4 x rle_size, Palette4.
pub const GRF_HEADER_SIZE: usize = 4 + 1 + 1 + 2 + 4 * 2 + 48;
