//! B061 物理系その1: 4成分ベクトル基本演算、三角形平面方程式、三角形最近点、
//! 慣性テンソル計算（点群／三角形／カプセル要素パラメータ）。
//! いずれも台帳要素トレースの計算順序・定数をそのまま写したものである。

/// 4成分ベクトル（w成分を含む）。
pub type Vec4 = [f32; 4];
/// 3x3行列（行優先）。
pub type Mat3 = [[f32; 3]; 3];

/// 成分ごとの減算。
pub fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
/// 成分ごとの加算。
pub fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
/// スカラー倍。
pub fn mul4(a: Vec4, s: f32) -> Vec4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}
/// a + b*s。
pub fn add_mul4(a: Vec4, b: Vec4, s: f32) -> Vec4 {
    add4(a, mul4(b, s))
}
/// xyz内積。
pub fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// xyz外積（wは0）。
pub fn cross(a: Vec4, b: Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}
/// xyz二乗長。
pub fn length_squared3(a: Vec4) -> f32 {
    dot3(a, a)
}
/// xyz長さ。
pub fn length3(a: Vec4) -> f32 {
    length_squared3(a).sqrt()
}
/// xyz正規化（長さ0の扱いは呼び出し側の前提に従う）。
pub fn normalize3(a: Vec4) -> Vec4 {
    mul4(a, 1.0 / length3(a))
}

/// 三角形の平面方程式行列を作る中核計算。
/// 辺 e0=tri[2]-tri[1], e1=tri[0]-tri[2], e2=tri[1]-tri[0]、
/// 法線 n = (e0 x e1) * normal_scale、平面 = n。
/// 各辺を edge_scales で割り（乗じ）たものと n の外積を列にし、
/// 列間の対称成分を入れ替え、列の w 行へ法線成分を入れ、
/// 第4列は (offset, 0, 0, 0) とする。
/// 戻り値: (平面ベクトル, 列0..列3)
pub fn triangle_plane_equations(
    tri: &[Vec4; 3],
    normal_scale: f32,
    edge_scales: [f32; 3],
    offset: f32,
) -> (Vec4, [Vec4; 4]) {
    let mut e0 = sub4(tri[2], tri[1]);
    let mut e1 = sub4(tri[0], tri[2]);
    let mut e2 = sub4(tri[1], tri[0]);
    let mut n = cross(e0, e1);
    n = mul4(n, normal_scale);
    let plane = n;
    e0 = mul4(e0, edge_scales[0]);
    e1 = mul4(e1, edge_scales[1]);
    e2 = mul4(e2, edge_scales[2]);
    let mut col0 = cross(e0, n);
    let mut col1 = cross(e1, n);
    let mut col2 = cross(e2, n);
    std::mem::swap(&mut col1[0], &mut col0[1]);
    std::mem::swap(&mut col2[0], &mut col0[2]);
    std::mem::swap(&mut col2[1], &mut col1[2]);
    col0[3] = plane[0];
    col1[3] = plane[1];
    col2[3] = plane[2];
    let col3 = [offset, 0.0, 0.0, 0.0];
    (plane, [col0, col1, col2, col3])
}

/// スケール集合版（G028:182）: 第4列先頭は work = -edge0_scale * unk10。
/// 引数 unk10 はトレース上の構造体フィールドそのまま。
pub fn triangle_plane_equations_scaled(
    tri: &[Vec4; 3],
    normal_scale: f32,
    edge_scales: [f32; 3],
    unk10: f32,
) -> (Vec4, [Vec4; 4]) {
    triangle_plane_equations(tri, normal_scale, edge_scales, unk10 * -edge_scales[0])
}

/// キャッシュ版（G028:184）: 法線スケールは逆法線長、第4列先頭は
/// -inv_edge_len[0] * normal_offset。
pub fn triangle_plane_equations_cached(
    tri: &[Vec4; 3],
    inv_tri_normal: f32,
    inv_edge_len: [f32; 3],
    normal_offset: f32,
) -> (Vec4, [Vec4; 4]) {
    triangle_plane_equations(
        tri,
        inv_tri_normal,
        inv_edge_len,
        -inv_edge_len[0] * normal_offset,
    )
}

/// 三角形最近点の面ヒット判定結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClosestTriangle {
    /// 面内部ヒット: (符号付き距離の絶対値, ヒット方向)
    Face(f32, Vec4),
    /// 辺側: 面判定で使った射影値とマスク。辺探索表は名前つきシーム
    /// （`closest_triangle_edge_seam`）側で解決する。
    Edge { q: f32, r: f32, mask_xyz: u32 },
}

/// 三角形最近点（G028:185）の中核: 面判定まで。
/// cache は (QR, RR, QQ, inv_tri_normal) = 辺ベクトル間の内積系キャッシュ。
/// rel_eps は 1e-3 固定。
pub fn closest_point_triangle_face(
    position: Vec4,
    tri: &[Vec4; 3],
    cache: (f32, f32, f32, f32),
) -> ClosestTriangle {
    let (qr, rr, qq, inv_tri_normal) = cache;
    let rel_pos = sub4(tri[1], position);
    let qv = sub4(tri[0], tri[1]);
    let sq = dot3(rel_pos, qv);
    let rv = sub4(tri[2], tri[1]);
    let sr = dot3(rel_pos, rv);
    let q = sr * qr - rr * sq;
    let r = sq * qr - qq * sr;
    let rel_eps = 1e-3f32;
    let proj = [q + rel_eps, 1.0 + rel_eps - q - r, r + rel_eps, rel_eps];
    let mut mask = 0u32;
    for i in 0..3 {
        if 0.0 < proj[i] {
            mask |= 1 << i;
        }
    }
    if mask == 0b111 {
        let mut hit = cross(qv, rv);
        hit = mul4(hit, inv_tri_normal);
        let mut distance = dot3(hit, rel_pos);
        if distance > 0.0 {
            hit = mul4(hit, -1.0);
        } else {
            distance = -distance;
        }
        return ClosestTriangle::Face(distance, hit);
    }
    ClosestTriangle::Edge { q, r, mask_xyz: mask }
}

/// 質量プロパティ（質量・重心・慣性テンソル・体積）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MassProperties {
    /// 質量。
    pub mass: f32,
    /// 体積。
    pub volume: f32,
    /// 重心。
    pub center_of_mass: Vec4,
    /// 慣性テンソル。
    pub inertia: Mat3,
}

/// 点群の慣性テンソル（G028:186）。頂点数が0以下なら None（失敗）。
/// 点質量 = mass / num、各点について重心まわりの二乗・積を加算する。
pub fn inertia_from_point_cloud(verts: &[Vec4], mass: f32) -> Option<MassProperties> {
    if verts.is_empty() {
        return None;
    }
    let n = verts.len() as f32;
    let point_mass = mass / n;
    let mut com = [0.0f32; 4];
    for v in verts {
        com = add4(com, *v);
    }
    com = mul4(com, 1.0 / n);
    let mut it = [[0.0f32; 3]; 3];
    for v in verts {
        let rx = v[0] - com[0];
        let ry = v[1] - com[1];
        let rz = v[2] - com[2];
        it[0][0] += (ry * ry + rz * rz) * point_mass;
        it[1][1] += (rx * rx + rz * rz) * point_mass;
        it[2][2] += (ry * ry + rx * rx) * point_mass;
        it[0][1] -= ry * rx * point_mass;
        it[1][0] -= ry * rx * point_mass;
        it[0][2] -= rz * rx * point_mass;
        it[2][0] -= rz * rx * point_mass;
        it[2][1] -= ry * rz * point_mass;
        it[1][2] -= ry * rz * point_mass;
    }
    Some(MassProperties {
        mass,
        volume: 0.0,
        center_of_mass: com,
        inertia: it,
    })
}

/// 重心まわりへ慣性テンソルを移す補助（平行軸相当、呼び出し側シーム用）。
/// 係数9.0は三角形薄板の二乗和で使う定数（原典データ表の double 9.0）。
pub const TRIANGLE_COM_COEF: f64 = 9.0;

/// 三角形の表面質量プロパティ（G028:187）。
/// mass<=0 または thickness<0 なら None。
/// thickness < 1e-5: 薄板式（係数9.0、二乗和は重心項＋各頂点項、/12）。
/// ただしその後、重心まわりへの移行は名前つきシーム
/// `shift_to_com_seam`（引数 closure）に委ねる。
/// twice_area < 1e-5（退化）: 重心を点質量として扱う式。
/// それ以外（厚みあり）: 6頂点化して幾何体積計算へ委ねる名前つきシーム
/// `geometry_volume_seam`（引数 closure）を使う。
pub fn inertia_from_triangle(
    v0: Vec4,
    v1: Vec4,
    v2: Vec4,
    mass: f32,
    thickness: f32,
    shift_to_com_seam: &dyn Fn(Vec4, f32, Mat3) -> Mat3,
    geometry_volume_seam: &dyn Fn(&[Vec4], f32) -> MassProperties,
) -> Option<MassProperties> {
    if mass <= 0.0 || thickness < 0.0 {
        return None;
    }
    let min_twice_area = 1e-5f32;
    let cb = sub4(v2, v1);
    let ab = sub4(v0, v1);
    let mut normal = cross(cb, ab);
    let twice_area = length3(normal);
    let mut com;
    let mut it;
    if thickness < 1e-5 {
        com = add4(add4(v0, v1), v2);
        com = mul4(com, 1.0 / 3.0);
        let c = TRIANGLE_COM_COEF as f32;
        let vs = [v0, v1, v2];
        let second = |i: usize, j: usize| -> f32 {
            mass / 12.0 * (com[i] * c * com[j] + vs[0][i] * vs[0][j] + vs[1][i] * vs[1][j] + vs[2][i] * vs[2][j])
        };
        let ixx = second(0, 0);
        let iyy = second(1, 1);
        let izz = second(2, 2);
        let ixy = second(0, 1);
        let ixz = second(0, 2);
        let iyz = second(1, 2);
        it = [
            [iyy + izz, -ixy, -ixz],
            [-ixy, ixx + izz, -iyz],
            [-ixz, -iyz, ixx + iyy],
        ];
        it = shift_to_com_seam(com, mass, it);
    } else if twice_area < min_twice_area {
        com = add4(add4(v0, v1), v2);
        com = mul4(com, 1.0 / 3.0);
        let (rx, ry, rz) = (com[0], com[1], com[2]);
        it = [
            [(ry * ry + rz * rz) * mass, -mass * (ry * rx), -mass * (rz * rx)],
            [-mass * (ry * rx), (rx * rx + rz * rz) * mass, -mass * (ry * rz)],
            [-mass * (rz * rx), -mass * (ry * rz), (ry * ry + rx * rx) * mass],
        ];
    } else {
        normal = normalize3(normal);
        let mut verts = Vec::with_capacity(6);
        for v in [v0, v1, v2] {
            verts.push(add_mul4(v, normal, thickness * 0.5));
            verts.push(add_mul4(v, normal, -thickness * 0.5));
        }
        // 頂点順はトレースどおり v0+,v0-,v1+,v1-,v2+,v2-。
        let props = geometry_volume_seam(&verts, mass);
        com = props.center_of_mass;
        it = props.inertia;
        let mut out = props;
        out.mass = mass;
        out.volume = twice_area * 0.5 * thickness;
        out.center_of_mass = com;
        out.inertia = it;
        return Some(out);
    }
    Some(MassProperties {
        mass,
        volume: twice_area * 0.5 * thickness,
        center_of_mass: com,
        inertia: it,
    })
}

/// カプセル／円柱の要素パラメータ（G028:188, 189 の中核計算）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CapsuleElements {
    /// 軸長。
    pub height: f32,
    /// 中心（軸の中点）。
    pub centre: Vec4,
    /// Z軸から軸方向への回転が必要か（|dot| < 0.99999 かつ height > 0）。
    pub needs_rotation: bool,
    /// 回転軸（cross(Z, axis) を正規化したもの。不要時はゼロ）。
    pub rot_axis: Vec4,
    /// 回転角 acos(dot(axis, Z))。
    pub rot_angle: f32,
    /// 球全体の体積 4/3*pi*r^3。
    pub volume_of_caps: f32,
    /// 円柱の体積 pi*r^2*h。
    pub volume_of_cylinder: f32,
    /// 円柱要素の慣性対角（質量を掛ける前）: (r^2*0.25 + (h/2)^2/3, 同左, r^2*0.5)。
    pub cylinder_inertia_diag: [f32; 3],
    /// 半球要素の重心オフセット量 r*0.375（符号は要素ごとに ±）。
    pub cap_com_offset: f32,
}

/// カプセル要素パラメータを計算する。mass<=0 または radius<=0 なら None。
/// 円柱のみ版（G028:189）では height==0 のときも None（失敗）。
/// 組み立て（要素の合成）は名前つきシーム `combine_elements_seam` 側。
pub fn capsule_element_params(
    start: Vec4,
    end: Vec4,
    radius: f32,
    mass: f32,
    cylinder_only: bool,
) -> Option<CapsuleElements> {
    if mass <= 0.0 || radius <= 0.0 {
        return None;
    }
    let mut axis = sub4(end, start);
    let height = length3(axis);
    if cylinder_only && height <= 0.0 {
        return None;
    }
    let mut needs_rotation = false;
    let mut rot_axis = [0.0f32; 4];
    let mut rot_angle = 0.0f32;
    if height > 0.0 {
        axis = normalize3(axis);
        let canonical_z = [0.0f32, 0.0, 1.0, 0.0];
        if dot3(axis, canonical_z).abs() < 0.99999 {
            needs_rotation = true;
            rot_axis = normalize3(cross(canonical_z, axis));
            rot_angle = dot3(axis, canonical_z).acos();
        }
    }
    let centre = mul4(add4(start, end), 0.5);
    let pi = std::f32::consts::PI;
    Some(CapsuleElements {
        height,
        centre,
        needs_rotation,
        rot_axis,
        rot_angle,
        volume_of_caps: 4.0 / 3.0 * pi * radius * radius * radius,
        volume_of_cylinder: pi * radius * radius * height,
        cylinder_inertia_diag: [
            radius * radius * 0.25 + (height / 2.0) * (height / 2.0) / 3.0,
            radius * radius * 0.25 + (height / 2.0) * (height / 2.0) / 3.0,
            radius * radius * 0.5,
        ],
        cap_com_offset: radius * 0.375,
    })
}
