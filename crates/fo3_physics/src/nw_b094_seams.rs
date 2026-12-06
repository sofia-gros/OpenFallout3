//! 大きな関数群の判定核と、未モデル化 callee をシームで受ける行の下書き。
use crate::nw_b094_vec::V4;

/// 008e1960 のスロット解決結果。
#[derive(Clone, Debug, PartialEq)]
pub struct SlotResolve {
    pub ok: bool,
    pub s4: i32,
    pub s6: i32,
    pub normalized_a: V4,
}
/// 008e1960: 引き当て（シーム）が -1 なら失敗、参照先（シーム）が -1 でも失敗。
/// 成功時は a ベクトルを逆長で正規化する。
pub fn resolve_slot(s4: i32, table: &[i32], mut a: V4) -> SlotResolve {
    let mut ok = true;
    let mut s6 = 0;
    if s4 == -1 {
        ok = false;
    } else {
        s6 = table.get(s4 as usize).copied().unwrap_or(-1);
        if s6 == -1 {
            ok = false;
        }
    }
    if ok {
        let l = a.len_sq3() + a.w * a.w;
        let inv = if l != 0.0 { 1.0 / l.sqrt() } else { 0.0 };
        a = a.mul4(inv);
        // w も含めた 4 成分正規化に合わせ、mul4 で一括する（上の len は 4 成分）。
    }
    SlotResolve { ok, s4, s6, normalized_a: a }
}

/// 008e4d50: 有効フラグが無ければ即 false。解決が成功し、追加条件と未生成なら
/// 既定平行移動 (9, 6, 0) を持つホルダ生成（シーム）を記録する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HolderCreate {
    pub created: bool,
    pub translate: V4,
    pub count: i32,
}
pub fn holder_create_path(enabled: bool, resolved_ok: bool, extra: bool, has_holder: bool) -> (bool, HolderCreate) {
    if !enabled {
        return (false, HolderCreate::default());
    }
    if !resolved_ok {
        return (false, HolderCreate::default());
    }
    let mut hc = HolderCreate::default();
    if extra && !has_holder {
        hc.created = true;
        hc.translate = V4::new(9.0, 6.0, 0.0, 0.0);
        hc.count = 2;
    }
    (true, hc)
}

/// 008e5c40 の有効化切替の核。
#[derive(Clone, Debug, PartialEq)]
pub enum EnableOutcome {
    EarlyReturn,
    RefreshAndReturn,
    Enable,
    Disable,
}
pub fn enable_toggle(has_owner: bool, currently: bool, requested: bool) -> EnableOutcome {
    if !has_owner || (!requested && !currently) {
        return EnableOutcome::EarlyReturn;
    }
    if currently && requested {
        return EnableOutcome::RefreshAndReturn;
    }
    if requested {
        EnableOutcome::Enable
    } else {
        EnableOutcome::Disable
    }
}

/// 008e8c80: 本体とワールド（シーム）が両方ある時だけスナップショット経路を取る。
pub fn snapshot_path(has_self: bool, has_world: bool) -> bool {
    has_self && has_world
}

/// 008ee870: 現在と違うアニメなら旧側の終了処理（シーム回数）を数え、新側を設定する。
pub fn anim_switch(current: i32, anim: i32, teardown: &mut dyn FnMut()) -> bool {
    if current == anim {
        return false;
    }
    if current != 0 {
        teardown();
        teardown();
    }
    anim != 0
}

/// 008efb10: ドライバ差し替え時の参照カウント処理の核。
/// 旧ドライバが新と違い、減算結果が 0 なら破棄する。
pub fn driver_replace(old: i32, new: i32, old_refs: i32) -> (bool, bool) {
    if old == new {
        return (false, false);
    }
    let destroy = old != 0 && old_refs - 1 == 0;
    (true, destroy)
}
/// 008efb10 前段: スケール積。
pub fn driver_scale(first: f32, second: f32) -> f32 {
    first * second
}

/// 008f15c0: 符号 = 1 - (dt / 周期) の整数部。a は評価値 + 全体の 1/4 を 0..上限で抑える。
pub fn cycle_sign(dt: f32, period: f32) -> f32 {
    1.0 - (dt / period) as i32 as f32
}
pub fn cycle_value(eval: f32, total: f32, cap: f32, sign: f32) -> f32 {
    let mut a = eval + total * 0.25;
    if a < 0.0 {
        a = 0.0;
    }
    if a > cap {
        a = cap;
    }
    a * sign
}

/// 008fa550: 全ての前提が揃った時だけ変換経路を取る。
pub fn attach_guard(destination: bool, body: bool, source: bool, has_a1: bool, a1_has_node: bool) -> bool {
    destination && body && source && has_a1 && a1_has_node
}

/// 008fe150: ワールド位置に係数（シーム）を掛けた平行移動。
pub fn spawn_translation(world_pos: V4, coef: f32) -> V4 {
    world_pos.mul4(coef)
}

/// 008ea300: 回転合成の適用判定（角度が非ゼロかつフラグあり）。
pub fn rotation_apply(angle: f32, flag: bool) -> bool {
    angle != 0.0 && flag
}

/// 008f3510: 名前が接頭辞（3 文字、大文字小文字無視）で始まり長さ 5、
/// 子名の 6 文字目以降が期待文字列と一致（大文字小文字無視）する時だけ修復対象。
pub fn repair_name_gate(name: &str, prefix: &str, child_name: Option<&str>, expected_tail: &str) -> bool {
    if name.len() < 3 || !name[..3].eq_ignore_ascii_case(prefix) {
        return false;
    }
    if name.len() != 5 {
        return false;
    }
    match child_name {
        Some(c) if c.len() > 6 => c[6..].eq_ignore_ascii_case(expected_tail),
        _ => false,
    }
}

/// 008f88e0: リセット→読込→検索（シーム）の順で呼び、見つかればその値を 0 にする経路。
pub fn stream_load_lookup(lookup_found: bool, steps: &mut Vec<&'static str>) -> bool {
    steps.push("reset");
    steps.push("load");
    steps.push("lookup");
    if lookup_found {
        steps.push("zero_field");
        return true;
    }
    false
}

/// 008f9990: 状態があれば値を 0 にし、リンク先に値が無ければ差し替え（シーム結果）を
/// 反映し、フラグを 0 にする。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StateReset {
    pub value: i32,
    pub link: i32,
    pub flags: i32,
}
pub fn state_reset(s: &mut StateReset, has_value_in_shape: bool, replacement_link: Option<i32>) {
    s.value = 0;
    if s.link != 0 && !has_value_in_shape {
        s.link = replacement_link.unwrap_or(0);
    }
    s.flags = 0;
}

/// 008fc1b0: 物理（シーム）がある時だけ切り離し処理を呼び結果を返す。
pub fn physics_detach(has_physics: bool, detach_result: bool) -> bool {
    if has_physics {
        return detach_result;
    }
    false
}

/// 008fdbe0 / 008fa6c0 / 008f94a0: 生成シームの共通形（生成されたかをそのまま返す）。
pub fn factory_make<T>(make: impl FnOnce() -> T) -> T {
    make()
}

/// 008fb0b0: 除外リストの所有者と一致せず所有者なしの要素だけフラグを立てる。
pub fn mark_entries(entries: &[(i32, i32)], excluded_owner: Option<i32>) -> Vec<bool> {
    let mut out = Vec::with_capacity(entries.len());
    for (value, owner) in entries {
        let marked = match excluded_owner {
            None => false,
            Some(ex) => *value != ex && *owner == 0,
        };
        out.push(marked);
        if excluded_owner.is_none() {
            break;
        }
    }
    out
}

/// 008fb1d0: Weapon と Backpack の 2 回分、ノードと親が両方ある時だけ付ける。
pub fn attach_two(found: &[(bool, bool)]) -> [bool; 2] {
    let mut out = [false; 2];
    for (i, (n, p)) in found.iter().enumerate().take(2) {
        out[i] = *n && *p;
    }
    out
}

/// 008fba10: 本体と保持先があり、引数がある場合はチェーン先が失敗しない時だけ進む。
pub fn chain_probe(has_self: bool, has_holder: bool, has_arg: bool, has_x: bool, has_y: bool, vfn39_ok: bool) -> bool {
    if !(has_self && has_holder) {
        return false;
    }
    if has_arg {
        if has_x && has_y && !vfn39_ok {
            return false;
        }
        return true;
    }
    true
}

/// 008ff460: 付け替え（シーム）が成功した時だけ検索先へ値を書く。
pub fn reparent_and_set(reparent_ok: bool, has_lookup_target: bool) -> bool {
    reparent_ok && has_lookup_target
}

/// 008ed120: 使用中（シーム）なら即戻り、親が決まらなければ各段で戻る判定。
pub fn attach_node_guard(busy: bool, has_parent: bool, has_finder_result: bool) -> bool {
    if busy {
        return false;
    }
    if !has_parent && !has_finder_result {
        return false;
    }
    has_parent || has_finder_result
}

/// 008ebc30: 閾値超過またはフラグ 0x4000 で早期終了。
pub fn push_guard(threshold_over: bool, flags: u32) -> bool {
    threshold_over || (flags & 0x4000) != 0
}
/// 008ebc30: 種別 2 の時だけ速度へ 20 を足して係数（シーム）を掛ける。
pub fn push_speed(speed: f32, kind: i32, coef: f64) -> f32 {
    if kind == 2 {
        ((speed + 20.0) as f64 * coef) as f32
    } else {
        speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_resolve_normalizes() {
        let r = resolve_slot(1, &[5, 7], V4::new(3.0, 4.0, 0.0, 0.0));
        assert!(r.ok);
        assert_eq!(r.s6, 7);
        assert!((r.normalized_a.x - 0.6).abs() < 1e-6);
        assert!(!resolve_slot(-1, &[5], V4::default()).ok);
    }
    #[test]
    fn holder_path() {
        let (ok, hc) = holder_create_path(true, true, true, false);
        assert!(ok && hc.created && hc.translate.x == 9.0);
        assert!(!holder_create_path(false, true, true, false).0);
    }
    #[test]
    fn enable_paths() {
        assert_eq!(enable_toggle(false, false, true), EnableOutcome::EarlyReturn);
        assert_eq!(enable_toggle(true, true, true), EnableOutcome::RefreshAndReturn);
        assert_eq!(enable_toggle(true, false, true), EnableOutcome::Enable);
        assert_eq!(enable_toggle(true, true, false), EnableOutcome::Disable);
    }
    #[test]
    fn cycle_math() {
        assert_eq!(cycle_sign(0.5, 1.0), 1.0);
        assert_eq!(cycle_sign(2.5, 1.0), -1.0);
        assert_eq!(cycle_value(1.0, 4.0, 10.0, -1.0), -2.0);
    }
    #[test]
    fn repair_gate() {
        assert!(repair_name_gate("Abcde", "abc", Some("012345TAIL"), "tail"));
        assert!(!repair_name_gate("Abcdef", "abc", Some("012345TAIL"), "tail"));
    }
    #[test]
    fn mark_and_attach() {
        assert_eq!(mark_entries(&[(1, 0), (2, 0)], Some(1)), vec![false, true]);
        assert_eq!(attach_two(&[(true, true), (true, false)]), [true, false]);
    }
    #[test]
    fn push_math() {
        assert!(push_guard(false, 0x4000));
        assert_eq!(push_speed(5.0, 2, 2.0), 50.0);
        assert_eq!(push_speed(5.0, 1, 2.0), 5.0);
    }
}
