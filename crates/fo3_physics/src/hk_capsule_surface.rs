//! 制約生成・カプセル接触・表面拘束の下書き群 (台帳 G025 行 288〜324)。
//! 根拠は各行のトレース。生成・表引きはシームに分離し、算術と
//! 条件順序はトレースどおりに写す。

use crate::hk_lazy_create::va_0090e570_create;

/// VA 0091b9a0: 0090e570 と同じ生成パターン (初期化が専用シーム)。
pub fn va_0091b9a0_create<T>(
    arg: u64,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    init: impl Fn(&mut T, u64),
) -> T {
    va_0090e570_create(arg as u32, lock, unlock, create, |o, a| init(o, a as u64))
}

/// VA 0091d130: 0090e570 と同じ生成パターン (対象型が異なる)。
pub fn va_0091d130_create<T>(
    argument: u32,
    lock: impl Fn(),
    unlock: impl Fn(),
    create: impl Fn() -> T,
    attach: impl Fn(&mut T, u32),
) -> T {
    va_0090e570_create(argument, lock, unlock, create, attach)
}

/// VA 0091be20: object が無ければ生成シームで作り、常に 32 を返す。
pub fn va_0091be20_ensure(object: &mut Option<u64>, create: impl Fn() -> u64) -> u32 {
    if object.is_none() {
        *object = Some(create());
    }
    32
}

/// VA 0091c870: source が無ければ生成シームで作り、常に 0xe0 を返す。
pub fn va_0091c870_ensure(source: &mut Option<u64>, create: impl Fn() -> u64) -> i32 {
    if source.is_none() {
        *source = Some(create());
    }
    0xe0
}

/// VA 0091bea0: フィールド初期化。a4 = 0、ac = 0、a10 = 0、
/// a8 = 1、vt = テーブルシーム値 の順に格納し this を返す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Obj91bea0 {
    pub a4: i32,
    pub ac: i32,
    pub a10: i32,
    pub a8: i32,
    pub vt: u32,
}

/// VA 0091bea0 本体。
pub fn va_0091bea0_init(vt: u32) -> Obj91bea0 {
    Obj91bea0 { a4: 0, ac: 0, a10: 0, a8: 1, vt }
}

/// VA 0091c080 / 0091cf00 (同型の別アドレス): unk0c が無ければ
/// Impl 生成シームで作り unk0c = (成功すれば data の識別子、
/// 失敗すれば 0) とし、unk08 があれば適用シーム (unk0c から
/// 復元した Impl 識別子) を呼び *created = true、そうでなければ
/// *created = false。unk0c があれば *created = false。
/// どちらも unk0c を返す。
pub fn va_0091c080_get_or_create(
    unk0c: &mut Option<u64>,
    has_unk08: bool,
    create: impl Fn() -> Option<u64>,
    apply: impl Fn(Option<u64>),
    created: &mut bool,
) -> Option<u64> {
    if unk0c.is_none() {
        let p = create();
        *unk0c = p;
        if has_unk08 {
            apply(p);
            *created = true;
        } else {
            *created = false;
        }
    } else {
        *created = false;
    }
    *unk0c
}

/// VA 0091cf00: 0091c080 と同型の別アドレス版。
pub fn va_0091cf00_get_or_create(
    unk0c: &mut Option<u64>,
    has_unk08: bool,
    create: impl Fn() -> Option<u64>,
    apply: impl Fn(Option<u64>),
    created: &mut bool,
) -> Option<u64> {
    va_0091c080_get_or_create(unk0c, has_unk08, create, apply, created)
}

/// VA 0091d050: 後処理シーム (output) → first を (data があれば
/// data->first、無ければ既定シーム値) から output->first へ
/// コピー → second も同様にコピーする。
pub fn va_0091d050_copy(
    data: Option<([f32; 4], [f32; 4])>,
    default_vec: [f32; 4],
    after: impl Fn(),
    out: &mut ([f32; 4], [f32; 4]),
) {
    after();
    let (first, second) = data.unwrap_or((default_vec, default_vec));
    out.0 = first;
    out.1 = second;
}

/// VA 0091d3f0: cache0C が 0 なら 0x30 バイト確保シーム → 成功すれば
/// 初期化シームの値、失敗すれば 0 を cache0C へ格納する。
/// field08 が非 0 なら適用シーム (cache0C) を呼び *outFlag = 1、
/// そうでなければ *outFlag = 0。cache0C を返す。
pub fn va_0091d3f0_get(
    cache: &mut u64,
    field08: u32,
    allocate: impl Fn() -> Option<u64>,
    apply: impl Fn(u64),
    out_flag: &mut u8,
) -> u64 {
    if *cache == 0 {
        let value = allocate().unwrap_or(0);
        *cache = value;
    }
    if field08 != 0 {
        apply(*cache);
        *out_flag = 1;
    } else {
        *out_flag = 0;
    }
    *cache
}

/// VA 0091d510 の config 定数: radius = 材質シーム値、flags = 0、
/// basisA = (0,0,0,0)、basisB = (1,0,0,0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapsuleConfig {
    pub radius: f32,
    pub flags: i32,
    pub basis_a: [f32; 4],
    pub basis_b: [f32; 4],
}

/// VA 0091d510 の config 組み立て要素。
pub fn va_0091d510_config(radius: f32) -> CapsuleConfig {
    CapsuleConfig { radius, flags: 0, basis_a: [0.0; 4], basis_b: [1.0, 0.0, 0.0, 0.0] }
}

/// VA 0091d650: 球とカプセルの接触判定。
/// capsB は変換シームで得た 2 頂点。pointOnEdge は最近点シーム。
/// aMinusB = sphere - pointOnEdge、radiusSum = sphere.w +
/// capsuleRadius、distSquared = |aMinusB|^2 (xyz) とし、
/// distSquared >= radiusSum^2 なら false。
/// distSquared > 0 なら dist = sqrt(distSquared) とし aMinusB を
/// lengthInverse3 (シーム値) で割る。そうでなければ dist = 0 とし
/// edge = capsB[1] - capsB[0] から垂直ベクトルシームで aMinusB を
/// 作って normalize3 (シーム) する。
/// 法線 = aMinusB (xyz)、位置 = sphere + 法線 * (capsuleRadius -
/// dist)、法線 w = dist - radiusSum とし true を返す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactPoint {
    pub normal: [f32; 4],
    pub position: [f32; 4],
}

/// VA 0091d650 本体。closest / perpendicular / normalize はシーム。
#[allow(clippy::too_many_arguments)]
pub fn va_0091d650_capsule_sphere(
    sphere: [f32; 4],
    caps_b: [[f32; 4]; 2],
    capsule_radius: f32,
    closest_point: impl Fn([f32; 4], [f32; 4], [f32; 4]) -> [f32; 4],
    perpendicular: impl Fn([f32; 4]) -> [f32; 4],
    normalize3: impl Fn([f32; 4]) -> [f32; 4],
    cpoint: &mut ContactPoint,
) -> bool {
    let point_on_edge = closest_point(sphere, caps_b[0], caps_b[1]);
    let mut a_minus_b = [
        sphere[0] - point_on_edge[0],
        sphere[1] - point_on_edge[1],
        sphere[2] - point_on_edge[2],
        sphere[3] - point_on_edge[3],
    ];
    let radius_sum = sphere[3] + capsule_radius;
    let dist_squared =
        a_minus_b[0] * a_minus_b[0] + a_minus_b[1] * a_minus_b[1] + a_minus_b[2] * a_minus_b[2];
    if dist_squared >= radius_sum * radius_sum {
        return false;
    }
    let dist: f32;
    if dist_squared > 0.0 {
        dist = dist_squared.sqrt();
        let inv_len = 1.0 / dist;
        a_minus_b[0] *= inv_len;
        a_minus_b[1] *= inv_len;
        a_minus_b[2] *= inv_len;
        a_minus_b[3] *= inv_len;
    } else {
        dist = 0.0;
        let edge = [
            caps_b[1][0] - caps_b[0][0],
            caps_b[1][1] - caps_b[0][1],
            caps_b[1][2] - caps_b[0][2],
            caps_b[1][3] - caps_b[0][3],
        ];
        a_minus_b = normalize3(perpendicular(edge));
    }
    cpoint.normal = [a_minus_b[0], a_minus_b[1], a_minus_b[2], dist - radius_sum];
    let r = capsule_radius - dist;
    cpoint.position = [
        sphere[0] + r * cpoint.normal[0],
        sphere[1] + r * cpoint.normal[1],
        sphere[2] + r * cpoint.normal[2],
        sphere[3] + r * cpoint.normal[3],
    ];
    true
}

/// VA 0091da10: コンストラクタ。a, b の xyz へ定数シーム値 k を
/// 掛けた aa, bb と r * k で初期化シームを呼ぶ。
pub fn va_0091da10_scaled(a: [f32; 3], b: [f32; 3], r: f32, k: f32) -> ([f32; 3], [f32; 3], f32) {
    (
        [a[0] * k, a[1] * k, a[2] * k],
        [b[0] * k, b[1] * k, b[2] * k],
        r * k,
    )
}

/// VA 0091dbd0: 平面列の更新。i = count から --i >= 0 の間
/// (逆順)、p->saved = p->d とし、dot = p->n ・ v[i 相当] を
/// 倍精度で計算し、p->d = saved * -dot とする。
/// v は反復ごとに次の要素へ進む (正典は ++v 相当: ここでは
/// 添字を進める)。法線列と d 列は p の歩進と同期する。
/// 戻り値は更新後の d 列。
pub fn va_0091dbd0_planes(normals: &[[f64; 3]], d: &mut [f32], v: &[[f32; 3]]) {
    let count = d.len() as i32;
    let mut idx = count - 1;
    let mut vi = 0usize;
    while idx >= 0 {
        let i = idx as usize;
        let saved = d[i];
        let n = normals[i];
        let vv = v[vi];
        let dot = (n[0] * vv[0] as f64 + n[1] * vv[1] as f64) + n[2] * vv[2] as f64;
        d[i] = (saved as f64 * -dot) as f32;
        vi += 1;
        idx -= 1;
    }
}

/// VA 0091dd70: sub があれば sub のシームを (a, f5c + f58) で呼ぶ。
pub fn va_0091dd70_forward(has_sub: bool, a: i32, f58: i32, f5c: i32, call: impl Fn(i32, i32)) {
    if has_sub {
        call(a, f5c + f58);
    }
}

/// Vec4 の Dot 要素 (VA 0091e120 のインライン): y*o.y + o.x*x + z*o.z
/// (w は含まない。項の順序もトレースどおり)。
pub fn dot_e(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[1] * b[1] + b[0] * a[0] + a[2] * b[2]
}

/// VA 0091e120: 項目の追加判定。dot = data[index].v ・ vec とし、
/// !(dot > 0.01) か !(value > dot) なら false。そうでなければ
/// 末尾へ data[index] のコピーを追加し (容量拡張はシーム)、
/// dot = -dot として dst.v += dot * vec (4 成分) し、
/// lenSq = xyz の二乗和から inv = lenSq が非 0 なら
/// 1/sqrtf(lenSq)、0 なら 0 を作り、dst.v の 4 成分へ掛けて
/// true を返す。
pub fn va_0091e120_add(
    data: &mut Vec<[f32; 4]>,
    index: usize,
    vec: [f32; 4],
    value: f32,
) -> bool {
    let dot = dot_e(data[index], vec);
    if !(dot > 0.01) || !(value > dot) {
        return false;
    }
    let src = data[index];
    data.push(src);
    let last = data.len() - 1;
    let neg = -dot;
    for i in 0..4 {
        data[last][i] += neg * vec[i];
    }
    let dst = data[last];
    let len_sq = dst[0] * dst[0] + dst[1] * dst[1] + dst[2] * dst[2];
    let inv = if len_sq != 0.0 { 1.0 / len_sq.sqrt() } else { 0.0 };
    for i in 0..4 {
        data[last][i] *= inv;
    }
    true
}

/// VA 0091e260: 色のブレンド係数。
/// length = |input.v| (xyz)、dot = plane.n ・ v、
/// factor = dot / length → limit / -factor → d - factor / length
/// の 3 段を経て、factor = max(0, min(factor, 1)) にクランプし、
/// inverse = 1 - factor として out = color * factor + out *
/// inverse (4 成分) を書き、factor * weight を返す。
/// 中間段は倍精度を経由する (トレースの (float) キャスト位置どおり)。
pub fn va_0091e260_blend(
    v: [f32; 3],
    plane_n: [f32; 3],
    plane_d: f32,
    threshold: f32,
    weight: f32,
    color: [f32; 4],
    out: &mut [f32; 4],
) -> f32 {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let dot = plane_n[0] * v[0] + plane_n[1] * v[1] + plane_n[2] * v[2];
    let mut factor = dot / length;
    factor = (threshold as f64 / -(factor as f64)) as f32;
    factor = ((plane_d as f64) - (factor as f64) / (length as f64)) as f32;
    factor = f32::max(0.0, f32::min(factor, 1.0));
    let inverse = 1.0 - factor;
    for i in 0..4 {
        out[i] = color[i] * factor + out[i] * inverse;
    }
    factor * weight
}

/// VA 0091e390: 表面拘束情報の構築。
/// plane = 接触法線 (4 成分) とし plane.w -= keepDistance、
/// 摩擦係数 4 つをコピーし、velocity = 0、priority = 0 とする。
/// 剛体があれば: 固定/キーフレームなら速度シーム (位置) で
/// velocity を取り、そうでなければ角速度×r + 線速度 (シーム値)
/// とし、plane.w -= (plane ・ velocity) (dot3) * timeTravelled
/// とする。種別が固定なら priority = 2、キーフレームなら 1。
/// plane.w < -1.1920928955078125e-07 なら velocity +=
/// (-plane.w * penetrationRecoverySpeed) * 接触方向 (シーム) とし
/// plane.w = 0 とする。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceInfo {
    pub plane: [f32; 4],
    pub static_friction: f32,
    pub dynamic_friction: f32,
    pub extra_up_static_friction: f32,
    pub extra_down_static_friction: f32,
    pub velocity: [f32; 4],
    pub priority: i32,
}

/// 剛体の種別 (VA 0091e390 の判定用)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyKind {
    Fixed,
    Keyframed,
    Dynamic,
}

/// VA 0091e390 本体。fixed_or_keyframed_velocity と
/// swept_velocity (linear, angular, r から cross + add 済みの値) は
/// シーム、contact_normal は押し戻し方向シーム。
#[allow(clippy::too_many_arguments)]
pub fn va_0091e390_surface(
    separating_normal: [f32; 4],
    keep_distance: f32,
    frictions: [f32; 4],
    penetration_recovery_speed: f32,
    body: Option<(BodyKind, [f32; 4], [f32; 4])>,
    time_travelled: f32,
    contact_normal: [f32; 4],
) -> SurfaceInfo {
    let mut s = SurfaceInfo {
        plane: separating_normal,
        static_friction: frictions[0],
        dynamic_friction: frictions[1],
        extra_up_static_friction: frictions[2],
        extra_down_static_friction: frictions[3],
        velocity: [0.0; 4],
        priority: 0,
    };
    s.plane[3] -= keep_distance;
    if let Some((kind, fixed_vel, swept_vel)) = body {
        match kind {
            BodyKind::Fixed | BodyKind::Keyframed => {
                s.velocity = fixed_vel;
            }
            BodyKind::Dynamic => {
                s.velocity = swept_vel;
            }
        }
        s.plane[3] -= crate::hk_character_step::dot3(s.plane, s.velocity) * time_travelled;
        if kind == BodyKind::Fixed {
            s.priority = 2;
        }
        if kind == BodyKind::Keyframed {
            s.priority = 1;
        }
    }
    if s.plane[3] < -1.192_092_895_507_812_5e-07 {
        let k = -s.plane[3] * penetration_recovery_speed;
        for i in 0..4 {
            s.velocity[i] += k * contact_normal[i];
        }
        s.plane[3] = 0.0;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn ensure_constants() {
        let mut obj = None;
        assert_eq!(va_0091be20_ensure(&mut obj, || 5), 32);
        assert_eq!(obj, Some(5));
        assert_eq!(va_0091be20_ensure(&mut obj, || 9), 32);
        assert_eq!(obj, Some(5));
        let mut src = None;
        assert_eq!(va_0091c870_ensure(&mut src, || 5), 0xe0);
        let o = va_0091bea0_init(0x1234);
        assert_eq!(o, Obj91bea0 { a4: 0, ac: 0, a10: 0, a8: 1, vt: 0x1234 });
    }

    #[test]
    fn get_or_create_0091c080() {
        let mut unk0c = None;
        let mut created = false;
        let r = va_0091c080_get_or_create(&mut unk0c, true, || Some(77), |_| {}, &mut created);
        assert_eq!(r, Some(77));
        assert!(created);
        let mut created2 = true;
        va_0091cf00_get_or_create(&mut unk0c, true, || None, |_| {}, &mut created2);
        assert!(!created2);
    }

    #[test]
    fn d3f0_get() {
        let mut cache = 0u64;
        let mut flag = 9u8;
        let log = RefCell::new(Vec::new());
        let r = va_0091d3f0_get(&mut cache, 1, || Some(55), |v| log.borrow_mut().push(v), &mut flag);
        assert_eq!(r, 55);
        assert_eq!(flag, 1);
        assert_eq!(*log.borrow(), vec![55]);
        let mut flag2 = 9u8;
        va_0091d3f0_get(&mut cache, 0, || None, |_| {}, &mut flag2);
        assert_eq!(flag2, 0);
        // 確保失敗は 0 をキャッシュする。
        let mut cache2 = 0u64;
        let mut flag3 = 0u8;
        assert_eq!(va_0091d3f0_get(&mut cache2, 0, || None, |_| {}, &mut flag3), 0);
    }

    #[test]
    fn capsule_sphere_hit() {
        // 球 (0,1,0,r=0.5)、カプセル軸 (-1,0,0)-(1,0,0) 半径 0.5。
        // 最近点 (0,0,0)、aMinusB = (0,1,0)、distSq = 1 < (1)^2? 
        // radiusSum = 1.0、distSq = 1.0 >= 1.0 → false になる境界。
        let mut cp = ContactPoint { normal: [0.0; 4], position: [0.0; 4] };
        let hit = va_0091d650_capsule_sphere(
            [0.0, 1.0, 0.0, 0.5],
            [[-1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
            0.5,
            |_s, _a, _b| [0.0, 0.0, 0.0, 0.0],
            |_| [0.0, 1.0, 0.0, 0.0],
            |v| v,
            &mut cp,
        );
        assert!(!hit);
        // 球を (0, 0.9, 0) へ: distSq = 0.81 < 1 → hit。
        // dist = 0.9、法線 (0,1,0)、w = 0.9 - 1.0 = -0.1、
        // 位置 = sphere + n * (0.5 - 0.9) = (0, 0.9 - 0.4, 0) = (0, 0.5, 0)。
        let hit2 = va_0091d650_capsule_sphere(
            [0.0, 0.9, 0.0, 0.5],
            [[-1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
            0.5,
            |_s, _a, _b| [0.0, 0.0, 0.0, 0.0],
            |_| [0.0, 1.0, 0.0, 0.0],
            |v| v,
            &mut cp,
        );
        assert!(hit2);
        assert_eq!(cp.normal[1], 1.0);
        assert!((cp.normal[3] - (-0.1)).abs() < 1e-6);
        assert!((cp.position[1] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn planes_0091dbd0() {
        // n = (1,0,0): dot = v.x。d = saved * -dot。
        let normals = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let mut d = [2.0f32, 3.0];
        // 逆順: i=1 が v[0]=(0,4,0) → dot=4 → d=3*-4=-12。
        // i=0 が v[1]=(5,0,0) → dot=5 → d=2*-5=-10。
        va_0091dbd0_planes(&normals, &mut d, &[[0.0, 4.0, 0.0], [5.0, 0.0, 0.0]]);
        assert_eq!(d, [-10.0, -12.0]);
    }

    #[test]
    fn e120_add() {
        let mut data = vec![[1.0, 0.0, 0.0, 0.0]];
        // dot = 1 (x 同士) > 0.01、value 2 > 1 → 追加。
        // dst = (1,0,0,0) + (-1)*(1,0,0,0) = 0 → lenSq 0 → inv 0 → 全 0。
        assert!(va_0091e120_add(&mut data, 0, [1.0, 0.0, 0.0, 0.0], 2.0));
        assert_eq!(data.len(), 2);
        assert_eq!(data[1], [0.0; 4]);
        // dot が小さい場合は false。
        let mut data2 = vec![[0.001, 0.0, 0.0, 0.0]];
        assert!(!va_0091e120_add(&mut data2, 0, [1.0, 0.0, 0.0, 0.0], 2.0));
        // value <= dot は false。
        let mut data3 = vec![[1.0, 0.0, 0.0, 0.0]];
        assert!(!va_0091e120_add(&mut data3, 0, [1.0, 0.0, 0.0, 0.0], 0.5));
    }

    #[test]
    fn e260_blend() {
        // v=(3,4,0) length=5、n=(1,0,0) dot=3、factor=3/5=0.6 →
        // limit / -0.6: limit=-0.6 → 1.0 → d - 1.0/5: d=1.2 → 1.0 →
        // clamp 1.0 → out = color、戻り = 1.0 * weight。
        let mut out = [0.0, 0.0, 0.0, 0.0];
        let r = va_0091e260_blend([3.0, 4.0, 0.0], [1.0, 0.0, 0.0], 1.2, -0.6, 2.0, [10.0, 20.0, 30.0, 40.0], &mut out);
        assert_eq!(r, 2.0);
        assert_eq!(out, [10.0, 20.0, 30.0, 40.0]);
    }

    #[test]
    fn e390_surface() {
        // 剛体なし: plane.w = 1 - 0.25 = 0.75、priority 0。
        let s = va_0091e390_surface([0.0, 1.0, 0.0, 1.0], 0.25, [0.1, 0.2, 0.3, 0.4], 2.0, None, 0.5, [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(s.plane, [0.0, 1.0, 0.0, 0.75]);
        assert_eq!(s.priority, 0);
        assert_eq!(s.static_friction, 0.1);
        // 固定剛体: velocity = fixed_vel (0,2,0)、plane.w =
        // 0.75 - (n・v)*t = 0.75 - 2*0.5 = -0.25 < -eps →
        // velocity += (0.25*2) * normal = +0.5 → (0, 2.5, 0)、w = 0。
        let s2 = va_0091e390_surface(
            [0.0, 1.0, 0.0, 1.0],
            0.25,
            [0.0; 4],
            2.0,
            Some((BodyKind::Fixed, [0.0, 2.0, 0.0, 0.0], [0.0; 4])),
            0.5,
            [0.0, 1.0, 0.0, 0.0],
        );
        assert_eq!(s2.priority, 2);
        assert_eq!(s2.plane[3], 0.0);
        assert_eq!(s2.velocity, [0.0, 2.5, 0.0, 0.0]);
    }

    #[test]
    fn misc_batch10() {
        assert_eq!(va_0091d510_config(3.5).basis_b, [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(va_0091d510_config(3.5).radius, 3.5);
        let (aa, bb, rr) = va_0091da10_scaled([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 7.0, 2.0);
        assert_eq!(aa, [2.0, 4.0, 6.0]);
        assert_eq!(bb, [8.0, 10.0, 12.0]);
        assert_eq!(rr, 14.0);
        let got = RefCell::new(Vec::new());
        va_0091dd70_forward(true, 3, 10, 20, |a, b| got.borrow_mut().push((a, b)));
        assert_eq!(*got.borrow(), vec![(3, 30)]);
        va_0091dd70_forward(false, 3, 10, 20, |a, b| got.borrow_mut().push((a, b)));
        assert_eq!(got.borrow().len(), 1);
        // d050 copy
        let mut out = ([0.0; 4], [0.0; 4]);
        va_0091d050_copy(Some(([1.0; 4], [2.0; 4])), [9.0; 4], || {}, &mut out);
        assert_eq!(out, ([1.0; 4], [2.0; 4]));
        va_0091d050_copy(None, [9.0; 4], || {}, &mut out);
        assert_eq!(out, ([9.0; 4], [9.0; 4]));
    }
}
