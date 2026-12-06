//! B092 ドラフト (アクション列挙 / キー受付 / 最良ヒット系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_types::*;

/// VA 0096ab90: カーソル列挙でアクションを順に適用する。アクションが
/// 無い位置で列挙を止める。カーソル (First/Next) とアクション取得、
/// 適用はシーム。
pub fn apply_action_sequence(
    count: usize,
    mut action_at: impl FnMut(usize) -> Option<u32>,
    mut apply: impl FnMut(u32),
) {
    let mut keep_going = true;
    let mut position: i32 = if count == 0 { -1 } else { 0 };
    while keep_going && position != -1 {
        let action = action_at(position as usize);
        position = if (position as usize) + 1 < count {
            position + 1
        } else {
            -1
        };
        match action {
            Some(a) => apply(a),
            None => keep_going = false,
        }
    }
}

/// VA 0096ac50 のコレクション項目。
#[derive(Clone, Copy, Debug, Default)]
pub struct AcceptEntry {
    pub has_target: bool,
    pub accepts: bool,
}

/// VA 0096ac50: キー検証シームが真で、コレクションの全項目 (対象が
/// あるもの) がキーを受け入れる間だけ真を保つ。
pub fn collection_accepts_key(
    key_ok: impl Fn() -> bool,
    entries: &[AcceptEntry],
) -> bool {
    let mut ok = key_ok();
    let mut i = 0usize;
    while i < entries.len() && ok {
        let entry = entries[i];
        if entry.has_target {
            ok = entry.accepts;
        }
        i += 1;
    }
    ok
}

/// VA 0096ad60 の入力レコード。
#[derive(Clone, Copy, Debug, Default)]
pub struct BestHitInput {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub left_root: usize,
    pub left_value: f32,
    pub right_root: usize,
    pub right_value: f32,
}

/// VA 0096ad60 の保持レコード。
#[derive(Clone, Copy, Debug, Default)]
pub struct BestHit {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub left: Option<usize>,
    pub left_value: f32,
    pub right: usize,
    pub right_value: f32,
    pub distance: f32,
}

/// VA 0096ad60: 左が無いか入力の b.w が保持中の b.w より小さい場合に
/// 入力で置き換える (a/b のコピー、左右ルートと値、距離 = b.w)。
pub fn best_hit_consider(best: &mut BestHit, input: &BestHitInput) {
    if best.left.is_none() || input.b[3] < best.b[3] {
        best.a = input.a;
        best.b = input.b;
        best.left = Some(input.left_root);
        best.left_value = input.left_value;
        best.right = input.right_root;
        best.right_value = input.right_value;
        best.distance = input.b[3];
    }
}

/// VA 0096ae00 の所有者レコード (抜粋)。
#[derive(Clone, Copy, Debug, Default)]
pub struct TaskOwner {
    pub kind: i32,
    pub value: f32,
    pub flags: u32,
    pub vector: V4,
    pub enable_calls: u32,
    pub fallback_calls: u32,
}

/// VA 0096ae00: 種別が 11 でなければフォールバックシームを呼んで戻る。
/// 種別 11 なら有効化 (flags |= 1024) し、ベクトルを (0, 0, value, 0)
/// に設定する。
pub fn task_owner_update(owner: &mut TaskOwner, mut fallback: impl FnMut()) {
    if owner.kind != 11 {
        fallback();
        owner.fallback_calls += 1;
        return;
    }
    owner.flags |= 1024;
    owner.enable_calls += 1;
    owner.vector = V4::new(0.0, 0.0, owner.value, 0.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_sequence_stops_at_none() {
        let mut applied = Vec::new();
        apply_action_sequence(
            4,
            |i| if i < 2 { Some(i as u32 + 10) } else { None },
            |a| applied.push(a),
        );
        assert_eq!(applied, vec![10, 11]);
    }

    #[test]
    fn accepts_and_best_hit_and_task() {
        assert!(collection_accepts_key(|| true, &[AcceptEntry { has_target: true, accepts: true }]));
        assert!(!collection_accepts_key(|| true, &[AcceptEntry { has_target: true, accepts: false }]));
        assert!(!collection_accepts_key(|| false, &[]));
        let mut best = BestHit::default();
        let input = BestHitInput {
            a: [1.0, 2.0, 3.0, 4.0],
            b: [0.0, 0.0, 0.0, 5.0],
            left_root: 7,
            left_value: 1.5,
            right_root: 8,
            right_value: 2.5,
        };
        best_hit_consider(&mut best, &input);
        assert_eq!(best.distance, 5.0);
        assert_eq!(best.left, Some(7));
        let worse = BestHitInput {
            b: [0.0, 0.0, 0.0, 9.0],
            ..input
        };
        best_hit_consider(&mut best, &worse);
        assert_eq!(best.distance, 5.0);
        let mut owner = TaskOwner {
            kind: 11,
            value: 3.0,
            ..Default::default()
        };
        task_owner_update(&mut owner, || {});
        assert_eq!(owner.flags, 1024);
        assert_eq!(owner.vector, V4::new(0.0, 0.0, 3.0, 0.0));
    }
}
