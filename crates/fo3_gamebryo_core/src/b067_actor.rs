//! 俳優まわりの問い合わせ・ラグドール制御・ノード走査の下書き。
//!
//! 中核の条件評価・代入順序は台帳トレース通りに実装し、エンジン本体への
//! 作用は名前つきシーム（クロージャ引数）として分離する。

/// 浮動小数クエリの初期化対象フィールド群。
#[derive(Debug, Clone, PartialEq)]
pub struct BooleanFloatQuery {
    pub f14: f32,
    pub i00: i32,
    pub f18: f32,
    pub i04: i32,
    pub f1c: f32,
    pub i08: i32,
    pub f20: f32,
    pub i0c: i32,
    pub f24: f32,
    pub i10: i32,
    pub f28: f32,
    pub f2c: f32,
    pub vec_a: [f32; 3],
    pub vec_b: [f32; 3],
    pub f34: f32,
    pub f5c: f32,
    pub i30: i32,
    pub i50: i32,
    pub i54: i32,
    pub i58: i32,
    pub i60: i32,
}

/// 浮動小数クエリを既定値で初期化する。代入順序はトレース通り。
pub fn init_boolean_float_query(q: &mut BooleanFloatQuery, default_vec: [f32; 3]) {
    q.f14 = 0.0;
    q.i00 = 0;
    q.f18 = 0.0;
    q.i04 = 0;
    q.f1c = 0.0;
    q.i08 = 0;
    q.f20 = 0.0;
    q.i0c = 0x49;
    q.f24 = 0.0;
    q.i10 = -1;
    q.f28 = 0.0;
    q.f2c = 0.0;
    q.vec_a = default_vec;
    q.vec_b = default_vec;
    q.f34 = 0.0;
    q.f5c = 0.0;
    q.i30 = 0;
    q.i50 = 0;
    q.i54 = 0;
    q.i58 = 0;
    q.i60 = 0;
}

/// 追加データの有無を示す参照カウンタ付き生成結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpawnedMiddle {
    /// 生成側カウンタの加算後値。
    pub spawn_counter: u32,
    /// 基底側カウンタの加算後値。
    pub base_counter: u32,
    /// 文脈ポインタに 4 を加えた添付先オフセット（文脈なしなら 0）。
    pub attach_offset: usize,
}

/// 中間オブジェクト生成：基底初期化の後に文脈へ添付し、両カウンタを進める。
pub fn spawn_middle(context_present: bool, counters: (u32, u32)) -> SpawnedMiddle {
    let attach_offset = if context_present { 4 } else { 0 };
    SpawnedMiddle {
        spawn_counter: counters.1 + 1,
        base_counter: counters.0 + 1,
        attach_offset,
    }
}

/// イベント配送の判定：対象があり、第三引数があるか追加データのビット 2 が
/// 立っていれば、イベント（種別 0x11）を組み立てて配送可否を返す。
pub fn should_dispatch_event(
    object_present: bool,
    third_arg: u8,
    extra_flag_word: Option<u32>,
    dispatcher_present: bool,
    a1: u8,
    a2: u8,
) -> (bool, Option<(u8, u32, u8)>) {
    let mut result = false;
    let mut event = None;
    if object_present {
        let extra_bit = extra_flag_word.map(|w| w & 2).unwrap_or(0);
        if third_arg != 0 || extra_bit != 0 {
            // イベント: unk04=a2, unk00=0, unk08=0x11, unk0c=a1 の順で構築
            let ev = (a2, 0x11u32, a1);
            result = true;
            if dispatcher_present {
                event = Some(ev);
            } else {
                event = Some(ev);
            }
        }
    }
    (result, event)
}

/// ラグドール制御の有効化状態を決める。
/// 制御フラグが 0 なら有効フラグと要求の積、そうでなければ既存状態を返す。
pub fn ragdoll_next_state(control_flag: u8, active_flag: u8, state_flag: u8, enabled: u8) -> u8 {
    if control_flag == 0 {
        if active_flag != 0 && enabled != 0 {
            1
        } else {
            0
        }
    } else {
        state_flag
    }
}

/// 無効化時に 2 つの姿勢ベクトルを単位クォータニオンへ戻し、汚染フラグを立てる。
pub fn reset_pose_vectors(pose_a: &mut [f32; 4], pose_b: &mut [f32; 4]) -> (bool, bool) {
    pose_a[0] = 0.0;
    pose_a[1] = 0.0;
    pose_a[2] = 0.0;
    pose_a[3] = 1.0;
    pose_b[3] = 1.0;
    pose_b[0] = 0.0;
    pose_b[1] = 0.0;
    pose_b[2] = 0.0;
    (true, true) // (dirty_b, dirty_a) の順で両方 1
}

/// フラグ制御：目標が偽でサブフラグが立っていれば解除処理を呼び、状態を書く。
pub fn apply_flag_controller(base_flag: bool, sub_flag: bool, enabled: bool) -> (bool, bool) {
    let target = base_flag && enabled;
    let call_clear = !target && sub_flag;
    (target, call_clear)
}

/// 三次元点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// 目標点までの距離と再評価条件を計算する（経路探索の再判定中核）。
pub fn path_recheck_distance(pos: Point3, target: Point3) -> f32 {
    let dx = pos.x - target.x;
    let dy = pos.y - target.y;
    let dz = pos.z - target.z;
    let len_sq = dx * dx + dy * dy + dz * dz;
    (len_sq as f64).sqrt() as f32
}

/// 再評価が必要かの条件：経過が上限超、または許可かつ距離超、または予約あり。
pub fn path_needs_reeval(
    now: f32,
    last_time: f32,
    interval_limit: f32,
    allow_far: bool,
    dist: f32,
    dist_limit: f32,
    reserved: i32,
) -> bool {
    now - last_time > interval_limit || (allow_far && dist > dist_limit) || reserved != -1
}

/// 間隔の再計算：保持した係数に定数を掛けて切り捨てる。
pub fn recompute_interval(factor: f32) -> i64 {
    (factor * 1000.0) as i64
}

/// ノードのフラグ判定：子孫探索で得たノードのビット 0x20 とビット 6 を見る。
pub fn node_flag_from_word(word: Option<u16>) -> u8 {
    match word {
        None => 0,
        Some(w) => {
            if w & 0x20 == 0 || (w >> 6) & 1 != 0 {
                0
            } else {
                1
            }
        }
    }
}

/// カテゴリ値の取得：内側テーブルがあればその 0xd8 のバイト、なければ 7。
pub fn category_or_default(inner_byte: Option<u8>) -> u32 {
    inner_byte.map(|b| b as u32).unwrap_or(7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b067_actor_nodes::{clear_field_bit_294, scan_floats_finite};

    #[test]
    fn query_init_defaults() {
        let mut q = BooleanFloatQuery {
            f14: 9.0,
            i00: 9,
            f18: 9.0,
            i04: 9,
            f1c: 9.0,
            i08: 9,
            f20: 9.0,
            i0c: 9,
            f24: 9.0,
            i10: 9,
            f28: 9.0,
            f2c: 9.0,
            vec_a: [9.0; 3],
            vec_b: [9.0; 3],
            f34: 9.0,
            f5c: 9.0,
            i30: 9,
            i50: 9,
            i54: 9,
            i58: 9,
            i60: 9,
        };
        init_boolean_float_query(&mut q, [1.0, 2.0, 3.0]);
        assert_eq!(q.i0c, 0x49);
        assert_eq!(q.i10, -1);
        assert_eq!(q.vec_a, [1.0, 2.0, 3.0]);
        assert_eq!(q.vec_b, [1.0, 2.0, 3.0]);
        assert_eq!(q.f14, 0.0);
    }

    #[test]
    fn ragdoll_state_and_poses() {
        assert_eq!(ragdoll_next_state(0, 1, 7, 1), 1);
        assert_eq!(ragdoll_next_state(0, 0, 7, 1), 0);
        assert_eq!(ragdoll_next_state(1, 1, 7, 1), 7);
        let mut a = [9.0; 4];
        let mut b = [9.0; 4];
        assert_eq!(reset_pose_vectors(&mut a, &mut b), (true, true));
        assert_eq!(a, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(b, [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn event_and_flag_logic() {
        assert_eq!(
            should_dispatch_event(true, 0, Some(2), false, 5, 6).0,
            true
        );
        assert_eq!(
            should_dispatch_event(true, 0, Some(1), false, 5, 6).0,
            false
        );
        assert_eq!(apply_flag_controller(true, true, false), (false, true));
        assert_eq!(apply_flag_controller(true, true, true), (true, false));
    }

    #[test]
    fn distance_and_scan() {
        assert_eq!(
            path_recheck_distance(
                Point3 { x: 3.0, y: 4.0, z: 0.0 },
                Point3 { x: 0.0, y: 0.0, z: 0.0 }
            ),
            5.0
        );
        let mut out = 9u8;
        scan_floats_finite(&mut out, &[1.0, f32::INFINITY, 2.0]);
        assert_eq!(out, 0);
        scan_floats_finite(&mut out, &[1.0, 2.0]);
        assert_eq!(out, 1);
        assert_eq!(category_or_default(None), 7);
        assert_eq!(clear_field_bit_294(0xffff_ffff), 0xffff_7fff);
        assert_eq!(recompute_interval(1.5), 1500);
    }
}
