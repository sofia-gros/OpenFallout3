//! RaceSexMenu のスライダー定義表 (形状 55 件・色調・
//! 髪色プリセット)。根拠は race_sex のモジュール冒頭注記。

use super::race_sex::list;

/// スライダー整数化の倍率 (DAT_00dc2d10 = 10.0、exe 実測)。
pub const SLIDER_SCALE: f32 = 10.0;
/// 形状・色調スライダーの既定範囲 (モジュール冒頭の注記参照)。
pub const MORPH_MIN: f32 = -3.0;
pub const MORPH_MAX: f32 = 3.0;

/// 形状スライダー定義 (FGGS 係数インデックス順、55 件)。
/// (所属リスト, ラベルキー, min, max)。None は原典でも
/// スライダーが生成されないインデックス (グループ 20)。
/// 根拠: FUN_0066e7b0 の shapes[55] 表 (ラベルスロットは
/// exe 文字列テーブルの実測解決)。
pub const SHAPE_SLIDERS: [Option<(usize, &str, f32, f32)>; 55] = [
    Some((list::BROW, "sRSMShapeOption01", MORPH_MIN, MORPH_MAX)), // 0
    Some((list::BROW, "sRSMShapeOption02", MORPH_MIN, MORPH_MAX)), // 1
    Some((list::BROW, "sRSMShapeOption03", MORPH_MIN, MORPH_MAX)), // 2
    Some((list::CHEEKS, "sRSMShapeOption04", MORPH_MIN, MORPH_MAX)), // 3
    Some((list::CHEEKS, "sRSMShapeOption05", MORPH_MIN, MORPH_MAX)), // 4
    None, // 5
    Some((list::CHEEKS, "sRSMShapeOption07", MORPH_MIN, MORPH_MAX)), // 6
    None, // 7
    Some((list::CHIN, "sRSMShapeOption09", MORPH_MIN, MORPH_MAX)), // 8
    Some((list::CHIN, "sRSMShapeOption10", MORPH_MIN, MORPH_MAX)), // 9
    None, // 10
    Some((list::CHIN, "sRSMShapeOption12", MORPH_MIN, MORPH_MAX)), // 11
    None, // 12
    Some((list::CHIN, "sRSMShapeOption14", MORPH_MIN, MORPH_MAX)), // 13
    None, // 14
    Some((list::EYES, "sRSMShapeOption16", MORPH_MIN, MORPH_MAX)), // 15
    Some((list::EYES, "sRSMShapeOption13", MORPH_MIN, MORPH_MAX)), // 16
    None, // 17
    Some((list::EYES, "sRSMShapeOption19", MORPH_MIN, MORPH_MAX)), // 18
    None, // 19
    None, // 20
    Some((list::GENERAL, "sRSMShapeOption22", -2.0, 2.0)), // 21
    None, // 22
    Some((list::GENERAL, "sRSMShapeOption06", -2.0, 2.0)), // 23
    Some((list::FOREHEAD, "sRSMShapeOption13", MORPH_MIN, MORPH_MAX)), // 24
    Some((list::FOREHEAD, "sRSMShapeOption14", MORPH_MIN, MORPH_MAX)), // 25
    Some((list::FOREHEAD, "sRSMShapeOption27", MORPH_MIN, MORPH_MAX)), // 26
    Some((list::JAW, "sRSMShapeOption11", MORPH_MIN, MORPH_MAX)), // 27
    Some((list::JAW, "sRSMShapeOption15", MORPH_MIN, MORPH_MAX)), // 28
    Some((list::JAW, "sRSMShapeOption30", MORPH_MIN, MORPH_MAX)), // 29
    Some((list::JAW, "sRSMShapeOption07", MORPH_MIN, MORPH_MAX)), // 30
    None, // 31
    None, // 32
    None, // 33
    None, // 34
    Some((list::MOUTH, "sRSMShapeOption36", MORPH_MIN, MORPH_MAX)), // 35
    None, // 36
    None, // 37
    None, // 38
    Some((list::MOUTH, "sRSMShapeOption40", MORPH_MIN, MORPH_MAX)), // 39
    None, // 40
    Some((list::NOSE, "sRSMShapeOption42", MORPH_MIN, MORPH_MAX)), // 41
    None, // 42
    Some((list::NOSE, "sRSMShapeOption16", MORPH_MIN, MORPH_MAX)), // 43
    Some((list::NOSE, "sRSMShapeOption45", MORPH_MIN, MORPH_MAX)), // 44
    Some((list::NOSE, "sRSMShapeOption46", MORPH_MIN, MORPH_MAX)), // 45
    None, // 46
    Some((list::NOSE, "sRSMShapeOption48", MORPH_MIN, MORPH_MAX)), // 47
    None, // 48
    Some((list::NOSE, "sRSMShapeOption50", MORPH_MIN, 3.0)), // 49 (max は DAT_00db886c)
    None, // 50
    None, // 51
    None, // 52
    Some((list::NOSE, "sRSMShapeOption54", MORPH_MIN, 3.0)), // 53 (同上)
    None, // 54
];

/// 色調スライダーの構築順 (FGTS 係数インデックス列)。
/// 原典 FUN_0066e7b0 はこの順でリスト 19 (Tone) へ生成する。
pub const TONE_ORDER: [usize; 12] = [29, 28, 30, 31, 8, 9, 18, 27, 22, 5, 6, 3];

/// 色調スライダーのラベルキー (FGTS 係数インデックス →
/// 文字列テーブルキー)。TONE_ORDER の対象のみ意味を持つ。
pub fn tone_label_key(index: usize) -> Option<&'static str> {
    Some(match index {
        29 => "sRSMToneOption24",
        28 => "sRSMToneOption01",
        30 => "sRSMToneOption25",
        31 => "sRSMToneOption26",
        8 => "sRSMEyeSockets",
        9 => "sEyebrows",
        18 => "sEyeliner",
        27 => "sNose",
        22 => "sLips",
        5 => "sRSMToneOption06",
        6 => "sCheeks",
        3 => "sBeard",
        _ => return None,
    })
}

/// 髪色プリセットの RGB (設定 iHairColor00..15 の exe 内蔵
/// 既定値、全 16 件を exe バイナリから実測。格納は
/// B<<16|G<<8|R で、読み出しは FUN_0066ffc0 の代入順
/// (R = 低位バイト) に従う)。
pub const HAIR_COLOR_PRESETS: [[u8; 3]; 16] = [
    [0x7e, 0x7e, 0x7e], // 00 Bleached (0x7e7e7e)
    [0x39, 0x37, 0x37], // 01 Brown (0x373739)
    [0x21, 0x1f, 0x1f], // 02 Chocolate (0x1f1f21)
    [0x7a, 0x72, 0x41], // 03 Platinum (0x41727a)
    [0x85, 0x6c, 0x47], // 04 Cornsilk (0x476c85)
    [0x5c, 0x49, 0x36], // 05 Suede (0x36495c)
    [0x4d, 0x47, 0x33], // 06 Pecan (0x33474d)
    [0x4d, 0x2f, 0x2b], // 07 Auburn (0x2b2f4d)
    [0x66, 0x3e, 0x2d], // 08 Ginger (0x2d3e66)
    [0x81, 0x6a, 0x41], // 09 Honey (0x416a81)
    [0x6a, 0x43, 0x0f], // 10 Gold (0x0f436a)
    [0x40, 0x1f, 0x1e], // 11 Rosewood (0x1e1f40)
    [0x22, 0x23, 0x2d], // 12 Black (0x2d2322)
    [0x31, 0x2c, 0x22], // 13 Chestnut (0x222c31)
    [0x6e, 0x6e, 0x6e], // 14 Steel (0x6e6e6e)
    [0x7c, 0x66, 0x52], // 15 Champagne (0x52667c)
];

