//! B008 ドラフト: 衝突判定系 (境界ボリューム読み書き・各種
//! インターセクタの評価と接触点計算) の関数群。
//!
//! 幾何の被呼び出し (線分距離・有向ボックス距離・点の単位化など) は
//! 継ぎ目として表し、本体側の計算トレース (条件・順序・定数) を写す。

/// 3 成分ベクトル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point3Value {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

impl Point3Value {
    /// 成分ごとの加算。
    pub fn add(self, other: Point3Value) -> Point3Value {
        Point3Value { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }
    /// 成分ごとの減算。
    pub fn sub(self, other: Point3Value) -> Point3Value {
        Point3Value { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
    /// スカラ倍。
    pub fn scale(self, factor: f32) -> Point3Value {
        Point3Value { x: self.x * factor, y: self.y * factor, z: self.z * factor }
    }
    /// 長さの 2 乗。
    pub fn sqr_length(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
    /// 単位化 (原典の単位化呼び出しと同じく、長さで割る)。
    pub fn unitize(self) -> Point3Value {
        let length = self.sqr_length().sqrt();
        if length == 0.0 {
            return self;
        }
        self.scale(1.0 / length)
    }
}

/// 線分 (始点と方向)。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SegmentValue {
    /// 始点。
    pub origin: Point3Value,
    /// 方向。
    pub direction: Point3Value,
}

impl SegmentValue {
    /// パラメータ位置の点 (始点 + 方向 × パラメータ)。
    pub fn point_at(self, parameter: f32) -> Point3Value {
        self.origin.add(self.direction.scale(parameter))
    }
}

/// 境界ボリューム生成の読み込み。原典トレース: ストリームから種別
/// (4 バイト) を読み、負なら 0 を返し、6 未満なら種別テーブルの関数へ
/// 委譲し、それ以外は 0 を返す。
pub fn bounding_volume_create_from_stream<Read, Dispatch>(
    read_type: Read,
    dispatch: Dispatch,
) -> u32
where
    Read: FnOnce(&mut i32),
    Dispatch: FnOnce(i32) -> u32,
{
    let mut volume_type = 0i32;
    read_type(&mut volume_type);
    if volume_type < 0 {
        return 0;
    }
    if volume_type < 6 {
        return dispatch(volume_type);
    }
    0
}

/// 色配列と追加ベクトルのストリーム保存 (2 変種共通の形)。
/// 原典トレース: 先頭色を保存し、続く 3 色を do-while で保存し、
/// 最後に 12 バイトの追加ベクトルを 1 要素として書き込み、書き込み
/// バイト数だけストリーム位置を進める。
pub fn color_set_save_binary<SaveColor, WriteVector>(
    mut save_color: SaveColor,
    write_vector: WriteVector,
) -> usize
where
    SaveColor: FnMut(usize),
    WriteVector: FnOnce() -> usize,
{
    save_color(0);
    let mut index = 1usize;
    let mut remaining = 3usize;
    loop {
        save_color(index);
        index += 1;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    write_vector()
}

/// カプセル対球インターセクタの評価。原典トレース: カプセル線分と
/// 球中心をそれぞれ速度 × 時刻で進め、中心から線分への距離 2 乗に
/// 係数を掛けて 1.0 を引いた値を返す。
pub fn capsule_sphere_evaluate<Distance>(
    capsule_segment: SegmentValue,
    sphere_center: Point3Value,
    capsule_velocity: Point3Value,
    sphere_velocity: Point3Value,
    time: f32,
    coefficient: f32,
    segment_parameter: &mut f32,
    distance_squared_to_segment: Distance,
) -> f32
where
    Distance: FnOnce(Point3Value, SegmentValue, &mut f32) -> f32,
{
    let mut segment = capsule_segment;
    segment.origin = segment.origin.add(capsule_velocity.scale(time));
    let center = sphere_center.add(sphere_velocity.scale(time));
    distance_squared_to_segment(center, segment, segment_parameter) * coefficient - 1.0
}

/// 接触形状の共通部分: 2 点間の法線と接触点を求める。
/// `request_type == 2` の場合は時刻で進めた点同士を使い、接触点は
/// カプセル点 + 法線 × カプセル半径。それ以外は中点を接触点とし、
/// 2 点が一致する場合は原典の既定法線を使う。
#[allow(clippy::too_many_arguments)]
pub fn contact_point_and_normal(
    capsule_point: Point3Value,
    sphere_point: Point3Value,
    velocity0: Point3Value,
    velocity1: Point3Value,
    time: f32,
    request_type: i32,
    capsule_radius: f32,
    default_normal: Point3Value,
    points_coincide: impl FnOnce(Point3Value, Point3Value) -> bool,
) -> (Point3Value, Point3Value) {
    let mut capsule_point = capsule_point;
    let mut sphere_point = sphere_point;
    if request_type == 2 {
        capsule_point = capsule_point.add(velocity0.scale(time));
        sphere_point = sphere_point.add(velocity1.scale(time));
        let normal = sphere_point.sub(capsule_point).unitize();
        let point = capsule_point.add(normal.scale(capsule_radius));
        (point, normal)
    } else {
        let point = capsule_point.add(sphere_point).scale(0.5);
        let normal = if points_coincide(capsule_point, sphere_point) {
            sphere_point.sub(capsule_point).unitize()
        } else {
            default_normal
        };
        (point, normal)
    }
}

/// カプセル対カプセルインターセクタの評価。原典トレース: 両線分を
/// それぞれのオフセット × 時刻で進め、線分間距離 (継ぎ目) に係数を
/// 掛けて 1.0 を引いた値を返す。
pub fn capsule_capsule_evaluate<Distance>(
    segment_a: SegmentValue,
    segment_b: SegmentValue,
    offset_a: Point3Value,
    offset_b: Point3Value,
    time: f32,
    coefficient: f32,
    parameter_a: &mut f32,
    parameter_b: &mut f32,
    segment_distance: Distance,
) -> f32
where
    Distance: FnOnce(SegmentValue, SegmentValue, &mut f32, &mut f32) -> f32,
{
    let mut a = segment_a;
    let mut b = segment_b;
    a.origin = a.origin.add(offset_a.scale(time));
    b.origin = b.origin.add(offset_b.scale(time));
    segment_distance(a, b, parameter_a, parameter_b) * coefficient - 1.0
}

/// カプセル対カプセルの接触点更新。原典トレース: 両線分のパラメータ
/// 点を求め、要求種別が 2 なら時刻オフセットを加えて法線と接触点を
/// 作り、それ以外は中点と (一致判定に応じた) 法線を作る。
#[allow(clippy::too_many_arguments)]
pub fn capsule_capsule_update_points(
    segment_a: SegmentValue,
    segment_b: SegmentValue,
    parameter_a: f32,
    parameter_b: f32,
    offset_a: Point3Value,
    offset_b: Point3Value,
    request_type: i32,
    time_factor: f32,
    radius_a: f32,
    default_normal: Point3Value,
    points_coincide: impl FnOnce(Point3Value, Point3Value) -> bool,
) -> (Point3Value, Point3Value) {
    let mut point_a = segment_a.point_at(parameter_a);
    let mut point_b = segment_b.point_at(parameter_b);
    if request_type == 2 {
        point_a = point_a.add(offset_a.scale(time_factor));
        point_b = point_b.add(offset_b.scale(time_factor));
        let normal = point_b.sub(point_a).unitize();
        let point = point_a.add(normal.scale(radius_a));
        (point, normal)
    } else {
        let point = point_b.add(point_a).scale(0.5);
        let normal = if points_coincide(point_b, point_a) {
            point_b.sub(point_a).unitize()
        } else {
            default_normal
        };
        (point, normal)
    }
}

/// ボックス対カプセルの評価。原典トレース: 両オフセットを係数で
/// 進めたボックスとカプセルデータの写しを作り、距離関数 (継ぎ目) の
/// 結果に係数を掛けて 1.0 を引いた値を返す。
pub fn box_capsule_evaluate<Distance>(
    box_min: Point3Value,
    capsule_origin: Point3Value,
    offset_a: Point3Value,
    offset_b: Point3Value,
    factor: f32,
    coefficient: f32,
    distance: Distance,
) -> f32
where
    Distance: FnOnce(Point3Value, Point3Value) -> f32,
{
    let capsule = capsule_origin.add(offset_a.scale(factor));
    let bounds = box_min.add(offset_b.scale(factor));
    distance(bounds, capsule) * coefficient - 1.0
}

/// ボックス対球の蓄積と評価。原典トレース: 2 つの入力ベクトルを係数
/// 倍して蓄積ブロックと対象ベクトルへ順に加え、有向ボックスへの距離
/// (継ぎ目) に係数を掛けて 1.0 を引いた値を返す。
pub fn box_sphere_accumulate_and_evaluate<Distance>(
    input_a: [f32; 3],
    input_b: [f32; 3],
    factor: f32,
    accumulated: &mut [f32; 3],
    target: &mut [f32; 3],
    coefficient: f32,
    distance: Distance,
) -> f32
where
    Distance: FnOnce(&[f32; 3], &[f32; 3]) -> f32,
{
    let mut sum = [input_a[0] * factor, input_a[1] * factor, input_a[2] * factor];
    accumulated[0] += sum[0];
    accumulated[1] += sum[1];
    accumulated[2] += sum[2];
    sum = [input_b[0] * factor, input_b[1] * factor, input_b[2] * factor];
    sum[0] += target[0];
    sum[1] += target[1];
    sum[2] += target[2];
    *target = sum;
    distance(&sum, accumulated) * coefficient - 1.0
}

/// ボックス対球の接触点設定。原典トレース: 要求種別が 2 なら拡大した
/// 開始点からボックス中心へ軸オフセットを加えた位置と、球中心へ
/// 進めた方向を作る。それ以外は開始・終了の長さ 2 乗の差で分岐し、
/// 差が -1e-05 未満なら球から設定し、1e-05 超ならボックス中心側、
/// 間なら両中心の平均を使う。方向は球中心 - 位置を単位化したもの。
#[allow(clippy::too_many_arguments)]
pub fn box_sphere_set_contact(
    request_type: i32,
    start: Point3Value,
    end: Point3Value,
    scale: f32,
    box_center: Point3Value,
    box_axes: [Point3Value; 3],
    box_offsets: [f32; 3],
    sphere_center: Point3Value,
    set_from_sphere: impl FnOnce(Point3Value),
) -> Option<(Point3Value, Point3Value)> {
    if request_type == 2 {
        let scaled_start = start.scale(scale);
        let mut position = box_center.add(scaled_start);
        for i in 0..3 {
            position = position.add(box_axes[i].scale(box_offsets[i]));
        }
        let direction = sphere_center.add(end.scale(scale)).sub(position).unitize();
        return Some((position, direction));
    }
    let end_sqr = end.sqr_length();
    let start_sqr = start.sqr_length();
    let difference = end_sqr - start_sqr;
    if difference < -1.0e-5 {
        set_from_sphere(start);
        return None;
    }
    let position = if difference > 1.0e-5 {
        let mut position = box_center;
        for i in 0..3 {
            position = position.add(box_axes[i].scale(box_offsets[i]));
        }
        position
    } else {
        sphere_center.add(box_center).scale(0.5)
    };
    let direction = sphere_center.sub(position).unitize();
    Some((position, direction))
}

/// カプセル対三角形の接触点更新。原典トレース: 接触点は基準点に 2 本の
/// 方向 × 係数を加えたもの、法線側の点は基準方向 (継ぎ目で評価) の
/// 符号反転。モードが 2 のときだけ入力方向 × 係数をさらに加える。
pub fn capsule_triangle_update_point<Evaluate>(
    base: Point3Value,
    direction_a: Point3Value,
    direction_b: Point3Value,
    factor_a: f32,
    factor_b: f32,
    mode: i32,
    input: Point3Value,
    input_factor: f32,
    evaluate_normal: Evaluate,
) -> (Point3Value, Point3Value)
where
    Evaluate: FnOnce(&mut Point3Value) -> Point3Value,
{
    let mut point = base.add(direction_a.scale(factor_a)).add(direction_b.scale(factor_b));
    let mut scratch = Point3Value::default();
    let evaluated = evaluate_normal(&mut scratch);
    let normal_point = evaluated.scale(-1.0);
    if mode == 2 {
        point = point.add(input.scale(input_factor));
    }
    (point, normal_point)
}

/// 三角形ペア評価 (カプセル対三角形のもう 1 行)。原典トレース:
/// 両形状の点列先頭へそれぞれのオフセット × 係数を加え、距離関数
/// (継ぎ目) の結果に係数を掛けて 1.0 を引いた値を返す。
pub fn triangle_pair_evaluate<Distance>(
    points_a: [Point3Value; 3],
    points_b: [Point3Value; 3],
    offset_a: Point3Value,
    offset_b: Point3Value,
    factor: f32,
    coefficient: f32,
    distance: Distance,
) -> f32
where
    Distance: FnOnce([Point3Value; 3], [Point3Value; 3]) -> f32,
{
    let mut a = points_a;
    let mut b = points_b;
    a[0] = a[0].add(offset_a.scale(factor));
    b[0] = b[0].add(offset_b.scale(factor));
    distance(a, b) * coefficient - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounding_volume_dispatch_bounds() {
        // 独立リテラル: 種別 -1 → 0、種別 3 → 委譲、種別 6 → 0。
        assert_eq!(bounding_volume_create_from_stream(|v| *v = -1, |_| 99), 0);
        assert_eq!(bounding_volume_create_from_stream(|v| *v = 3, |t| (t as u32) * 10), 30);
        assert_eq!(bounding_volume_create_from_stream(|v| *v = 6, |_| 99), 0);
    }

    #[test]
    fn color_set_save_order() {
        // 独立リテラル: 保存順は 0,1,2,3 の 4 色。
        let mut order = Vec::new();
        let written = color_set_save_binary(|i| order.push(i), || 12);
        assert_eq!(order, vec![0, 1, 2, 3]);
        assert_eq!(written, 12);
    }

    #[test]
    fn capsule_sphere_evaluate_formula() {
        // 独立リテラル: 距離 2 乗 4.0、係数 0.25 → 4*0.25-1 = 0。
        let segment = SegmentValue { origin: Point3Value::default(), direction: Point3Value { x: 1.0, y: 0.0, z: 0.0 } };
        let mut parameter = 0.0f32;
        let value = capsule_sphere_evaluate(
            segment, Point3Value::default(),
            Point3Value::default(), Point3Value::default(),
            0.5, 0.25, &mut parameter, |_, _, _| 4.0,
        );
        assert_eq!(value, 0.0);
    }

    #[test]
    fn box_sphere_accumulate_formula() {
        // 独立リテラル: 距離 2.0、係数 3.0 → 2*3-1 = 5。
        let mut accumulated = [1.0f32, 0.0, 0.0];
        let mut target = [0.0f32; 3];
        let value = box_sphere_accumulate_and_evaluate(
            [2.0, 0.0, 0.0], [1.0, 0.0, 0.0], 0.5,
            &mut accumulated, &mut target, 3.0, |_, _| 2.0,
        );
        assert_eq!(value, 5.0);
        assert_eq!(accumulated, [2.0, 0.0, 0.0]);
        assert_eq!(target, [0.5, 0.0, 0.0]);
    }

    #[test]
    fn contact_midpoint_branch() {
        // 独立リテラル: 種別 2 以外では中点 (1,0,0) が接触点。
        let (point, _) = contact_point_and_normal(
            Point3Value { x: 0.0, y: 0.0, z: 0.0 },
            Point3Value { x: 2.0, y: 0.0, z: 0.0 },
            Point3Value::default(), Point3Value::default(),
            0.0, 0, 1.0, Point3Value { x: 0.0, y: 1.0, z: 0.0 },
            |_, _| false,
        );
        assert_eq!(point, Point3Value { x: 1.0, y: 0.0, z: 0.0 });
    }
}
