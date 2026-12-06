//! 007c93e0〜007cbcb0 区間: 保存/読込の書式列と衝突登録の下書き。
//! 保存系は「どのフィールドを何バイトでどの順に書くか」がトレースの本体なので、
//! 書き込み列をそのまま検証可能な列として表す。

use crate::b121::common::{CallLog, Vec3};

/// 書き込み/読み込み1件（フィールド名, バイト数）。
pub type IoOp = (&'static str, u32);

/// 行118: 発射体の保存列。基底保存の後、固定順でフィールドを書き、
/// 原因参照は存在すれば参照ID、無ければ 0xFFFFFFFF を書く。
/// 末尾でリスト要素数を数えて書き戻す。
pub fn va007c93e0_save_ops(cause_present: bool, unk144_present: bool, list_items: &[bool]) -> Vec<String> {
    let mut ops: Vec<String> = vec!["base_save".into()];
    for (name, size) in [
        ("wordC8", 4), ("floatCC", 4), ("floatD4", 4), ("floatD0", 4), ("floatD8", 4),
        ("floatDC", 4), ("floatE0", 4), ("floatE4", 4), ("floatE8", 4),
    ] {
        ops.push(format!("write({},{},0)", name, size));
    }
    for name in ["wordF8", "wordFC", "word100"] {
        ops.push(format!("write_ref({},0)", name));
    }
    ops.push("write(position,12,0)".into());
    ops.push("write(float110,4,0)".into());
    ops.push("write(byte118,1,0)".into());
    ops.push("write(float124,4,0)".into());
    ops.push("write_block(transform,36,0)".into());
    ops.push("write(transform.translation,12,0)".into());
    ops.push("write(transform.scale,4,0)".into());
    for name in ["floatEC", "floatF0", "floatF4"] {
        ops.push(format!("write({},4,0)", name));
    }
    ops.push(format!("write(cause_ref={},4,0)", if cause_present { "id" } else { "0xFFFFFFFF" }));
    ops.push(format!("write(has_unk144={},1,0)", unk144_present));
    if unk144_present {
        ops.push("save_unk144".into());
    }
    let mut count = 0;
    for (i, present) in list_items.iter().enumerate() {
        if *present {
            ops.push(format!("save_list_item[{}]", i));
            count += 1;
        }
    }
    ops.push(format!("write_count_back({})", count));
    ops.push("write(byte90,1,0)".into());
    ops
}

/// 行120: 読込。基底読込の後、版が14以上なら一覧読込シームを呼ぶ。
pub fn va007c9720_load(version: u32, log: &mut CallLog) {
    log.call("base_load");
    if version >= 14 {
        log.call("load_entries");
    }
}

/// 行122: 位置状態の構築。2つの 0 と原点シーム値で初期化される（本体は空）。
pub fn va007c9ab0_ctor(zero_vec: Vec3) -> (i32, i32, Vec3) {
    (0, 0, zero_vec)
}

/// 行123: 目標位置の解決。対象があれば変換シーム、対象が無く記録保持者があれば
/// 記録位置（記録位置が無ければ代替シーム値）、無ければ保持者の位置。
pub fn va007c9ae0_target_pos(
    has_target: bool,
    target_pos: Vec3,
    has_object: bool,
    has_record: bool,
    record_pos: Option<Vec3>,
    object_pos: Vec3,
    zero_vec: Vec3,
    fallback_pos: Vec3,
) -> Vec3 {
    let mut result = zero_vec;
    if has_target {
        result = target_pos;
    } else if has_object {
        if has_record {
            result = record_pos.unwrap_or(fallback_pos);
        } else {
            result = object_pos;
        }
    }
    result
}

/// 行125: 名前付きオブジェクト探索の再帰。種別が合えば位置を写して真、
/// ノードなら子を順に再帰し、見つかった時点で止まる。
pub struct SearchNode {
    pub is_kind: bool,
    pub world_translate: Vec3,
    pub is_node: bool,
    pub children: Vec<SearchNode>,
}

/// 行125本体。
pub fn va007c9cd0_find(node: &SearchNode, out: &mut Vec3) -> bool {
    let mut found = false;
    if node.is_kind {
        found = true;
        *out = node.world_translate;
    }
    if node.is_node {
        let mut i = 0;
        while !found && i < node.children.len() {
            if va007c9cd0_find(&node.children[i], out) {
                found = true;
            }
            i += 1;
        }
    }
    found
}

/// 行130: 移動量の計算。混合係数 v と速度から縦方向ベクトルを作り適用シームへ。
pub fn va007ca970_move(v: f32, base_speed: f64, fallback_const: f32, unk_c8: f32, f: f32, log: &mut CallLog) -> Vec3 {
    let ptr = ((v as f64 * base_speed) + (1.0 - v) as f64 * fallback_const as f64) as f32 * unk_c8;
    let form = Vec3::new(0.0, ptr * f, 0.0);
    log.call("apply_move");
    form
}

/// 行132: コピー代入。基底コピーシームの後に unk50 を写し、自身を返す。
pub fn va007cb010_assign(unk50: &mut i32, src_unk50: i32, log: &mut CallLog) {
    log.call("base_copy17");
    *unk50 = src_unk50;
}

/// 行135: 破棄。一覧が空になるまで先頭要素を削除し、2つの保持物を解放する。
pub fn va007cb5d0_destroy(list_len: usize, has118: bool, has138: bool, log: &mut CallLog) {
    for _ in 0..list_len {
        log.call("delete_head");
        log.call("remove_head");
    }
    if has118 {
        log.call("release118");
    }
    if has138 {
        log.call("delete138");
    }
}

/// 行136: 発射体の読込列（版分岐つき）。読込順とサイズ、版条件を列で表す。
pub fn va007cb6a0_load_ops(version: u32, has_extra: bool, extra_count: usize, impact_count: usize) -> Vec<String> {
    let mut ops: Vec<String> = vec!["base_load".into()];
    for name in ["m_c0", "m_c4", "m_cc", "m_c8", "m_d0", "m_d4", "m_d8", "m_dc", "m_e0"] {
        ops.push(format!("read({},4)", name));
    }
    ops.push("resolve_weapon".into());
    ops.push("read_ref(m_f4)".into());
    ops.push("read_ref(m_f8)".into());
    ops.push("read(m_fc,12)".into());
    ops.push("read(m_108,4)".into());
    ops.push("read(m_110,1)".into());
    ops.push("read(m_11c,4)".into());
    ops.push("read_block(m_8c,36)".into());
    if version >= 13 {
        ops.push("read(m_8c.translate,12)".into());
        ops.push("read(m_8c.scale,4)".into());
    }
    if version >= 8 {
        ops.push("read(m_e4,4)".into());
        ops.push("read(m_e8,4)".into());
    }
    if version >= 14 {
        ops.push("read(m_ec,4)".into());
    }
    ops.push("read(cause_id,4)".into());
    ops.push("resolve_cause".into());
    if version >= 3 {
        ops.push("read(has_extra,1)".into());
        if has_extra {
            ops.push("load_extra".into());
            if extra_count == 0 {
                ops.push("delete_extra".into());
            }
        }
    }
    if version >= 14 {
        for _ in 0..impact_count {
            ops.push("load_impact".into());
            ops.push("append_impact".into());
        }
    }
    if version >= 16 {
        ops.push("read(m_88,1)".into());
    }
    ops
}

/// 行137: 手続きの再初期化。一覧を空にし、数値群を初期値へ戻し、
/// 保持物を解放して、引数の bit2 が立っていれば更新シームを呼ぶ。
pub fn va007cba30_reinit(list_len: usize, has118: bool, has13c: bool, arg_bit2: bool, zero_vec: Vec3, log: &mut CallLog) -> [f32; 8] {
    log.call("base_reinit");
    for _ in 0..list_len {
        log.call("delete_head");
        log.call("remove_head");
    }
    let vals = [0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]; // c0,c4,c8,cc,d0,d4,108,d8 の順
    let _ = zero_vec;
    log.call("clear_vec_c");
    log.call("clear_list_10c");
    log.call("clear_list_114");
    if has118 {
        log.call("release118");
    }
    log.call("reset_sub8c");
    if has13c {
        log.call("release13c");
    }
    if arg_bit2 {
        log.call("refresh");
    }
    vals
}

/// 行138: 交差判定。対象が無く、またはフラグ bit1 が無ければ false。
/// 開始高度が基準より上で終端高度が基準以下なら、その比を書き true。
pub fn va007cbc10_cross(has_a: bool, flags24: u32, v1: f32, start_z: f32, pos_z: f32, scale_const: f32) -> Option<f32> {
    if !has_a {
        return None;
    }
    if flags24 & 2 == 0 {
        return None;
    }
    let start = start_z * scale_const;
    if start > v1 && pos_z <= v1 {
        return Some((v1 - start) / (pos_z - start));
    }
    None
}

/// 行119（部分）: セル再解決の外形。基底シームの後、2つの保持参照を再解決し、
/// 追加要素があれば委譲、版が 0xe 以上なら参照一覧を走査して再解決する。
pub fn va007c9630_resolve(version: u32, has_extra: bool, slots: &[bool], log: &mut CallLog) {
    log.call("base_resolve");
    log.call("resolve_f4");
    log.call("resolve_f8");
    if has_extra {
        log.call("extra_resolve");
    }
    if version >= 0xe {
        for (i, present) in slots.iter().enumerate() {
            if *present {
                log.0.push(format!("resolve_slot[{}]", i));
                log.0.push(format!("mark_slot[{}]", i));
            }
        }
    }
}

/// 行129（部分）: 更新の外形。時間差の倍率適用、透明度の減衰と下限、
/// 委譲シーム呼び出し、経過加算、初回登録シームの順序を写す。
pub fn va007ca820_update(
    mode_is_vats: bool,
    flag_c0_2: bool,
    is_player_owner: bool,
    is_other_owner: bool,
    scale_a: f32,
    scale_b: f32,
    base_delta: f32,
    flag_c0_5: bool,
    alpha: &mut f32,
    base_life: f32,
    has_3d: bool,
    elapsed: &mut f32,
    registered: &mut bool,
    allowed: i32,
    log: &mut CallLog,
) {
    let mut delta = base_delta;
    if mode_is_vats && !flag_c0_2 {
        if is_player_owner {
            delta *= scale_a;
        } else if is_other_owner {
            delta *= scale_b;
        }
    }
    if flag_c0_5 {
        let mut a = *alpha - delta / base_life;
        if a <= 0.0 {
            a = 0.0;
        }
        *alpha = a;
        if has_3d {
            log.call("apply_alpha");
        }
    }
    log.call1("vtable_update", delta);
    *elapsed += delta;
    log.call("update_alpha_target");
    if !*registered {
        log.0.push(format!("register_once({})", allowed));
        *registered = true;
    }
}

/// 行134: 保持物の走査。先頭フィールドが引数と一致すれば後処理シーム、
/// 一覧中の一致要素でも後処理、一覧後方の保持ノードの参照を解放する。
pub fn va007cb510_release(
    unk_f8: &mut i32,
    arg: i32,
    flag_c0_10: bool,
    list: &[(i32, i32)],
    unk_f4: i32,
    node_key: Option<i32>,
    log: &mut CallLog,
) {
    if *unk_f8 == arg {
        let b = flag_c0_10;
        *unk_f8 = 0;
        if b {
            log.call("finish_release");
        }
    }
    for &(key, _id) in list {
        if key != arg {
            continue;
        }
        log.call("finish_release");
        break;
    }
    if unk_f4 == arg {
        log.call("finish_release");
    }
    if let Some(k) = node_key {
        if k == arg {
            log.call("dec_ref_node");
            log.call("free_node");
        }
    }
}

#[cfg(test)]
#[path = "m04_save_load_tests.rs"]
mod tests;
