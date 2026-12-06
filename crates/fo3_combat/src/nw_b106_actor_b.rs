//! B106: アクター行動行 (台帳 G018, 中盤) の部分着地下書き。
//! 判定ゲートと呼び出し順序はトレースどおりに実装し、
//! 未モデル化の内部処理は op ログのシームへ分離する。
//! テストの期待値は台帳トレースだけから先に決めた。

/// VA 007007c0 (部分着地): 骨格。
/// unk60 があれば v280 を先に呼び、基底処理の後、対象リストが
/// 有効な場合だけ名前解決と適用を行う。
pub fn on_process_change(has_unk60: bool, list_valid: bool, entry_ok: bool, ops: &mut Vec<&'static str>) {
    if has_unk60 {
        ops.push("v280");
    }
    ops.push("base_7698d0");
    if list_valid && entry_ok {
        ops.push("resolve_name");
        ops.push("apply_to_target");
    }
    ops.push("refresh_722a10");
    if has_unk60 {
        ops.push("maybe_v224");
        ops.push("maybe_v81");
        ops.push("v484");
    }
    ops.push("v251");
}

/// VA 007010f0: 効果メッセージの構築中核。
/// form が無く actor があり、その種別引きが成功すれば form と
/// kind を差し替える。msg の各値はトレースの代入どおり。
pub struct EffectMsg {
    pub scale: f32,
    pub form: usize,
    pub unk1c: i32,
    pub msg_type: i32,
    pub kind: i8,
    pub range: f32,
    pub key: i64,
}

pub fn build_effect_msg(
    mut form: usize,
    mut kind: i32,
    actor_entry: Option<(usize, i32)>,
    owner_index: Option<i32>,
    actor_tests: bool,
    this_id: i64,
    ops: &mut Vec<&'static str>,
) -> EffectMsg {
    if form == 0 {
        if let Some((f, k)) = actor_entry {
            form = f;
            kind = k & 0x1f;
        }
    }
    let msg = EffectMsg {
        scale: 0.5,
        form,
        unk1c: 0,
        msg_type: 0x20,
        kind: kind as i8,
        range: 100.0,
        key: form as i64 + this_id,
    };
    let owner = owner_index.unwrap_or(-1);
    let _ = owner;
    if actor_tests {
        ops.push("notify_actor");
        return msg;
    }
    if kind != 6 {
        ops.push("notify_self");
    }
    ops.push("post_msg");
    msg
}

/// VA 00702a80 の中核: 経過時間の決定。
/// プレイヤー以外で processState がある場合のみ更新する。
/// delta が 0 で更新不要印が無い場合、モード 4 かつ対象が
/// カメラ対象なら delta = base * scale、それ以外は base。
pub fn tick_delta(
    is_player: bool,
    has_state: bool,
    elapsed: f32,
    no_update: bool,
    mode: i32,
    is_camera_target: bool,
    base_delta: f32,
    scale: f32,
) -> Option<f32> {
    if is_player {
        return None;
    }
    if !has_state {
        return None;
    }
    let mut delta = elapsed;
    if delta == 0.0 && !no_update {
        if mode == 4 && is_camera_target {
            delta = base_delta * scale;
        } else {
            delta = base_delta;
        }
    }
    Some(delta)
}

/// VA 00703100 の中核ゲート: 出力位置を決める分岐。
/// 条件を満たさなければ原点 (シーム定数) を書いて false。
pub fn head_position_gate(
    has_v1d0: bool,
    flags110: u32,
    player_busy: bool,
    has_v230: bool,
    v22c: bool,
    ops: &mut Vec<&'static str>,
) -> bool {
    if !has_v1d0 || (flags110 & 7) != 0 || player_busy {
        ops.push("write_origin");
        return false;
    }
    if !has_v230 && !v22c {
        ops.push("mover_path");
        return true;
    }
    ops.push("cell_path");
    true
}

/// VA 007034e0 の中核: カテゴリ決定。
/// sequence があり状態が 3 でなければカテゴリ表 (シーム) を引き、
/// 既定は 10。カテゴリ 1 のスキップ判定は呼び出し側で行う。
pub fn weapon_out_category(sequence: Option<i32>, state: i32, category_of: &dyn Fn(i32) -> i32) -> i32 {
    let mut category = 10;
    if let Some(group) = sequence {
        if state != 3 {
            category = category_of(group);
        }
    }
    category
}

/// VA 007041b0 の中核ゲート (部分着地): 移動可否の前段。
/// 大きな条件が偽で force も無ければ即 false。
pub fn move_gate(pre_ok: bool, force: bool) -> bool {
    pre_ok || force
}

/// VA 00705930 の前段ゲート (部分着地):
/// 対象が無い/3D が無い場合は false、死者を見られない場合は false、
/// 距離 2.0 以下は角度を無効化して true。
pub fn visibility_early(other_ok: bool, other_dead: bool, can_see_dead: bool, force: bool, distance: f32) -> Option<bool> {
    if !other_ok {
        return Some(false);
    }
    if other_dead && !can_see_dead && !force {
        return Some(false);
    }
    if distance <= 2.0 {
        return Some(true);
    }
    None
}

/// VA 007060d0 の前段ゲート (部分着地):
/// 視錐外は false、セルが無ければ false。
pub fn los_early(ignore_cone: bool, in_cone: bool, has_cell: bool) -> Option<bool> {
    if !ignore_cone && !in_cone {
        return Some(false);
    }
    if !has_cell {
        return Some(false);
    }
    None
}

/// VA 00706310 (部分着地): アニメーション再選択の骨格。
pub fn reselect_action(
    controller_query: bool,
    is_player: bool,
    saved_mode: i32,
    has_object: bool,
    ops: &mut Vec<&'static str>,
    state: &mut (i32, i32),
) {
    if !controller_query {
        return;
    }
    let old = saved_mode;
    if is_player {
        state.0 = 1;
        state.1 = 1;
    }
    if has_object {
        ops.push("apply_object_action");
        ops.push("clear_controller");
    }
    ops.push("attach");
    if is_player && old == 0 {
        state.0 = 0;
        state.1 = 0;
    }
}

/// VA 00707450 の中核 (部分着地): 適格判定。
/// interaction があり状態が 1 でなければ ready 分岐へ。
/// 種別 -1 は常時適格、種別 4 はグループ判定で不適格になる場合がある。
pub fn action_eligible(
    has_interaction: bool,
    interaction_state: i32,
    active: bool,
    kind: i32,
    group_special: bool,
    group_loose: bool,
    obj_state: i32,
) -> Option<bool> {
    if has_interaction && interaction_state != 1 {
        return None;
    }
    let mut eligible = active;
    match kind {
        -1 => eligible = true,
        4 => {
            if group_special {
                if group_loose {
                    eligible = false;
                } else if obj_state < 3 {
                    eligible = false;
                }
            } else if group_loose {
                eligible = false;
            }
        }
        _ => {}
    }
    Some(eligible)
}

/// VA 007081b0 (部分着地): リセット処理の呼び出し順序。
pub fn reset_actor(ops: &mut Vec<&'static str>) {
    ops.push("set_dead_false");
    ops.push("extra_clear_a");
    ops.push("extra_clear_b");
    ops.push("mark_modified_20000");
    ops.push("register");
    ops.push("extra_attach");
}

/// VA 007086f0 の前段 (部分着地): 検知計算の入口条件。
/// process が無ければ 0、距離 8192 以上は -100。
pub fn detection_early(has_process: bool, self_dist: f32, target_dist: f32) -> Option<i32> {
    if !has_process {
        return Some(0);
    }
    if self_dist >= 8192.0 || target_dist >= 8192.0 {
        return Some(-100);
    }
    None
}

/// VA 00709320 の中核: 落下ダメージ計算。
/// 速度が上限を超えた分へ pow を適用して係数を掛ける。
/// 上限・指数・係数は原典 .rdata 由来でシームで受ける。
pub fn fall_damage(speed: f32, limit: f32, exponent: f32, coeff: f32) -> f32 {
    if speed > limit {
        let excess = speed - limit;
        excess.powf(exponent) * coeff
    } else {
        0.0
    }
}

/// VA 007095b0 (部分着地): 種別 0x16 の対象への転送。
pub fn forward_if_kind16(kind: i32, has_inner: bool, arg: i32, ops: &mut Vec<&'static str>) {
    if kind == 0x16 && has_inner {
        ops.push("forward_arg");
        let _ = arg;
    }
}

/// VA 0070a9a0 の中核: 肢ノードのマスク計算。
/// 名前が接頭辞と一致する子について、その番号をビットに立てる。
/// 一致しなければ対象外 (continue)。
pub fn limb_mask(names: &[Option<&str>], prefix_len: usize, parse_index: &dyn Fn(&str) -> u32) -> u32 {
    let mut mask: u32 = 0;
    for name in names {
        let Some(name) = name else { continue };
        let _ = prefix_len;
        let idx = parse_index(name);
        mask |= 1u32 << idx;
    }
    mask
}

/// VA 0070abd0 の中核: アニメーションパスの構築。
/// 元パスの最後の '\\' 以降を "\\Locomotion\\" で置き換え、
/// hurt なら "Hurt\\"、プレイヤー幼児なら "Toddler\\" を加え、
/// 最後に "IdleAnims" を付ける。'\\' が無ければ None。
pub fn build_locomotion_path(base: &str, hurt: bool, toddler: bool) -> Option<String> {
    let pos = base.rfind('\\')?;
    // 原典は '\\' の位置から strcpy_s で上書きする ('\\' 自体も
    // 新しい文字列の先頭に含まれる)。
    let mut out = String::from(&base[..pos]);
    out.push_str("\\Locomotion\\");
    if hurt {
        out.push_str("Hurt\\");
    } else if toddler {
        out.push_str("Toddler\\");
    }
    out.push_str("IdleAnims");
    Some(out)
}

/// VA 0070abd0 の第 2 パス: 性別/子供分岐のサフィックス。
pub fn locomotion_subpath(is_child: bool, is_female_kind: bool) -> &'static str {
    if is_child {
        "\\Locomotion\\Child\\"
    } else if is_female_kind {
        "\\Locomotion\\Female\\"
    } else {
        "\\Locomotion\\Male\\"
    }
}

/// VA 0070bb40: スケール付き参照の適用中核。
/// ノードと追加データがあれば各エントリを名前で引き、見つかれば
/// スケール適用する。1 件でも処理すれば true ではなく、
/// 原典はループ後に無条件で result=true にする (両方ある場合)。
pub fn apply_scaled_refs(
    has_node: bool,
    entries: &[Option<usize>],
    lookup: &dyn Fn(usize) -> Option<usize>,
    apply: &mut dyn FnMut(usize),
) -> bool {
    if !has_node {
        return false;
    }
    for e in entries {
        if let Some(name_id) = e {
            if let Some(found) = lookup(*name_id) {
                apply(found);
            }
        }
    }
    true
}

/// VA 0071a460: アイテム移転ループの中核。
/// 件数が 0 なら 1 にし、エントリがある間だけ移転して減らす。
/// 戻り値は原典どおり常に false。
pub fn transfer_loop(
    count_in: u32,
    has_inventory: bool,
    entries: &mut dyn FnMut() -> bool,
    transfer: &mut dyn FnMut(u32),
) -> bool {
    let mut count = count_in;
    if count == 0 {
        count = 1;
    }
    if has_inventory {
        while count != 0 {
            if !entries() {
                break;
            }
            transfer(count);
            count -= 1;
        }
    }
    false
}

#[cfg(test)]
#[path = "nw_b106_actor_b_tests.rs"]
mod tests;
