//! バウンド再計算の 2 経路の下書き。
//!
//! システム経路は粒子バウンド列から、対象経路はスロット列から、
//! それぞれ間引きサンプリングでバウンドを再計算する。

use crate::b035_bound_update_modifier::{Bound, BoundUpdateState};

/// 粒子バウンド列からの再計算本体（システム経路）。先頭粒子の
/// バウンド（無い場合は既定バウンド）を起点に、間引きサンプル
/// した各粒子のバウンドをマージし、現在スロットへ書き、残り
/// スロットを 0 にし、半径非 0 のスロットをマージし、半径が
/// 0 なら先頭の大きさ×半径で代替して対象バウンドへ書く
/// （部分着地：マージ計算は名前つきシーム）。
#[allow(clippy::too_many_arguments)]
pub fn recompute_bounds_from_particle_bounds(
    state: &mut BoundUpdateState,
    particle_bounds: &[Option<Bound>],
    default_bound: Bound,
    first_size: f32,
    first_radius: f32,
    set_skip: &mut dyn FnMut(&mut BoundUpdateState, i16),
    merge: &mut dyn FnMut(&mut Bound, &Bound),
    out_bound: &mut Bound,
) {
    let count = particle_bounds.len() as i32;
    if state.update_skip == -1 {
        let v = (count / 20 + 1) as i16;
        set_skip(state, v);
    }
    let max_skip = count / 20 + 1;
    let mut skip = state.update_skip as i32;
    if skip >= max_skip {
        skip = max_skip;
    }
    if skip <= 1 {
        skip = 1;
    }
    let mut bound = particle_bounds[0].unwrap_or(default_bound);
    let mut i = state.current_bound as i32;
    while i < count {
        let pb = particle_bounds[i as usize].unwrap_or(default_bound);
        merge(&mut bound, &pb);
        i += skip;
    }
    let cur = state.current_bound as usize;
    if state.bounds.len() <= cur {
        state.bounds.resize(cur + 1, Bound::ZERO);
    }
    state.bounds[cur] = bound;
    let skip_total = state.update_skip as i32;
    for k in skip..skip_total {
        let ku = k as usize;
        if state.bounds.len() <= ku {
            state.bounds.resize(ku + 1, Bound::ZERO);
        }
        state.bounds[ku] = Bound::ZERO;
    }
    for k in 1..skip {
        let ku = k as usize;
        if ku < state.bounds.len() && state.bounds[ku].radius != 0.0 {
            let b = state.bounds[ku];
            merge(&mut bound, &b);
        }
    }
    if bound.radius == 0.0 {
        bound.radius = first_size * first_radius;
    }
    *out_bound = bound;
    state.current_bound += 1;
    if state.current_bound as i32 >= skip {
        state.current_bound = 0;
    }
}

/// スロット列からの再計算本体（対象経路）。各スロットの点と
/// 半径（半径×内側値）から最小・最大を求め、中心と半径を現在
/// スロットへ書き、残りスロットを 0 にし、半径非 0 のスロット
/// をマージし、半径が 0 なら先頭スロットの大きさ×半径で代替
/// する（部分着地：スロット読み取りとマージは名前つきシーム）。
#[allow(clippy::too_many_arguments)]
pub fn recompute_bounds_from_slots(
    state: &mut BoundUpdateState,
    slots: &[Vec<([f32; 3], f32)>],
    first_size: f32,
    first_radius: f32,
    set_skip: &mut dyn FnMut(&mut BoundUpdateState, i16),
    merge: &mut dyn FnMut(&mut Bound, &Bound),
    out_bound: &mut Bound,
) {
    let count = slots.len() as i32;
    if state.update_skip == -1 {
        let v = (count / 10 + 1) as i16;
        set_skip(state, v);
    }
    let mut stride = state.update_skip as i32;
    let stride_cap = count / 10 + 1;
    if stride >= stride_cap {
        stride = stride_cap;
    }
    if stride <= 1 {
        stride = 1;
    }
    // 先頭スロット先頭点で最小・最大を初期化する。
    let first = slots[0][0].0;
    let (mut lo, mut hi) = (first, first);
    let mut i = state.current_bound as i32;
    while i < count {
        for &(p, r) in slots[i as usize].iter() {
            for axis in 0..3 {
                let low = p[axis] - r;
                if low < lo[axis] {
                    lo[axis] = low;
                }
                let high = p[axis] + r;
                if high > hi[axis] {
                    hi[axis] = high;
                }
            }
        }
        i += stride;
    }
    let center = [(hi[0] + lo[0]) * 0.5, (hi[1] + lo[1]) * 0.5, (hi[2] + lo[2]) * 0.5];
    let extent = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let radius = (extent[0] * extent[0] + extent[1] * extent[1] + extent[2] * extent[2]).sqrt() * 0.5;
    let cur = state.current_bound as usize;
    if state.bounds.len() <= cur {
        state.bounds.resize(cur + 1, Bound::ZERO);
    }
    state.bounds[cur] = Bound { center, radius };
    let skip_total = state.update_skip as i32;
    for k in stride..skip_total {
        let ku = k as usize;
        if state.bounds.len() <= ku {
            state.bounds.resize(ku + 1, Bound::ZERO);
        }
        state.bounds[ku] = Bound::ZERO;
    }
    let mut merged = state.bounds[cur];
    for k in 1..stride {
        let ku = k as usize;
        if ku < state.bounds.len() && state.bounds[ku].radius != 0.0 {
            let b = state.bounds[ku];
            merge(&mut merged, &b);
        }
    }
    *out_bound = merged;
    if out_bound.radius == 0.0 {
        out_bound.radius = first_size * first_radius;
    }
    state.current_bound += 1;
    if state.current_bound as i32 >= stride {
        state.current_bound = 0;
    }
}
