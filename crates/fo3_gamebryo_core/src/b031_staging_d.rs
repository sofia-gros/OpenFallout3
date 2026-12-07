//! アイテム配置試行の本体の下書き。回転・正規化・フィルタ合成等の
//! この処理自身の計算は中核に着地させ、視点取得・レイ照射・幻影重なり検査の
//! ワールド依存部は名前つきシームとして明示する。補助計算は b031_staging_b の
//! 配置ヘルパ群を使う。

use crate::b031_staging_b::{
    advance_spin_angle, placement_clear, placement_lift, placement_pullback, placement_step_angle,
    placement_tries,
};

/// 一回転分の角度（回転角の折返しに使う）。
const FULL_TURN: f32 = 6.283_185_5;

/// 配置試行が保持する回転角の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlacementSpinState {
    /// 前進対象の回転角
    pub angle: f32,
    /// 前回使用した回転角（非前進時に使う）
    pub saved_angle: f32,
}

/// Z 軸回転の適用: x' = cos*x + sin*y, y' = -sin*x + cos*y, z' = z。
fn rotate_z(angle: f32, v: [f32; 3]) -> [f32; 3] {
    let (s, c) = angle.sin_cos();
    [c * v[0] + s * v[1], -s * v[0] + c * v[1], v[2]]
}

/// ベクトルの正規化: 長さが 1e-6 より大きければ逆数で割し、そうでなければ零にする。
fn unitize(v: &mut [f32; 3]) {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-6 {
        let inv = 1.0 / len;
        v[0] *= inv;
        v[1] *= inv;
        v[2] *= inv;
    } else {
        v[0] = 0.0;
        v[1] = 0.0;
        v[2] = 0.0;
    }
}

/// 層フィルタ語の合成: グループを上位半分へ置き、層を OR で重ねる。
fn make_filter(layer: u32, group: u16) -> u32 {
    let mut word = (group as u32) << 16;
    word |= layer;
    word
}

/// アイテム配置試行の本体。
///
/// 幅 = アイテム寸法 * 2、最小隙間 = 設定値に単位換算係数を掛けたもの、
/// 配置距離 = 距離基礎値 * 距離倍率、を先に求める。次に視点と狙い方向を取り、
/// 前進指定があれば回転角を進めて（使用角を保存し、さらに進めて一回転で折返す）、
/// 無ければ保存角を使う。配置済みでない間 i = 0..=試行回数 を回し、各試行で
/// 方向 = 回転 * 狙い（i>=1 では z を落として正規化し、試行角だけ追加回転する）、
/// 層42＋自グループのフィルタでレイを照射する。命中時は命中長から引き戻して
/// 配置点を求め、平面方向の隙間が最小隙間を超えたときだけ空きとする。外れた
/// ときは配置距離＋半幅まで伸ばした点を空きとする。空きなら半径＝半幅の球で
/// 幻影を作り重なり対を集め、重なりが無ければ配置成立とする。全試行が不成立で
/// 周囲試行ありなら、自位置を持ち上げ量だけ上げた点を返し真を返す。
///
/// シーム: `eye_and_aim` は視点と狙い方向を返す（内部で真偽引数 true を渡す呼出し）。
/// `collision_group` は衝突グループ番号を返し、正典の位置で2回呼ばれる。
/// `cast_ray` は (フィルタ, 始点, 変位) を受け、命中すれば最初の命中割合を返す
/// （始点・変位の物理単位換算はシーム側で行う）。
/// `ghost_overlap_count` は (フィルタ, 球半径, 配置点) を受け、球の生成・記述子設定
/// （恒等変換＋配置点の物理単位換算）・幻影生成と自エリア空間への接続・対収集・
/// 解除・球解放までを正典順に行い、重なり対の数を返す。
#[allow(clippy::too_many_arguments)]
pub fn try_place_item(
    spin: &mut PlacementSpinState,
    item_extent: f32,
    gap_setting: f32,
    dist_base: f32,
    dist_scale: f32,
    own_pos: [f32; 3],
    try_around: bool,
    advance: bool,
    out_pos: &mut [f32; 3],
    mut eye_and_aim: impl FnMut() -> ([f32; 3], [f32; 3]),
    mut collision_group: impl FnMut() -> u16,
    mut cast_ray: impl FnMut(u32, [f32; 3], [f32; 3]) -> Option<f32>,
    mut ghost_overlap_count: impl FnMut(u32, f32, [f32; 3]) -> usize,
) -> bool {
    let span = item_extent * 2.0;
    let min_gap = (gap_setting as f64 * 6.999_040_126_800_537) as f32;
    let place_dist = dist_base * dist_scale;
    let (eye, aim) = eye_and_aim();
    let spin_used = if advance {
        let (used, next) = advance_spin_angle(spin.angle, span, place_dist, FULL_TURN);
        spin.saved_angle = used;
        spin.angle = next;
        used
    } else {
        spin.saved_angle
    };
    let mut placed = false;
    let tries = placement_tries(try_around);
    let mut i = 0;
    while !placed && i <= tries {
        let mut dir = rotate_z(spin_used, aim);
        if i != 0 {
            dir[2] = 0.0;
            unitize(&mut dir);
            let step = placement_step_angle(i, tries);
            dir = rotate_z(step, dir);
        }
        let mut clear = false;
        let filter = make_filter(42, collision_group());
        let delta = [
            dir[0] * (place_dist + span),
            dir[1] * (place_dist + span),
            dir[2] * (place_dist + span),
        ];
        match cast_ray(filter, eye, delta) {
            Some(frac) => {
                let hit_len = ((place_dist + span) as f64 * frac as f64) as f32;
                let pull_back = placement_pullback(hit_len, span);
                dir[0] *= pull_back;
                dir[1] *= pull_back;
                dir[2] *= pull_back;
                *out_pos = [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]];
                let flat_len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
                if placement_clear(flat_len, span, min_gap) {
                    clear = true;
                }
            }
            None => {
                let reach = span / 2.0 + place_dist;
                dir[0] *= reach;
                dir[1] *= reach;
                dir[2] *= reach;
                *out_pos = [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]];
                clear = true;
            }
        }
        if clear {
            let shape_filter = make_filter(42, collision_group());
            let overlaps = ghost_overlap_count(shape_filter, span / 2.0, *out_pos);
            if overlaps == 0 {
                placed = true;
            }
        }
        i += 1;
    }
    if !placed && try_around {
        let lift = placement_lift(span);
        *out_pos = own_pos;
        out_pos[2] += lift;
        return true;
    }
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// 呼出し記録つきシーム一式。
    struct Rig {
        group_calls: Rc<RefCell<u32>>,
        cast_log: Rc<RefCell<Vec<(u32, [f32; 3], [f32; 3])>>>,
        ghost_log: Rc<RefCell<Vec<(u32, f32, [f32; 3])>>>,
    }

    fn rig() -> Rig {
        Rig {
            group_calls: Rc::new(RefCell::new(0)),
            cast_log: Rc::new(RefCell::new(Vec::new())),
            ghost_log: Rc::new(RefCell::new(Vec::new())),
        }
    }

    #[test]
    fn miss_first_try_places() {
        let r = rig();
        let gc = r.group_calls.clone();
        let cl = r.cast_log.clone();
        let gl = r.ghost_log.clone();
        let mut spin = PlacementSpinState { angle: 0.0, saved_angle: 0.0 };
        let mut out = [0.0; 3];
        // span=4, place_dist=10*1=10, aim=+x, eye=原点
        let ok = try_place_item(
            &mut spin,
            2.0,
            0.0,
            10.0,
            1.0,
            [100.0, 200.0, 300.0],
            false,
            false,
            &mut out,
            || ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            || {
                *gc.borrow_mut() += 1;
                7
            },
            |filter, start, delta| {
                cl.borrow_mut().push((filter, start, delta));
                None
            },
            |filter, radius, pos| {
                gl.borrow_mut().push((filter, radius, pos));
                0
            },
        );
        assert!(ok);
        // 外れ: out = eye + dir * (span/2 + placeDist) = (12, 0, 0)
        assert_eq!(out, [12.0, 0.0, 0.0]);
        // フィルタは group<<16 | 42、変位は dir * (placeDist + span) = 14
        assert_eq!(*r.cast_log.borrow(), vec![((7 << 16) | 42, [0.0; 3], [14.0, 0.0, 0.0])]);
        // 幻影: 半径 span/2 = 2、位置は配置点
        assert_eq!(*r.ghost_log.borrow(), vec![((7 << 16) | 42, 2.0, [12.0, 0.0, 0.0])]);
        // グループ取得はレイ用と形状用で2回
        assert_eq!(*r.group_calls.borrow(), 2);
    }

    #[test]
    fn hit_without_gap_never_tests_ghost() {
        let r = rig();
        let gl = r.ghost_log.clone();
        let mut spin = PlacementSpinState { angle: 0.0, saved_angle: 0.0 };
        let mut out = [0.0; 3];
        // span=4, place_dist=10, 命中割合0.5 → hitLen=7, pullBack=5, flat長=5
        // gap = 5 - 2 = 3, minGap = 1.0 * 6.999... ≈ 7 → 3 - 7 は正でないので不成立
        let ok = try_place_item(
            &mut spin,
            2.0,
            1.0,
            10.0,
            1.0,
            [100.0, 200.0, 300.0],
            false,
            false,
            &mut out,
            || ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            || 7,
            |_, _, _| Some(0.5),
            |filter, radius, pos| {
                gl.borrow_mut().push((filter, radius, pos));
                0
            },
        );
        assert!(!ok);
        // 命中時は配置点が書かれる (eye + dir*pullBack)
        assert_eq!(out, [5.0, 0.0, 0.0]);
        assert!(r.ghost_log.borrow().is_empty());
    }

    #[test]
    fn hit_with_gap_but_overlap_not_placed() {
        let mut spin = PlacementSpinState { angle: 0.0, saved_angle: 0.0 };
        let mut out = [0.0; 3];
        // 命中割合1.0 → hitLen=14, pullBack=12, flat長=12, gap=10 > minGap(≈7) で空き
        // しかし重なり1件 → 不成立、周囲試行なしなので偽
        let ok = try_place_item(
            &mut spin,
            2.0,
            1.0,
            10.0,
            1.0,
            [100.0, 200.0, 300.0],
            false,
            false,
            &mut out,
            || ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            || 7,
            |_, _, _| Some(1.0),
            |_, _, _| 1,
        );
        assert!(!ok);
        assert_eq!(out, [12.0, 0.0, 0.0]);
    }

    #[test]
    fn fallback_lifts_own_position_after_all_tries() {
        let casts = Rc::new(RefCell::new(0u32));
        let cc = casts.clone();
        let mut spin = PlacementSpinState { angle: 0.0, saved_angle: 0.0 };
        let mut out = [0.0; 3];
        // 全試行で外れるが重なりあり → 11回 (i=0..=10) 回って fallback
        let ok = try_place_item(
            &mut spin,
            2.0,
            0.0,
            10.0,
            1.0,
            [100.0, 200.0, 300.0],
            true,
            false,
            &mut out,
            || ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            || 7,
            |_, _, _| {
                *cc.borrow_mut() += 1;
                None
            },
            |_, _, _| 3,
        );
        assert!(ok);
        assert_eq!(*casts.borrow(), 11);
        // fallback: 自位置 + min(64, span/2)=2 を z へ
        assert_eq!(out, [100.0, 200.0, 302.0]);
    }

    #[test]
    fn advance_updates_spin_state() {
        let mut spin = PlacementSpinState { angle: 0.0, saved_angle: 9.0 };
        let mut out = [0.0; 3];
        let ok = try_place_item(
            &mut spin,
            2.0,
            0.0,
            10.0,
            1.0,
            [0.0; 3],
            false,
            true,
            &mut out,
            || ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            || 7,
            |_, _, _| None,
            |_, _, _| 0,
        );
        assert!(ok);
        // angle=0 では1回目の加算は飛ばされ used=0 が保存角になり、
        // 2回目の加算 asin(min(1, 4*0.5/10)) = asin(0.2) が前進角になる
        assert_eq!(spin.saved_angle, 0.0);
        assert!((spin.angle - 0.2f32.asin()).abs() < 1e-6);
    }
}
