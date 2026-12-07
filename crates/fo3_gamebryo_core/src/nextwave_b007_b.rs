//! B007 ドラフト (その2): 物理ヘルパー・分離速度・凸包・フラグ操作など。
//!
//! 計算トレースをモデル化した値の上で再現する。未モデル化の呼び出し先は
//! 継ぎ目として宣言する。

/// 4 成分ベクトル (物理計算用)。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec4f {
    /// X 成分。
    pub x: f32,
    /// Y 成分。
    pub y: f32,
    /// Z 成分。
    pub z: f32,
    /// W 成分。
    pub w: f32,
}

impl Vec4f {
    /// 成分を指定して作る。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    /// 差 (self - other)。
    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z, self.w - other.w)
    }
    /// 外積 (XYZ)。
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
            0.0,
        )
    }
    /// 3 成分内積。
    pub fn dot3(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    /// 線形補間。
    pub fn interpolate(self, other: Self, t: f32) -> Self {
        Self::new(
            self.x + (other.x - self.x) * t,
            self.y + (other.y - self.y) * t,
            self.z + (other.z - self.z) * t,
            self.w + (other.w - self.w) * t,
        )
    }
}

/// カプセル同士の衝突ペア判定に使う入力。
pub struct CapsulePairInput {
    /// 形状 A のワールド端点 2 点。
    pub world_a: [Vec4f; 2],
    /// 形状 B のワールド端点 2 点。
    pub world_b: [Vec4f; 2],
    /// 半径 A。
    pub radius_a: f32,
    /// 半径 B。
    pub radius_b: f32,
    /// 線分同士の最近接計算の結果 (二乗距離)。継ぎ目。
    pub segment_dist_sq: f32,
}

/// カプセル同士の判定。
///
/// トレース: 方向ベクトルを端点差から作り、線分最近接を求め、
/// 二乗距離が半径合計の二乗未満ならペアを追加する。
/// モニタ記録の開始/終了イベントは呼び出し順どおりに発行する。
pub fn capsule_capsule_pair(
    input: &CapsulePairInput,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("monitor_begin");
    let _dir_a = input.world_a[1].sub(input.world_a[0]);
    let _dir_b = input.world_b[1].sub(input.world_b[0]);
    let radius = input.radius_a + input.radius_b;
    let hit = input.segment_dist_sq < radius * radius;
    if hit {
        events.push("add_pair");
    }
    events.push("monitor_end");
    hit
}

/// 高さフィールドへの球衝突。
///
/// トレース: ループ変数 i は末尾から数えるが、球ポインタと出力
/// インデックス j は前方へ進む (sphere++, j++) ため、球は先頭から
/// 順に消費され、出力も前方順に書かれる。出力の初期値は
/// (0, 1, 0, 最大距離)。整数座標が解像度-1 以上ならその球は飛ばす。
/// 投影方式でなければ距離は (位置 Y - 高さ) * 逆スケール - 半径、
/// 投影方式なら法線との射影から求める。最後に出力 W へ距離を書く。
pub struct HeightFieldSphere {
    /// 球の位置 (W は半径)。
    pub pos: Vec4f,
    /// 整数化した X 座標。
    pub cell_x: i32,
    /// 整数化した Z 座標。
    pub cell_z: i32,
    /// 小数部 X。
    pub sub_x: f32,
    /// 小数部 Z。
    pub sub_z: f32,
}

/// 球 1 個の処理結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightFieldHit {
    /// 法線 (スケール適用・正規化済みを継ぎ目から受ける)。
    pub normal: Vec4f,
    /// 距離。
    pub distance: f32,
}

/// 高さフィールド球衝突の本体。
///
/// `sample` 継ぎ目は (セル X, セル Z, 小数部 X, 小数部 Z) から
/// (法線, 高さ, 頂点 X, 頂点高さ) を返す。
#[allow(clippy::too_many_arguments)]
pub fn heightfield_collide_spheres(
    spheres: &[HeightFieldSphere],
    x_res: i32,
    z_res: i32,
    max_distance: f32,
    use_projection: bool,
    int_to_float_y: f32,
    mut sample: impl FnMut(i32, i32, f32, f32) -> HeightFieldHit,
) -> Vec<Option<Vec4f>> {
    let mut outputs: Vec<Option<Vec4f>> = vec![None; spheres.len()];
    // トレースのループは i を末尾側から数えるが、球と出力は前方順。
    for (j, sphere) in spheres.iter().enumerate() {
        let mut output = Vec4f::new(0.0, 1.0, 0.0, max_distance);
        if sphere.cell_x < x_res - 1 && sphere.cell_z < z_res - 1 {
            let hit = sample(sphere.cell_x, sphere.cell_z, sphere.sub_x, sphere.sub_z);
            output = hit.normal;
            let dist = if !use_projection {
                (sphere.pos.y - hit.distance) * int_to_float_y - sphere.pos.w
            } else {
                hit.distance - sphere.pos.w
            };
            output.w = dist;
            outputs[j] = Some(output);
        }
    }
    outputs
}

/// クラス集合のレイアウト走査。
///
/// トレース: イテレータが有効な間、値を取り出してレイアウト処理へ
/// 渡し、次へ進める。
pub fn layout_class_set(
    classes: &[u32],
    mut process: impl FnMut(u32),
) {
    let mut iter = classes.iter();
    while let Some(&klass) = iter.next() {
        process(klass);
        let _next = iter.clone();
    }
}

/// 凸包の面テスト。
///
/// トレース: i = 0..3 について索引表 a[i], b[i] を引き、両方の符号付き
/// 距離が 0 以上なら辺ベクトルと法線候補の内積 da, db, na, nb を計算し、
/// s = da*nb - db*na が負なら b 側、正でなければ a 側の距離を番兵値で
/// 上書きする。最後に距離配列の先頭 3 件 (索引 0, 1, 2) だけを見て、
/// 正である最初の番号を返し、無ければ -1 (第 4 件は走査対象外)。
pub fn convex_face_test(
    vertices: &[Vec4f; 4],
    point: Vec4f,
    distances: &mut [f32; 4],
    index_a: [usize; 3],
    index_b: [usize; 3],
    sentinel: f32,
) -> i32 {
    for i in 0..3 {
        let a = index_a[i];
        let b = index_b[i];
        if distances[a] >= 0.0 && distances[b] >= 0.0 {
            let ea = vertices[a].sub(vertices[i]);
            let eb = vertices[b].sub(vertices[i]);
            let d = point.sub(vertices[i]);
            let n = vertices[3].sub(vertices[i]);
            let da = d.dot3(ea);
            let db = d.dot3(eb);
            let na = n.dot3(ea);
            let nb = n.dot3(eb);
            let s = da * nb - db * na;
            if s < 0.0 {
                distances[b] = sentinel;
            } else {
                distances[a] = sentinel;
            }
        }
    }
    for idx in 0..3 {
        if distances[idx] > 0.0 {
            return idx as i32;
        }
    }
    -1
}

/// 分離速度の計算。
///
/// トレース: 相対速度は線形項の符号反転から始める。A 側について
/// 補間値で重心を求め、分離点との差と角変位の外積を加える。
/// B 側も同様だが外積は引く。最後に分離法線との内積を返す。
#[allow(clippy::too_many_arguments)]
pub fn separating_velocity(
    linear_info: Vec4f,
    point: Vec4f,
    normal: Vec4f,
    interp_a: f32,
    center_a0: Vec4f,
    center_a1: Vec4f,
    delta_angle_a: Vec4f,
    interp_b: f32,
    center_b0: Vec4f,
    center_b1: Vec4f,
    delta_angle_b: Vec4f,
) -> f32 {
    let mut rel_vel = Vec4f::new(-linear_info.x, -linear_info.y, -linear_info.z, -linear_info.w);
    let center_a = center_a0.interpolate(center_a1, interp_a);
    let rel_pos_a = point.sub(center_a);
    let arm_a = delta_angle_a.cross(rel_pos_a);
    rel_vel = Vec4f::new(rel_vel.x + arm_a.x, rel_vel.y + arm_a.y, rel_vel.z + arm_a.z, rel_vel.w + arm_a.w);
    let center_b = center_b0.interpolate(center_b1, interp_b);
    let rel_pos_b = point.sub(center_b);
    let arm_b = delta_angle_b.cross(rel_pos_b);
    rel_vel = Vec4f::new(rel_vel.x - arm_b.x, rel_vel.y - arm_b.y, rel_vel.z - arm_b.z, rel_vel.w - arm_b.w);
    rel_vel.dot3(normal)
}

/// 凸包の支持点から平面群を構築する際の方向表 (13 方向)。
pub const HULL_DIRECTIONS: [[f32; 3]; 13] = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 1.0, 1.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 0.0],
    [0.0, 1.0, -1.0],
    [1.0, 0.0, -1.0],
    [1.0, -1.0, 0.0],
    [1.0, 1.0, 1.0],
    [1.0, 1.0, -1.0],
    [1.0, -1.0, -1.0],
    [1.0, -1.0, 1.0],
];

/// 方向ごとの支持点と平面の組を作る。
///
/// トレース: 各方向について正規化した法線で支持点を求めて点列へ追加し、
/// 平面 (法線, -内積) を追加する。続いて方向そのものを符号反転した
/// 法線 (w は元の方向の w = 0 を反転した値) でも同じ。
pub fn build_hull_planes(
    mut support: impl FnMut(Vec4f) -> Vec4f,
) -> (Vec<Vec4f>, Vec<Vec4f>) {
    let mut points = Vec::new();
    let mut planes = Vec::new();
    for dir in HULL_DIRECTIONS {
        let raw = Vec4f::new(dir[0], dir[1], dir[2], 0.0);
        let len = (raw.x * raw.x + raw.y * raw.y + raw.z * raw.z).sqrt();
        let mut normal = Vec4f::new(raw.x / len, raw.y / len, raw.z / len, 0.0);
        let point = support(normal);
        points.push(point);
        // 反転側の w は平面の w ではなく、元の方向の w (= 0) の反転。
        let direction_w = normal.w;
        normal.w = -(normal.x * point.x + point.y * normal.y + point.z * normal.z);
        planes.push(normal);
        let mut flipped = Vec4f::new(-normal.x, -normal.y, -normal.z, -direction_w);
        let point2 = support(flipped);
        points.push(point2);
        let d = flipped.dot3(point2);
        flipped.w = -d;
        planes.push(flipped);
    }
    (points, planes)
}

/// AABB の 6 平面を平面列へ追加する。
///
/// トレース: 現在のサイズ + 6 を新しいサイズとし、末尾 6 件に
/// 最大側 3 平面 (法線 +軸, 定数 -最大) と最小側 3 平面
/// (法線 -軸, 定数 +最小) を順に書く。
pub fn append_aabb_planes(
    planes: &mut Vec<Vec4f>,
    minimum: Vec4f,
    maximum: Vec4f,
) {
    let count = planes.len() + 6;
    planes.resize(count, Vec4f::default());
    planes[count - 6] = Vec4f::new(1.0, 0.0, 0.0, -maximum.x);
    planes[count - 5] = Vec4f::new(0.0, 1.0, 0.0, -maximum.y);
    planes[count - 4] = Vec4f::new(0.0, 0.0, 1.0, -maximum.z);
    planes[count - 3] = Vec4f::new(-1.0, 0.0, 0.0, minimum.x);
    planes[count - 2] = Vec4f::new(0.0, -1.0, 0.0, minimum.y);
    planes[count - 1] = Vec4f::new(0.0, 0.0, -1.0, minimum.z);
}

/// 共有フラグセルのビット 0 をクリアする。
pub fn clear_flag_bit0(flags: &mut u32) {
    *flags &= !1u32;
}

/// 共有フラグセルのビット 1 をクリアする。
pub fn clear_flag_bit1(flags: &mut u32) {
    *flags &= !2u32;
}

/// 形状ディスパッチのオペランドとなる形状モデル: フラグと
/// データフィールドを持つ (原典の形状レイアウトではフラグは
/// オフセット 0x0B のバイト、データは後続の int フィールド)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DispatchShape {
    /// フラグ (ビット 0x20 が広い経路のゲート)
    pub flags: u32,
    /// データフィールド (狭い経路ではこの値が先頭オペランドになる)
    pub data: i32,
}

/// 形状ディスパッチ: 形状のフラグ 0x20 が立っていれば広いシームを
/// (agent, shape, input, output, collector) の順で 1 回だけ呼んで
/// 即復帰する。立っていなければ狭いシームを
/// (shape.data, collector, input, output) の順で 1 回だけ呼ぶ
/// (データは形状から導出し、残りのオペランドは並べ替える)。
pub fn dispatch_shape<Wide, Narrow>(
    agent: u32,
    shape: DispatchShape,
    input: u32,
    output: u32,
    collector: u32,
    wide: &mut Wide,
    narrow: &mut Narrow,
) where
    Wide: FnMut(u32, DispatchShape, u32, u32, u32),
    Narrow: FnMut(i32, u32, u32, u32),
{
    if shape.flags & 0x20 != 0 {
        wide(agent, shape, input, output, collector);
        return;
    }
    narrow(shape.data, collector, input, output);
}

#[cfg(test)]
mod dispatch_tests {
    use super::*;

    #[test]
    fn wide_path_carries_all_five_operands_in_order() {
        let shape = DispatchShape { flags: 0x20, data: 77 };
        let mut wide_calls: Vec<(u32, DispatchShape, u32, u32, u32)> = Vec::new();
        let mut narrow_calls: Vec<(i32, u32, u32, u32)> = Vec::new();
        dispatch_shape(
            11,
            shape,
            22,
            33,
            44,
            &mut |a, s, i, o, c| wide_calls.push((a, s, i, o, c)),
            &mut |d, c, i, o| narrow_calls.push((d, c, i, o)),
        );
        assert_eq!(wide_calls, vec![(11, shape, 22, 33, 44)]);
        assert!(narrow_calls.is_empty());
    }

    #[test]
    fn narrow_path_carries_data_then_permuted_operands() {
        // 0x20 以外のビットが立っていてもゲートは開かない。
        let shape = DispatchShape { flags: 0xdf, data: 77 };
        let mut wide_calls: Vec<(u32, DispatchShape, u32, u32, u32)> = Vec::new();
        let mut narrow_calls: Vec<(i32, u32, u32, u32)> = Vec::new();
        dispatch_shape(
            11,
            shape,
            22,
            33,
            44,
            &mut |a, s, i, o, c| wide_calls.push((a, s, i, o, c)),
            &mut |d, c, i, o| narrow_calls.push((d, c, i, o)),
        );
        assert!(wide_calls.is_empty());
        assert_eq!(narrow_calls, vec![(77, 44, 22, 33)]);
    }
}
