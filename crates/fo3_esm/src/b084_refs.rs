//! B084 参照フォーム作用群。

/// 耐久段階エントリ。
#[derive(Clone, Copy, Default, Debug)]
pub struct DurabilityEntry {
    /// 段階レベル（百分率）。
    pub level: u8,
    /// 部品識別子A。
    pub part_a: u32,
    /// 効果識別子。
    pub effect_id: u32,
    /// モデル識別子。
    pub model: u32,
    /// フラグ1（到達時に残量を段階値へ丸める）。
    pub flag1: bool,
    /// フラグ2（音・振動系の作用）。
    pub flag2: bool,
    /// フラグ4（非表示化の作用）。
    pub flag4: bool,
}

/// 耐久割合から段階レベルへ変換する係数計算の結果。
#[derive(Clone, Debug, Default)]
pub struct DurabilityOutcome {
    /// 旧レベル。
    pub old_level: u8,
    /// 新レベル。
    pub new_level: u8,
    /// 残量。
    pub remaining: f32,
    /// 採用された部品。
    pub new_part: u32,
    /// 採用されたモデル。
    pub new_model: u32,
    /// 効果識別子。
    pub effect_id: u32,
    /// 横切った区間の末尾添字+1。
    pub crossed_end: usize,
    /// 未到達区間の先頭添字+1。
    pub first_pending: usize,
    /// 保持される部品。
    pub kept_part: u32,
    /// 未到達側の効果識別子。
    pub pending_id: u32,
    /// フラグ2作用が要るか。
    pub flag2_action: bool,
    /// フラグ4作用が要るか。
    pub flag4_action: bool,
    /// 残量0で非表示化するか。
    pub hide_at_zero: bool,
}

/// 百分率レベルへの変換（切り捨て方向の u8 化）。
pub fn percent_level(value: f32) -> u8 {
    value as u8
}

/// 耐久消費の核計算（L142）。
///
/// 現在量から消費量を引き、旧・新レベルを百分率で求め、段階表を走査して
/// 横切った段階の部品・モデル・効果と作用フラグを集める。
pub fn apply_durability(
    max_value: f32,
    current_raw: f32,
    amount: f32,
    override_remaining: Option<f32>,
    entries: &[DurabilityEntry],
) -> Option<DurabilityOutcome> {
    let mut current = current_raw;
    if current == -1.0 {
        current = max_value;
    }
    if current == 0.0 {
        return None;
    }
    let old_level = percent_level(current * 100.0 / max_value);
    let mut remaining = current - amount;
    if let Some(o) = override_remaining {
        remaining = o;
    }
    if remaining <= 0.0 {
        remaining = 0.0;
    }
    let new_level = percent_level(remaining * 100.0 / max_value);
    if new_level == 0 && remaining > 0.0 {
        // 原典はこの後に段階表走査で再計算するため、ここでは保持する
    }
    let mut out = DurabilityOutcome { old_level, new_level, remaining, ..Default::default() };
    for (idx, e) in entries.iter().enumerate() {
        if e.level < old_level && e.level >= new_level {
            if e.part_a != 0 {
                out.new_part = e.part_a;
            }
            if e.model != 0 {
                out.new_model = e.model;
            }
            out.effect_id = e.effect_id;
            out.crossed_end = idx + 1;
            if e.flag2 {
                out.flag2_action = true;
            }
            if e.flag4 {
                out.flag4_action = true;
            }
            if e.flag1 {
                out.remaining = max_value * e.level as f32 / 100.0;
                out.new_level = e.level;
                break;
            }
        } else if old_level <= e.level && new_level < e.level {
            out.first_pending = idx + 1;
            if e.part_a != 0 {
                out.kept_part = e.part_a;
            }
            out.pending_id = e.effect_id;
        }
    }
    if out.remaining <= 0.0 {
        out.remaining = 0.0;
    }
    out.hide_at_zero = out.remaining <= 0.0;
    // 段階丸め（フラグ1）が起きた場合は走査側で new_level が段階値に差し替わっている
    Some(out)
}

/// 耐久リセットの要否（L132・核）。
/// 永続系でなければ対象外。体力値が -1.0 なら何もしない。
pub fn health_reset_applies(is_persistent_like: bool, health: f32) -> bool {
    is_persistent_like && health != -1.0
}

/// ドア開閉の分岐（L173・核）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorAction {
    /// 対象外。
    None,
    /// 遠隔操作系へ委譲。
    DelegateRemote,
    /// 開く作用を呼ぶ。
    Open,
    /// 閉じる作用を呼ぶ。
    Close,
}

/// ドア開閉の作用選択。
pub fn door_action(has_ref: bool, base_valid: bool, remote_available: bool, is_remote_target: bool, open: bool) -> DoorAction {
    if !has_ref || !base_valid {
        return DoorAction::None;
    }
    if remote_available && !is_remote_target {
        return DoorAction::DelegateRemote;
    }
    if open {
        DoorAction::Open
    } else {
        DoorAction::Close
    }
}

/// 開閉アニメーションの組選択（L173・核）：開く場合は 開→閉 の順で再生元と先を返す。
pub fn door_sequence_pair(open: bool, open_seq: u32, close_seq: u32) -> Option<(u32, u32)> {
    if open_seq == 0 || close_seq == 0 {
        return None;
    }
    if open {
        Some((open_seq, close_seq))
    } else {
        Some((close_seq, open_seq))
    }
}

/// フォーム生成（L441・核）。
/// 種別から生成できれば初期化し、追跡登録する。
pub fn create_form_object(type_id: u32, creatable: &[u32]) -> Option<u32> {
    if creatable.contains(&type_id) {
        Some(type_id)
    } else {
        None
    }
}

/// スカラー削除デストラクタ（L443・DTOR行）。
/// 本体初期化後に、フラグ1があれば解放する。常に自分を返す。
pub fn scalar_deleting_destructor<T>(value: T, flags: u32, mut free: impl FnMut(&T)) -> T {
    if flags & 1 != 0 {
        free(&value);
    }
    value
}

/// グループ書き出しの核（L55・部分）。
/// フォームが属さない最後のグループまで現在グループを畳む必要があるかを返す。
pub fn group_unwind_target(form_in_groups: &[bool]) -> Option<usize> {
    let mut last = None;
    for (i, inside) in form_in_groups.iter().enumerate() {
        if !inside {
            last = Some(i);
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durability_basic_crossing() {
        let entries = vec![
            DurabilityEntry { level: 75, part_a: 11, effect_id: 1, model: 0, ..Default::default() },
            DurabilityEntry { level: 50, part_a: 12, effect_id: 2, model: 0, ..Default::default() },
            DurabilityEntry { level: 25, part_a: 13, effect_id: 3, model: 0, ..Default::default() },
        ];
        let out = apply_durability(100.0, 100.0, 40.0, None, &entries).unwrap();
        assert_eq!(out.old_level, 100);
        assert_eq!(out.remaining, 60.0);
        assert_eq!(out.new_part, 11);
        assert_eq!(out.crossed_end, 1);
    }
    #[test]
    fn durability_sentinel_and_zero() {
        let out = apply_durability(80.0, -1.0, 80.0, None, &[]).unwrap();
        assert_eq!(out.old_level, 100);
        assert_eq!(out.remaining, 0.0);
        assert!(out.hide_at_zero);
        assert!(apply_durability(80.0, 0.0, 1.0, None, &[]).is_none());
    }
    #[test]
    fn durability_flag1_rounds() {
        let entries = vec![DurabilityEntry { level: 50, part_a: 7, effect_id: 9, model: 0, flag1: true, ..Default::default() }];
        let out = apply_durability(200.0, 200.0, 120.0, None, &entries).unwrap();
        assert_eq!(out.remaining, 100.0);
        assert_eq!(out.new_level, 50);
    }
    #[test]
    fn health_and_door() {
        assert!(health_reset_applies(true, 3.0));
        assert!(!health_reset_applies(true, -1.0));
        assert!(!health_reset_applies(false, 3.0));
        assert_eq!(door_action(true, true, true, false, true), DoorAction::DelegateRemote);
        assert_eq!(door_action(true, true, false, false, false), DoorAction::Close);
        assert_eq!(door_action(false, true, false, false, true), DoorAction::None);
        assert_eq!(door_sequence_pair(true, 10, 20), Some((10, 20)));
        assert_eq!(door_sequence_pair(false, 10, 20), Some((20, 10)));
        assert_eq!(door_sequence_pair(true, 0, 20), None);
    }
    #[test]
    fn create_and_scalar_delete() {
        assert_eq!(create_form_object(5, &[1, 5]), Some(5));
        assert_eq!(create_form_object(9, &[1, 5]), None);
        let mut freed = 0;
        let v = scalar_deleting_destructor(42, 1, |_| freed += 1);
        assert_eq!(v, 42);
        assert_eq!(freed, 1);
        let v2 = scalar_deleting_destructor(42, 0, |_| freed += 1);
        assert_eq!(v2, 42);
        assert_eq!(freed, 1);
    }
    #[test]
    fn group_unwind() {
        assert_eq!(group_unwind_target(&[true, false, true, false]), Some(3));
        assert_eq!(group_unwind_target(&[true, true]), None);
    }
}
