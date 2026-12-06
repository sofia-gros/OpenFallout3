//! B008 ドラフト: Havok アニメーション系 (スケルトンマッパ・
//! ラグドール実体と貫通検出・ラグドールユーティリティ) の関数群。

/// 4 成分ベクトル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector4Value {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

impl Vector4Value {
    /// 3 成分としての長さ。
    pub fn length3(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    /// 成分ごとの減算。
    pub fn sub(self, other: Vector4Value) -> Vector4Value {
        Vector4Value { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z, w: self.w - other.w }
    }
}

/// asin の入力クランプ。原典トレース: 絶対値が 1.0 以上なら元の符号に
/// 応じて ±1.5707963705062866 を返し、それ以外は asinf(元の値) を返す。
pub fn clamp_asin(angle: f32) -> f32 {
    let original = angle;
    let magnitude = angle.abs();
    if magnitude >= 1.0 {
        if original > 0.0 {
            1.570_796_370_506_286_6f32
        } else {
            -1.570_796_370_506_286_6f32
        }
    } else {
        original.asin()
    }
}

/// 骨 1 本分のマッピング情報 (名前と平行移動ロック)。
#[derive(Debug, Clone)]
pub struct BoneInfo {
    /// 骨名。
    pub name: String,
    /// 平行移動がロックされているか。
    pub lock_translation: bool,
}

/// スケルトンマッパの整合チェック。原典トレース: 単純マッピングを
/// 順に辿り、B 側の骨が平行移動ロックのとき A 側への変換の平行移動
/// 長さが 0.01 を超えたら警告 (継ぎ目) を出す。続いて B 側スケルトン
/// の骨を辿り、ロックされた骨が 1 本も無ければ警告を出す。
pub fn skeleton_mapper_check_alignment<Warn>(
    mappings: &[(usize, usize, Vector4Value)],
    bones_a: &[BoneInfo],
    bones_b: &[BoneInfo],
    mut warn: Warn,
) where
    Warn: FnMut(u32, String),
{
    for (bone_a, bone_b, translation) in mappings {
        let bone_b_info = &bones_b[*bone_b];
        if bone_b_info.lock_translation {
            let error = translation.length3();
            if error > 0.01 {
                warn(
                    0xabba_efbf,
                    format!(
                        "Bones A:{} and B:{} are not fully aligned (error :{}).",
                        bones_a[*bone_a].name, bone_b_info.name, error
                    ),
                );
            }
        }
    }
    let mut at_least_one = false;
    for bone in bones_b {
        if bone.lock_translation {
            at_least_one = true;
            break;
        }
    }
    if !at_least_one {
        warn(
            0xabba_77a5,
            "None of the bones in skeleton have translations locked - did you forget to lock translations ?. ".to_string(),
        );
    }
}

/// グローバル現在値の転送。原典トレース: グローバルの現在値 (継ぎ目)
/// を取得し、対象・キー・値とともに受信側 (継ぎ目) へ転送する。
/// 受信側は対象とその内部ポインタが有効なときだけ実処理を行う。
pub fn mapper_utils_forward_current_value(
    get_current_value: impl FnOnce() -> f32,
    forward: impl FnOnce(f32),
    _key: i32,
    _value: f32,
) {
    let current = get_current_value();
    forward(current);
}

/// 骨ペア情報。原典トレース: 2 組の骨索引・オフセット・回転・尺度・
/// 相対回転を保持する。
#[derive(Debug, Default)]
pub struct BonePairInfo {
    /// A 側の第 1 骨。
    pub bone_a0: i16,
    /// A 側の第 2 骨。
    pub bone_a1: i16,
    /// B 側の第 1 骨。
    pub bone_b0: i16,
    /// B 側の第 2 骨。
    pub bone_b1: i16,
    /// オフセット。
    pub offset: Vector4Value,
    /// 回転 (x, y, z, w)。
    pub rotation: [f32; 4],
    /// 尺度 (全成分同一)。
    pub scale: f32,
    /// 相対回転 (x, y, z, w)。
    pub relative_rotation: [f32; 4],
}

/// 骨ペア情報の構築。原典トレース: 索引を書き、オフセット計算
/// (継ぎ目、許容誤差 1e-5・重み 1.0) を呼び、両スケルトンの骨間
/// ベクトルと長さ (継ぎ目) を取得して単位化し、B から A への回転
/// (継ぎ目) を作り、尺度を A 側長さの逆数で全成分へ入れ、相対回転
/// (継ぎ目) を求める。
#[allow(clippy::too_many_arguments)]
pub fn build_bone_pair_info<Offset, BoneVector, Rotation, Relative>(
    bone_a0: i16,
    bone_a1: i16,
    bone_b0: i16,
    bone_b1: i16,
    compute_offset: Offset,
    bone_vector: BoneVector,
    rotation_between: Rotation,
    relative_rotation: Relative,
) -> BonePairInfo
where
    Offset: FnOnce(&mut Vector4Value, f32, f32),
    BoneVector: Fn(i16, i16) -> (f32, Vector4Value),
    Rotation: FnOnce(Vector4Value, Vector4Value) -> [f32; 4],
    Relative: FnOnce(i16, i16) -> [f32; 4],
{
    let mut info = BonePairInfo { bone_a0, bone_a1, bone_b0, bone_b1, ..Default::default() };
    compute_offset(&mut info.offset, 1.0e-5, 1.0);
    let (length_a, direction_a) = bone_vector(bone_a0, bone_a1);
    let (length_b, direction_b) = bone_vector(bone_b0, bone_b1);
    let _ = length_b;
    let direction_a = normalize3(direction_a);
    let direction_b = normalize3(direction_b);
    info.rotation = rotation_between(direction_b, direction_a);
    info.scale = 1.0 / length_a;
    info.relative_rotation = relative_rotation(bone_a1, bone_b1);
    info
}

/// 3 成分単位化。
fn normalize3(value: Vector4Value) -> Vector4Value {
    let length = value.length3();
    if length == 0.0 {
        return value;
    }
    let inverse = 1.0 / length;
    Vector4Value { x: value.x * inverse, y: value.y * inverse, z: value.z * inverse, w: value.w }
}

/// Havok 配列の最小モデル (データ・件数・容量状態)。
#[derive(Debug)]
pub struct HkArrayModel<T> {
    /// 要素。
    pub items: Vec<T>,
    /// 容量状態ワード (下位 30 ビットが容量、最上位ビットが自前確保印)。
    pub capacity_state: u32,
}

impl<T> Default for HkArrayModel<T> {
    fn default() -> Self {
        HkArrayModel { items: Vec::new(), capacity_state: 0x8000_0000 }
    }
}

impl<T: Clone> HkArrayModel<T> {
    /// 容量を確保する。原典トレース: 容量が件数未満なら、容量の 2 倍と
    /// 必要件数の大きい方へ広げる。
    pub fn reserve_for(&mut self, count: usize, fill: T) {
        let capacity = (self.capacity_state & 0x3fff_ffff) as usize;
        if capacity < count {
            let doubled = capacity * 2;
            let new_capacity = if count < doubled { doubled } else { count };
            self.capacity_state = (self.capacity_state & 0xc000_0000) | new_capacity as u32;
            self.items.resize(new_capacity, fill);
        }
    }
}

/// ラグドール実体の構築。原典トレース: 参照数を 1 にし、3 つの配列を
/// 初期化し、基底初期化 (継ぎ目) を行い、骨マップをスケルトンの骨数
/// へ広げて恒等写像 (0, 1, 2, ...) で埋める。
pub fn ragdoll_instance_construct(
    bone_count: usize,
    bone_map: &mut HkArrayModel<i32>,
    initialize_base: impl FnOnce(),
) -> i32 {
    let reference_count = 1;
    initialize_base();
    bone_map.reserve_for(bone_count, 0);
    bone_map.items.truncate(bone_count);
    for index in 0..bone_count {
        bone_map.items[index] = index as i32;
    }
    reference_count
}

/// ラグドール実体の複製構築の骨マップ写し。原典トレース: 容量が
/// 写し元の件数未満なら確保し直し、件数を写し、要素を順にコピーする。
pub fn ragdoll_instance_copy_bone_map(
    bone_map: &mut HkArrayModel<i32>,
    source: &[i32],
) {
    let capacity = (bone_map.capacity_state & 0x3fff_ffff) as usize;
    if capacity < source.len() {
        bone_map.capacity_state =
            (bone_map.capacity_state & 0x4000_0000) | source.len() as u32;
        bone_map.items.resize(source.len(), 0);
    }
    bone_map.items.truncate(source.len());
    bone_map.items.copy_from_slice(source);
}

/// 軸と四元数から直交基底を作る補助計算。原典トレース: 軸の最大成分に
/// 直交する単位ベクトルを選び、四元数で回転させて 2 倍し、軸との外積
/// で up を作って単位化し、基底 (x = axis × up, y = axis, z = up) の
/// x 成分を返す。完全な基底は呼び出し側の継ぎ目で使う。
pub fn axis_frame_x(axis: Vector4Value, rotation: [f32; 4]) -> Vector4Value {
    let mut side = [0.0f32; 3];
    let ax = axis.x.abs();
    let ay = axis.y.abs();
    let az = axis.z.abs();
    let major = if ax < ay {
        if ay < az { 2 } else { 1 }
    } else if ax < az {
        2
    } else {
        0
    };
    side[(major + 1) % 3] = 1.0;
    let (qx, qy, qz, qw) = (rotation[0], rotation[1], rotation[2], rotation[3]);
    let factor = qw * qw - 0.5;
    let dot = qx * side[0] + qy * side[1] + qz * side[2];
    let mut scaled = [
        side[0] * factor + dot * qx,
        side[1] * factor + dot * qy,
        side[2] * factor + dot * qz,
    ];
    let cross = [
        qy * side[2] - qz * side[1],
        qz * side[0] - qx * side[2],
        qx * side[1] - qy * side[0],
    ];
    for i in 0..3 {
        scaled[i] += qw * cross[i];
    }
    let doubled = [scaled[0] * 2.0, scaled[1] * 2.0, scaled[2] * 2.0];
    let mut up = Vector4Value {
        x: doubled[1] * axis.z - doubled[2] * axis.y,
        y: doubled[2] * axis.x - doubled[0] * axis.z,
        z: doubled[0] * axis.y - doubled[1] * axis.x,
        w: 0.0,
    };
    let length = up.x * up.x + up.y * up.y + up.z * up.z;
    let scale = if length != 0.0 { 1.0 / length.sqrt() } else { 0.0 };
    up.x *= scale;
    up.y *= scale;
    up.z *= scale;
    up.w = 0.0 * scale;
    Vector4Value {
        x: axis.y * up.z - axis.z * up.y,
        y: axis.z * up.x - axis.x * up.z,
        z: axis.x * up.y - axis.y * up.x,
        w: 0.0,
    }
}

/// ポーズ列への追加。原典トレース: 容量が尽きていれば広げ (継ぎ目)、
/// 末尾へポーズを写し、件数を 1 増やして追加位置 (旧件数) を返す。
pub fn pose_array_append<T: Clone>(
    items: &mut Vec<T>,
    capacity: usize,
    item: T,
    grow: impl FnOnce(&mut Vec<T>),
) -> usize {
    if items.len() == capacity {
        grow(items);
    }
    let position = items.len();
    items.push(item);
    position
}

/// 貫通検出の生成。原典トレース: 参照数を 1 にし、索引値配列を
/// 初期化し、説明文の件数を取得して、その件数へ配列を広げ、増えた
/// 分を 1 で埋め、フラグを false にする。
pub fn penetration_detector_construct(
    item_count: usize,
    indexed_values: &mut HkArrayModel<i32>,
) -> bool {
    indexed_values.reserve_for(item_count, 1);
    let old_count = indexed_values.items.len();
    if item_count > old_count {
        indexed_values.items.resize(item_count, 1);
        for value in indexed_values.items.iter_mut().skip(old_count) {
            *value = 1;
        }
    }
    indexed_values.items.truncate(item_count);
    false
}

/// 貫通ペアの探索。原典トレース: 出力件数を 0 にし、フラグが立って
/// いなければ、有効な索引ペアのボックスで全体境界を広げ、境界が
/// 有効ならシンクへ渡し (継ぎ目)、各ペアをテスト (継ぎ目) して
/// 当たったものを出力へ追加する。続いて索引値を全て 0 に戻し、
/// 出力が空ならフラグを立てて false、そうでなければ到達可能集合
/// (継ぎ目) で索引値を 1 / 2 に塗り分けて true を返す。
#[allow(clippy::too_many_arguments)]
pub fn penetration_find_pairs<Tester, Collect>(
    flag: &mut bool,
    indexed_values: &mut [i32],
    index_map: &[i16],
    item_count: i16,
    is_box_valid: impl Fn(i16) -> bool,
    box_point: impl Fn(i16) -> Vector4Value,
    mut tester: Tester,
    mut collect_reachable: Collect,
) -> Vec<(i16, i16)>
where
    Tester: FnMut(i16, i16) -> bool,
    Collect: FnMut(i16) -> Vec<i16>,
{
    let mut output: Vec<(i16, i16)> = Vec::new();
    if !*flag {
        let mut minimum = Vector4Value::default();
        let mut maximum = Vector4Value::default();
        let mut any = false;
        for i in 1..item_count {
            let index = index_map[i as usize];
            if indexed_values[index as usize] != 0 {
                let a = box_point(index);
                let b = box_point(i);
                if !any {
                    minimum = a;
                    maximum = a;
                    any = true;
                }
                include_point(&mut minimum, &mut maximum, a);
                include_point(&mut minimum, &mut maximum, b);
            }
        }
        let _ = (minimum, maximum);
        for i in 1..item_count {
            let index = index_map[i as usize];
            if indexed_values[index as usize] != 0 && is_box_valid(index) {
                if tester(index, i) {
                    output.push((index, i));
                }
            }
        }
    }
    for value in indexed_values.iter_mut() {
        *value = 0;
    }
    if output.is_empty() {
        *flag = true;
        return output;
    }
    for (point_a, _) in &output {
        let c = *point_a;
        if indexed_values[c as usize] != 2 {
            indexed_values[c as usize] = 1;
        }
        let list = collect_reachable(c);
        for p in list {
            if indexed_values[p as usize] != 2 {
                indexed_values[p as usize] = 2;
            }
        }
    }
    output
}

/// 点を境界へ取り込む。
fn include_point(minimum: &mut Vector4Value, maximum: &mut Vector4Value, point: Vector4Value) {
    minimum.x = minimum.x.min(point.x);
    minimum.y = minimum.y.min(point.y);
    minimum.z = minimum.z.min(point.z);
    maximum.x = maximum.x.max(point.x);
    maximum.y = maximum.y.max(point.y);
    maximum.z = maximum.z.max(point.z);
}

/// ラグドール制約の対応判定。原典トレース: 制約の種別 (継ぎ目) が
/// 0, 1, 2, 6, 7, 8 のいずれかなら true。それ以外で報告指定があれば
/// 警告 (継ぎ目) を出し、false を返す。
pub fn is_supported_ragdoll_constraint(
    constraint_type: i32,
    report_error: bool,
    report: impl FnOnce(u32, &str),
) -> bool {
    match constraint_type {
        0 | 1 | 2 | 6 | 7 | 8 => return true,
        _ => {}
    }
    if report_error {
        report(0xabba_bf3b, "Unsupported type of constraint in rag doll");
    }
    false
}

/// 制約データへのポインタ取得。原典トレース: 種別 0 はオフセット
/// 0x30、1, 2, 6, 7 は 0x90、8 は 0x20 の位置を返し、それ以外は
/// 警告 (継ぎ目) を出して 0 を返す。
pub fn ragdoll_constraint_data_offset(
    constraint_type: i32,
    report: impl FnOnce(u32, &str),
) -> Option<usize> {
    match constraint_type {
        0 => Some(0x30),
        1 | 2 | 6 | 7 => Some(0x90),
        8 => Some(0x20),
        _ => {
            report(0xabba_bf3b, "Unsupported type of constraint in rag doll.");
            None
        }
    }
}

/// ラグドール制約処理の連結判定。原典トレース: 3 つの判定 (継ぎ目)
/// を順に呼び、最初に真になった時点で 1 を返し、全て偽なら 0 を返す。
pub fn ragdoll_constraint_chain(
    first: impl FnOnce() -> bool,
    second: impl FnOnce() -> bool,
    third: impl FnOnce() -> bool,
) -> i32 {
    if first() {
        return 1;
    }
    if second() {
        return 1;
    }
    if third() {
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_asin_bounds() {
        // 独立リテラル: 1.0 以上は π/2、0.0 は 0。
        assert_eq!(clamp_asin(2.0), 1.570_796_370_506_286_6f32);
        assert_eq!(clamp_asin(-2.0), -1.570_796_370_506_286_6f32);
        assert_eq!(clamp_asin(0.0), 0.0);
    }

    #[test]
    fn supported_constraint_types() {
        // 独立リテラル: 種別 6 は対応、種別 4 は非対応。
        assert!(is_supported_ragdoll_constraint(6, false, |_, _| panic!("報告しない")));
        assert!(!is_supported_ragdoll_constraint(4, false, |_, _| panic!("報告しない")));
        assert_eq!(ragdoll_constraint_data_offset(8, |_, _| {}), Some(0x20));
        assert_eq!(ragdoll_constraint_data_offset(0, |_, _| {}), Some(0x30));
        assert_eq!(ragdoll_constraint_data_offset(3, |_, _| {}), None);
    }

    #[test]
    fn ragdoll_bone_map_identity() {
        // 独立リテラル: 骨数 3 なら骨マップは [0, 1, 2]。
        let mut map = HkArrayModel::default();
        ragdoll_instance_construct(3, &mut map, || {});
        assert_eq!(map.items, vec![0, 1, 2]);
    }

    #[test]
    fn penetration_detector_fills_ones() {
        // 独立リテラル: 件数 3 へ広げると全て 1 で埋まる。
        let mut values = HkArrayModel::default();
        let flag = penetration_detector_construct(3, &mut values);
        assert!(!flag);
        assert_eq!(values.items, vec![1, 1, 1]);
    }

    #[test]
    fn chain_short_circuits() {
        // 独立リテラル: 第 1 判定が真なら後続は呼ばれない。
        let result = ragdoll_constraint_chain(|| true, || panic!("呼ばれない"), || panic!("呼ばれない"));
        assert_eq!(result, 1);
        assert_eq!(ragdoll_constraint_chain(|| false, || false, || false), 0);
    }
}
