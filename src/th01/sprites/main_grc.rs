//! Port of th01/sprites/main_grc.h

pub type main_grc_slot_t = i16;

// .GRC slots that can be freely used by bosses.
pub const GRC_SLOT_BOSS_1: main_grc_slot_t = 0;
pub const GRC_SLOT_BOSS_2: main_grc_slot_t = 1;
pub const GRC_SLOT_BOSS_3: main_grc_slot_t = 2;
pub const GRC_SLOT_BOSS_4: main_grc_slot_t = 3;

pub const GRC_SLOT_BOMB_KUJI_1: main_grc_slot_t = 6; // kuzi1.grc
pub const GRC_SLOT_BOMB_KUJI_2: main_grc_slot_t = 7; // kuzi2.grc
pub const GRC_SLOT_COUNT: main_grc_slot_t = 8;
