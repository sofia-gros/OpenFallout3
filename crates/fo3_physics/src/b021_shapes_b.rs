//! B021 ドラフト: マルチスフィア形状と BV 形状。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 球ベクトル（xyz が中心、w が半径）（台帳 G236:4）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphereVec {
    /// 中心
    pub center: [f32; 3],
    /// 半径
    pub radius: f32,
}

/// 2 倍射影（台帳 G236:4）。内積を 2 回足す。
fn twice_projection(delta: [f32; 3], from: [f32; 3]) -> f32 {
    let dot = delta[0] * from[0] + delta[1] * from[1] + delta[2] * from[2];
    dot + dot
}

/// 計時モニタのシーム（台帳 G236:4）。
pub trait MonitorTimer {
    /// 計時区間の名前を記録する。
    fn record(&mut self, name: MonitorName);
}

/// 計時名トークン（台帳 G236:4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonitorName {
    /// 線分球交差の開始
    SegmentSphereBegin,
    /// 終了
    End,
}

/// 線分と球列の交差判定（台帳 G236:4）。
/// 各球について 2 次方程式を解き、区間内ヒットを詰める。戻り値はヒット数。
pub fn segment_sphere_hits(
    timer: &mut dyn MonitorTimer,
    seg_a: [f32; 3],
    seg_b: [f32; 3],
    spheres: &[SphereVec],
    hit_indices: &mut [i32],
    hit_params: &mut [f32],
) -> i32 {
    timer.record(MonitorName::SegmentSphereBegin);
    let mut hit_count = 0usize;
    for (i, sphere) in spheres.iter().enumerate() {
        let mut e = seg_b;
        let mut s = seg_a;
        for c in 0..3 {
            e[c] -= sphere.center[c];
            s[c] -= sphere.center[c];
        }
        let mut d1 = [0.0f32; 3];
        for c in 0..3 {
            d1[c] = e[c] - s[c];
        }
        let b = twice_projection(d1, s);
        if b >= 0.0 {
            continue;
        }
        let a = d1[0] * d1[0] + d1[1] * d1[1] + d1[2] * d1[2];
        let c_coef = s[0] * s[0] + s[1] * s[1] + s[2] * s[2];
        let q = sphere.radius * sphere.radius;
        let cc = c_coef - q;
        let disc = b * b - cc * (a * 4.0);
        if disc <= 0.0 {
            continue;
        }
        let sq = disc.sqrt();
        let tn = -b - sq;
        let t = tn * 0.5;
        if t >= a {
            continue;
        }
        if t < 0.0 {
            continue;
        }
        hit_params[hit_count] = t / a;
        hit_indices[hit_count] = i as i32;
        hit_count += 1;
    }
    timer.record(MonitorName::End);
    hit_count as i32
}

/// 球ペアリスト（台帳 G236:3）。
#[derive(Debug, Clone, PartialEq)]
pub struct SpherePairList {
    /// ペア列（lo, hi）
    pub items: Vec<([f32; 4], [f32; 4])>,
}

/// 球コピーの呼び先シーム（台帳 G236:3）。
pub trait SphereCopySeams {
    /// 前段の基本コピー。
    fn base_copy(&mut self);
    /// ペア 1 件の変換コピー。
    fn copy_pair(&mut self, lo: [f32; 4], hi: [f32; 4]);
}

/// 球列のコピー（台帳 G236:3）。
/// 基本コピーを呼んでから、行き先リストの各ペアを順に変換コピーする。
pub fn copy_spheres(seams: &mut dyn SphereCopySeams, dst: &SpherePairList) {
    seams.base_copy();
    for pair in &dst.items {
        seams.copy_pair(pair.0, pair.1);
    }
}

/// レイ文脈トークン（台帳 G236:5）。中身はシーム側が持つ。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RayContext {
    /// トークン
    pub token: usize,
}

/// マルチスフィアのレイキャスト（台帳 G236:5）— 部分着地。
/// 2 つの出力文脈を用意し、線分球交差シームと後段ヘルパシームを
/// トレースの引数順でつなぎ、ヘルパ結果が -1 でないかを ok へ書く。
/// 交差シーム内部（引数役割の確定）は未接続のためシームに残す。
pub fn multisphere_raycast(
    sweep: fn(&mut RayContext, &RayContext, &[SphereVec], usize, &mut RayContext) -> usize,
    helper: fn(&[SphereVec], &RayContext, &RayContext, usize, &RayContext, usize) -> i32,
    ok: &mut u8,
    input: &RayContext,
    spheres: &[SphereVec],
    owner_token: usize,
    extra: usize,
) {
    let mut keys = [RayContext::default(), RayContext::default()];
    let (first, rest) = keys.split_at_mut(1);
    let r = sweep(&mut first[0], input, spheres, owner_token, &mut rest[0]);
    let v = helper(spheres, &keys[1], &keys[0], r, input, extra);
    *ok = (v != -1) as u8;
}

/// レイキャスト出力（台帳 G236:6）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHitOutput {
    /// ヒット法線
    pub hit_normal: [f32; 4],
    /// ヒット割合
    pub hit_fraction: f32,
    /// 付加情報
    pub extra_info: i32,
}

impl RayHitOutput {
    /// リセット（台帳 G236:6 の reset 相当）。
    pub fn reset(&mut self) {
        self.hit_fraction = 1.0;
        self.extra_info = -1;
    }
}

/// ヒットコレクタのシーム（台帳 G236:6）。
pub trait RayHitCollector {
    /// ヒットを 1 件受け取る。
    fn collect_ray_hit(&mut self, body_token: usize, output: &RayHitOutput);
}

/// マルチスフィアのレイキャスト収集（台帳 G236:6）。
/// 最大 8 件まで集め、選択・法線変換・受け渡し・末尾との入れ替えを繰り返す。
#[allow(clippy::too_many_arguments)]
pub fn multisphere_cast_ray_with_collector(
    sweep: fn(usize, &[SphereVec], &mut [f32; 8], &mut [i32; 8]) -> i32,
    pick: fn(&mut RayHitOutput, &[SphereVec], &[f32; 8], &[i32; 8], i32, usize) -> i32,
    query_token: usize,
    spheres: &[SphereVec],
    rotation_columns: &[[f32; 4]; 3],
    body_token: usize,
    collector: &mut dyn RayHitCollector,
) {
    let mut fractions = [0.0f32; 8];
    let mut hit_indices = [0i32; 8];
    let mut hits = sweep(query_token, spheres, &mut fractions, &mut hit_indices);
    if hits == 0 {
        return;
    }
    let mut output = RayHitOutput {
        hit_normal: [0.0; 4],
        hit_fraction: 1.0,
        extra_info: -1,
    };
    loop {
        output.reset();
        let i = pick(
            &mut output,
            spheres,
            &fractions,
            &hit_indices,
            hits,
            query_token,
        );
        let x = output.hit_normal[0];
        let y = output.hit_normal[1];
        let z = output.hit_normal[2];
        output.hit_normal[0] =
            rotation_columns[0][0] * x + rotation_columns[1][0] * y + rotation_columns[2][0] * z;
        output.hit_normal[1] =
            rotation_columns[0][1] * x + rotation_columns[1][1] * y + rotation_columns[2][1] * z;
        output.hit_normal[2] =
            rotation_columns[0][2] * x + rotation_columns[1][2] * y + rotation_columns[2][2] * z;
        output.hit_normal[3] = 0.0;
        collector.collect_ray_hit(body_token, &output);
        hits -= 1;
        fractions[i as usize] = fractions[hits as usize];
        hit_indices[i as usize] = hit_indices[hits as usize];
        if hits == 0 {
            break;
        }
    }
}

/// 形状メソッド 7 のビュー（台帳 G242:3）。
pub trait ShapeMethod7 {
    /// 7 番メソッドへ転送する。
    fn method7(&mut self, value: i32, current_time: f32, query_filter: usize);
}

/// 形状メソッド 7 のディスパッチ（台帳 G242:3）。
/// 保持する形状へそのまま転送する。
pub fn dispatch_shape_method7(
    shape: &mut dyn ShapeMethod7,
    value: i32,
    current_time: f32,
    query_filter: usize,
) {
    shape.method7(value, current_time, query_filter);
}

/// BV レイ入力（台帳 G242:4）。
#[derive(Debug, Clone, PartialEq)]
pub struct BvRayInput {
    /// オフセット 0x04 のカウンタ
    pub counter_at_0x04: i32,
    /// 先頭からのスロット列（インデックスはカウンタ + 8 で使う）
    pub slots: Vec<i32>,
}

/// 子アトムのビュー（台帳 G242:4）。
pub trait ChildAtomView {
    /// 0x20 番仮想呼び出しでレイを子へ通す。
    fn cast_ray_v20(&self, ret: &mut u8, a: i32, input: &mut BvRayInput);
}

/// BV 形状のレイキャスト（台帳 G242:4）。
/// 計時開始、カウンタ加算、子呼び出し、カウンタ減算の順で進み、
/// 結果が真ならカウンタ位置 + 8 のスロットを 0 にし、計時を閉じる。
pub fn bv_shape_cast_ray(
    timer: &mut dyn MonitorTimer,
    child: &dyn ChildAtomView,
    ret: &mut u8,
    a: i32,
    input: &mut BvRayInput,
) {
    timer.record(MonitorName::SegmentSphereBegin);
    input.counter_at_0x04 += 1;
    child.cast_ray_v20(ret, a, input);
    input.counter_at_0x04 -= 1;
    if *ret != 0 {
        let idx = (input.counter_at_0x04 + 8) as usize;
        input.slots[idx] = 0;
    }
    timer.record(MonitorName::End);
}

/// 衝突ボディ（台帳 G242:5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdBody {
    /// 親ボディのトークン
    pub parent: usize,
    /// モーション状態のトークン
    pub motion_state: usize,
    /// 衝突形状のトークン
    pub collision_shape: usize,
    /// 衝突形状キー
    pub collision_shape_key: u32,
}

/// 子形状のレイキャストビュー（台帳 G242:5）。
pub trait ChildShapeRaycast {
    /// コレクタつきレイキャストへ転送する。
    fn cast_ray_with_collector(&self, input: usize, body: &CdBody, collector: usize);
}

/// BV 形状のコレクタつきレイキャスト（台帳 G242:5）。
/// 親から子ボディを組み立て（キーは 0）、子形状へ転送する。
pub fn bv_shape_cast_ray_with_collector(
    timer: &mut dyn MonitorTimer,
    child: &dyn ChildShapeRaycast,
    child_token: usize,
    input: usize,
    parent: &CdBody,
    collector: usize,
) {
    timer.record(MonitorName::SegmentSphereBegin);
    let body = CdBody {
        parent: parent.parent,
        motion_state: parent.motion_state,
        collision_shape: child_token,
        collision_shape_key: 0,
    };
    child.cast_ray_with_collector(input, &body, collector);
    timer.record(MonitorName::End);
}

/// 解放時のテーブルトークン（台帳 G242:6）。
pub const RELEASE_TABLE_TOKEN: usize = 0x00e7_ce74;
/// 解放後の基本テーブル トークン（台帳 G242:6）。
pub const BASE_TABLE_TOKEN: usize = 0x0102_e388;

/// BV 形状の解放状態（台帳 G242:6）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BvShapeReleaseState {
    /// 現在のテーブル トークン
    pub vtable: usize,
    /// オフセット 0x18 の子
    pub child_at_0x18: Option<usize>,
    /// オフセット 0x1c の子
    pub child_at_0x1c: Option<usize>,
}

/// BV 形状の解放（台帳 G242:6）。
/// テーブルを解放用へ替え、両方の子を順に解放して空にし、
/// 最後にテーブルを基本へ戻す。
pub fn bv_shape_release(state: &mut BvShapeReleaseState, release_child: fn(usize)) {
    state.vtable = RELEASE_TABLE_TOKEN;
    if let Some(child) = state.child_at_0x18 {
        release_child(child);
        state.child_at_0x18 = None;
    }
    if let Some(child) = state.child_at_0x1c {
        release_child(child);
        state.child_at_0x1c = None;
    }
    state.vtable = BASE_TABLE_TOKEN;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoTimer;
    impl MonitorTimer for NoTimer {
        fn record(&mut self, _n: MonitorName) {}
    }

    #[test]
    fn segment_hits_sphere_head_on() {
        let mut timer = NoTimer;
        let spheres = [SphereVec { center: [0.0, 0.0, 0.0], radius: 1.0 }];
        let mut idx = [0i32; 4];
        let mut par = [0.0f32; 4];
        // 始点 (-2,0,0) から終点 (2,0,0): 球面 x=-1 で入る
        let hits = segment_sphere_hits(
            &mut timer,
            [-2.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            &spheres,
            &mut idx,
            &mut par,
        );
        assert_eq!(hits, 1);
        assert_eq!(idx[0], 0);
        assert!((par[0] - 0.25).abs() < 1e-6);
    }

    #[test]
    fn segment_misses_sphere() {
        let mut timer = NoTimer;
        let spheres = [SphereVec { center: [0.0, 5.0, 0.0], radius: 1.0 }];
        let mut idx = [0i32; 4];
        let mut par = [0.0f32; 4];
        let hits = segment_sphere_hits(
            &mut timer,
            [-2.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            &spheres,
            &mut idx,
            &mut par,
        );
        assert_eq!(hits, 0);
    }

    #[test]
    fn release_clears_children() {
        let mut state = BvShapeReleaseState {
            vtable: 1,
            child_at_0x18: Some(10),
            child_at_0x1c: None,
        };
        bv_shape_release(&mut state, |_c| {});
        assert_eq!(state.child_at_0x18, None);
        assert_eq!(state.vtable, BASE_TABLE_TOKEN);
    }
}
