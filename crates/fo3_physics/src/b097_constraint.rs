//! 制約ヤコビアン構築系。
use crate::b097_vec4::V4;

/// VA 009f7bd0: 2 物体間の方向と距離を pair へ詰め、呼び出し引数 (radius - dist) を作る。
pub fn f009f7bd0(pos_a: V4, pos_b: V4, radius: f32, zero_dir_seam: V4) -> (V4, f32) {
    let mut dir = V4::sub(pos_a, pos_b);
    let len = dir.len3();
    let mut dist = len;
    let normal;
    if len > 0.0 {
        dir = dir.mul_scalar(1.0 / len);
        normal = dir;
    } else {
        normal = zero_dir_seam;
        dist = 0.0;
    }
    (normal, radius - dist)
}

/// VA 009f7d40: 三角形レコードの構築（v0=a 移動、v1=b 移動、v2=b 回転列 key）。
pub fn f009f7d40(a_trans: V4, b_trans: V4, b_rot_col: V4) -> [V4; 3] {
    [a_trans, b_trans, b_rot_col]
}

/// VA 009f7dc0: ピボット間ベクトルへ角速度外積の時間刻み分を加減する。
#[allow(clippy::too_many_arguments)]
pub fn f009f7dc0(
    pivot_a: V4,
    pivot_b: V4,
    com_a: V4,
    com_b: V4,
    ang_vel_a: V4,
    ang_vel_b: V4,
    core_a: &dyn Fn(V4) -> V4,
    core_b: &dyn Fn(V4) -> V4,
    inv_delta_time: f32,
) -> V4 {
    let delta_time = 1.0 / inv_delta_time;
    let mut rhs = V4::sub(pivot_b, pivot_a);
    let arm_a = V4::sub(pivot_a, com_a);
    let arm_b = V4::sub(pivot_b, com_b);
    let av_a = core_a(ang_vel_a);
    let av_b = core_b(ang_vel_b);
    let vel_a = V4::cross3(arm_a, av_a);
    let vel_b = V4::cross3(arm_b, av_b);
    rhs = V4::add(rhs, vel_b.mul_scalar(delta_time));
    rhs = V4::sub(rhs, vel_a.mul_scalar(delta_time));
    rhs
}

/// VA 009f80d0: 2 つの変換合成（outA = bodiesA * atomA、outB = bodiesB * atomB）は行列積シーム。
pub fn f009f80d0_args() -> (&'static str, &'static str) {
    ("mul(bodyA,atomA)", "mul(bodyB,atomB)")
}

/// VA 009f82f0: ピボットを各変換で写し out の平行移動列へ入れる骨格。
pub fn f009f82f0(pivot_a: V4, pivot_b: V4, t0: &dyn Fn(V4) -> V4, t1: &dyn Fn(V4) -> V4) -> (V4, V4) {
    (t0(pivot_a), t1(pivot_b))
}

/// VA 009f83f0: 2 組の回転適用の呼び出し束（開始位置 0 と 3、件数 4）。
pub fn f009f83f0_args() -> [(usize, usize); 2] {
    [(0, 0), (3, 0)]
}

/// VA 009f86b0: オフセット表を引いて 3 平面をコピーし処理する走査骨格。オフセット表はシーム。
pub fn f009f86b0(start: i32, count: i32, offsets: &[i32]) -> Vec<(i32, i32, i32)> {
    let mut out = Vec::new();
    for i in start..start + count {
        out.push((
            offsets[i as usize],
            offsets[(i + 1) as usize],
            offsets[(i + 2) as usize],
        ));
    }
    out
}

/// VA 009f8d90: 単位基底 3 方向について線形二方向ヤコビアン構築を繰り返す骨格。
pub fn f009f8d90_dirs(identity_cols: [V4; 3]) -> [V4; 3] {
    identity_cols
}

/// VA 009f90f0: Build 結果 denom で割り、係数行を書き、カーソルを進める。
/// 行レコードは [ang0(4), ang1(4), v2(4)] 相当の 12 float で表す。
pub fn f009f90f0(v1: [f32; 4], f08: f32, denom: f32, row: &mut [f32; 12]) {
    let wgt = v1[3];
    row[3] = wgt / denom;
    let k = -f08;
    row[7] = v1[2] * k;
    row[8] = v1[0] * k * wgt;
    row[9] = k * v1[1] * wgt;
    row[10] = wgt;
    row[0] = (row[0] as f64 + 1.1920928955078125e-07) as f32;
    // 先頭バイトへ種別 12 を書く原典操作はバイト表現シーム（ここでは記録のみ）
}

/// VA 009f9370: 方向を core 系へ回転し、対角＋epsilon の逆数を仮想質量とする。
pub fn f009f9370(
    dir: V4,
    rotate_a: &dyn Fn(V4) -> V4,
    rotate_neg_b: &dyn Fn(V4) -> V4,
    angular_diag: f32,
) -> (V4, V4, f32) {
    let a0 = rotate_a(dir);
    let a1 = rotate_neg_b(dir);
    let dj = angular_diag + 1.1920928955078125e-7;
    let vm = 1.0 / dj;
    (a0, a1, vm)
}

/// VA 009f9580: 委譲先 build0 へそのまま渡す引数束。
pub fn f009f9580_delegate() -> &'static str {
    "build0"
}

/// VA 009f97a0: 行列レコード先頭への epsilon 加算と種別バイト 14 の記録、後続フィールドのスケール代入。
pub fn f009f97a0(
    v: [f32; 6],
    s: [f32; 3],
    dest_f1c: &mut f32,
    mat: &mut [f32; 6],
) -> u8 {
    *dest_f1c = s[2] * v[0];
    mat[0] = (mat[0] as f64 + 1.1920928955078125e-07) as f32;
    mat[1] = v[1] * s[1];
    mat[2] = v[2] * s[1];
    mat[3] = v[3];
    mat[4] = v[4];
    mat[5] = v[5];
    14
}

/// VA 009f9d90: 照会レコードの構築（a=other頂点3、b=shape頂点3、c=shape頂点 index、u/v コピー）。
pub fn f009f9d90(
    shape_v3: V4,
    other_v3: V4,
    shape_vi: V4,
    u: f32,
    v: f32,
) -> (V4, V4, V4, f32, f32) {
    (other_v3, shape_v3, shape_vi, u, v)
}

/// VA 009fa300: レコードの添字で引いた 2 ベクトルを実装シームへ渡す骨格。
pub fn f009fa300_pick(b: &[V4], c: &[V4], ib: usize, ic: usize) -> (V4, V4) {
    (c[ic], b[ib])
}

/// VA 009fa730: 条件成立時はレコード生成シーム、そうでなければ簡易レコードを 1 件書く。
pub fn f009fa730(
    m02: u8,
    m08: f32,
    m03: i32,
    m04: i32,
    a1: i32,
    cur_value: f32,
) -> Option<(i32, f32, i32)> {
    if m02 != 0 && m08 != 0.0 {
        return None; // 生成シーム経路
    }
    let _ = (m03, a1);
    let r = cur_value as f64 + 1.1920928955078125e-07;
    Some((m04, r as f32, 3))
}

/// VA 009fa730 生成経路のキー計算。
pub fn f009fa730_key(m03: i32, a1: i32) -> i32 {
    (m03 << 4) + a1
}

/// VA 009fc3a0 / 009fcad0 / 009fcb10 共通: 記録の先頭 float へ固定シーム値を加える。
pub fn f009fc_add(old: f32, seam_add: f64) -> f32 {
    (old as f64 + seam_add) as f32
}

/// VA 009fc3a0 の記録フィールド束。
#[derive(Clone, Copy, Debug)]
pub struct RecC3a0 {
    pub high: u16,
    pub whole: u32,
    pub low: u16,
    pub value: u32,
    pub rec_type: i32,
    pub flag: u8,
}

/// VA 009fc3a0 本体（フィールド詰め）。
pub fn f009fc3a0(unk54: u32, unk50: u32, unk48: u32, value_bits: u32, flag: u8) -> RecC3a0 {
    RecC3a0 {
        high: unk54 as u16,
        whole: unk48,
        low: unk50 as u16,
        value: value_bits,
        rec_type: 1,
        flag,
    }
}

/// VA 009fcad0 の記録フィールド束。
pub fn f009fcad0(unk54: u32, unk50: u32, unk48: u32, index: u8) -> (u16, u16, u32, i32, u8) {
    (unk50 as u16, unk54 as u16, unk48, 1, index)
}

/// VA 009fcb10 の記録フィールド束。
pub fn f009fcb10(ctx54: u32, ctx50: u32, value48: u32, input: u32, option: u8) -> (u16, u16, u32, u32, i32, u8) {
    (ctx54 as u16, ctx50 as u16, value48, input, 1, option)
}

/// VA 009fc3e0: tau でスケールした入力束を作る。
pub fn f009fc3e0_scale(virt: f32, tau_in: f32, damping: f32, tau: f32) -> (f32, f32, f32) {
    (virt * tau, tau_in * tau, damping * tau)
}

/// VA 009fc3e0: 許容インパルスで maxImpulse を締める走査。
pub fn f009fc3e0_clamp(distances: &[f32], max_impulses: &mut [f32], allowed_base: f32) {
    for (i, d) in distances.iter().enumerate() {
        if allowed_base + d < max_impulses[i] {
            max_impulses[i] = allowed_base + d;
        }
    }
}

/// VA 009fc3e0 の allowed 計算。
pub fn f009fc3e0_allowed(max_accel: f32, micro: f32, sub: f32, tau: f32) -> f32 {
    max_accel * micro * sub / tau
}

/// VA 009fc620: 逆質量スケールと子呼び出し前後の復元順序の骨格。
pub fn f009fc620_scale(inv_a: V4, inv_b: V4, fa: f32, fb: f32) -> (V4, V4) {
    (inv_a.mul_scalar(fa), inv_b.mul_scalar(fb))
}

/// VA 009fb4b0: 方向の正規化。A 側は pivot-pos で失敗時 identity、B 側は pos-pivot で失敗時 -identity。
pub fn f009fb4b0_dir(pivot: V4, pos: V4, identity: V4, negate: bool) -> V4 {
    let d = if negate {
        V4::sub(pos, pivot)
    } else {
        V4::sub(pivot, pos)
    };
    let len2 = d.len_sq3();
    if len2 > 1.192092896e-07 {
        let inv = 1.0 / len2.sqrt();
        d.mul_scalar(inv)
    } else if negate {
        identity.neg()
    } else {
        identity
    }
}
