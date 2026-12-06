//! ドラッグ場モディファイアの下書き。
//!
//! 粒子の速度へ減衰を掛ける場モディファイアの本体群。影響係数と
//! 粒子の年齢から係数を求め、1 未満なら速度を縮め、以上なら
//! 速度を 0 にする。

/// 粒子の最小モデル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragParticle {
    /// 粒子の年齢。
    pub age: f32,
    /// 速度。
    pub velocity: [f32; 3],
}

/// ドラッグ場モディファイアの状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragFieldState {
    /// 影響係数。
    pub influence: f32,
    /// 場の減衰。
    pub field_attenuation: f32,
    /// 距離上限が有効かどうか。
    pub enable_max_distance: bool,
    /// 距離上限（二乗距離と比較される）。
    pub distance_limit: f32,
    /// オフセット 0x30 のフラグ。
    pub flag30: bool,
    /// オフセット 0x34 のベクトル。
    pub vector34: [f32; 3],
    /// 場オブジェクトがあるかどうか。
    pub field_object_present: bool,
}

impl Default for DragFieldState {
    fn default() -> Self {
        Self {
            influence: 0.0,
            field_attenuation: 0.0,
            enable_max_distance: false,
            distance_limit: 0.0,
            flag30: false,
            vector34: [0.0; 3],
            field_object_present: false,
        }
    }
}

/// 減衰適用本体。各粒子について (経過時間 - 年齢) * 減衰係数を
/// 求め、1 未満なら速度へ (1 - 係数) を掛け、以上なら速度を
/// 0 にする。
pub fn apply_drag_damping(damping: f32, delta_time: f32, particles: &mut [DragParticle]) {
    for p in particles.iter_mut() {
        let alpha = (delta_time - p.age) * damping;
        if alpha < 1.0 {
            let factor = 1.0 - alpha;
            p.velocity[0] *= factor;
            p.velocity[1] *= factor;
            p.velocity[2] *= factor;
        } else {
            p.velocity = [0.0; 3];
        }
    }
}

/// 複製本体。確保フック成功時は初期化済みでフラグ 0・ベクトル
/// 原点の複製を返し、失敗時はメンバコピーフック経由の複製へ
/// 自分のフラグとベクトルを写す（トレースの分岐をそのまま
/// 保持する部分着地）。
pub fn clone_drag_field_modifier(
    state: &DragFieldState,
    allocated: Option<DragFieldState>,
    copy_members: &mut dyn FnMut() -> DragFieldState,
) -> DragFieldState {
    match allocated {
        Some(mut clone) => {
            clone.flag30 = false;
            clone.vector34 = [0.0; 3];
            clone
        }
        None => {
            let mut clone = copy_members();
            clone.flag30 = state.flag30;
            clone.vector34 = state.vector34;
            clone
        }
    }
}

/// 場適用本体。場原点フックから得た原点との距離二乗が上限以下
/// の粒子について、(時刻 - 年齢) * 影響係数が 0 でない場合に、
/// 1 未満なら速度へ (1 - 係数) を掛け、以上なら 0 にする
/// （部分着地：場原点の変換計算は名前つきシーム）。
pub fn apply_field_mod_to_particles(
    state: &DragFieldState,
    time: f32,
    positions: &[[f32; 3]],
    particles: &mut [DragParticle],
    field_origin: [f32; 3],
) {
    for (i, p) in particles.iter_mut().enumerate() {
        let ft = (time - p.age) * state.influence;
        if ft != 0.0 {
            let pos = positions[i];
            let diff = [pos[0] - field_origin[0], pos[1] - field_origin[1], pos[2] - field_origin[2]];
            let dist_sq = diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2];
            if dist_sq <= state.distance_limit {
                if ft < 1.0 {
                    let scale = 1.0 - ft;
                    p.velocity[0] *= scale;
                    p.velocity[1] *= scale;
                    p.velocity[2] *= scale;
                } else {
                    p.velocity = [0.0; 3];
                }
            }
        }
    }
}

/// 等値判定本体。基底等値フックが真で、フラグが等しく、ベクトル
/// 差異フックが真の場合に限り true を返す（トレースの形を
/// そのまま保持）。
pub fn drag_field_is_equal(
    base_equal: bool,
    state: &DragFieldState,
    other: &DragFieldState,
    vector_differs: &mut dyn FnMut([f32; 3], [f32; 3]) -> bool,
) -> bool {
    if base_equal && other.flag30 == state.flag30 && vector_differs(other.vector34, state.vector34) {
        return true;
    }
    false
}

/// 更新の振り分け本体。影響係数が 0、粒子が無い、場オブジェクト
/// が無い場合は何もしない。フラグが無く減衰も 0 の場合は距離
/// 上限の有無で場適用か減衰適用へ振り分けて戻る。それ以外は
/// 運動経路フックへ委ねる（部分着地）。
pub fn update_drag_modifier(
    state: &DragFieldState,
    time: f32,
    positions: &[[f32; 3]],
    particles: &mut [DragParticle],
    field_origin: [f32; 3],
    motion_path: &mut dyn FnMut(&mut [DragParticle]),
) {
    if state.influence == 0.0 {
        return;
    }
    if particles.is_empty() || !state.field_object_present {
        return;
    }
    if !state.flag30 && state.field_attenuation == 0.0 {
        if state.enable_max_distance {
            apply_field_mod_to_particles(state, time, positions, particles, field_origin);
        } else {
            apply_drag_damping(state.influence, time, particles);
        }
        return;
    }
    motion_path(particles);
}

/// コールバック呼び出しと更新本体。読み込みフック、コールバック
/// 呼び出しフック（戻り値を累計へ加算）、結果の真偽をフラグへ
/// 書き込み、子オブジェクト更新フックの順に進む（部分着地：
/// 各外部呼び出しは名前つきシーム）。
pub fn invoke_callback_and_update(
    state: &mut DragFieldState,
    total: &mut i32,
    load: &mut dyn FnMut(),
    invoke: &mut dyn FnMut() -> (i32, bool),
    child_update: &mut dyn FnMut(),
) {
    load();
    let (count, flag) = invoke();
    *total += count;
    state.flag30 = flag;
    child_update();
}

/// 閲覧文字列書き出し（パラメータ版）本体。基底書き出しフック、
/// 有効フラグを渡すコールバックフック（戻り値を所有者の累計へ
/// 加算）、子書き出しフックの順に進む（部分着地）。
pub fn drag_parameter_viewer_strings(
    enabled: bool,
    total: &mut i32,
    base_write: &mut dyn FnMut(),
    callback: &mut dyn FnMut(bool) -> i32,
    child_write: &mut dyn FnMut(),
) {
    base_write();
    *total += callback(enabled);
    child_write();
}

/// 閲覧文字列書き出し本体。基底書き出しフックの後、見出し・
/// 属性・子オブジェクトの 3 文字列を順に配列へ追加する。各追加
/// は容量不足時に容量を広げる（部分着地：書式化は名前つき
/// シーム）。
pub fn drag_write_viewer_strings(
    array: &mut crate::b035_single_interp_controller::ViewerStringArray,
    base_write: &mut dyn FnMut(&mut crate::b035_single_interp_controller::ViewerStringArray),
    make_header: &mut dyn FnMut() -> String,
    make_attribute: &mut dyn FnMut() -> String,
    make_child: &mut dyn FnMut() -> String,
) {
    base_write(array);
    let header = make_header();
    array.add(header);
    let attribute = make_attribute();
    array.add(attribute);
    let child = make_child();
    array.add(child);
}

/// ドラッグ場の大域オブジェクト参照。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragGlobalObject;

/// 大域オブジェクト取得本体。静的な大域オブジェクトへの参照を
/// そのまま返す。
pub fn drag_field_global_object() -> &'static DragGlobalObject {
    static GLOBAL: DragGlobalObject = DragGlobalObject;
    &GLOBAL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damping_scales_below_one_and_zeroes_above() {
        let mut ps = vec![
            DragParticle { age: 1.0, velocity: [10.0, 20.0, 30.0] },
            DragParticle { age: 0.0, velocity: [1.0, 2.0, 3.0] },
        ];
        apply_drag_damping(0.25, 3.0, &mut ps);
        assert_eq!(ps[0].velocity, [5.0, 10.0, 15.0]);
        assert_eq!(ps[1].velocity, [0.25, 0.5, 0.75]);
        let mut ps2 = vec![DragParticle { age: 0.0, velocity: [1.0, 2.0, 3.0] }];
        apply_drag_damping(1.0, 3.0, &mut ps2);
        assert_eq!(ps2[0].velocity, [0.0; 3]);
    }

    #[test]
    fn field_mod_respects_distance_limit() {
        let state = DragFieldState {
            influence: 0.5,
            distance_limit: 4.0,
            field_object_present: true,
            ..Default::default()
        };
        let positions = [[1.0, 0.0, 0.0], [10.0, 0.0, 0.0]];
        let mut ps = vec![
            DragParticle { age: 0.0, velocity: [8.0, 8.0, 8.0] },
            DragParticle { age: 0.0, velocity: [8.0, 8.0, 8.0] },
        ];
        apply_field_mod_to_particles(&state, 1.0, &positions, &mut ps, [0.0; 3]);
        assert_eq!(ps[0].velocity, [4.0, 4.0, 4.0]);
        assert_eq!(ps[1].velocity, [8.0, 8.0, 8.0]);
    }

    #[test]
    fn update_dispatches_to_damping() {
        let state = DragFieldState {
            influence: 0.5,
            field_object_present: true,
            ..Default::default()
        };
        let mut ps = vec![DragParticle { age: 0.0, velocity: [4.0, 4.0, 4.0] }];
        update_drag_modifier(&state, 1.0, &[[0.0; 3]], &mut ps, [0.0; 3], &mut |_| panic!("no motion"));
        assert_eq!(ps[0].velocity, [2.0, 2.0, 2.0]);
    }
}
