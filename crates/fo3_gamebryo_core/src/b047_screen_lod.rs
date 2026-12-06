//! 画面基準 LOD データ: 画面占有率による LOD 選択とバウンド管理。
//!
//! 根拠: 台帳要素トレース（画面 LOD データ本体ファイルの各行）。
//! 基底の読み込みと対象の準備は名前つきシームとして明示する。

use crate::b047_range_lod::{read_bound, read_i32, read_u32};
use crate::scene_graph::bound_updated_by_transform;
use crate::{NiBound, NiTransform, Vec3};

/// トランスフォームの逆変換（回転は転置、スケールは逆数）。
pub fn invert_transform(t: &NiTransform) -> NiTransform {
    let rotation = t.rotation.transpose();
    let scale = 1.0 / t.scale;
    NiTransform { rotation, translation: (rotation * (-t.translation)) * scale, scale }
}

/// 点だけをトランスフォームで移す（半径は変えない）。
pub fn transform_bound_point(bound: &mut NiBound, t: &NiTransform) {
    bound.center = t.rotation * (bound.center * t.scale) + t.translation;
}

/// 画面 LOD データ: 2 つのバウンドと比率の列。
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenLodData {
    /// バウンド A（モデル側）。
    pub bound_a: NiBound,
    /// バウンド B（ワールド側）。
    pub bound_b: NiBound,
    /// 比率の列（要素数は LOD 数）。
    pub proportions: Vec<f32>,
}

impl Default for ScreenLodData {
    fn default() -> Self {
        ScreenLodData { bound_a: NiBound::default(), bound_b: NiBound::default(), proportions: Vec::new() }
    }
}

impl ScreenLodData {
    /// 構築: 両バウンドは中心原点・半径 0、比率数とポインタは 0。
    pub fn new() -> Self {
        ScreenLodData::default()
    }

    /// インデックスを LOD 数で丸める: 負なら 0、上限は要素数そのもの。
    pub fn clamp_to_lod_count(&self, index: i32) -> i32 {
        if index < 0 {
            return 0;
        }
        let n = self.proportions.len() as i32;
        if index < n {
            index
        } else {
            n
        }
    }

    /// 比率数を設定する: 0 なら解放、そうでなければ旧要素を小さい方の
    /// 個数だけコピーして差し替える。
    pub fn set_proportion_count(&mut self, count: usize) {
        if count != self.proportions.len() {
            if count == 0 {
                self.proportions = Vec::new();
                return;
            }
            let mut new_proportions = vec![0.0f32; count];
            let copy = self.proportions.len().min(count);
            new_proportions[..copy].copy_from_slice(&self.proportions[..copy]);
            self.proportions = new_proportions;
        }
    }

    /// カメラに対する LOD レベル: 射影済み比率がしきい値以下になる最初の段。
    /// 中心が半径内か距離が微小なら 0。
    pub fn compute_lod_level(&self, camera: &ScreenCamera) -> u32 {
        let delta = self.bound_a.center - camera.position;
        let squared = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
        let distance = squared.sqrt();
        let radius = self.bound_a.radius;
        if distance < radius || distance <= 0.000001f32 {
            return 0;
        }
        let ratio = if camera.orthographic { radius } else { radius / distance };
        let width = 2.0 / (camera.right - camera.left);
        let height = 2.0 / (camera.top - camera.bottom);
        let extent = if width > height { width } else { height };
        let projected = extent * ratio * camera.scale;
        let mut level = 0u32;
        while (level as usize) < self.proportions.len() {
            if self.proportions[level as usize] <= projected {
                return level;
            }
            level += 1;
        }
        level
    }

    /// 複製: バウンド A と比率列だけを写す（バウンド B は写さない）。
    pub fn clone_data(&self) -> ScreenLodData {
        let mut data = ScreenLodData::new();
        data.bound_a = self.bound_a;
        data.set_proportion_count(self.proportions.len());
        data.proportions.copy_from_slice(&self.proportions);
        data
    }

    /// バウンドつき複製: バウンド A の中心と半径を写し、比率列を写す。
    pub fn clone_with_bounds(&self) -> ScreenLodData {
        let mut data = ScreenLodData::new();
        data.bound_a.center = self.bound_a.center;
        data.bound_a.radius = self.bound_a.radius;
        data.set_proportion_count(self.proportions.len());
        data.proportions.copy_from_slice(&self.proportions);
        data
    }

    /// 書き出し: 基底書き出し（名前つきシーム）の後、両バウンド・要素数・
    /// 各要素（整数ビューでビット列）を書く。
    pub fn save_binary(&self, out: &mut Vec<u8>) {
        for bound in [self.bound_a, self.bound_b] {
            for value in [bound.center.x, bound.center.y, bound.center.z, bound.radius] {
                out.extend_from_slice(&value.to_le_bytes());
            }
        }
        out.extend_from_slice(&(self.proportions.len() as u32).to_le_bytes());
        for value in &self.proportions {
            out.extend_from_slice(&value.to_bits().to_le_bytes());
        }
    }

    /// 等価判定: どちらかのバウンドが異なれば false、要素数と各要素を見る。
    pub fn equals(&self, other: &ScreenLodData) -> bool {
        if bound_differs(&self.bound_a, &other.bound_a) {
            return false;
        }
        if bound_differs(&self.bound_b, &other.bound_b) {
            return false;
        }
        if self.proportions.len() != other.proportions.len() {
            return false;
        }
        for i in 0..self.proportions.len() {
            if other.proportions[i].to_bits() != self.proportions[i].to_bits() {
                return false;
            }
        }
        true
    }

    /// 読み込み: 基底読み込み（名前つきシーム）の後、両バウンド・要素数・
    /// 各要素（整数ビューでビット列）を読む。
    pub fn load_binary(&mut self, cursor: &mut &[u8]) -> bool {
        let Some(bound_a) = read_bound(cursor) else { return false };
        self.bound_a = bound_a;
        let Some(bound_b) = read_bound(cursor) else { return false };
        self.bound_b = bound_b;
        let Some(count) = read_u32(cursor) else { return false };
        self.set_proportion_count(count as usize);
        for i in 0..count as usize {
            let Some(bits) = read_i32(cursor) else { return false };
            self.proportions[i] = f32::from_bits(bits as u32);
        }
        true
    }

    /// 表示用文字列の列: クラス名・両バウンド・各比率の整形文字列。
    pub fn viewer_strings(&self) -> Vec<String> {
        let mut out = vec![
            "NiScreenLODData".to_string(),
            bound_string("Bound", &self.bound_a),
            bound_string("World Bound", &self.bound_b),
        ];
        for (i, value) in self.proportions.iter().enumerate() {
            out.push(format!("Proportion[{}] = {}", i, crate::b047_quaternion::g_format(*value)));
        }
        out
    }
}

/// バウンドの表示文字列（名前つき）。
pub fn bound_string(name: &str, bound: &NiBound) -> String {
    format!(
        "{} = ({}, {}, {}), {}",
        name,
        crate::b047_quaternion::g_format(bound.center.x),
        crate::b047_quaternion::g_format(bound.center.y),
        crate::b047_quaternion::g_format(bound.center.z),
        crate::b047_quaternion::g_format(bound.radius)
    )
}

/// バウンドが異なるか（中心か半径のいずれかが不一致）。
pub fn bound_differs(a: &NiBound, b: &NiBound) -> bool {
    a.center != b.center || a.radius != b.radius
}

/// LOD レベル計算に使うカメラ情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenCamera {
    /// カメラ位置。
    pub position: Vec3,
    /// 平行投影かどうか。
    pub orthographic: bool,
    /// フラスタム左端。
    pub left: f32,
    /// フラスタム右端。
    pub right: f32,
    /// フラスタム上端。
    pub top: f32,
    /// フラスタム下端。
    pub bottom: f32,
    /// フラスタムのスケール係数。
    pub scale: f32,
}

impl Default for ScreenCamera {
    fn default() -> Self {
        ScreenCamera {
            position: Vec3::ZERO,
            orthographic: false,
            left: -1.0,
            right: 1.0,
            top: 1.0,
            bottom: -1.0,
            scale: 1.0,
        }
    }
}

/// 画面バウンド計算の入力: ボーンのバウンド列・対象のワールド変換・
/// ルートのワールド変換・データ側変換。
#[derive(Clone, Debug, Default)]
pub struct ScreenBoundSource {
    /// ボーンごとのバウンド。
    pub bone_bounds: Vec<NiBound>,
    /// 対象ごとのワールド変換。
    pub object_worlds: Vec<NiTransform>,
    /// ルートのワールド変換。
    pub root_world: NiTransform,
    /// データ側の変換。
    pub data_transform: NiTransform,
}

/// 画面バウンドの更新: 全ボーンのバウンドをワールドへ移して結合し、
/// 最後にルート逆変換とデータ変換の合成で点だけを移す。
pub fn update_screen_bound(source: &ScreenBoundSource, bound: &mut NiBound) {
    *bound = bound_updated_by_transform(&source.bone_bounds[0], &source.object_worlds[0]);
    let count = source.bone_bounds.len();
    for i in 1..count {
        let transform = &source.object_worlds[i];
        let mut current;
        if transform.scale == 1.0f32 {
            current = source.bone_bounds[i];
            current.center = current.center + transform.translation;
        } else {
            current = bound_updated_by_transform(&source.bone_bounds[i], transform);
        }
        bound.merge(&current);
    }
    let mut inverse = invert_transform(&source.root_world);
    inverse = source.data_transform.compose(&inverse);
    transform_bound_point(bound, &inverse);
}

/// LOD ノードの部分バウンド: ローカルバウンドとワールドバウンド。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenLodPart {
    /// ワールドバウンド。
    pub world_bound: NiBound,
    /// ローカルバウンド。
    pub local_bound: NiBound,
}

impl ScreenLodPart {
    /// 元対象からバウンドを結合する: ローカル半径を 0 に戻し、対象ごとの
    /// バウンド（なければ既定バウンド）を結合し、ローカル変換で移す。
    /// （名前つきシーム: 元対象の準備は呼び出し側で行う）
    pub fn merge_bounds_from_source(&mut self, objects: &[Option<NiBound>], local: &NiTransform) {
        self.local_bound.radius = 0.0;
        for object in objects {
            let bound = object.unwrap_or_default();
            self.local_bound.merge(&bound);
        }
        self.world_bound = bound_updated_by_transform(&self.local_bound, local);
    }

    /// ワールドバウンドの更新: ローカル半径が 0 なら元対象から結合し直し、
    /// そうでなければローカルバウンドをノードのワールド変換で移す。
    pub fn update_world_bound(
        &mut self,
        node_world: &NiTransform,
        source_objects: &[Option<NiBound>],
        source_local: &NiTransform,
    ) {
        if self.local_bound.radius == 0.0 {
            self.merge_bounds_from_source(source_objects, source_local);
        } else {
            self.world_bound = bound_updated_by_transform(&self.local_bound, node_world);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_bounds() {
        let mut data = ScreenLodData::new();
        data.set_proportion_count(3);
        assert_eq!(data.clamp_to_lod_count(-2), 0);
        assert_eq!(data.clamp_to_lod_count(1), 1);
        assert_eq!(data.clamp_to_lod_count(9), 3);
    }

    #[test]
    fn set_proportion_count_preserves_prefix() {
        let mut data = ScreenLodData::new();
        data.proportions = vec![0.5, 0.25];
        data.set_proportion_count(3);
        assert_eq!(data.proportions, vec![0.5, 0.25, 0.0]);
        data.set_proportion_count(0);
        assert!(data.proportions.is_empty());
    }

    #[test]
    fn lod_level_inside_radius_is_zero() {
        let mut data = ScreenLodData::new();
        data.bound_a = NiBound { center: Vec3::ZERO, radius: 10.0 };
        data.proportions = vec![0.5, 0.1];
        let camera = ScreenCamera::default();
        assert_eq!(data.compute_lod_level(&camera), 0);
    }

    #[test]
    fn lod_level_thresholds() {
        let mut data = ScreenLodData::new();
        data.bound_a = NiBound { center: Vec3::new(0.0, 0.0, 100.0), radius: 10.0 };
        data.proportions = vec![0.5, 0.05];
        // 距離 100・半径 10 → 比率 0.1、extent 1、projected 0.1。
        // 0.5 > 0.1 で段 0 は不通過、0.05 <= 0.1 で段 1。
        let camera = ScreenCamera::default();
        assert_eq!(data.compute_lod_level(&camera), 1);
    }

    #[test]
    fn clone_skips_bound_b() {
        let mut data = ScreenLodData::new();
        data.bound_a = NiBound { center: Vec3::new(1.0, 2.0, 3.0), radius: 4.0 };
        data.bound_b = NiBound { center: Vec3::new(9.0, 9.0, 9.0), radius: 9.0 };
        data.proportions = vec![0.5];
        let clone = data.clone_data();
        assert_eq!(clone.bound_a, data.bound_a);
        assert_eq!(clone.bound_b, NiBound::default());
        assert_eq!(clone.proportions, vec![0.5]);
    }

    #[test]
    fn equals_detects_proportion_difference() {
        let mut a = ScreenLodData::new();
        a.proportions = vec![0.5];
        let mut b = ScreenLodData::new();
        b.proportions = vec![0.25];
        assert!(!a.equals(&b));
        b.proportions = vec![0.5];
        assert!(a.equals(&b));
    }

    #[test]
    fn save_load_round_trip() {
        let mut data = ScreenLodData::new();
        data.bound_a = NiBound { center: Vec3::new(1.0, 0.0, 0.0), radius: 2.0 };
        data.proportions = vec![0.5, 0.25];
        let mut bytes = Vec::new();
        data.save_binary(&mut bytes);
        let mut loaded = ScreenLodData::new();
        let mut cursor: &[u8] = &bytes;
        assert!(loaded.load_binary(&mut cursor));
        assert!(loaded.equals(&data));
    }

    #[test]
    fn merge_bounds_from_source_resets_radius() {
        let mut part = ScreenLodPart::default();
        part.local_bound = NiBound { center: Vec3::ZERO, radius: 5.0 };
        let objects = vec![Some(NiBound { center: Vec3::new(10.0, 0.0, 0.0), radius: 1.0 }), None];
        part.merge_bounds_from_source(&objects, &NiTransform::default());
        assert!(part.local_bound.radius > 0.0);
        assert_eq!(part.world_bound.center, part.local_bound.center);
    }
}
