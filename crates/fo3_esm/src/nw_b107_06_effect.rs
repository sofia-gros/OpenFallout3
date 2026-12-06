//! 効果 (MagicItem / EffectSetting) 系の行。

#[derive(Debug, PartialEq)]
pub struct EffectSetting {
    pub base_cost: f32, pub speed: f32, pub actor_value: i32, pub skill: i32,
    pub resistance: i32, pub flags: u32, pub associated: u32, pub counter_count: u32,
    pub light: u32, pub shader: u32, pub enchant_shader: u32, pub cast_sound: u32,
    pub bolt_sound: u32, pub hit_sound: u32, pub area_sound: u32,
    pub enchantment_factor: f32, pub barter_factor: f32, pub archetype: u32,
    pub form_type: u8,
}
/// 00404f20: 効果設定の既定構築。順序: baseCost=0, speed=1, actorValue/skill/resistance=-1,
/// flags/associated/counterCount/light/shader/enchantShader/各種 sound=0,
/// enchantmentFactor/barterFactor はグローバルシーム値, archetype=0, callback/predicate=0,
/// counterEffects 空, formType=0x10。
pub fn r00404f20_effect_setting_new(enchantment_factor: f32, barter_factor: f32) -> EffectSetting {
    EffectSetting {
        base_cost: 0.0, speed: 1.0, actor_value: -1, skill: -1, resistance: -1,
        flags: 0, associated: 0, counter_count: 0, light: 0, shader: 0, enchant_shader: 0,
        cast_sound: 0, bolt_sound: 0, hit_sound: 0, area_sound: 0,
        enchantment_factor, barter_factor, archetype: 0, form_type: 0x10,
    }
}

/// 004046e0 (部分): 効果設定の確定。呼び出し順 (基底確定→説明→名前→アイコン 'NOCI'→
/// モデル 'LDOM','TDOM') と ID 化する 3 フィールドの順序を着地。残りはシーム。
pub fn r004046e0_finalize_effect(
    fields: &mut [u32; 3],
    mut call: impl FnMut(u8, &[u32]),
    to_id: &mut dyn FnMut(u32) -> u32,
) {
    call(0, &[]);
    call(1, &[]);
    call(2, &[]);
    call(3, &[0x4e4f4349]);
    call(4, &[0x4c444f4d, 0x54444f4d]);
    for f in fields.iter_mut() { *f = to_id(*f); }
}

/// 00403cf0 (部分): 効果説明文の構築。書式化の本体 (単位換算 h/m/s、符号反転、
/// 倍率適用、"、" 連結、書式シーム) は本体トレースどおりだが、文字列処理の
/// 詳細はシームに分離し、ここでは走査順序と振り分け (即時文字列化 vs リスト追加) を着地。
pub fn r00403cf0_build_description(
    effects: &[Option<(bool, bool)>], // (未準備, テキスト化フラグ)
    mut call: impl FnMut(u8, usize),
) {
    for (i, e) in effects.iter().enumerate() {
        let Some((not_ready, textual)) = e else { break };
        if *not_ready {
            if *textual { call(0, i); } else { call(1, i); }
        }
    }
    call(2, 0); // 後段リストの書式化走査
}

/// 00404120 (部分): ネイティブ効果の初期化。Initialized なら即帰る。
/// 関連フォーム条件 ((表フラグ&0x7c) かつ !(f58&0x180000)) を満たせば f60 を解決し、
/// 続く 7 フィールドを順に解決する。各解決は (変換→引き当て→失敗時警告) の順。
/// フィールド解決の詳細はシーム、順序と条件は着地。
pub fn r00404120_init_native_effect(
    initialized: bool, table_flags: u8, f58: u32, fields: &[u32; 8],
    resolve: &mut dyn FnMut(u8, u32) -> u32, warn: &mut dyn FnMut(u8, u32),
) -> [u32; 8] {
    let mut out = *fields;
    if initialized { return out; }
    if (table_flags & 0x7c) != 0 && (f58 & 0x180000) == 0 {
        if out[0] != 0 {
            out[0] = resolve(0, out[0]);
            if out[0] == 0 { warn(0, fields[0]); }
        }
    } else {
        out[0] = 0;
    }
    for i in 1..8 {
        if out[i] != 0 {
            out[i] = resolve(i as u8, out[i]);
            if out[i] == 0 { warn(i as u8, fields[i]); }
        }
    }
    out
}

/// 004050d0: 合計の計算。管理者シームが真なら total=6。total+=4。
/// ノード列で Flag が真の項目ごとに total+=4。最後に記録シーム (条件付き) は呼び出し側。
pub fn r004050d0_total(manager_active: bool, item_flags: &[bool]) -> i32 {
    let mut total = 0i32;
    if manager_active { total = 6; }
    total += 4;
    for f in item_flags { if *f { total += 4; } }
    total
}
/// 00405170: ノード列の各項目へ slot10(1) を呼び、最後にリスト破棄シーム。
pub fn r00405170_touch_all(items: &[u32], touch: &mut dyn FnMut(u32), clear: &mut dyn FnMut()) {
    for v in items { touch(*v); }
    clear();
}
/// 004051a0: ノード列の各項目へ slot88 シーム。
pub fn r004051a0_touch_all(items: &[u32], touch: &mut dyn FnMut(u32)) {
    for v in items { touch(*v); }
}
/// 00405220: item があればリスト除去シームへ渡す。
pub fn r00405220_remove(item: Option<u32>, remove: &mut dyn FnMut(u32)) {
    if let Some(v) = item { remove(v); }
}

/// 00405240 (部分): 効果設定の生成。既存 ID があれば 0。生成・登録の詳細はシーム。
pub fn r00405240_create_effect(existing: bool, create: &mut dyn FnMut() -> Option<u32>) -> Option<u32> {
    if existing { return None; }
    create()
}
/// 00405340 (部分): 組み込み効果設定の一括登録。登録呼び出し列の先頭定数は
/// トレースのもの (0x14a ScriptEffect 等)。全列はシームへ委ね、件数のみ着地しない
/// (発明を避け、本体はシームとして記録)。
pub fn r00405340_register_builtins(register_all: &mut dyn FnMut()) { register_all(); }

/// 00406400 (部分): ロード進行の本体はシーム。
pub fn r00406400_load_magic(immediate: bool, seam: &mut dyn FnMut(bool)) { seam(immediate); }
/// 004068c0 (部分): 解放処理の本体はシーム。
pub fn r004068c0_release_magic(release: bool, seam: &mut dyn FnMut(bool)) { seam(release); }
/// 00406d90 (部分): ロード/解放の振り分け本体はシーム。
pub fn r00406d90_load_or_release(seam: &mut dyn FnMut()) { seam(); }
/// 00407680 (部分): ファイルからの形式読み取り (チャンク分岐) 本体はシーム。
pub fn r00407680_load_form(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 00407960 (部分): ファイルからの物体読み取り本体はシーム。
pub fn r00407960_load_object(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 00407c30 (部分): 組み込み音声等の初期化本体はシーム。
pub fn r00407c30_init_builtins(seam: &mut dyn FnMut()) { seam(); }

/// 00407600: 変換シームで相手を得たら、基底取り込み→構成要素コピー→部分コピーの順。
pub fn r00407600_copy_from(arg: i32, cast: &mut dyn FnMut(i32) -> bool, mut call: impl FnMut(u8)) {
    if cast(arg) { call(0); call(1); call(2); }
}
/// 004078e0: 変換できなければ即帰る。できれば基底取り込み→構成要素コピー→部分コピーの順。
pub fn r004078e0_copy_from(arg: i32, cast: &mut dyn FnMut(i32) -> bool, mut call: impl FnMut(u8)) {
    if !cast(arg) { return; }
    call(0); call(1); call(2);
}
