//! B106: アクター行動行 (台帳 G018, 後半) の部分着地下書き。
//! ゲートと呼び出し順序をトレースどおりにし、内部処理は
//! op ログのシームへ分離する。テスト期待値はトレースから先に決めた。

/// VA 00701250 (部分着地): 効果オブジェクト構築の順序。
pub fn construct_effect(ops: &mut Vec<&'static str>) {
    ops.push("new_effect");
    ops.push("set_type_1e");
    ops.push("clear_flags_6");
    ops.push("new_controller");
    ops.push("attach_controller");
    ops.push("set_flag_2000");
    ops.push("new_timer");
    ops.push("attach_timer");
    ops.push("set_kind_21");
    ops.push("timer_setup");
    ops.push("attach_to_actor");
}

/// VA 00701ff0 のゲート (部分着地): 開始可否。
/// 相手が無効/プロセス無しなら false、ブロック中で回避判定が
/// どちらも成功すれば false、ガード生成後の検証失敗でも false。
pub fn attach_gate(other_valid: bool, has_other_process: bool, blocked: bool, dodge1: bool, dodge2: bool, guard_ok: bool, other_is_player: bool) -> bool {
    if !other_valid || !has_other_process {
        return false;
    }
    if blocked && (dodge1 || dodge2) {
        return false;
    }
    if !other_is_player && !guard_ok {
        return false;
    }
    true
}

/// VA 007034e0 の適用ゲート: process が無いか check21c なら中止、
/// force でなければ現在値と desired が同じなら中止、
/// カテゴリ 1 のスキップ条件でも中止する。
pub fn weapon_out_gate(has_process: bool, check21c: bool, force: bool, current: bool, desired: bool, skip_cat1: bool, category: i32) -> bool {
    if !has_process || check21c {
        return false;
    }
    if !force && current == desired {
        return false;
    }
    if skip_cat1 && category == 1 {
        return false;
    }
    true
}

/// VA 0070da60 の種別振り分け (部分着地):
/// 0x28 は武器経路、0x18 は先に v3c0 を呼んでから 0x1a と合流する。
pub fn add_item_route(form_type: u32, ops: &mut Vec<&'static str>) {
    match form_type {
        0x28 => {
            ops.push("weapon_path");
            ops.push("sound_slot_a");
            ops.push("sound_slot_b");
            ops.push("process_notify");
        }
        0x18 => {
            ops.push("v3c0");
            ops.push("container_add");
        }
        0x1a => {
            ops.push("container_add");
        }
        _ => {}
    }
}

/// VA 0070e0a0 の中核計算: 残存量 j の決定。
/// j = condition - l、1.0 未満なら 0。l はプレイヤーでない場合の
/// 特殊条件でのみ condition へ差し替わる。
pub fn item_damage_amount(condition: f32, amount: f32, special_npc: bool) -> (f32, f32) {
    let l = if special_npc { condition } else { amount };
    let mut j = condition - l;
    if j < 1.0 {
        j = 0.0;
    }
    (l, j)
}

/// VA 0070eaf0 の中核: 音声フラグと遅延の計算。
/// 2D でなければ 0x104|2、2D なら 0x104|1、非プレイヤーで
/// 特殊条件なら 0x80104 を基にする。lip がある場合の遅延は
/// duration + lip_delay、無い場合は文字数 * 係数。
pub fn speech_flags(is_player: bool, is_2d: bool, special: bool) -> u32 {
    let mut flags: u32 = if !is_player && special { 0x80104 } else { 0x104 };
    if !is_2d {
        flags |= 2;
    } else {
        flags |= 1;
    }
    flags
}

pub fn speech_delay(lip: Option<(f32, f32)>, handle_duration_ms: Option<f32>, string_len: i32, len_coeff: f32) -> f32 {
    match lip {
        Some((duration, lip_delay)) => {
            if duration > 0.0 {
                duration + lip_delay
            } else if let Some(ms) = handle_duration_ms {
                ms / 1000.0 + lip_delay
            } else {
                string_len as f32 * len_coeff + lip_delay
            }
        }
        None => string_len as f32 * len_coeff,
    }
}

/// VA 007114f0 の中核: 有効時はソース値を写し、無効時は
/// 2 つの配列を破棄する。
pub fn sync_process_values(
    enabled: bool,
    source: Option<(i32, bool, bool)>,
    state: &mut SyncState,
    ops: &mut Vec<&'static str>,
) {
    if enabled {
        if let Some((value, flag, has_process)) = source {
            state.i11c = value;
            state.b11b = flag;
            if !has_process {
                return;
            }
            ops.push("fill_first");
            ops.push("fill_second");
        }
    } else {
        state.b11b = false;
        state.i11c = 0;
        ops.push("delete_first");
        ops.push("delete_second");
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SyncState {
    pub i11c: i32,
    pub b11b: bool,
}

/// VA 00717dc0 の中核分岐: 値の符号変化への反応決定。
/// プレイヤー対象の limb 値なら先行処理 (シーム)。
/// 非アクター経路では id<25 は末尾へ、id>30 かつ id!=31 は末尾へ、
/// id==31 は crossing のときだけ Change を呼ぶ。
pub fn av_change_route(is_actor: bool, id: i32, new_value: f32, current: f32, old_value: f32, ops: &mut Vec<&'static str>) {
    if is_actor {
        if new_value < 0.0 && id != 72 {
            let crossing = current <= 0.0 && old_value > 0.0;
            if crossing {
                ops.push("on_depleted");
            }
        }
        return;
    }
    if new_value < 0.0 {
        let crossing = current <= 0.0 && old_value > 0.0;
        if id >= 25 && id <= 30 {
            // そのまま末尾処理へ。
        } else if id == 31 {
            if !crossing {
                return;
            }
            ops.push("change_100");
        }
    }
    ops.push("tail");
}

/// VA 0071bc50 のゲート (部分着地): 反応開始の入口条件。
pub fn hit_reaction_gate(fc: i32, is_self: bool, v22c: bool, unk10c: i32) -> bool {
    if fc == 5 || fc == 3 {
        return false;
    }
    if is_self {
        return false;
    }
    if v22c {
        return false;
    }
    if unk10c != 0 {
        return false;
    }
    true
}

/// VA 0071c320 の中核: 死亡適用の振り分け。
/// base (AV16) が 1.0 未満のときだけ適用する。キュー経由なら
/// データを積み、それ以外は直接適用する。
pub fn death_apply_gate(base_av: f32) -> bool {
    base_av < 1.0
}

/// VA 0071c280 の中核: テーブル引きが成功した場合だけ
/// 計算・適用・肢ダメージへ進む。
pub fn limb_hit_route(table_ok: bool, entry_index: Option<i32>, ops: &mut Vec<&'static str>) {
    if table_ok {
        if let Some(_idx) = entry_index {
            ops.push("calc_and_apply");
        }
        ops.push("limb_damage");
    }
}

/// VA 007198e0 は nw_b106_lists の dispatch_by_form_type で実装済み。
/// VA 0070c030 と VA 0070c3b0 (部分着地): 犯罪/警報の入口ゲート。
pub fn crime_gate(is_player_self: bool) -> bool {
    is_player_self
}

/// VA 0070bc20 の中核ゲート (部分着地):
/// unk0A4 が無いかそのフラグが無ければ false。
pub fn activate_gate(has_u0a4: bool, u0a4_flag: bool) -> bool {
    has_u0a4 && u0a4_flag
}

/// VA 00716d90 のゲート (部分着地): 死亡処理の入口。
pub fn death_gate(essential_check: bool, has_global: bool, dying: bool, ops: &mut Vec<&'static str>) -> bool {
    if has_global && essential_check {
        return false;
    }
    if dying {
        ops.push("set_mode2");
        return false;
    }
    true
}

/// VA 00706a80 の中核ゲート (部分着地): リロード/攻撃の入口。
/// アクション 9 は不可、武器が出ていなければ不可、
/// 照準中でなければ不可、アニメーションが無ければ不可。
pub fn attack_gate(action_state: i32, has_process: bool, weapon_out: bool, aiming: bool, has_anim: bool) -> bool {
    if has_process && action_state == 9 {
        return false;
    }
    if !has_process || !weapon_out {
        return false;
    }
    if !aiming {
        return false;
    }
    if !has_anim {
        return false;
    }
    true
}

/// VA 0070e560 の中核ゲート: 攻撃可否。
/// プレイヤー以外でグローバル禁止なら false、弾薬不足は false、
/// アクション 9 は false、攻撃不可/照準中でない/アニメ無しも false。
pub fn attack_gate_b(
    is_player: bool,
    global_block: bool,
    needs_ammo: bool,
    ammo_enough: bool,
    anim_action: i32,
    can_attack: bool,
    aiming: bool,
    has_anim: bool,
) -> bool {
    if !is_player && global_block {
        return false;
    }
    if needs_ammo && !ammo_enough {
        return false;
    }
    if anim_action == 9 {
        return false;
    }
    if !can_attack {
        return false;
    }
    if !aiming {
        return false;
    }
    if !has_anim {
        return false;
    }
    true
}

/// VA 0071ed50 のフラグ処理順序 (部分着地):
/// 処理フラグは読み取り後にクリアされ、ビットごとの処理が
/// トレースの順序で走る。ここでは順序表を返す。
pub fn process_flag_order() -> &'static [u32] {
    &[
        0x20, 0x1000, 0x800, 0x400, 0x8000, 0x1, 0x2, 0x4, 0x8, 0x200,
        0x80, 0x10, 0x2000, 0x40, 0x100, 0x4000, 0x20000, 0x10000,
    ]
}

/// VA 0071bfe0 の中核 (部分着地): 切断/爆発の可否決定。
/// strongSever は flag40 かつ chance>=100。hit フラグ 6 で切断、
/// フラグ 5 で爆発が有効になる。
pub fn sever_decision(
    flag40: bool,
    chance: i32,
    hit_flag6: bool,
    hit_flag5: bool,
    seam_result: (bool, bool),
) -> (bool, bool, bool) {
    let strong = flag40 && chance >= 100;
    let mut can_sever = strong;
    let mut can_explode = false;
    if hit_flag6 {
        can_sever = true;
    } else if hit_flag5 {
        can_explode = true;
    } else if !strong {
        let (e, s) = seam_result;
        can_explode = e;
        can_sever = s;
    }
    (strong, can_explode, can_sever)
}

#[cfg(test)]
#[path = "nw_b106_actor_c_tests.rs"]
mod tests;
