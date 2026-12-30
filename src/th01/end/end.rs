//! Port of th01/end/end.hpp + end.cpp: the endings, the boss slideshow, and
//! the verdict screen.

use crate::libs::master_lib::graph::graph_scrollup;
use crate::libs::master_lib::random::irand;
use crate::pc98::*;
use crate::th01::end::pic::*;
use crate::th01::end::type_::*;
use crate::th01::formats::grp::grp_put_palette_show;
use crate::th01::formats::scoredat::{SCOREDAT_CLEARED_JIGOKU, SCOREDAT_CLEARED_MAKAI};
use crate::th01::fuuin_01::end_resident_clear;
use crate::th01::fuuin_02::{input_reset_sense, input_sense};
use crate::th01::fuuin_04::*;
use crate::th01::hardware::graph::{
    graph_accesspage_func, graph_copy_accessed_page_to_other, z_graph_clear,
};
use crate::th01::hardware::grp_text::graph_printf_fx;
use crate::th01::hardware::grppsafx::FX_WEIGHT_HEAVY;
use crate::th01::hardware::input_mf::{input_ok, input_shot};
use crate::th01::hiscore::regist::{regist_colors_set, regist_menu};
use crate::th01::rank::*;
use crate::th01::resident::{
    continues_per_scene, continues_total, credit_lives_extra, end_flag, rank, score,
    score_highest, ES_JIGOKU, ES_MAKAI,
};
use crate::th01::score::score_t;
use crate::th01::shiftjis::end::*;
use crate::th01::shiftjis::fns::REGIST_BG_CLEARED;
use crate::th01::shiftjis::scoredat::SCOREDAT_ROUTE_CLEAR;
use crate::th01::shiftjis::title::*;
use crate::th01::snd::mdrv2::{
    mdrv2_bgm_fade_out_nonblock, mdrv2_bgm_load, mdrv2_bgm_play, mdrv2_bgm_stop,
};

fn pic_caption_type_n(line: i16, len: usize, str_: &str) {
    // > rendering text to VRAM, where it wouldn't be limited to the byte grid
    // > still aligning it to the byte grid
    let left: screen_x_t = ((RES_X / 2) - ((len as i16 * GLYPH_HALF_W) / 2) + BYTE_MASK as i16)
        & !(BYTE_MASK as i16);
    let top: vram_y_t = CUTSCENE_PIC_TOP + CUTSCENE_PIC_H + (((line * 2) + 1) * GLYPH_H);
    graph_type_ank_n(left, top, len, &crate::shiftjis::sjis(str_));
}

/// [incorrect_extra_w] makes the original read past the end of the strings.
fn pic_caption_type_2(line_1: &str, line_2: &str, incorrect_extra_w: usize) {
    pic_caption_type_n(0, line_1.len() + incorrect_extra_w, line_1);
    pic_caption_type_n(1, line_2.len() + incorrect_extra_w, line_2);
}

// Endings
// -------

const FINAL_DELAY_FRAMES: u16 = 300;

fn end_pic_show_and_delay(quarter: i16, delay_frames: u16) {
    end_pic_show(quarter);
    frame_delay(delay_frames);
}

fn end_pic_white_in_and_delay(quarter: i16, white_in_speed: u16, delay_frames: u16) {
    end_pic_show(quarter);
    grp_palette_white_in(white_in_speed);
    frame_delay(delay_frames);
}

fn end_done() {
    mdrv2_bgm_fade_out_nonblock();
    grp_palette_black_out(10);

    z_graph_clear();
    mdrv2_bgm_stop();
    mdrv2_bgm_load("st1.mdt");
    mdrv2_bgm_play();
}

pub fn end_and_verdict_and_regist_animate() {
    const WHITE_OUT_STEP: i16 = 5;
    const WHITE_OUT_INTERVAL: u16 = 16;

    mdrv2_bgm_load("iris.mdt");
    mdrv2_bgm_play();
    grp_palette_settone(0);
    end_pics_load_palette_show("ED1A.grp");

    end_pic_show(0);
    grp_palette_black_in(6);
    frame_delay(100);

    grp_palette_white_out(5);
    frame_delay(100);

    // Closing barn door
    end_pic_show(1);
    grp_palette_settone(100);
    frame_delay(13);
    end_pic_show_and_delay(2, 13);
    end_pic_show_and_delay(3, 50);

    // Seal
    end_pics_load_palette_show("ED1B.grp");
    end_pic_show_and_delay(0, 10);
    end_pic_show_and_delay(1, 10);
    end_pic_show_and_delay(2, 100);
    grp_palette_black_out(6);

    graph_accesspage_func(0);
    z_graph_clear(); // ZUN bloat
    grp_palette_settone(100);

    // Reimu sweeping
    end_pics_load_palette_show("ED1C.GRP");
    for _ in 0..6 {
        end_pic_show_and_delay(0, 20);
        end_pic_show_and_delay(1, 20);
    }
    end_pic_show_and_delay(0, 40);
    end_pic_show_and_delay(2, 40);

    // Reimu looking at the Orb
    end_pics_load_palette_show("ED1D.GRP");
    end_pic_show_and_delay(3, 70);
    for i in 0..100 {
        if i == 0 {
            end_pic_show(0);
        }
        for first_frame in [20, 50, 90] {
            // blink_at()
            if i == first_frame {
                end_pic_show(1);
            }
            if i == (first_frame + 4) {
                end_pic_show(2);
            }
            if i == (first_frame + 8) {
                end_pic_show(0);
            }
        }
        frame_delay(2);
    }
    end_pic_show_and_delay(3, 60);
    end_pic_show_and_delay(0, 20);
    end_pic_show(3);
    grp_palette_settone(105);

    // Orb hovering and sparkling
    end_pics_load_palette_show("ED1E.GRP");
    end_pic_show(0);
    for i in 0..((130 - 110) / WHITE_OUT_STEP) {
        grp_palette_settone(110 + (i * WHITE_OUT_STEP));
        frame_delay(WHITE_OUT_INTERVAL);
    }
    for i in 0..((205 - 130) / WHITE_OUT_STEP) {
        end_pic_show_and_delay(1, WHITE_OUT_INTERVAL / 2);
        end_pic_show_and_delay(2, WHITE_OUT_INTERVAL / 2);
        grp_palette_settone(130 + (i * WHITE_OUT_STEP));
    }

    if unsafe { continues_total } == 0 {
        end_good();
        boss_slides_animate();
    } else {
        end_bad();
        end_done();
    }
    verdict_animate_and_regist_menu();
}

fn shake_then_boom(shake_duration: i16, boom_duration: i16) {
    // <= instead of <? Let's better not treat the parameters as "frames" then.
    for i in 0..=shake_duration {
        graph_scrollup(if (i & 3) == 0 { 8 } else { 0 });
        end_pic_show_and_delay(1, 1);
        grp_palette_settone(if (i & 1) != 0 { 170 } else { 100 });
    }

    for i in 0..=boom_duration {
        graph_scrollup(if (i & 3) == 0 { 8 } else { 0 });
        end_pic_show_and_delay(1, 2);

        // ZUN bug: No delay after rendering pic #2. Still (partly) visible on
        // real hardware due to how slow the blit is.
        end_pic_show(if (i & 1) != 0 { 2 } else { 1 });
    }
}

fn end_bad() {
    end_pics_load_palette_show("ed2a.grp");
    grp_palette_settone(200); // (redundant, we white in anyway)
    end_pic_white_in_and_delay(0, 5, 120);

    if unsafe { end_flag } == ES_JIGOKU {
        shake_then_boom(64, 16);
        shake_then_boom(32, 32);
        graph_scrollup(0);
        frame_delay(50);

        end_pic_show_and_delay(3, 100);
        pic_caption_type_2(END_BAD_LINE_1, END_BAD_LINE_2_JIGOKU, 0);
    } else {
        const WHITE_OUT_STEP: i16 = 5;

        end_pics_load_palette_show("ed4a.grp");

        for _ in 0..20 {
            end_pic_show_and_delay(0, 3);
            end_pic_show_and_delay(1, 3);
        }
        for i in 0..((200 - 100) / WHITE_OUT_STEP) {
            end_pic_show_and_delay(0, 3);
            end_pic_show_and_delay(1, 3);
            grp_palette_settone(100 + (i * WHITE_OUT_STEP));
        }
        end_pic_white_in_and_delay(2, 5, 200);
        end_pic_show_and_delay(3, 100);
        pic_caption_type_2(END_BAD_LINE_1, END_BAD_LINE_2_MAKAI, 0);
    }
    frame_delay(FINAL_DELAY_FRAMES);
}

fn end_good() {
    const WHITE_IN_STEP: i16 = 5;
    const WHITE_OUT_STEP: i16 = 10;

    end_pics_load_palette_show("ed3a.grp");

    grp_palette_settone(200);
    for i in 0..((200 - 100) / WHITE_IN_STEP) {
        end_pic_show_and_delay(0, 8);
        end_pic_show_and_delay(1, 8);
        grp_palette_settone(200 - (i * WHITE_IN_STEP));
    }
    grp_palette_settone(100);

    for _ in 0..10 {
        end_pic_show_and_delay(0, 8);
        end_pic_show_and_delay(1, 8);
    }

    for i in 0..((200 - 100) / WHITE_OUT_STEP) {
        end_pic_show_and_delay(i & 1, 8);
        grp_palette_settone(100 + (i * WHITE_OUT_STEP));
    }
    grp_palette_settone(200);

    if unsafe { end_flag } == ES_MAKAI {
        end_good_makai();
    } else {
        end_good_jigoku();
    }
}

fn end_good_jigoku() {
    end_pics_load_palette_show("ed3b.grp");
    end_pic_white_in_and_delay(0, 4, 250);
    end_pic_show_and_delay(1, 200);
    end_pic_show_and_delay(2, 150);
    end_pic_show_and_delay(3, 150);
    pic_caption_type_2(END_GOOD_LINE_1, END_GOOD_LINE_2_JIGOKU, 0);
    frame_delay(FINAL_DELAY_FRAMES);
}

fn end_good_makai() {
    end_pics_load_palette_show("ed5a.grp");
    end_pic_white_in_and_delay(0, 4, 300);

    for _ in 0..15 {
        end_pic_show_and_delay(1, 8);
        end_pic_show_and_delay(2, 8);
    }

    end_pics_load_palette_show("ed5b.grp");
    end_pic_show_and_delay(0, 150);
    end_pic_show_and_delay(1, 100);
    end_pic_show_and_delay(2, 100);
    end_pic_show_and_delay(3, 100);

    end_pics_load_palette_show("ed5c.grp");
    end_pic_show_and_delay(0, 100);
    end_pic_show_and_delay(1, 150);
    end_pic_show_and_delay(2, 150);
    pic_caption_type_2(END_GOOD_LINE_1, END_GOOD_LINE_2_MAKAI, 0);
    frame_delay(FINAL_DELAY_FRAMES);
}
// -------

// Boss slideshow
// --------------

const BOSS_SLIDE_DELAY: u16 = 150;
const BOSS_TEXT_DELAY: u16 = 50;

fn boss_slide_next(quarter: i16) {
    frame_delay(BOSS_SLIDE_DELAY);
    grp_palette_black_out(5);
    z_graph_clear();
    end_pic_show(quarter);
    grp_palette_black_in(5);
    frame_delay(BOSS_TEXT_DELAY);
}

fn boss_slides_animate() {
    end_done();

    let makai = unsafe { end_flag } == ES_MAKAI;
    end_pics_load_palette_show(if makai { "endb_a.grp" } else { "endb_b.grp" });
    end_pic_show(0);
    grp_palette_settone(100);
    frame_delay(BOSS_TEXT_DELAY);

    // ZUN calculated with one extra romaji? Was this character originally
    // called "ShinGyoku" after all?!
    pic_caption_type_2(SLIDES_TITLE_5, SLIDES_BOSS_5, 1);

    boss_slide_next(1);
    let boss = if makai { SLIDES_BOSS_10_MAKAI } else { SLIDES_BOSS_10_JIGOKU };
    pic_caption_type_2(SLIDES_TITLE_10, boss, 0);

    boss_slide_next(2);
    let boss = if makai { SLIDES_BOSS_15_MAKAI } else { SLIDES_BOSS_15_JIGOKU };
    pic_caption_type_2(SLIDES_TITLE_15, boss, 0);

    boss_slide_next(3);
    let boss = if makai { SLIDES_BOSS_20_MAKAI } else { SLIDES_BOSS_20_JIGOKU };
    pic_caption_type_2(SLIDES_TITLE_20, boss, 0);

    frame_delay(BOSS_SLIDE_DELAY);
}
// --------------

// Verdict screen
// --------------

const FX_TITLE: i16 = FX_WEIGHT_HEAVY | 2;

const VERDICT_LEFT: screen_x_t = 296;

fn verdict_line_top(i: i16) -> screen_y_t {
    i * (GLYPH_H * 2)
}

/// Both of the original macros needlessly print stuff to VRAM.
fn verdict_line_render(i: i16, text: &str) {
    graph_printf_fx(VERDICT_LEFT, verdict_line_top(i), COL_TYPE, text);
    frame_delay(30);
}

/// `verdict_title_calculate_and_render()`'s skill score
pub fn verdict_skill() -> i16 {
    let mut skill: i16 = 0;
    unsafe {
        // ZUN bug: The original compares these as signed values.
        let score_s = score as score_t;
        let highest = score_highest;

        if score_s >= 2500000 {
            skill += 10;
        } else if score_s >= 2000000 {
            skill += 8;
        } else if score_s >= 1500000 {
            skill += 6;
        } else if score_s >= 1000000 {
            skill += 4;
        } else if score_s >= 500000 {
            skill += 2;
        }

        if highest >= 3000000 {
            skill += 10;
        } else if highest >= 2600000 {
            skill += 8;
        } else if highest >= 2200000 {
            skill += 6;
        } else if highest >= 1800000 {
            skill += 4;
        } else if highest >= 1400000 {
            skill += 2;
        }

        skill += match continues_total {
            0 => 30,
            ..=2 => 10,
            3..=4 => 8,
            5..=6 => 6,
            7..=8 => 4,
            9..=10 => 2,
            11..=12 => 0,
            13..=14 => -2,
            15..=16 => -4,
            17..=18 => -6,
            19..=20 => -8,
            _ => -10,
        };

        match rank as rank_t {
            RANK_LUNATIC => skill += 50,
            RANK_HARD => skill += 30,
            RANK_NORMAL => skill += 10,
            RANK_EASY => skill -= 10,
            _ => {}
        }

        if end_flag == ES_JIGOKU {
            skill += 5;
        }

        match credit_lives_extra {
            4 => skill -= 10,
            3 => skill -= 5,
            1 => skill += 5,
            0 => skill += 10,
            _ => {}
        }
    }
    skill
}

fn verdict_title_calculate_and_render() {
    let skill = verdict_skill();
    let group = irand() as usize % VERDICT_GROUPS;
    let level: usize = if skill >= 80 {
        5
    } else if skill >= 60 {
        4
    } else if skill >= 40 {
        3
    } else if skill >= 20 {
        2
    } else if skill >= 0 {
        1
    } else {
        0
    };

    let title_left_offset = shiftjis_w("    ");
    let title_padded_w = shiftjis_w(VERDICT_TITLE_PADDED);
    graph_printf_fx(
        VERDICT_LEFT - title_left_offset + title_padded_w,
        verdict_line_top(12),
        FX_TITLE,
        VERDICT_TITLES[group][level],
    );
}

fn verdict_animate_and_regist_menu() {
    // (Including the spaces of GAME_VER " " and GAME_TITLE "  ".)
    let verdict_w = shiftjis_w(VERDICT_RANK) + shiftjis_w("LUNATIC");
    let game_right = VERDICT_LEFT + verdict_w - shiftjis_w("  ");
    let game_version_left = game_right - shiftjis_w(GAME_VERSION);
    let game_ver_left = game_version_left - (shiftjis_w(GAME_VER) + shiftjis_w(" "));
    let game_title_left = game_ver_left - (shiftjis_w(GAME_TITLE) + shiftjis_w("  "));

    grp_palette_black_out(10);

    graph_accesspage_func(1);
    grp_put_palette_show(REGIST_BG_CLEARED);
    graph_copy_accessed_page_to_other();

    graph_accesspage_func(0);
    grp_palette_black_in(8);

    graph_type_kanji(game_title_left, verdict_line_top(1), GAME_TITLE);
    graph_type_ank(game_ver_left, verdict_line_top(1), GAME_VER);
    graph_type_ank(game_version_left, verdict_line_top(1), GAME_VERSION);
    frame_delay(30);

    let (rank_cur, highest, score_cur, per_scene, total, flag) = unsafe {
        (rank, score_highest, score, continues_per_scene, continues_total, end_flag)
    };
    let makai = flag == ES_MAKAI;

    verdict_line_render(
        2,
        &format!("{}{}", VERDICT_RANK, RANKS_CAPS_CENTERED[rank_cur as usize]),
    );
    verdict_line_render(3, &format!("{}{:7}", VERDICT_SCORE_HIGHEST, highest as u32));
    verdict_line_render(4, &format!("{}{:7}", VERDICT_SCORE, score_cur));

    verdict_line_render(5, VERDICT_SCENE_CONTINUES);

    let scene_labels = if makai {
        [VERDICT_SHRINE, VERDICT_MAKAI_1, VERDICT_MAKAI_2, VERDICT_MAKAI_3]
    } else {
        [VERDICT_SHRINE, VERDICT_JIGOKU_1, VERDICT_JIGOKU_2, VERDICT_JIGOKU_3]
    };
    for (i, label) in scene_labels.iter().enumerate() {
        verdict_line_render(6 + i as i16, &format!("{}{:3}", label, per_scene[i] as u32));
    }
    let total_label = if makai { VERDICT_MAKAI_TOTAL } else { VERDICT_JIGOKU_TOTAL };
    verdict_line_render(10, &format!("{}{:5}", total_label, total as u32));

    graph_type_ank(VERDICT_LEFT, verdict_line_top(11), VERDICT_THANKYOU);

    graph_printf_fx(
        VERDICT_LEFT - shiftjis_w("    "),
        verdict_line_top(12),
        FX_TITLE,
        VERDICT_TITLE,
    );
    frame_delay(50);

    verdict_title_calculate_and_render();

    let mut timeout: i16 = 0;
    frame_delay(100);
    input_reset_sense();
    loop {
        let timed_out = timeout >= 2000;
        timeout += 1;
        if timed_out || unsafe { input_ok || input_shot } {
            break;
        }
        input_sense(false);
        frame_delay(1);
    }

    // Unblit all text
    graph_accesspage_func(1);
    graph_copy_accessed_page_to_other();
    graph_accesspage_func(0);

    grp_palette_settone(50);
    regist_colors_set();
    let cleared = if makai { SCOREDAT_CLEARED_MAKAI } else { SCOREDAT_CLEARED_JIGOKU };
    regist_menu(score_cur as score_t, cleared, &SCOREDAT_ROUTE_CLEAR);
    end_resident_clear();
}
// --------------
