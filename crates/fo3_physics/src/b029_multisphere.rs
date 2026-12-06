//! マルチスフィア（複数球）衝突エージェントの計算モデル（下書き）。
//!
//! コールバック包装・全通知・項目変換走査・球ごとの処理振り分けを
//! 台帳トレースの計算順序そのままにモデル化する。
//! 実際の子エージェント処理は名前つきシームとして渡す。

use crate::b029_capsule_triangle::{CallbackTemp, CpuCallData, CALLBACK_BOUND_TOKEN, CALLBACK_DESCRIPTOR_TOKEN, CALLBACK_VTABLE_TOKEN};

/// コールバック包装（マルチスフィア版）: 一時状態（値・フラグ 0・
/// 仮想表トークン）を作り、引数の順を入れ替えて処理シームを呼ぶ。
pub fn multisphere_callback(
    arg1: usize,
    arg2: usize,
    arg3: usize,
    value: u32,
    process: &dyn Fn(usize, usize, usize, &CallbackTemp),
) {
    let temp = CallbackTemp { value, flag: 0, vtable_token: CALLBACK_VTABLE_TOKEN };
    process(arg2, arg1, arg3, &temp);
}

/// コレクタつき実行: 値でコレクタを作り（シーム）、引数の順を入れ替えて
/// 処理シームを呼ぶ。
pub fn run_with_collector(
    first: usize,
    second: usize,
    third: usize,
    value: i32,
    make_collector: &dyn Fn(i32) -> usize,
    process: &dyn Fn(usize, usize, usize, usize),
) {
    let collector = make_collector(value);
    process(second, first, third, collector);
}

/// コレクタエントリ: フィルタ値でコレクタを作り（シーム）、引数の順を
/// 入れ替えて処理シームを呼ぶ。
pub fn multisphere_collector_entry(
    first: usize,
    second: usize,
    third: usize,
    filter: i32,
    make_collector: &dyn Fn(i32) -> usize,
    process: &dyn Fn(usize, usize, usize, usize),
) {
    let collector = make_collector(filter);
    process(second, first, third, collector);
}

/// リスナ項目のモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NotifyEntry {
    /// リスナ識別子。
    pub listener_id: usize,
}

/// 全通知: 全項目のリスナへ値を通知し、最後に終了シームを 1 で呼ぶ。
pub fn notify_all(entries: &[NotifyEntry], value: u32, notify: &dyn Fn(usize, u32), finish: &dyn Fn(i32)) {
    for e in entries {
        notify(e.listener_id, value);
    }
    finish(1);
}

/// 4 成分ベクトルのモデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4Model {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

/// 変換行列のモデル（行優先 3x3 + 平行移動）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MatrixModel {
    /// 行 0。
    pub row0: Vec4Model,
    /// 行 1。
    pub row1: Vec4Model,
    /// 行 2。
    pub row2: Vec4Model,
    /// 平行移動。
    pub translation: Vec4Model,
}

/// 項目変換走査の 1 項目。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformEntry {
    /// 基準点列へのオフセット。
    pub offset: usize,
    /// 子呼び出し識別子。
    pub child_id: usize,
}

/// 項目変換走査: 項目を末尾から先頭へ走査し、各項目について
/// 基準点 + オフセット + 2 の点を変換行列で回転させ平行移動を加え、
/// 衝突情報へ点の w を入れ、文脈を組み立てて子呼び出しシームを呼ぶ。
/// 平行移動 w には定数シームの値を加える。
pub fn transform_entries_scan(
    base_points: &[Vec4Model],
    entries: &[TransformEntry],
    source: &MatrixModel,
    w_constant: f32,
    child_call: &dyn Fn(usize, usize, f32), // (子識別子, 添字, 衝突半径成分)
) {
    let mut copy = *source;
    let mut i = entries.len() as i32 - 1;
    if i >= 0 {
        let mut e_index = 0usize;
        loop {
            let e = entries[e_index];
            let p = base_points[e.offset + 2];
            let (x, y, z) = (p.x, p.y, p.z);
            let n = Vec4Model {
                x: x * copy.row0.x + y * copy.row1.x + z * copy.row2.x,
                y: x * copy.row0.y + y * copy.row1.y + z * copy.row2.y,
                z: x * copy.row0.z + y * copy.row1.z + z * copy.row2.z,
                w: 0.0,
            };
            let s = source.translation;
            copy.translation = Vec4Model {
                x: s.x + n.x,
                y: s.y + n.y,
                z: s.z + n.z,
                w: s.w + w_constant,
            };
            child_call(e.child_id, i as usize, p.w);
            e_index += 1;
            i -= 1;
            if i < 0 {
                break;
            }
        }
    }
}

/// 球項目のモデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SphereEntry {
    /// 形状キー。
    pub key: usize,
    /// 子エージェント識別子。
    pub agent_id: usize,
}

/// 球ごとの処理振り分け: 残り件数を件数-1 から 0 まで数え、各球について
/// 球中心を回転させ本体平行移動を加えた代理平行移動を作り、半径を設定し、
/// キー = 残り件数で代理を設定して子エージェント処理シームを呼ぶ。
/// コレクタの早期終了が立ったら止める。
#[allow(clippy::too_many_arguments)]
pub fn process_spheres(
    sphere_points: &[Vec4Model],
    rotation_columns: &[Vec4Model; 3],
    body_translation: Vec4Model,
    entries: &[SphereEntry],
    process_agent: &dyn Fn(usize, Vec4Model, f32, i32) -> bool, // (agent, 平行移動, 半径, キー) -> 早期終了
) {
    let mut remaining = entries.len() as i32 - 1;
    let mut index = 0usize;
    while remaining >= 0 {
        let entry = entries[index];
        let point = sphere_points[entry.key];
        let (v0, v1, v2) = (point.x, point.y, point.z);
        let rotated = Vec4Model {
            x: rotation_columns[0].x * v0 + rotation_columns[1].x * v1 + rotation_columns[2].x * v2,
            y: rotation_columns[0].y * v0 + rotation_columns[1].y * v1 + rotation_columns[2].y * v2,
            z: rotation_columns[0].z * v0 + rotation_columns[1].z * v1 + rotation_columns[2].z * v2,
            w: 0.0,
        };
        let dst = Vec4Model {
            x: body_translation.x + rotated.x,
            y: body_translation.y + rotated.y,
            z: body_translation.z + rotated.z,
            w: body_translation.w + rotated.w,
        };
        let radius = point.w;
        let early_out = process_agent(entry.agent_id, dst, radius, remaining);
        if early_out {
            break;
        }
        index += 1;
        remaining -= 1;
    }
}

/// 貫通取得の呼び出し: 呼び出しデータ（値・境界・記述子）を作り、
/// 引数の順を入れ替えて貫通取得シームを呼ぶ。
pub fn multisphere_get_penetrations_call(
    first: usize,
    second: usize,
    third: usize,
    value: u32,
    get_penetrations: &dyn Fn(usize, usize, usize, &CpuCallData),
) {
    let data = CpuCallData {
        value,
        bound_token: CALLBACK_BOUND_TOKEN,
        descriptor_token: CALLBACK_DESCRIPTOR_TOKEN,
    };
    get_penetrations(second, first, third, &data);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn notify_all_then_finish() {
        let calls = RefCell::new(Vec::new());
        let entries = vec![NotifyEntry { listener_id: 1 }, NotifyEntry { listener_id: 2 }];
        notify_all(&entries, 7, &|id, v| calls.borrow_mut().push((id, v)), &|n| calls.borrow_mut().push((999, n as u32)));
        assert_eq!(*calls.borrow(), vec![(1, 7), (2, 7), (999, 1)]);
    }

    #[test]
    fn transform_scan_reverse_order() {
        let base: Vec<Vec4Model> = (0..6).map(|i| Vec4Model { x: i as f32, y: 0.0, z: 0.0, w: 100.0 + i as f32 }).collect();
        let entries = vec![
            TransformEntry { offset: 0, child_id: 10 },
            TransformEntry { offset: 1, child_id: 20 },
        ];
        let source = MatrixModel {
            row0: Vec4Model { x: 1.0, ..Default::default() },
            row1: Vec4Model { y: 1.0, ..Default::default() },
            row2: Vec4Model { z: 1.0, ..Default::default() },
            translation: Vec4Model::default(),
        };
        let seen = RefCell::new(Vec::new());
        transform_entries_scan(&base, &entries, &source, 0.5, &|child, idx, w| {
            seen.borrow_mut().push((child, idx, w));
        });
        // 添字は 1, 0 の順（逆走査）、点は offset+2
        assert_eq!(*seen.borrow(), vec![(10, 1, 102.0), (20, 0, 103.0)]);
    }

    #[test]
    fn process_spheres_reverse_keys_and_early_out() {
        let points = vec![
            Vec4Model { x: 1.0, y: 0.0, z: 0.0, w: 0.5 },
            Vec4Model { x: 0.0, y: 2.0, z: 0.0, w: 1.5 },
        ];
        let cols = [
            Vec4Model { x: 1.0, ..Default::default() },
            Vec4Model { y: 1.0, ..Default::default() },
            Vec4Model { z: 1.0, ..Default::default() },
        ];
        let entries = vec![SphereEntry { key: 0, agent_id: 11 }, SphereEntry { key: 1, agent_id: 22 }];
        let seen = RefCell::new(Vec::new());
        process_spheres(&points, &cols, Vec4Model::default(), &entries, &|agent, dst, radius, key| {
            seen.borrow_mut().push((agent, dst.x + dst.y, radius, key));
            false
        });
        assert_eq!(*seen.borrow(), vec![(11, 1.0, 0.5, 1), (22, 2.0, 1.5, 0)]);
        // 早期終了
        let count = RefCell::new(0);
        process_spheres(&points, &cols, Vec4Model::default(), &entries, &|_, _, _, _| {
            *count.borrow_mut() += 1;
            true
        });
        assert_eq!(*count.borrow(), 1);
    }

    #[test]
    fn callback_and_collector_swap() {
        let seen = RefCell::new(Vec::new());
        multisphere_callback(1, 2, 3, 8, &|a, b, c, t| seen.borrow_mut().push((a, b, c, t.value)));
        assert_eq!(*seen.borrow(), vec![(2, 1, 3, 8)]);
        let seen2 = RefCell::new(Vec::new());
        run_with_collector(1, 2, 3, 5, &|v| (v * 10) as usize, &|a, b, c, col| {
            seen2.borrow_mut().push((a, b, c, col));
        });
        assert_eq!(*seen2.borrow(), vec![(2, 1, 3, 50)]);
    }
}
