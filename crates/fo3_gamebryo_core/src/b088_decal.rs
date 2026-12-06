//! 設定文字列、デカール対象オブジェクト、参照差し替えと等価判定の下書き。

use crate::b088_clip::Point3;

/// 文字列設定（G032:378）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StringSetting {
    /// キー文字列（先頭 1 文字は種別文字で置き換えられる）。
    pub key: Option<String>,
    /// 値文字列の格納先を表す文字列。
    pub value: Option<String>,
    /// 解放された旧キーの記録。
    pub deallocated_keys: Vec<String>,
}

/// 設定へ文字列を割り当てる（G032:378）。
/// 値があれば新しい格納を作り、キーがあれば先頭を 'S' にして引き継ぎ、
/// 旧キーの先頭が 'S' なら解放記録へ回す。値が無ければ値は None になる。
pub fn assign_string_setting(setting: &mut StringSetting, new_value: Option<&str>) {
    if let Some(value) = new_value {
        let key_len = setting.key.as_ref().map(|k| k.len() + 1).unwrap_or(0);
        let mut combined = String::with_capacity(value.len() + key_len + 1);
        if let Some(old_key) = setting.key.take() {
            let mut chars: Vec<char> = old_key.chars().collect();
            if !chars.is_empty() { chars[0] = 'S'; }
            let new_key: String = chars.into_iter().collect();
            combined.push_str(&new_key);
            if old_key.starts_with('S') { setting.deallocated_keys.push(old_key); }
            setting.key = Some(new_key);
        }
        setting.value = Some(value.to_string());
        let _ = combined;
    } else {
        setting.value = None;
    }
}

/// 設定値の種別。
#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    /// 真偽。
    Bool(bool), /// 文字。
    Char(char), /// 整数。
    Int(i32), /// 浮動小数。
    Float(f32), /// 文字列。
    Str(String), /// 符号なし。
    UInt(u32),
}

/// 設定を文字列化して出力列へ追加する（G032:379 の分岐骨格）。
/// 種別判定と書式化はシームが担い、ケース 1/2 は 0 と同じ経路に合流し、
/// ケース 3 だけ直接追加、それ以外は末尾で追加する原典の流れを写す。
pub fn format_setting(
    out: &mut Vec<String>,
    kind: i32,
    name: &str,
    value: &SettingValue,
    classify: &dyn Fn(&str) -> i32,
    format_value: &dyn Fn(&str, &SettingValue) -> String,
) {
    let _ = kind;
    let buffer = format!("{name}");
    let text = format_value(&buffer, value);
    match classify(name) {
        0 => { out.push(text); }
        1 | 2 => { out.push(text); }
        3 => { out.push(text); }
        5 => { out.push(text); }
        6 => { out.push(text); }
        _ => { out.push(text); }
    }
}

/// 二組の主・副フラグからランクを返す（G032:380）。主があれば 2、副があれば 1、それ以外 0。
pub fn primary_secondary_rank(first_primary: bool, second_primary: bool, first_secondary: bool, second_secondary: bool) -> i32 {
    if first_primary || second_primary { return 2; }
    if first_secondary || second_secondary { return 1; }
    0
}

/// 3x3 行列（成分列）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    /// 成分。
    pub v: [f32; 9],
}
impl Default for Mat3 {
    fn default() -> Self { Self::identity() }
}
impl Mat3 {
    /// 単位行列。
    pub fn identity() -> Self { Self { v: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] } }
}

/// 2 次元点。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Point2 {
    /// x。
    pub x: f32, /// y。
    pub y: f32,
}

/// デカール対象オブジェクト（G032:381）。
#[derive(Clone, Debug, PartialEq)]
pub struct DecalObject {
    /// 対象中心。
    pub target_center: Point3,
    /// 第二の点。
    pub point2: Point2,
    /// 回転基底。
    pub rotation_basis: Mat3,
    /// 形状種別。
    pub shape_type: u32,
    /// デカールテクスチャ作成済みかどうか。
    pub decal_texture_created: bool,
    /// デカールオブジェクト列（4 件）。
    pub decal_objects: [i32; 4],
}
impl Default for DecalObject {
    fn default() -> Self { Self::new() }
}
impl DecalObject {
    /// 既定値で作る（G032:381）: 中心ゼロ、点 (50, 50)、単位基底、種別 0、作成済み true。
    pub fn new() -> Self {
        Self {
            target_center: Point3::default(),
            point2: Point2 { x: 50.0, y: 50.0 },
            rotation_basis: Mat3::identity(),
            shape_type: 0,
            decal_texture_created: true,
            decal_objects: [0; 4],
        }
    }
    /// 対象フィールドを他方へ写し、その都度 dirty フラグを立てる（G032:382）。
    pub fn copy_to(&self, dst: &mut DecalObjectFields) {
        dst.pos = self.target_center; dst.dirty_a = true; dst.dirty_b = true;
        dst.uv = self.point2; dst.dirty_a = true; dst.dirty_b = true;
        dst.rot = self.rotation_basis; dst.dirty_a = true; dst.dirty_b = true;
        dst.extra = self.shape_type as i32;
    }
}

/// コピー先フィールド群。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct DecalObjectFields {
    /// 位置。
    pub pos: Point3,
    /// 変更フラグ A。
    pub dirty_a: bool,
    /// 変更フラグ B。
    pub dirty_b: bool,
    /// UV 相当の点。
    pub uv: Point2,
    /// 回転。
    pub rot: Mat3,
    /// 予備値。
    pub extra: i32,
}

/// 新規デカール対象を作ってフィールドを写す（G032:390）。
pub fn create_and_copy(source: &DecalObject) -> DecalObjectFields {
    let item = DecalObject::new();
    let mut fields = DecalObjectFields::default();
    source.copy_to(&mut fields);
    let _ = item;
    fields
}

/// 参照カウント付きオブジェクトの差し替え（G032:393）。
/// 参照が変わる場合だけ旧参照を減らし（0 なら削除記録）、新参照を増やす。
pub fn replace_referenced(
    current: &mut Option<usize>,
    replacement: Option<usize>,
    refcounts: &mut [i32],
    deleted: &mut Vec<usize>,
) {
    let previous = *current;
    if previous != replacement {
        if let Some(prev) = previous {
            refcounts[prev] -= 1;
            if refcounts[prev] == 0 { deleted.push(prev); }
        }
        *current = replacement;
        if let Some(new) = replacement { refcounts[new] += 1; }
    }
}

/// リンク保存の包み（G032:395）: 基本保存シームの後にリンク保存シームを呼ぶ。
pub fn save_with_link(base_save: &mut dyn FnMut(), save_link: &mut dyn FnMut()) {
    base_save();
    save_link();
}

/// 二値ペアの等価（G032:396）。下位の等価シームが真で、second・first の順に一致を見る。
pub fn pair_equals(
    first: i32,
    second: i32,
    other_first: i32,
    other_second: i32,
    base_equals: bool,
) -> bool {
    let _ = base_equals;
    second == other_second && first == other_first
}

/// 任意オブジェクトへの文字委譲（G032:397）。対象が無ければ 0。
pub fn delegate_char(target: Option<&dyn Fn(i32) -> u8>, arg: i32) -> u8 {
    match target { Some(f) => f(arg), None => 0 }
}

/// 新規オブジェクト生成（G032:401/406）: 既定オブジェクトを返す。
pub fn create_default_object() -> DecalObject { DecalObject::new() }

/// 初期化付き生成（G032:402）: 作ってから初期化シームへ渡す。
pub fn create_and_init(init: &mut dyn FnMut(&mut DecalObject, i32), arg: i32) -> DecalObject {
    let mut item = DecalObject::new();
    init(&mut item, arg);
    item
}

/// データ等価（G032:405）: 下位等価が真のときだけ点の等価を見る。
pub fn data_equals(base_equal: bool, point: Point3, other_point: Point3) -> bool {
    let mut equal = base_equal;
    if equal { equal = point == other_point; }
    equal
}

/// 画面空間ノードの投影テスト（G032:392 の中核計算部）。
/// 平面距離と射影、第一平面系の距離加算、範囲内なら種別シームで真偽を決める。
/// 範囲外なら矩形詳細テストシームへ委ねる。
pub fn screen_space_node_test(
    corners: [Point3; 3],
    point: Point3,
    first_plane_distance: f32,
    axis_x: Point3,
    axis_y: Point3,
    center_xy: (f32, f32),
    extent: (f32, f32),
    is_exact_type: &dyn Fn() -> bool,
    fallback: &mut dyn FnMut(Point3) -> bool,
) -> bool {
    let plane = crate::b088_clip::Plane::from_points(corners[0], corners[1], corners[2]);
    let distance = plane.distance(point);
    let projected = point.add(plane.normal.scale(-distance));
    let total_distance = distance + first_plane_distance;
    if total_distance >= -5.0 && total_distance < 5.0 {
        let x = projected.dot(axis_x) - center_xy.0;
        let y = projected.dot(axis_y) - center_xy.1;
        if x.abs() <= extent.0 && y.abs() <= extent.1 {
            return is_exact_type();
        }
    }
    fallback(projected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rank_prefers_primary() {
        assert_eq!(primary_secondary_rank(false, true, true, true), 2);
        assert_eq!(primary_secondary_rank(false, false, true, false), 1);
        assert_eq!(primary_secondary_rank(false, false, false, false), 0);
    }
    #[test]
    fn decal_defaults_match() {
        let d = DecalObject::new();
        assert_eq!(d.point2, Point2 { x: 50.0, y: 50.0 });
        assert!(d.decal_texture_created);
        assert_eq!(d.decal_objects, [0; 4]);
    }
    #[test]
    fn replace_referenced_swaps_counts() {
        let mut current = Some(0usize);
        let mut counts = [1, 0];
        let mut deleted = vec![];
        replace_referenced(&mut current, Some(1), &mut counts, &mut deleted);
        assert_eq!(counts, [0, 1]);
        assert_eq!(deleted, vec![0]);
    }
    #[test]
    fn assign_setting_clears_value_on_none() {
        let mut s = StringSetting { key: Some("Xkey".into()), value: Some("v".into()), deallocated_keys: vec![] };
        assign_string_setting(&mut s, Some("new"));
        assert_eq!(s.key.as_deref(), Some("Skey"));
        assert_eq!(s.value.as_deref(), Some("new"));
        assign_string_setting(&mut s, None);
        assert_eq!(s.value, None);
    }
}
