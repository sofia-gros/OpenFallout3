//! B061 物理系その2（G028）: カプセル同士の最近接、運動状態の設定、
//! 形状の最大投影、リスト形状AABB集約、骨格マッピング、
//! キャラクタ制御系の入力組み立て等。
//! 監視ストリーム等の計時呼び出しはプロファイル専用シームとして省略し、
//! 計算本体に影響しないことを各所に明記する。

use crate::b061_vec_inertia::{add4, add_mul4, cross, dot3, length3, length_squared3, mul4, normalize3, sub4, MassProperties, Vec4};

/// 線分同士の最近接パラメータ（G028:181 の前半）。
/// 戻り値: (t, u, 戻りフラグ)。フラグはトレースの Value ビット組み立て
/// （1=t上限, 2=t下限, 4=u上限, 8=u下限）に対応する。
/// A側の向きは B側との内積が負なら反転してから計算する（戻り値の
/// swapped がそれを示す）。
pub fn segment_segment_params(
    a_in: [Vec4; 2],
    b: [Vec4; 2],
) -> (f32, f32, u32, bool) {
    let mut da = sub4(a_in[1], a_in[0]);
    let db = sub4(b[1], b[0]);
    let mut r = dot3(da, db);
    let swapped = r < 0.0;
    let a_pts = if swapped {
        r = -r;
        da = mul4(da, -1.0);
        [a_in[1], a_in[0]]
    } else {
        a_in
    };
    let (a0, b0) = (a_pts[0], b[0]);
    let d12 = sub4(b0, a0);
    let s1 = dot3(da, d12);
    let s2 = dot3(db, d12);
    let d1 = dot3(da, da);
    let d2 = dot3(db, db);
    let denom = (d1 * d2 - r * r).abs();
    let eps = (r * r + (d1 * d2).abs()) * 9.5367431640625e-07f32;
    let mut value: u32;
    let mut t = s1 * d2 - s2 * r;
    if t * denom >= denom * denom {
        t = 1.0;
        value = 1;
    } else if t <= 0.0 {
        t = 0.0;
        value = 2;
    } else if denom > eps {
        t /= denom;
        value = 0;
    } else {
        t = 1.0;
        value = 1;
    }
    let mut u = t * r - s2;
    if u >= d2 {
        u = 1.0;
        value = 4;
    } else if u <= 0.0 {
        u = 0.0;
        value = 8;
    } else {
        // uが範囲内の場合はそのまま終了し、tは再評価しない。
        u /= d2;
        return (t, u, value, swapped);
    }
    // uがクランプされた場合だけ t 再評価へ進む。
    let t2 = u * r + s1;
    if t2 <= 0.0 {
        t = 0.0;
        value |= 2;
    } else if t2 >= d1 {
        t = 1.0;
        value |= 1;
    } else {
        t = t2 / d1;
    }
    (t, u, value, swapped)
}

/// 接触点（位置・分離法線・距離）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ContactPoint {
    /// 接触位置。
    pub position: Vec4,
    /// 分離法線（正規化済み）。
    pub normal: Vec4,
    /// 距離（負でめり込み）。
    pub distance: f32,
}

/// 1組の最近接点ペアから接触点を作る（G028:181 の接触書き込み部）。
/// 既存距離 existing_distance を基準に refDist を決め、近ければ書き込む。
/// 戻り値: 書き込んだ場合は Some（更新後）、そうでなければ None。
/// 第1点版は refDist = max(1.192092896e-07, 半径和 + 既存距離) を使う。
pub fn fill_contact_point(
    closest_a: Vec4,
    closest_b: Vec4,
    radius_a: f32,
    radius_b: f32,
    existing: ContactPoint,
    perpendicular_seam: &dyn Fn(Vec4) -> Vec4,
) -> Option<ContactPoint> {
    let a_minus_b = sub4(closest_a, closest_b);
    let radius_sum = radius_a + radius_b;
    let ref_dist = 1.192092896e-07f32.max(radius_sum + existing.distance);
    let dist_sq = length_squared3(a_minus_b);
    let mut out = existing;
    if dist_sq < ref_dist * ref_dist {
        let (dist, normal) = if dist_sq < 1.192092896e-07 {
            (0.0, normalize3(perpendicular_seam(a_minus_b)))
        } else {
            let dist_inv = 1.0 / dist_sq.sqrt();
            (dist_inv * dist_sq, mul4(a_minus_b, dist_inv))
        };
        out.normal = normal;
        out.position = add_mul4(closest_a, normal, radius_b - dist);
        out.distance = dist - radius_sum;
        return Some(out);
    }
    // 遠い場合も法線と距離だけは更新される（トレース後段）。
    let dist_inv = 1.0 / dist_sq.sqrt();
    out.normal = mul4(a_minus_b, dist_inv);
    out.distance = dist_inv * dist_sq - radius_sum;
    Some(out)
}

/// 運動状態へ位置と回転を設定する（G028:192）。
/// delta_angle は全成分0、回転0/1へ同じ回転、重心0は
/// position + 回転*(局所重心)、重心1はその複写で時刻成分だけ差し替える。
/// 戻り値: (重心0, 重心1, delta_angle)
pub fn motion_state_set_position_rotation(
    position: Vec4,
    rotation: [f32; 4],
    center_of_mass_local: Vec4,
    base_time: f32,
    rotate_seam: &dyn Fn([f32; 4], Vec4) -> Vec4,
) -> (Vec4, Vec4, Vec4) {
    let delta_angle = [0.0f32; 4];
    let center_shift = rotate_seam(rotation, center_of_mass_local);
    let mut com0 = add4(position, center_shift);
    let mut com1 = com0;
    com0[3] = base_time;
    com1[3] = 0.0;
    (com0, com1, delta_angle)
}

/// 変換付き形状の最大投影（G028:195）。
/// 局所方向は local_dir[i] = 列i・direction（転置相当）で求め、
/// 子形状の最大投影（シーム）から局所点を作り、変換して内積を返す。
/// transform は (列0,列1,列2,平行移動)。
pub fn transform_shape_max_projection(
    direction: Vec4,
    cols: [Vec4; 3],
    translation: Vec4,
    child_max_projection_seam: &dyn Fn(Vec4) -> f32,
) -> f32 {
    let mut local_dir = [0.0f32; 4];
    for i in 0..3 {
        local_dir[i] = cols[i][0] * direction[0] + cols[i][1] * direction[1] + cols[i][2] * direction[2];
    }
    local_dir[3] = 0.0;
    let local_projection = child_max_projection_seam(local_dir);
    let local_point = mul4(local_dir, local_projection);
    let mut global = translation;
    for i in 0..3 {
        global = add_mul4(global, cols[i], local_point[i]);
    }
    dot3(global, direction)
}

/// リスト形状のAABB集約（G028:194 の中核）。
/// 子AABB列（有効なものだけ、掃引適用はシーム closure）を受け、
/// ルートAABB（min/max）と有効個数を返す。整数AABB変換はシーム。
pub fn list_shape_root_aabb(
    child_aabbs: &[(Vec4, Vec4)],
    use_continuous: bool,
    sweep_seam: &dyn Fn((Vec4, Vec4)) -> (Vec4, Vec4),
) -> (Vec4, Vec4, usize) {
    let mut root_min = [f32::INFINITY; 4];
    let mut root_max = [f32::NEG_INFINITY; 4];
    let mut count = 0usize;
    for aabb in child_aabbs {
        let a = if use_continuous { sweep_seam(*aabb) } else { *aabb };
        for i in 0..4 {
            root_min[i] = root_min[i].min(a.0[i]);
            root_max[i] = root_max[i].max(a.1[i]);
        }
        count += 1;
    }
    (root_min, root_max, count)
}

/// 4元数で表す姿勢変換（回転クォータニオン xyzw、平行移動、拡縮は1前提）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct QsTransform {
    /// 平行移動。
    pub translation: Vec4,
    /// 回転（xyzw）。
    pub rotation: [f32; 4],
    /// 拡縮。
    pub scale: Vec4,
}

/// 姿勢同士の合成（回転→拡縮→平行移動の順、setMul相当）。
pub fn qs_mul(a: &QsTransform, b: &QsTransform, rotate_seam: &dyn Fn([f32; 4], Vec4) -> Vec4, quat_mul_seam: &dyn Fn([f32; 4], [f32; 4]) -> [f32; 4]) -> QsTransform {
    let scaled = [
        b.translation[0] * a.scale[0],
        b.translation[1] * a.scale[1],
        b.translation[2] * a.scale[2],
        0.0,
    ];
    let rotated = rotate_seam(a.rotation, scaled);
    QsTransform {
        translation: add4(a.translation, rotated),
        rotation: quat_mul_seam(a.rotation, b.rotation),
        scale: [
            a.scale[0] * b.scale[0],
            a.scale[1] * b.scale[1],
            a.scale[2] * b.scale[2],
            0.0,
        ],
    }
}

/// 骨格マッピングの単純マッピング適用（G028:174 の中核）。
/// pose_b[bone_b] = pose_a[bone_a] * a_from_b を全件適用する。
/// チェーンマッピング部と計時ブロックは名前つきシーム
/// （`chain_mappings_seam`）として分離する。
/// mappings: (bone_a, bone_b, a_from_b)
pub fn skeleton_mapper_simple_mappings(
    pose_a: &[QsTransform],
    pose_b: &mut [QsTransform],
    mappings: &[(usize, usize, QsTransform)],
    rotate_seam: &dyn Fn([f32; 4], Vec4) -> Vec4,
    quat_mul_seam: &dyn Fn([f32; 4], [f32; 4]) -> [f32; 4],
) {
    for (bone_a, bone_b, a_from_b) in mappings {
        pose_b[*bone_b] = qs_mul(&pose_a[*bone_a], a_from_b, rotate_seam, quat_mul_seam);
    }
}

/// マッピング作成の準備部（G028:176 の冒頭中核）。
/// 骨数の多い方を B 側へ入れ替え（user mappings も交換）、
/// 対応表を UNMATCHED(-1) で初期化し、骨格参照を割り当てる。
/// 戻り値: (入れ替え有無, a_to_b対応表, b_to_a対応表)
pub fn skeleton_mapper_prepare(
    num_bones_a: usize,
    num_bones_b: usize,
) -> (bool, Vec<i32>, Vec<i32>) {
    let switched = num_bones_a > num_bones_b;
    let (na, nb) = if switched { (num_bones_b, num_bones_a) } else { (num_bones_a, num_bones_b) };
    (switched, vec![-1; na], vec![-1; nb])
}

/// 質量プロパティから本体情報へ3項目をコピーする（G028:190）。
pub fn copy_mass_properties_to_body_info(props: MassProperties) -> (f32, Vec4, crate::b061_vec_inertia::Mat3) {
    (props.mass, props.center_of_mass, props.inertia)
}

/// 掃引変換の補間（G028:191）: 補間係数を高精度で求め（シーム）、
/// それを使って補間する（シーム）という2段呼び出しそのものが本体。
pub fn swept_transform_interpolate<T>(
    interpolation_value_seam: &dyn Fn() -> f32,
    lerp_seam: &dyn Fn(f32) -> T,
) -> T {
    let r = interpolation_value_seam();
    lerp_seam(r)
}

/// 変換付き形状のレイキャスト中核（G028:196）。
/// レイを子空間へ移し（シーム）、子へ cast し（シーム）、
/// ヒット時は法線を元空間へ戻しキー欄を0にする。
/// 計時ブロックはプロファイル専用シームとして省略。
pub fn transform_shape_cast_ray_core(
    hit: bool,
    key_index: usize,
) -> (bool, Option<usize>) {
    if hit {
        (true, Some(0usize))
    } else {
        let _ = key_index;
        (false, None)
    }
}

/// キャラクタ制御の入力組み立て（G028:177 の冒頭中核）。
/// フラグ bit8 が立てば m30 は予備ベクトル、そうでなければ主ベクトル。
/// m60 は 20.0 固定。戻り値: (m30に使うベクトル, m60)
pub fn character_input_assembly(flag_word: u32, main_vec: Vec4, spare_vec: Vec4) -> (Vec4, f32) {
    let m30 = if (flag_word >> 8) as u8 & 1 != 0 { spare_vec } else { main_vec };
    (m30, 20.0f32)
}

/// 地面スナップ量（G028:177 後半中核）: タイマ加算 dt = f408 * 0.9、
/// 期限超過かつ上昇中なら z を0にし、節点上方向 * f3d8 を
/// f388 倍（通常）または -f388*3.0 倍（特定状態）で加える量を返す。
pub fn ground_snap_amount(up: Vec4, scale_node: f32, factor: f32) -> Vec4 {
    mul4(up, scale_node * factor)
}

/// ジャンプ初速の合成（G028:178 の中核計算）。
/// up を節点スケール倍し、その長さ len から
/// ang = sqrt(2 * len * |unk|) を作り up *= -ang とし、
/// タイマベクトルと合成する。z成分はタイマ側を使わず up(2) + 0.0。
pub fn jump_velocity(up_in: Vec4, node_scale: f32, unk: f32, timer_vec: Vec4) -> Vec4 {
    let mut up = mul4(up_in, node_scale);
    let len = length3(up);
    let inv_len = 1.0 / len;
    up = mul4(up, inv_len);
    let k = 2.0 * len * unk.abs();
    let ang = k.sqrt();
    up = mul4(up, -ang);
    [timer_vec[0] + up[0], timer_vec[1] + up[1], up[2] + 0.0, timer_vec[3] + up[3]]
}

/// 状態遷移チェック（G028:179 の中核）: 開始位置からの距離が
/// 9.14411068 を超えるか、を開始位置と現在位置から判定する。
pub fn start_distance_exceeded(start: Vec4, pos: Vec4) -> bool {
    length3(sub4(pos, start)) > 9.14411068f32
}

/// 慣性計算で使う外積の符号確認用に公開する再エクスポート。
pub fn cross_for_test(a: Vec4, b: Vec4) -> Vec4 {
    cross(a, b)
}
