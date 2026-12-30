//! Port of th01/shiftjis/end.hpp

// Endings
// -------

pub const END_BAD_LINE_1: &str = "Try to 'No continue'!!";
pub const END_BAD_LINE_2_MAKAI: &str = "      Bad Ending1     ";
pub const END_BAD_LINE_2_JIGOKU: &str = "      Bad Ending2     ";
pub const END_GOOD_LINE_1: &str = "Congratulations!";
pub const END_GOOD_LINE_2_MAKAI: &str = "     Good Ending1     ";
pub const END_GOOD_LINE_2_JIGOKU: &str = "     Good Ending2     ";
// -------

// Boss slideshow
// --------------

pub const SLIDES_TITLE_5: &str = "STAGE 5 BOSS";
pub const SLIDES_TITLE_10: &str = "STAGE 10 BOSS";
pub const SLIDES_TITLE_15: &str = "STAGE 15 BOSS";
pub const SLIDES_TITLE_20: &str = "STAGE 20 BOSS";
pub const SLIDES_BOSS_5: &str = "Gatekeeper 'SinGyoku'";
pub const SLIDES_BOSS_10_MAKAI: &str = "EvilEyes 'YuugenMagan'";
pub const SLIDES_BOSS_10_JIGOKU: &str = "Revengeful Ghost 'Mima'";
pub const SLIDES_BOSS_15_MAKAI: &str = "Innocence Devil 'Elis'";
pub const SLIDES_BOSS_15_JIGOKU: &str = "HellMoon 'Kikuri'";
pub const SLIDES_BOSS_20_MAKAI: &str = "Angel of Death'Sariel'";
pub const SLIDES_BOSS_20_JIGOKU: &str = "Astral Knight 'Konngara'";
// --------------

// Verdict screen
// --------------

pub const VERDICT_RANK: &str = "難易度　　　　　　　　　　  ";
pub const VERDICT_SCORE_HIGHEST: &str = "今回の最高得点　　　　　　  ";
pub const VERDICT_SCORE: &str = "最終得点　　　　　　　　　  ";
pub const VERDICT_SCENE_CONTINUES: &str = "コンティニュー回数";
pub const VERDICT_SHRINE: &str = "　神社　　　　（１面～５面） 　 ";
pub const VERDICT_MAKAI_1: &str = "　ゲート　　　（６面～１０面）  ";
pub const VERDICT_MAKAI_2: &str = "  ヴィナの廃墟（１１面～１５面）";
pub const VERDICT_MAKAI_3: &str = "  堕ちたる神殿（１５面～２０面）";
pub const VERDICT_JIGOKU_1: &str = "　祠　　　　　（６面～１０面）  ";
pub const VERDICT_JIGOKU_2: &str = "　炎の腐界　　（１１面～１５面）";
pub const VERDICT_JIGOKU_3: &str = "　静かなる神殿（１５面～２０面）";
pub const VERDICT_MAKAI_TOTAL: &str = "  魔界ルート総合　　　　　　  ";
pub const VERDICT_JIGOKU_TOTAL: &str = "　地獄ルート総合　　　　　　　";
pub const VERDICT_THANKYOU: &str = "    Thank you for Playing !! ";
/// (yes, outdented by 4 spaces)
pub const VERDICT_TITLE: &str = "★★★あなたの称号★★★";

/// [VERDICT_TITLE] "    "
pub const VERDICT_TITLE_PADDED: &str = "★★★あなたの称号★★★    ";

pub const VERDICT_GROUPS: usize = 3;
pub const VERDICT_LEVELS: usize = 6;
pub const VERDICT_TITLES: [[&str; VERDICT_LEVELS]; VERDICT_GROUPS] = [
    [
        "　モンキー　",
        "　類人猿",
        "ホモサピエンス",
        "　超人",
        "　靈神　",
        "　神を超越",
    ],
    [
        "お子様ゲーマー",
        "似非スコアラー",
        "ミドルスコアラー",
        "ハイスコアラー",
        "スーパーゲーマー",
        "ゲーマーを超越",
    ],
    [
        "腐ったみかん",
        "ザックームの実",
        "禁断の林檎",
        "世界樹の葉",
        "黄帝九鼎神丹経",
        "　アムリタ",
    ],
];
// --------------
