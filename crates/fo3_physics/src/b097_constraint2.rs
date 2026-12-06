//! 制約ヤコビアン構築系その 2（行構築の大きな関数群）。
use crate::b097_vec4::V4;

/// 行レコード（009f8810 / 009f9800 共用）。
#[derive(Clone, Copy, Debug, Default)]
pub struct JacRow {
    pub linear: V4,
    pub angular_a: V4,
    pub angular_b: V4,
}

/// 物体要約（009f8810）。
#[derive(Clone, Copy, Debug)]
pub struct BodyF {
    pub center: V4,
    pub inertia: V4,
    pub local: bool,
}

/// VA 009f8810: 3 軸分の行を構築する。回転シームは basis 適用関数。
#[allow(clippy::too_many_arguments)]
pub fn f009f8810(
    point_a: V4,
    point_b: V4,
    timestep: f32,
    scale: f32,
    a: &BodyF,
    b: &BodyF,
    axes: [V4; 3],
    omega_a: V4,
    omega_b: V4,
    rotate: &dyn Fn(V4, V4) -> V4,
) -> Vec<JacRow> {
    let inv = 1.0 / timestep;
    let mut correction = V4::sub(point_b, point_a);
    let lever_a = V4::sub(point_a, a.center);
    let lever_b = V4::sub(point_b, b.center);
    let cross_a = V4::cross3(lever_a, omega_a);
    let cross_b = V4::cross3(lever_b, omega_b);
    correction = V4::add(correction, cross_b.mul_scalar(inv));
    correction = V4::sub(correction, cross_a.mul_scalar(inv));
    let mut rows = Vec::new();
    for (i, axis) in axes.iter().enumerate() {
        let mut row = JacRow { linear: *axis, ..Default::default() };
        let ra = V4::sub(point_a, a.center);
        let rb = V4::sub(point_b, b.center);
        let ja = V4::cross3(ra, *axis);
        row.angular_a = if a.local { ja } else { rotate(ja, *axis) };
        let jb = V4::cross3(*axis, rb);
        row.angular_b = if b.local { jb } else { rotate(jb, *axis) };
        let mut sqa = V4::mul_comp(row.angular_a, row.angular_a);
        let mut sqb = V4::mul_comp(row.angular_b, row.angular_b);
        sqa.x *= a.inertia.x;
        sqa.y *= a.inertia.y;
        sqa.z *= a.inertia.z;
        sqb.x *= b.inertia.x;
        sqb.y *= b.inertia.y;
        sqb.z *= b.inertia.z;
        let sum = V4::add(sqa, sqb);
        let mut mass = sum.x + sum.y + sum.z + (b.inertia.w + a.inertia.w);
        mass = (mass as f64 + 1.1920928955078125e-7) as f32;
        row.angular_b.w = mass;
        row.angular_a.w = scale / mass;
        let distance = axis.x * (point_b.x - point_a.x)
            + (point_b.y - point_a.y) * axis.y
            + axis.z * (point_b.z - point_a.z);
        row.linear.w = distance * timestep;
        row.linear.w = correction.get(i) * timestep;
        row.linear.x = (row.linear.x as f64 + 1.1920928955078125e-7) as f32;
        rows.push(row);
    }
    rows
}

/// VA 009f9800: 3 軸分の行を構築する（009f8810 と同型、差分ベクトルに w シーム項を含む）。
#[allow(clippy::too_many_arguments)]
pub fn f009f9800(
    unk20: f32,
    unk1c: f32,
    pos_a: V4,
    pos_b: V4,
    center_a: V4,
    center_b: V4,
    inertia_a: V4,
    inertia_b: V4,
    local_a: bool,
    local_b: bool,
    axes: [V4; 3],
    omega_a: V4,
    omega_b: V4,
    w_seam: f32,
    rotate: &dyn Fn(V4, V4) -> V4,
) -> Vec<JacRow> {
    let cnt = 1.0 / unk1c;
    let mut dv = V4::sub(pos_b, pos_a);
    let ra0 = V4::sub(pos_a, center_a);
    let rb0 = V4::sub(pos_b, center_b);
    let ca = V4::cross3(ra0, omega_a);
    let cb = V4::cross3(rb0, omega_b);
    dv.x += cnt * cb.x;
    dv.y += cb.y * cnt;
    dv.z += cnt * cb.z;
    dv.w += w_seam * cnt;
    dv.x -= ca.x * cnt;
    dv.y -= cnt * ca.y;
    dv.z -= ca.z * cnt;
    dv.w -= w_seam * cnt;
    let mut rows = Vec::new();
    for (i, q) in axes.iter().enumerate() {
        let mut row = JacRow { linear: *q, ..Default::default() };
        let r1 = V4::sub(pos_a, center_a);
        let r2 = V4::sub(pos_b, center_b);
        let c1 = V4::cross3(r1, *q);
        row.angular_a = if local_a { c1 } else { rotate(c1, *q) };
        let c2 = V4::cross3(*q, r2);
        row.angular_b = if local_b { c2 } else { rotate(c2, *q) };
        let mut sa = V4::mul_comp(row.angular_a, row.angular_a);
        let mut sb = V4::mul_comp(row.angular_b, row.angular_b);
        sa.x *= inertia_a.x;
        sa.y *= inertia_a.y;
        sa.z *= inertia_a.z;
        sb.x *= inertia_b.x;
        sb.y *= inertia_b.y;
        sb.z *= inertia_b.z;
        sa.x = sb.x + sa.x;
        sa.y += sb.y;
        sa.z = sb.z + sa.z;
        sa.w = inertia_b.w + inertia_a.w;
        let mut k_iter = sa.y + sa.x + sa.z + sa.w;
        k_iter += 1.1920928955078125e-7;
        row.angular_b.w = k_iter;
        row.angular_a.w = unk20 / k_iter;
        let diff = V4::sub(pos_b, pos_a);
        let val = diff.x * q.x + diff.y * q.y + q.z * diff.z;
        row.linear.w = val * unk1c;
        row.linear.w = dv.get(i) * unk1c;
        row.linear.x += 1.1920928955078125e-7;
        rows.push(row);
    }
    rows
}

/// VA 009fbbc0: プーリー制約の行構築。
#[allow(clippy::too_many_arguments)]
pub fn f009fbbc0(
    position_a: V4,
    position_b: V4,
    pivot_a: V4,
    pivot_b: V4,
    rope_length: f32,
    leverage: f32,
    body_a_pos: V4,
    body_b_pos: V4,
    inv_inertia_a: V4,
    inv_inertia_b: V4,
    fixed_a: bool,
    fixed_b: bool,
    rhs_factor: f32,
    mass_factor: f32,
    identity_seam: V4,
    rotate: &dyn Fn(V4, V4) -> V4,
) -> JacRow {
    let mut dir_a = V4::sub(pivot_a, position_a);
    let mut dir_b = V4::sub(position_b, pivot_b);
    if dir_a.len_sq3() > 1.1920928955078125e-7 {
        dir_a = dir_a.normalize3();
    } else {
        dir_a = identity_seam;
    }
    if dir_b.len_sq3() > 1.1920928955078125e-7 {
        dir_b = dir_b.normalize3();
    } else {
        dir_b = identity_seam.neg();
    }
    let sb = dir_b.mul_scalar(leverage);
    let mut row = JacRow { linear: dir_a, ..Default::default() };
    let arm_a = V4::sub(position_a, body_a_pos);
    let arm_b = V4::sub(position_b, body_b_pos);
    let c = V4::cross3(arm_a, dir_a);
    row.angular_a = if fixed_a {
        V4::new(c.x, c.y, c.z, 0.0)
    } else {
        rotate(c, dir_a)
    };
    let cb = V4::cross3(sb, arm_b);
    row.angular_b = if fixed_b {
        V4::new(cb.x, cb.y, cb.z, 0.0)
    } else {
        rotate(cb, dir_b)
    };
    row.linear = V4::new(dir_a.x, dir_a.y, dir_a.z, row.linear.w);
    let mut qa = V4::mul_comp(row.angular_a, row.angular_a);
    let mut qb = V4::mul_comp(row.angular_b, row.angular_b);
    qa = V4::mul_comp(qa, inv_inertia_a);
    qb = V4::mul_comp(qb, inv_inertia_b);
    let q = V4::add(qa, qb);
    let lev2 = leverage * leverage;
    let mass = (lev2 as f64 * inv_inertia_b.w as f64
        + inv_inertia_a.w as f64
        + 1.1920928955078125e-7) as f32;
    let sum = mass + (q.x + q.y + q.z);
    row.angular_a.w = mass_factor / sum;
    let a2 = V4::sub(pivot_a, position_a);
    let b2 = V4::sub(position_b, pivot_b);
    let total = a2.len_sq3().sqrt() + b2.len_sq3().sqrt() * leverage;
    let dev = total - rope_length;
    row.linear.w = dev * rhs_factor;
    row.linear.x = (row.linear.x as f64 + 1.1920928955078125e-7) as f32;
    // 線形 B は sb（トレース: out->linearB = sB）。行の分離表現として返す呼び出し側で使う。
    row.angular_b.x = sb.x;
    row
}

/// VA 009fa7a0: 角度の巻き戻し（±π を超えたら 2π シーム分を加減する）。
pub fn f009fa7a0_unwrap(mut computed: f32, last: f32, two_pi_seam: f32) -> f32 {
    while last - computed > 3.14159265358979 {
        computed += two_pi_seam;
    }
    while computed - last > 3.14159265358979 {
        computed -= two_pi_seam;
    }
    computed
}

/// VA 009fa7a0: モータ入力束（deltaTarget / positionError）。
pub fn f009fa7a0_motor_in(target: f32, prev_target: f32, computed: f32) -> (f32, f32) {
    (target - prev_target, prev_target - computed)
}

/// VA 009fa7a0: 終了条件（prevTarget を target へ更新すべきか）。
pub fn f009fa7a0_should_update(prev_target: f32, target: f32, initialized: bool) -> bool {
    prev_target != target || !initialized
}

/// VA 009fc870: 速度の法線成分を除いた deltaVel（符号反転込み）。
pub fn f009fc870_delta(velocity: V4, normal: V4) -> V4 {
    let dot = V4::dot3(normal, velocity);
    let mut d = velocity;
    d = V4::sub(d, normal.mul_scalar(dot));
    d.neg()
}

/// VA 009fc870: 累積側選択（accumulatorAIndex == 0 なら B 側）。
pub fn f009fc870_side(accum_a_index: i32) -> bool {
    accum_a_index == 0
}
