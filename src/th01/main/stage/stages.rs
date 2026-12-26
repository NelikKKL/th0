//! Port of th01/main/stage/stages.hpp. The globals of the header are defined
//! in main_01.rs; `stage_entrance()` is there as well, and
//! `scene_init_and_load()` is in stageobj.rs.

use crate::th01::common::{BOSS_STAGE, STAGES_PER_SCENE};

pub fn stage_is_boss(stage_id: i16) -> bool {
    (stage_id % STAGES_PER_SCENE) == BOSS_STAGE
}

pub fn stage_on_route(stage_id: i16) -> bool {
    stage_id >= (1 * STAGES_PER_SCENE)
}

pub fn stage_resets_game_state(stage_id: i16) -> bool {
    (stage_id % STAGES_PER_SCENE) == 0 || stage_is_boss(stage_id)
}
