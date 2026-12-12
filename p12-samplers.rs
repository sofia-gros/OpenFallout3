/// キー列の中で時刻 `time` を含む区間 [idx, idx+1] と正規化位置を返す。
/// 戻り値が None の場合は端点値をそのまま使う (先頭以前 / 末尾以降 / 単一キー)。
fn key_segment<T>(keys: &[fo3_nif::Key<T>], time: f32) -> Option<(usize, f32)> {
    if keys.len() < 2 || time <= keys[0].time || time >= keys[keys.len() - 1].time {
        return None;
    }
    let idx = match keys.binary_search_by(|k| k.time.partial_cmp(&time).unwrap()) {
        Ok(exact) => exact,
        Err(insert) => insert.saturating_sub(1),
    };
    if idx + 1 >= keys.len() {
        return None;
    }
    let span = keys[idx + 1].time - keys[idx].time;
    let alpha = if span > 1e-6 {
        (time - keys[idx].time) / span
    } else {
        0.0
    };
    Some((idx, alpha))
}

/// 3次ベジェ補間 (Quadratic キー: forward / backward は値空間の制御点)。
fn cubic_bezier(v0: f32, f0: f32, b1: f32, v1: f32, u: f32) -> f32 {
    let w = 1.0 - u;
    w * w * w * v0 + 3.0 * w * w * u * f0 + 3.0 * w * u * u * b1 + u * u * u * v1
}

/// Kochanek-Bartels (TCB) スプラインの区間評価。
/// `prev`, `p0`, `p1`, `next` は連続する 4 キーの値 (端点では複製)、
/// `tbc0` は区間開始キーの TBC、`tbc1` は区間終了キーの TBC、
/// `dt` は区間時間幅 (接線は時間微分なので dt を掛ける)。
///
/// 参照元: Gamebryo 2.2 NiTCBKeyframe (Kochanek-Bartels spline)。
/// f3_decomp: corelibs/nianimation の TCBKEY (KeyType = 3)。
fn kb_hermite(
    prev: f32,
    p0: f32,
    p1: f32,
    next: f32,
    tbc0: Option<fo3_nif::Tbc>,
    tbc1: Option<fo3_nif::Tbc>,
    dt: f32,
    u: f32,
) -> f32 {
    let (t0, b0, c0) = tbc0.map(|x| (x.t, x.b, x.c)).unwrap_or((0.0, 0.0, 0.0));
    let (t1, b1, c1) = tbc1.map(|x| (x.t, x.b, x.c)).unwrap_or((0.0, 0.0, 0.0));
    // 開始キーの外向き接線
    let m0 = 0.5 * ((1.0 - t0) * (1.0 + b0) * (1.0 + c0) * (p1 - p0)
        + (1.0 - t0) * (1.0 - b0) * (1.0 - c0) * (p0 - prev));
    // 終了キーの内向き接線
    let m1 = 0.5 * ((1.0 - t1) * (1.0 + b1) * (1.0 - c1) * (next - p1)
        + (1.0 - t1) * (1.0 - b1) * (1.0 + c1) * (p1 - p0));
    let u2 = u * u;
    let u3 = u2 * u;
    (2.0 * u3 - 3.0 * u2 + 1.0) * p0
        + (u3 - 2.0 * u2 + u) * dt * m0
        + (-2.0 * u3 + 3.0 * u2) * p1
        + (u3 - u2) * dt * m1
}

/// スカラキーグループを KeyType に従ってサンプリングする単一チャンネル評価。
fn sample_float_channel(keys: &[fo3_nif::Key<f32>], kind: fo3_nif::KeyType, time: f32) -> Option<f32> {
    if keys.is_empty() {
        return None;
    }
    if keys.len() == 1 || time <= keys[0].time {
        return Some(keys[0].value);
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return Some(keys[last].value);
    }
    let (idx, alpha) = key_segment(keys, time)?;
    let k0 = &keys[idx];
    let k1 = &keys[idx + 1];
    let v = match kind {
        fo3_nif::KeyType::Const => k0.value,
        fo3_nif::KeyType::Quadratic => match (k0.forward, k1.backward) {
            (Some(f), Some(b)) => cubic_bezier(k0.value, f, b, k1.value, alpha),
            _ => k0.value + (k1.value - k0.value) * alpha,
        },
        fo3_nif::KeyType::Tbc => {
            let prev = if idx == 0 { k0.value } else { keys[idx - 1].value };
            let next = if idx + 2 >= keys.len() {
                k1.value
            } else {
                keys[idx + 2].value
            };
            kb_hermite(
                prev,
                k0.value,
                k1.value,
                next,
                k0.tbc,
                k1.tbc,
                k1.time - k0.time,
                alpha,
            )
        }
        _ => k0.value + (k1.value - k0.value) * alpha,
    };
    Some(v)
}

/// クォータニオンの対数 (単位クォータニオン → 純虚部ベクトル * 角度)。
fn quat_log(q: Quat) -> Vec3 {
    let v = Vec3::new(q.x, q.y, q.z);
    let len = v.length();
    if len < 1e-6 {
        return Vec3::ZERO;
    }
    let angle = 2.0 * len.atan2(q.w.clamp(-1.0, 1.0));
    v / len * (angle * 0.5)
}

/// クォータニオンの指数 (純虚部ベクトル → 単位クォータニオン)。
fn quat_exp(v: Vec3) -> Quat {
    let theta = v.length();
    if theta < 1e-6 {
        return Quat::IDENTITY;
    }
    let axis = v / theta;
    Quat::from_xyzw(
        axis.x * theta.sin(),
        axis.y * theta.sin(),
        axis.z * theta.sin(),
        theta.cos(),
    )
}

/// SQUAD 補間 (球面四角形補間)。
fn quat_squad(q0: Quat, q1: Quat, s0: Quat, s1: Quat, u: f32) -> Quat {
    let a = q0.slerp(q1, u);
    let b = s0.slerp(s1, u);
    a.slerp(b, 2.0 * u * (1.0 - u))
}

/// クォータニオンキーフレーム列から指定時刻の回転をサンプリングする。
/// KeyType::Linear は Slerp、KeyType::Tbc は Kochanek-Bartels SQUAD、
/// それ以外は Slerp にフォールバックする。
///
/// 参照元: Gamebryo 2.2 NiRotKey (TimedRotationKey::InterpolatePosition)。
pub fn sample_quaternion(
    keys: &[QuatKey],
    time: f32,
    key_type: fo3_nif::KeyType,
) -> Option<Quat> {
    if keys.is_empty() {
        return None;
    }
    if keys.len() == 1 || time <= keys[0].time {
        return Some(keys[0].value.to_glam());
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return Some(keys[last].value.to_glam());
    }
    let idx = match keys.binary_search_by(|k| k.time.partial_cmp(&time).unwrap()) {
        Ok(exact) => return Some(keys[exact].value.to_glam()),
        Err(insert) => insert.saturating_sub(1),
    };
    if idx + 1 >= keys.len() {
        return Some(keys[last].value.to_glam());
    }
    let k0 = &keys[idx];
    let k1 = &keys[idx + 1];
    let span = k1.time - k0.time;
    let alpha = if span > 1e-6 {
        (time - k0.time) / span
    } else {
        0.0
    };
    let q0 = k0.value.to_glam();
    let q1 = k1.value.to_glam();
    if key_type != fo3_nif::KeyType::Tbc {
        return Some(q0.slerp(q1, alpha));
    }
    // Kochanek-Bartels SQUAD: 内側制御点を各キーの TBC から構成する。
    let get_q = |i: isize| -> Quat {
        let clamped = i.clamp(0, last as isize) as usize;
        keys[clamped].value.to_glam()
    };
    let control = |i: usize, outgoing: bool| -> Quat {
        let qi = get_q(i as isize);
        let qnext = get_q(i as isize + 1);
        let qprev = get_q(i as isize - 1);
        // 半球を qi に揃える
        let align = |q: Quat| if q.dot(qi) < 0.0 { -q } else { q };
        let log_next = quat_log((qi.inverse() * align(qnext)).normalize());
        let log_prev = quat_log((qi.inverse() * align(qprev)).normalize());
        let (t, b, c) = keys[i]
            .tbc
            .map(|x| (x.t, x.b, x.c))
            .unwrap_or((0.0, 0.0, 0.0));
        let (w_next, w_prev) = if outgoing {
            (
                (1.0 - t) * (1.0 + b) * (1.0 - c),
                (1.0 - t) * (1.0 - b) * (1.0 + c),
            )
        } else {
            (
                (1.0 - t) * (1.0 + b) * (1.0 + c),
                (1.0 - t) * (1.0 - b) * (1.0 - c),
            )
        };
        let tangent = (log_next * w_next + log_prev * w_prev) * -0.25;
        (qi * quat_exp(tangent)).normalize()
    };
    let s0 = control(idx, true);
    let s1 = control(idx + 1, false);
    Some(quat_squad(q0, q1, s0, s1, alpha))
}

/// 3次元ベクトルキーフレーム列から指定時刻の値を KeyType に従ってサンプリングする。
pub fn sample_vector3(group: &KeyGroup<fo3_nif::types::Vector3>, time: f32) -> Option<Vec3> {
    let keys = &group.keys;
    if keys.is_empty() {
        return None;
    }
    let to_vec3 = |v: &fo3_nif::types::Vector3| Vec3::new(v.x, v.y, v.z);
    if keys.len() == 1 || time <= keys[0].time {
        return Some(to_vec3(&keys[0].value));
    }
    let last = keys.len() - 1;
    if time >= keys[last].time {
        return Some(to_vec3(&keys[last].value));
    }
    let (idx, alpha) = key_segment(keys, time)?;
    let k0 = &keys[idx];
    let k1 = &keys[idx + 1];
    let v0 = to_vec3(&k0.value);
    let v1 = to_vec3(&k1.value);
    let out = match group.interpolation {
        fo3_nif::KeyType::Const => v0,
        fo3_nif::KeyType::Quadratic => match (k0.forward, k1.backward) {
            (Some(f), Some(b)) => Vec3::new(
                cubic_bezier(v0.x, f.x, b.x, v1.x, alpha),
                cubic_bezier(v0.y, f.y, b.y, v1.y, alpha),
                cubic_bezier(v0.z, f.z, b.z, v1.z, alpha),
            ),
            _ => v0.lerp(v1, alpha),
        },
        fo3_nif::KeyType::Tbc => {
            let prev = if idx == 0 {
                v0
            } else {
                to_vec3(&keys[idx - 1].value)
            };
            let next = if idx + 2 >= keys.len() {
                v1
            } else {
                to_vec3(&keys[idx + 2].value)
            };
            let dt = k1.time - k0.time;
            Vec3::new(
                kb_hermite(prev.x, v0.x, v1.x, next.x, k0.tbc, k1.tbc, dt, alpha),
                kb_hermite(prev.y, v0.y, v1.y, next.y, k0.tbc, k1.tbc, dt, alpha),
                kb_hermite(prev.z, v0.z, v1.z, next.z, k0.tbc, k1.tbc, dt, alpha),
            )
        }
        _ => v0.lerp(v1, alpha),
    };
    Some(out)
}

/// 浮動小数点キーフレーム列から指定時刻の値を KeyType に従ってサンプリングする。
pub fn sample_float(group: &KeyGroup<f32>, time: f32) -> Option<f32> {
    sample_float_channel(&group.keys, group.interpolation, time)
}
