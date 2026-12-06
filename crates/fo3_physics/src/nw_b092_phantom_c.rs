//! B092 ドラフト (追跡レコード / シミュレーション系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_types::*;

/// VA 0097e450 / 0097e570 共通: 追跡レコード同士の近接判定。
/// 距離二乗が tol (許容フィールド二乗) 未満で、回転差シーム値 × f^2 が
/// 回転許容二乗未満なら true を返し何もしない。そうでなければ相手の
/// 位置・回転を自分へコピーして false を返す。tol フィールドと回転
/// 許容フィールドの組が 2 行で異なる (54/58 と 5c/60)。
#[derive(Clone, Copy, Debug, Default)]
pub struct TrackRecord {
    pub pos: V4,
    pub rot: V4,
    pub tol_pos_a: f32,
    pub tol_rot_a: f32,
    pub tol_pos_b: f32,
    pub tol_rot_b: f32,
    pub other_factor: f32,
}

pub fn track_record_check(
    rec: &mut TrackRecord,
    other: &TrackRecord,
    use_b_fields: bool,
    rotation_diff: impl Fn(V4, V4) -> f32,
) -> bool {
    let f = other.other_factor;
    let d = V4::new(
        rec.pos.x - other.pos.x,
        rec.pos.y - other.pos.y,
        rec.pos.z - other.pos.z,
        0.0,
    );
    let len_sq = d.x * d.x + d.y * d.y + d.z * d.z;
    let (tol_pos, tol_rot) = if use_b_fields {
        (rec.tol_pos_b, rec.tol_rot_b)
    } else {
        (rec.tol_pos_a, rec.tol_rot_a)
    };
    let tol = tol_pos * tol_pos;
    if len_sq < tol {
        let r = rotation_diff(rec.rot, other.rot);
        let a = r * f * f;
        let b = tol_rot * tol_rot;
        if a < b {
            return true;
        }
    }
    rec.pos = other.pos;
    rec.rot = other.rot;
    false
}

/// VA 0097f1c0: シミュレーションの構築。基底構築の後、14/18 番目を
/// 0、20 番目を -1、24 番目を 0.0001、28 番目を 0、10 番目を 1、
/// 08 番目を 0 に設定する (オフセットはフィールド順で表現)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SimulationRecord {
    pub world: i32,
    pub unk08: i32,
    pub unk10: i32,
    pub unk14: f32,
    pub unk18: f32,
    pub unk20: f32,
    pub unk24: f32,
    pub unk28: i32,
}

pub fn simulation_new(world: i32) -> SimulationRecord {
    SimulationRecord {
        world,
        unk08: 0,
        unk10: 1,
        unk14: 0.0,
        unk18: 0.0,
        unk20: -1.0,
        unk24: 0.0001,
        unk28: 0,
    }
}

/// VA 0097f4f0: 全アイランドの全エンティティへ処理シームを呼ぶ
/// (処理対象はワールド情報で、呼び出し回数だけが観測可能な原典形)。
pub fn simulation_process_islands(islands: &[usize], mut process: impl FnMut()) {
    for &count in islands {
        for _ in 0..count {
            process();
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn simulation_and_track() {
        let sim = simulation_new(3);
        assert_eq!(sim.unk20, -1.0);
        assert_eq!(sim.unk24, 0.0001);
        assert_eq!(sim.unk10, 1);
        let calls = Cell::new(0);
        simulation_process_islands(&[2, 3], || calls.set(calls.get() + 1));
        assert_eq!(calls.get(), 5);
        // 近接: 距離 0、回転差 0 -> true でコピーしない。
        let mut rec = TrackRecord {
            pos: V4::new(1.0, 0.0, 0.0, 0.0),
            tol_pos_a: 2.0,
            tol_rot_a: 1.0,
            ..Default::default()
        };
        let other = TrackRecord {
            pos: V4::new(1.0, 0.0, 0.0, 0.0),
            other_factor: 3.0,
            ..Default::default()
        };
        assert!(track_record_check(&mut rec, &other, false, |_a, _b| 0.0));
        // 遠方: false で相手をコピー。
        let far = TrackRecord {
            pos: V4::new(100.0, 0.0, 0.0, 0.0),
            ..Default::default()
        };
        assert!(!track_record_check(&mut rec, &far, false, |_a, _b| 0.0));
        assert_eq!(rec.pos, V4::new(100.0, 0.0, 0.0, 0.0));
    }
}
