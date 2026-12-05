//! # ジオメトリ実行時モデル
//!
//! 可視ジオメトリオブジェクトの実行時表現と、その更新・複製・
//! ストリーム連携・変換適用の各処理を実装する。
//! 基底オブジェクト部分（名前・追加データ、プロパティ列、衝突オブジェクト、
//! コントローラ列、ローカル／ワールド変換）もここで保持する。

use crate::{NiBound, NiTransform, RuntimeTypeRecord};
use glam::{Mat3, Vec3};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// ---------------------------------------------------------------------------
// 3x3 回転行列（行優先の要素配列）
// ---------------------------------------------------------------------------

/// 3x3 行列。要素は `entries[行][列]` の行優先で保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RotationMatrix3 {
    /// 行列要素
    pub entries: [[f32; 3]; 3],
}

impl RotationMatrix3 {
    /// glam の列優先行列から変換する。
    pub fn from_glam(matrix: Mat3) -> Self {
        let cols = matrix.to_cols_array_2d();
        let mut entries = [[0.0f32; 3]; 3];
        for row in 0..3 {
            for col in 0..3 {
                entries[row][col] = cols[col][row];
            }
        }
        RotationMatrix3 { entries }
    }

    /// glam の列優先行列へ変換する。
    pub fn to_glam(&self) -> Mat3 {
        Mat3::from_cols_array_2d(&[
            [self.entries[0][0], self.entries[1][0], self.entries[2][0]],
            [self.entries[0][1], self.entries[1][1], self.entries[2][1]],
            [self.entries[0][2], self.entries[1][2], self.entries[2][2]],
        ])
    }

    /// 行列同士の積（標準の行×列の合成）。
    pub fn multiply(&self, other: &RotationMatrix3) -> RotationMatrix3 {
        let a = &self.entries;
        let b = &other.entries;
        let mut result = [[0.0f32; 3]; 3];
        result[0][0] = a[0][0] * b[0][0] + a[0][1] * b[1][0] + a[0][2] * b[2][0];
        result[0][1] = a[0][0] * b[0][1] + a[0][1] * b[1][1] + a[0][2] * b[2][1];
        result[0][2] = a[0][0] * b[0][2] + a[0][1] * b[1][2] + a[0][2] * b[2][2];
        result[1][0] = a[1][0] * b[0][0] + a[1][1] * b[1][0] + a[1][2] * b[2][0];
        result[1][1] = a[1][0] * b[0][1] + a[1][1] * b[1][1] + a[1][2] * b[2][1];
        result[1][2] = a[1][0] * b[0][2] + a[1][1] * b[1][2] + a[1][2] * b[2][2];
        result[2][0] = a[2][0] * b[0][0] + a[2][1] * b[1][0] + a[2][2] * b[2][0];
        result[2][1] = a[2][0] * b[0][1] + a[2][1] * b[1][1] + a[2][2] * b[2][1];
        result[2][2] = a[2][0] * b[0][2] + a[2][1] * b[1][2] + a[2][2] * b[2][2];
        RotationMatrix3 { entries: result }
    }

    /// 左合成用の積: 第 1 オペランドを転置してから掛ける積。
    /// 結果[i][j] = Σ_k self[k][i] * other[k][j]（標準の行列積とは異なる）。
    pub fn multiply_compose(&self, other: &RotationMatrix3) -> RotationMatrix3 {
        let a = &self.entries;
        let b = &other.entries;
        let mut result = [[0.0f32; 3]; 3];
        result[0][0] = a[0][0] * b[0][0] + a[1][0] * b[1][0] + a[2][0] * b[2][0];
        result[0][1] = a[0][0] * b[0][1] + a[1][0] * b[1][1] + a[2][0] * b[2][1];
        result[0][2] = a[0][0] * b[0][2] + a[1][0] * b[1][2] + a[2][0] * b[2][2];
        result[1][0] = a[0][1] * b[0][0] + a[1][1] * b[1][0] + a[2][1] * b[2][0];
        result[1][1] = a[0][1] * b[0][1] + a[1][1] * b[1][1] + a[2][1] * b[2][1];
        result[1][2] = a[0][1] * b[0][2] + a[1][1] * b[1][2] + a[2][1] * b[2][2];
        result[2][0] = a[0][2] * b[0][0] + a[1][2] * b[1][0] + a[2][2] * b[2][0];
        result[2][1] = a[0][2] * b[0][1] + a[1][2] * b[1][1] + a[2][2] * b[2][1];
        result[2][2] = a[0][2] * b[0][2] + a[1][2] * b[1][2] + a[2][2] * b[2][2];
        RotationMatrix3 { entries: result }
    }

    /// 逆行列を求める。特異行列なら false を返し `inverse` は変更しない。
    pub fn inverse(&self, inverse: &mut RotationMatrix3) -> bool {
        let a = &self.entries;
        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        if det == 0.0 {
            return false;
        }
        let inv_det = 1.0 / det;
        let mut result = [[0.0f32; 3]; 3];
        result[0][0] = (a[1][1] * a[2][2] - a[1][2] * a[2][1]) * inv_det;
        result[0][1] = (a[0][2] * a[2][1] - a[0][1] * a[2][2]) * inv_det;
        result[0][2] = (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * inv_det;
        result[1][0] = (a[1][2] * a[2][0] - a[1][0] * a[2][2]) * inv_det;
        result[1][1] = (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * inv_det;
        result[1][2] = (a[0][2] * a[1][0] - a[0][0] * a[1][2]) * inv_det;
        result[2][0] = (a[1][0] * a[2][1] - a[1][1] * a[2][0]) * inv_det;
        result[2][1] = (a[0][1] * a[2][0] - a[0][0] * a[2][1]) * inv_det;
        result[2][2] = (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * inv_det;
        *inverse = RotationMatrix3 { entries: result };
        true
    }

    /// 行列 × 点（列ベクトル扱い）。
    pub fn transform_point(&self, point: [f32; 3]) -> [f32; 3] {
        let e = &self.entries;
        [
            e[0][0] * point[0] + e[0][1] * point[1] + e[0][2] * point[2],
            e[1][0] * point[0] + e[1][1] * point[1] + e[1][2] * point[2],
            e[2][0] * point[0] + e[2][1] * point[1] + e[2][2] * point[2],
        ]
    }

    /// 点 × 行列（行ベクトル扱い。法線変換で使う）。
    pub fn transform_point_from_left(&self, point: [f32; 3]) -> [f32; 3] {
        let e = &self.entries;
        [
            e[0][0] * point[0] + e[1][0] * point[1] + e[2][0] * point[2],
            e[0][1] * point[0] + e[1][1] * point[1] + e[2][1] * point[2],
            e[0][2] * point[0] + e[1][2] * point[1] + e[2][2] * point[2],
        ]
    }

    /// 左適用時の頂点変換。一部の積は倍精度で評価される（原典の
    /// ワイド積の配置どおり: 第 2 行は x 成分と z 成分、第 3 行は x 成分）。
    pub fn transform_left_vertex(&self, point: [f32; 3]) -> [f32; 3] {
        let e = &self.entries;
        let x = point[0];
        let y = point[1];
        let z = point[2];
        [
            e[0][0] * x + e[0][1] * y + e[0][2] * z,
            (e[1][0] as f64 * x as f64 + (e[1][1] * y) as f64 + z as f64 * e[1][2] as f64)
                as f32,
            (e[2][0] as f64 * x as f64 + (e[2][1] * y) as f64 + (e[2][2] * z) as f64) as f32,
        ]
    }
}

/// 点同士の加算。
fn point_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// 点同士の減算。
fn point_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// 点のスカラ除算（逆数乗算で評価する）。
fn point_divide(point: [f32; 3], scalar: f32) -> [f32; 3] {
    let inverse = 1.0 / scalar;
    [inverse * point[0], inverse * point[1], inverse * point[2]]
}

// ---------------------------------------------------------------------------
// プロパティ / コントローラ / 衝突オブジェクト
// ---------------------------------------------------------------------------

/// レンダリングプロパティ（種別番号で識別される）。
#[derive(Clone, Debug, PartialEq)]
pub struct Property {
    /// プロパティ種別（0..=7 がプロパティ状態のスロット対象）
    pub property_type: u32,
    /// このプロパティの動的クラスの実行時型情報レコード。
    pub rtti: &'static RuntimeTypeRecord,
}

/// プロパティ状態（種別ごとのスロット表）。
#[derive(Clone, Debug)]
pub struct PropertyState {
    /// 種別インデックスのスロット列
    pub properties: [Option<Rc<Property>>; 8],
}

impl Default for PropertyState {
    fn default() -> Self {
        PropertyState {
            properties: std::array::from_fn(|_| None),
        }
    }
}

/// 時間コントローラの最小インターフェース。
pub trait TimeControllerLike {
    /// 対象コントローラ（ターゲットコントローラ）か。
    fn is_target_controller(&self) -> bool;
    /// 表示前イテレーションのコールバック。
    fn on_pre_display(&mut self);
}

/// 衝突オブジェクトのリセット状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CollisionResetState {
    /// 値
    pub value: f32,
    /// フラグ 5 つ
    pub flags: [u8; 5],
}

impl CollisionResetState {
    /// 全て 0 の状態。
    pub fn zeroed() -> Self {
        CollisionResetState {
            value: 0.0,
            flags: [0, 0, 0, 0, 0],
        }
    }
}

/// 衝突オブジェクト。
#[derive(Clone, Debug, Default)]
pub struct CollisionObjectState {
    /// オブジェクト ID
    pub object_id: usize,
    /// 単純リセットが呼ばれた回数
    pub simple_reset_count: u32,
    /// 状態付きリセットで渡された状態の履歴
    pub reset_states: Vec<CollisionResetState>,
}

impl CollisionObjectState {
    /// 単純リセット。
    pub fn reset_simple(&mut self) {
        self.simple_reset_count += 1;
    }

    /// 状態付きリセット。
    pub fn reset_with_state(&mut self, state: &CollisionResetState) {
        self.reset_states.push(*state);
    }
}

// ---------------------------------------------------------------------------
// ジオメトリデータ / スキンインスタンス / シェーダ
// ---------------------------------------------------------------------------

/// ジオメトリデータ（頂点・法線・境界球・整合性フラグ）。
#[derive(Clone, Debug, Default)]
pub struct GeometryDataState {
    /// オブジェクト ID
    pub object_id: usize,
    /// 参照カウント
    pub ref_count: u32,
    /// 頂点列
    pub vertices: Vec<[f32; 3]>,
    /// 法線列（頂点列と同数、無い場合は None）
    pub normals: Option<Vec<[f32; 3]>>,
    /// 三角形列
    pub triangles: Vec<[u16; 3]>,
    /// バウンディングスフィア
    pub bound: NiBound,
    /// データ整合性フラグ（0x4000 = 静的、それ以外は 0）
    pub data_consistency: i32,
}

impl GeometryDataState {
    /// 有効頂点数。
    pub fn active_vertex_quantity(&self) -> u16 {
        self.vertices.len() as u16
    }

    /// 法線を再計算する（面法線の面積重み付き蓄積 + 正規化）。
    pub fn calculate_normals(&mut self) {
        let mut normals = vec![[0.0f32; 3]; self.vertices.len()];
        for tri in &self.triangles {
            let a = self.vertices[tri[0] as usize];
            let b = self.vertices[tri[1] as usize];
            let c = self.vertices[tri[2] as usize];
            let ab = point_sub(b, a);
            let ac = point_sub(c, a);
            let face = [
                ab[1] * ac[2] - ab[2] * ac[1],
                ab[2] * ac[0] - ab[0] * ac[2],
                ab[0] * ac[1] - ab[1] * ac[0],
            ];
            for corner in 0..3 {
                let slot = &mut normals[tri[corner] as usize];
                *slot = point_add(*slot, face);
            }
        }
        for normal in &mut normals {
            let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2])
                .sqrt();
            if length != 0.0 {
                *normal = point_divide(*normal, length);
            }
        }
        self.normals = Some(normals);
    }

    /// 先頭 `count` 頂点からバウンディングスフィアを再計算する
    /// （重心を中心とし、全頂点を含む最小半径）。
    pub fn compute_bounding_sphere(&mut self, count: u16) {
        let used = (count as usize).min(self.vertices.len());
        if used == 0 {
            self.bound = NiBound {
                center: Vec3::ZERO,
                radius: 0.0,
            };
            return;
        }
        let mut center = [0.0f32; 3];
        for vertex in &self.vertices[..used] {
            center = point_add(center, *vertex);
        }
        center = point_divide(center, used as f32);
        let mut radius: f32 = 0.0;
        for vertex in &self.vertices[..used] {
            let delta = point_sub(*vertex, center);
            let distance =
                (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
            if distance > radius {
                radius = distance;
            }
        }
        self.bound = NiBound {
            center: Vec3::new(center[0], center[1], center[2]),
            radius,
        };
    }

    /// データ整合性フラグを設定する。
    pub fn set_data_consistency(&mut self, consistency: i32) {
        self.data_consistency = consistency;
    }

    /// もう一方と等しいか（頂点・法線・境界球の比較）。
    pub fn is_equal_to(&self, other: &GeometryDataState) -> bool {
        self.vertices == other.vertices
            && self.normals == other.normals
            && self.bound == other.bound
    }

    /// ストリームへ自身を登録する。
    pub fn register_streamables(&self, stream: &mut StreamState) {
        stream.register(self.object_id);
    }
}

/// スキンインスタンス。
#[derive(Clone, Debug, Default)]
pub struct SkinInstanceState {
    /// オブジェクト ID
    pub object_id: usize,
    /// スキンパーティション数（パーティションが無ければ None）
    pub partition_count: Option<usize>,
    /// 画面空間バウンド
    pub screen_bound: NiBound,
}

impl SkinInstanceState {
    /// もう一方と等しいか。
    pub fn is_equal_to(&self, other: &SkinInstanceState) -> bool {
        self.partition_count == other.partition_count && self.screen_bound == other.screen_bound
    }

    /// ストリームへ自身を登録する。
    pub fn register_streamables(&self, stream: &mut StreamState) {
        stream.register(self.object_id);
    }

    /// 画面空間バウンドをワールドバウンドへ反映する。
    pub fn update_screen_bound(&self, world_bound: &mut NiBound) {
        *world_bound = self.screen_bound;
    }

    /// 複製処理用のクローンを作る。
    pub fn clone_via(&self, process: &mut CloningProcess) -> Rc<RefCell<SkinInstanceState>> {
        if let Some(CloneEntry::SkinInstance(existing)) = process.clone_map.get(&self.object_id) {
            return existing.clone();
        }
        let clone = Rc::new(RefCell::new(SkinInstanceState {
            object_id: self.object_id,
            partition_count: self.partition_count,
            screen_bound: self.screen_bound,
        }));
        process
            .clone_map
            .insert(self.object_id, CloneEntry::SkinInstance(clone.clone()));
        clone
    }

    /// 複製後処理（基底の処理のみで追加要素は無い）。
    pub fn process_clone(&self, _process: &mut CloningProcess) {}
}

/// シェーダ。
#[derive(Clone, Debug, Default)]
pub struct ShaderState {
    /// オブジェクト ID
    pub object_id: usize,
    /// 実行時型情報名
    pub rtti_name: String,
    /// 厳密に D3D シェーダインターフェース型か
    pub is_exact_d3d_shader_interface: bool,
    /// オブジェクト名
    pub name: String,
    /// ファイル名
    pub file_name: String,
    /// 選択中マジックアイテム名
    pub selected_magic_item: String,
    /// アタッチされた回数
    pub attach_count: u32,
}

impl ShaderState {
    /// ジオメトリへアタッチする。
    pub fn attach(&mut self, _geometry_id: usize) {
        self.attach_count += 1;
    }
}

// ---------------------------------------------------------------------------
// ストリーム / 複製 / カリング
// ---------------------------------------------------------------------------

/// ストリームへ読み込まれたオブジェクト。
pub enum LoadedObject {
    /// ジオメトリデータ
    GeometryData(Rc<RefCell<GeometryDataState>>),
    /// スキンインスタンス
    SkinInstance(Rc<RefCell<SkinInstanceState>>),
    /// その他（オブジェクト ID のみ）
    Other(usize),
}

/// ストリームの登録・読み込み状態。
#[derive(Default)]
pub struct StreamState {
    /// 登録されたオブジェクト ID 列
    pub registered: Vec<usize>,
    /// 読み込み済みオブジェクトのキュー
    pub loaded: std::collections::VecDeque<LoadedObject>,
}

impl StreamState {
    /// オブジェクトを登録する。
    pub fn register(&mut self, object_id: usize) {
        self.registered.push(object_id);
    }

    /// 読み込み済みオブジェクトを 1 つ取り出す。
    pub fn get_loaded_object(&mut self) -> Option<LoadedObject> {
        self.loaded.pop_front()
    }
}

/// 保存ストリームの記録。
#[derive(Default)]
pub struct SaveStreamState {
    /// 保存されたリンク ID 列
    pub link_ids: Vec<Option<usize>>,
    /// 書き出されたバイト列
    pub bytes: Vec<u8>,
    /// 基底保存が呼ばれた回数
    pub base_save_count: u32,
}

impl SaveStreamState {
    /// リンク ID を保存する。
    pub fn save_link_id(&mut self, object_id: Option<usize>) {
        self.link_ids.push(object_id);
    }

    /// u32 を書き出す。
    pub fn write_u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    /// u8 を書き出す。
    pub fn write_u8(&mut self, value: u8) {
        self.bytes.push(value);
    }
}

/// 複製マップのエントリ。
pub enum CloneEntry {
    /// ジオメトリ
    Geometry(Rc<RefCell<NiGeometry>>),
    /// スキンインスタンス
    SkinInstance(Rc<RefCell<SkinInstanceState>>),
    /// 衝突オブジェクト
    CollisionObject(Rc<RefCell<CollisionObjectState>>),
}

/// 複製処理の状態（元オブジェクト ID → 複製先）。
#[derive(Default)]
pub struct CloningProcess {
    /// 複製マップ
    pub clone_map: HashMap<usize, CloneEntry>,
}

/// カリング処理（可視オブジェクトの収集先）。
#[derive(Default)]
pub struct CullingProcess {
    /// 追加されたオブジェクト ID 列
    pub appended: Vec<usize>,
}

impl CullingProcess {
    /// ジオメトリを追加する。
    pub fn append(&mut self, object_id: usize) {
        self.appended.push(object_id);
    }
}

/// レンダラ状態（プロパティ状態の受け渡し先とフラグ）。
#[derive(Default)]
pub struct RendererState {
    /// プロパティ状態への参照トークン（アドレス値）
    pub property_state_token: usize,
    /// レンダラフラグ
    pub flags: u32,
}

// ---------------------------------------------------------------------------
// 基底オブジェクト（オブジェクトネット + 可視オブジェクト）
// ---------------------------------------------------------------------------

/// オブジェクトネット部分（名前ハンドルと追加データ）。
#[derive(Clone, Debug, Default)]
pub struct ObjectNetState {
    /// オブジェクト名
    pub name: String,
    /// 名前ハンドル
    pub name_handle: i32,
    /// 追加データ列
    pub extra_data: Vec<i32>,
}

impl ObjectNetState {
    /// 名前ハンドルの設定（転送入口）。
    pub fn forward_name_handle(&mut self, value: i32) {
        self.set_name_handle(value);
    }

    /// 名前ハンドルを設定する。
    pub fn set_name_handle(&mut self, value: i32) {
        self.name_handle = value;
    }

    /// メンバデータを複製先へコピーする。
    pub fn copy_member_data_to(&self, dest: &mut ObjectNetState) {
        dest.name = self.name.clone();
        dest.name_handle = self.name_handle;
        dest.extra_data = self.extra_data.clone();
    }
}

/// 可視オブジェクト基底部分。
pub struct AvObjectState {
    /// オブジェクト ID
    pub object_id: usize,
    /// 参照カウント
    pub ref_count: u32,
    /// オブジェクトネット部分
    pub net: ObjectNetState,
    /// フラグワード（bit 19 = 境界更新抑制条件、bit 13 / bit 22 など）
    pub flags: u32,
    /// ローカル変換
    pub local_transform: NiTransform,
    /// ワールド変換
    pub world_transform: NiTransform,
    /// プロパティ列
    pub properties: Vec<Rc<Property>>,
    /// コントローラ列
    pub controllers: Vec<Box<dyn TimeControllerLike>>,
    /// 衝突オブジェクト
    pub collision_object: Option<Rc<RefCell<CollisionObjectState>>>,
    /// ワールド境界球
    pub world_bound: NiBound,
}

impl Default for AvObjectState {
    fn default() -> Self {
        AvObjectState {
            object_id: 0,
            ref_count: 0,
            net: ObjectNetState::default(),
            flags: 0,
            local_transform: NiTransform::default(),
            world_transform: NiTransform::default(),
            properties: Vec::new(),
            controllers: Vec::new(),
            collision_object: None,
            world_bound: NiBound::default(),
        }
    }
}

impl AvObjectState {
    /// フラグ bit 19 を読む。
    pub fn flag19(&self) -> bool {
        (self.flags >> 19) & 1 != 0
    }

    /// フラグ bit 13 を読む。
    pub fn flag13(&self) -> bool {
        (self.flags >> 13) & 1 != 0
    }

    /// 自身を複製先へコピーする: 基底コピー → フラグへ 0x80000 を立てる →
    /// ローカル変換コピー → プロパティ列コピー → 衝突オブジェクト複製。
    pub fn copy_to(&self, dest: &mut AvObjectState, process: &mut CloningProcess) {
        self.net.copy_member_data_to(&mut dest.net);
        dest.flags = self.flags | 0x80000;
        dest.local_transform = self.local_transform;
        if !self.properties.is_empty() {
            copy_property_list(self, dest, process);
        }
        if let Some(collision) = &self.collision_object {
            dest.collision_object = Some(clone_collision_object(collision, process));
        }
    }

    /// プロパティ状態の下方伝播（基底処理）。
    pub fn update_properties_downward_pass(&mut self, _state: &PropertyState) {}

    /// 選択的更新フラグの調整（基底処理）。
    pub fn update_selective_update_flags(
        &self,
        _selective_update: &mut bool,
        _selective_update_transforms: bool,
        _rigid: &mut bool,
    ) {
    }

    /// ストリーム登録（基底処理）。常に成功する。
    pub fn register_streamables(&self, stream: &mut StreamState) -> bool {
        stream.register(self.object_id);
        true
    }

    /// 等値比較（基底処理）。
    pub fn is_equal_to(&self, other: &AvObjectState) -> bool {
        self.flags == other.flags
            && self.local_transform == other.local_transform
            && self.net.name_handle == other.net.name_handle
    }

    /// リンク解決（基底処理）。
    pub fn link_object(&mut self, _stream: &mut StreamState) {}

    /// 保存（基底処理）。
    pub fn save_binary(&self, stream: &mut SaveStreamState) {
        stream.base_save_count += 1;
    }

    /// プロパティ状態の適用。
    pub fn apply_property_state(&mut self, _state: &PropertyState) {}

    /// メンバデータコピー（基底処理）。
    pub fn copy_member_data(&mut self) {}

    /// ビューア文字列（基底処理）: 基底クラス群の見出しと各メンバの
    /// 書式化文字列を、基底側から順に追加する。
    pub fn append_viewer_strings(&self, strings: &mut Vec<String>) {
        strings.push(format!("--- {} ---", crate::OBJECT_RUNTIME_TYPE.name));
        strings.push(format!(
            "this = {}",
            format_pointer(self as *const Self as usize)
        ));
        strings.push(format!("m_uiRefCount = {}", self.ref_count));
        strings.push(format!("--- {} ---", crate::OBJECT_NET_RUNTIME_TYPE.name));
        if self.net.name.is_empty() {
            strings.push("m_kName = NULL".to_string());
        } else {
            strings.push(format!("m_kName = {}", self.net.name));
        }
        strings.push(format!("--- {} ---", crate::AV_OBJECT_RUNTIME_TYPE.name));
        strings.push(format!(
            "m_bAppCulled = {}",
            format_bool(self.flags & 1 != 0)
        ));
        if self.flags >> 11 & 1 != 0 {
            strings.push("AlwaysDraw = true".to_string());
        }
        strings.push(format_vector_entry(
            "m_localTranslate",
            self.local_transform.translation,
        ));
        strings.push(format_rotation_entry(
            "m_localRotate",
            self.local_transform.rotation,
        ));
        strings.push(format!(
            "m_fLocalScale = {}",
            format_float_g(self.local_transform.scale)
        ));
        strings.push(format_vector_entry(
            "m_worldTranslate",
            self.world_transform.translation,
        ));
        strings.push(format_rotation_entry(
            "m_worldRotate",
            self.world_transform.rotation,
        ));
        strings.push(format!(
            "m_worldScale = {}",
            format_float_g(self.world_transform.scale)
        ));
        strings.push(format!(
            "WorldBound = ({}, {}, {}) , {}",
            format_float_g(self.world_bound.center.x),
            format_float_g(self.world_bound.center.y),
            format_float_g(self.world_bound.center.z),
            format_float_g(self.world_bound.radius)
        ));
        strings.push(format!(
            "SelUpdate = {}",
            format_bool(self.flags >> 1 & 1 != 0)
        ));
        strings.push(format!(
            "SelUpdateTransforms = {}",
            format_bool(self.flags >> 2 & 1 != 0)
        ));
        strings.push(format!(
            "SelUpdateRigid = {}",
            format_bool(self.flags >> 4 & 1 != 0)
        ));
        strings.push(format!(
            "SelUpdatePropControllers = {}",
            format_bool(self.flags >> 3 & 1 != 0)
        ));
        for property in &self.properties {
            strings.push(format!(
                "{} = {}",
                property.rtti.name,
                format_pointer(Rc::as_ptr(property) as *const () as usize)
            ));
        }
        if let Some(collision) = &self.collision_object {
            strings.push(format!(
                "m_spCollisionObject = {}",
                format_pointer(Rc::as_ptr(collision) as *const () as usize)
            ));
        }
        if self.flags >> 10 & 1 != 0 {
            strings.push("No Decals = true".to_string());
        }
        if self.flags >> 13 & 1 != 0 {
            strings.push("Fixed Bound = true".to_string());
        }
    }
}

/// 真理値をビューア書式（true / false）へ変換する。
fn format_bool(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

/// ポインタをビューア書式（大文字 16 進、最小 8 桁ゼロ詰め）へ変換する。
fn format_pointer(address: usize) -> String {
    format!("{:08X}", address)
}

/// 浮動小数点数を C の %g 書式（有効数字 6 桁、末尾ゼロ除去、
/// 指数は符号付き 3 桁最小）へ変換する。
fn format_float_g(value: f32) -> String {
    let value = value as f64;
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0".to_string()
        } else {
            "0".to_string()
        };
    }
    if !value.is_finite() {
        return format!("{}", value);
    }
    let scientific = format!("{:.5e}", value);
    let (mantissa_text, exponent_text) = scientific
        .split_once('e')
        .expect("scientific notation contains exponent");
    let exponent: i32 = exponent_text.parse().expect("exponent is numeric");
    if (-4..6).contains(&exponent) {
        let decimals = (5 - exponent) as usize;
        let fixed = format!("{:.*}", decimals, value);
        trim_trailing_zeros(fixed)
    } else {
        let mantissa = trim_trailing_zeros(mantissa_text.to_string());
        let sign = if exponent < 0 { "-" } else { "+" };
        format!("{}e{}{:03}", mantissa, sign, exponent.abs())
    }
}

/// 固定小数文字列の末尾ゼロと小数点を除去する。
fn trim_trailing_zeros(text: String) -> String {
    if text.contains('.') {
        let trimmed = text.trim_end_matches('0').trim_end_matches('.');
        trimmed.to_string()
    } else {
        text
    }
}

/// 3 成分ベクトルのビューア書式エントリを作る。
fn format_vector_entry(label: &str, vector: Vec3) -> String {
    format!(
        "{} = ({},{},{})",
        label,
        format_float_g(vector.x),
        format_float_g(vector.y),
        format_float_g(vector.z)
    )
}

/// 3x3 回転行列のビューア書式エントリを行優先で作る。
fn format_rotation_entry(label: &str, rotation: Mat3) -> String {
    let matrix = RotationMatrix3::from_glam(rotation);
    let mut parts = Vec::new();
    for row in matrix.entries {
        parts.push(format!(
            "({},{},{})",
            format_float_g(row[0]),
            format_float_g(row[1]),
            format_float_g(row[2])
        ));
    }
    format!("{} = ({})", label, parts.join(","))
}

/// プロパティ列を複製先へコピーする。
fn copy_property_list(source: &AvObjectState, dest: &mut AvObjectState, _process: &mut CloningProcess) {
    dest.properties = source.properties.clone();
}

/// 衝突オブジェクトを複製マップ経由で複製する。
fn clone_collision_object(
    collision: &Rc<RefCell<CollisionObjectState>>,
    process: &mut CloningProcess,
) -> Rc<RefCell<CollisionObjectState>> {
    let id = collision.borrow().object_id;
    if let Some(CloneEntry::CollisionObject(existing)) = process.clone_map.get(&id) {
        return existing.clone();
    }
    let clone = Rc::new(RefCell::new(collision.borrow().clone()));
    process
        .clone_map
        .insert(id, CloneEntry::CollisionObject(clone.clone()));
    clone
}

// ---------------------------------------------------------------------------
// ジオメトリ本体
// ---------------------------------------------------------------------------

/// 可視ジオメトリ。
pub struct NiGeometry {
    /// 基底部分
    pub av: AvObjectState,
    /// 先頭のスカラワード列（コピー時にゼロ化される領域）
    pub leading_words: [u32; 7],
    /// ジオメトリデータ
    pub geometry_data: Option<Rc<RefCell<GeometryDataState>>>,
    /// スキンインスタンス
    pub skin_instance: Option<Rc<RefCell<SkinInstanceState>>>,
    /// シェーダ
    pub shader: Option<Rc<RefCell<ShaderState>>>,
    /// プロパティ状態
    pub property_state: PropertyState,
    /// ワールドバウンド（未確保なら None）
    pub world_bound: Option<NiBound>,
    /// マテリアル列（名前と追加データ）
    pub materials: Vec<(String, u32)>,
    /// 有効マテリアル番号
    pub active_material: u32,
    /// データ変更フラグ
    pub data_dirty: bool,
    /// 最終更新が呼ばれた引数の履歴
    pub final_update_calls: Vec<bool>,
}

impl Default for NiGeometry {
    fn default() -> Self {
        NiGeometry {
            av: AvObjectState::default(),
            leading_words: [0; 7],
            geometry_data: None,
            skin_instance: None,
            shader: None,
            property_state: PropertyState::default(),
            world_bound: None,
            materials: Vec::new(),
            active_material: 0,
            data_dirty: false,
            final_update_calls: Vec::new(),
        }
    }
}

impl NiGeometry {
    /// ジオメトリデータを指定して生成する。データがあれば参照カウントを
    /// 増やし、スキンインスタンスとシェーダは空で初期化する。
    pub fn new(geometry_data: Option<Rc<RefCell<GeometryDataState>>>) -> Self {
        if let Some(data) = &geometry_data {
            data.borrow_mut().ref_count += 1;
        }
        NiGeometry {
            geometry_data,
            skin_instance: None,
            shader: None,
            ..Default::default()
        }
    }

    /// このクラスに対応する実行時型情報レコード（カメラクラス分）。
    pub fn rtti_name() -> &'static RuntimeTypeRecord {
        &crate::CAMERA_RUNTIME_TYPE
    }

    /// メンバデータコピー: 自身の先頭ワード列をゼロ化してから
    /// 基底のメンバデータコピーを行い、自身を返す。
    pub fn copy_member_data(&mut self) -> &mut Self {
        self.leading_words = [0; 7];
        self.av.copy_member_data();
        self
    }

    /// 可視判定: カリング処理へ自身を追加する。
    pub fn on_visible(&self, process: &mut CullingProcess) {
        process.append(self.av.object_id);
    }

    /// ジオメトリデータへ法線再計算を転送する。データは無条件に
    /// 参照される（データが無い状態は原典では参照そのものが失敗する
    /// 状態であり、所有モデルでは unwrap のパニックとして表す）。
    pub fn calculate_normals(&self) {
        let data = self.geometry_data.as_ref().unwrap();
        data.borrow_mut().calculate_normals();
    }

    /// 変換を適用する。
    ///
    /// 左適用時: ローカル回転と合成した回転で頂点を変換し、平行移動は
    /// ローカル空間へ引き戻してから加える。右適用時: 与えられた行列と
    /// 平行移動をそのまま頂点へ適用する。法線はどちらの場合も
    /// 適用行列の逆行列を右から掛けて変換する。
    /// 最後にバウンディングスフィアを再計算する。
    pub fn apply_transform(&mut self, matrix: &RotationMatrix3, translation: [f32; 3], on_left: bool) {
        // データは先頭で無条件に参照される（None 早期リターンは無い）。
        let data_rc = self.geometry_data.clone().unwrap();
        let local_rotation = RotationMatrix3::from_glam(self.av.local_transform.rotation);
        let local_translation = self.av.local_transform.translation;
        let local_translation_point = [local_translation.x, local_translation.y, local_translation.z];
        let local_scale = self.av.local_transform.scale;

        let mut data = data_rc.borrow_mut();
        let vertex_count = data.active_vertex_quantity();
        if on_left {
            let composed = local_rotation.multiply_compose(&matrix.multiply(&local_rotation));
            let moved = point_add(
                translation,
                point_sub(
                    matrix.transform_point(local_translation_point),
                    local_translation_point,
                ),
            );
            let trans = point_divide(
                local_rotation.transform_point_from_left(moved),
                local_scale,
            );
            for vertex in &mut data.vertices {
                *vertex = point_add(composed.transform_left_vertex(*vertex), trans);
            }
            if let Some(normals) = &mut data.normals {
                let mut inverse = RotationMatrix3::default();
                composed.inverse(&mut inverse);
                for normal in normals.iter_mut() {
                    *normal = inverse.transform_point_from_left(*normal);
                }
            }
        } else {
            for vertex in &mut data.vertices {
                *vertex = point_add(matrix.transform_point(*vertex), translation);
            }
            if let Some(normals) = &mut data.normals {
                let mut inverse = RotationMatrix3::default();
                matrix.inverse(&mut inverse);
                for normal in normals.iter_mut() {
                    *normal = inverse.transform_point_from_left(*normal);
                }
            }
        }
        data.compute_bounding_sphere(vertex_count);
    }

    /// ストリーム登録: 基底 → ジオメトリデータ → スキンインスタンスの順。
    /// 基底が失敗したら false を返す。
    pub fn register_streamables(&self, stream: &mut StreamState) -> bool {
        if !self.av.register_streamables(stream) {
            return false;
        }
        // ジオメトリデータは無条件に登録される。スキンインスタンスは
        // 原典どおり存在する場合のみ登録される。
        self.geometry_data
            .as_ref()
            .unwrap()
            .borrow()
            .register_streamables(stream);
        if let Some(skin) = &self.skin_instance {
            skin.borrow().register_streamables(stream);
        }
        true
    }

    /// 等値比較: 基底 → スキンインスタンスの有無一致 → スキン等値 →
    /// ジオメトリデータ等値。
    pub fn is_equal_to(&self, other: &NiGeometry) -> bool {
        if !self.av.is_equal_to(&other.av) {
            return false;
        }
        if self.skin_instance.is_none() != other.skin_instance.is_none() {
            return false;
        }
        if let (Some(skin), Some(other_skin)) = (&self.skin_instance, &other.skin_instance) {
            if !skin.borrow().is_equal_to(&other_skin.borrow()) {
                return false;
            }
        }
        // 最終比較: 両側のジオメトリデータは無条件に参照される。
        let data = self.geometry_data.as_ref().unwrap().borrow();
        let other_data = other.geometry_data.as_ref().unwrap().borrow();
        data.is_equal_to(&other_data)
    }

    /// モデルデータを差し替える。差し替え先がある場合のみ行い、
    /// 衝突オブジェクトがあれば先にリセットする（単純リセット →
    /// ゼロ状態での状態付きリセット）。
    pub fn replace_model_data(&mut self, data: Option<Rc<RefCell<GeometryDataState>>>) {
        if data.is_some() {
            if let Some(collision) = &self.av.collision_object {
                let mut collision = collision.borrow_mut();
                collision.reset_simple();
                collision.reset_with_state(&CollisionResetState::zeroed());
            }
            self.geometry_data = data;
        }
    }

    /// ワールドバウンドを更新する。
    ///
    /// 前回バウンドを控え、フラグ条件（bit 19 が立ち bit 13 が落ちて
    /// おらず、かつ前回半径が 0 でない）なら何もしない。
    /// バウンド未確保なら確保してゼロ初期化し、スキンがあれば画面
    /// バウンド経由、無ければジオメトリデータのバウンドとワールド
    /// 変換から更新する。bit 22 が立っていれば、新しいバウンドが
    /// 前回と等しいとき bit 22 を立て直し、異なるとき落とす。
    pub fn update_world_bound(&mut self) {
        // 前回バウンドは入口時点の現在のワールドバウンドのコピー
        // （未確保なら既定バウンド）。フィールドには保持しない。
        let previous = self.world_bound.unwrap_or_default();
        if !(self.av.flag19() && !self.av.flag13()) && previous.radius != 0.0 {
            return;
        }
        if self.world_bound.is_none() {
            self.world_bound = Some(NiBound {
                center: Vec3::ZERO,
                radius: 0.0,
            });
        }
        let world_transform = self.av.world_transform;
        if let Some(skin) = &self.skin_instance {
            let skin = skin.borrow();
            let mut world = self.world_bound.unwrap();
            skin.update_screen_bound(&mut world);
            self.world_bound = Some(NiBound {
                center: world_transform.rotation * (world.center * world_transform.scale)
                    + world_transform.translation,
                radius: world.radius * world_transform.scale,
            });
        } else if let Some(data) = &self.geometry_data {
            let data_bound = data.borrow().bound;
            let mut world = self.world_bound.unwrap();
            world = data_bound.transform(&world_transform);
            self.world_bound = Some(world);
        }
        let mut saved_flags = self.av.flags;
        if (saved_flags >> 22) & 1 != 0 {
            let world = self.world_bound.unwrap();
            if world == previous {
                saved_flags |= 0x400000;
            } else {
                saved_flags &= !0x400000;
            }
            self.av.flags = saved_flags;
        }
    }

    /// プロパティ状態を下方伝播する: 基底処理 → 自身のプロパティ状態へ
    /// コピー → プロパティ列のうち種別 0..=7 のものを種別スロットへ
    /// 配置 → 最終更新。
    pub fn update_properties_downward_pass(&mut self, state: &PropertyState) {
        self.av.update_properties_downward_pass(state);
        self.property_state = state.clone();
        let properties = self.av.properties.clone();
        for property in &properties {
            if property.property_type <= 7 {
                self.property_state.properties[property.property_type as usize] =
                    Some(property.clone());
            }
        }
        self.final_update(true);
    }

    /// 最終更新の記録。
    fn final_update(&mut self, arg: bool) {
        self.final_update_calls.push(arg);
    }

    /// 選択的更新フラグの調整: 基底処理の後、スキンインスタンスが
    /// あればフラグ bit 2 と bit 1 を立て、選択的更新を有効にし、
    /// 剛体扱いを解除する。
    pub fn update_selective_update_flags(
        &mut self,
        selective_update: &mut bool,
        selective_update_transforms: bool,
        rigid: &mut bool,
    ) {
        self.av
            .update_selective_update_flags(selective_update, selective_update_transforms, rigid);
        if self.skin_instance.is_some() {
            self.av.flags |= 4;
            *selective_update = true;
            self.av.flags |= 2;
            *rigid = false;
        }
    }

    /// データ整合性を計算する: 対象コントローラがあれば 0、
    /// スキンのパーティションが無い場合も 0（ツール時はレンダラ
    /// フラグを見ない）、それ以外は 0x4000。結果をジオメトリデータへ
    /// 設定する。
    pub fn update_data_consistency(&self, tool_mode: bool, renderer_flags: Option<u32>) {
        let mut consistency: i32 = 0x4000;
        for controller in &self.av.controllers {
            if controller.is_target_controller() {
                consistency = 0;
                break;
            }
        }
        if let Some(skin) = &self.skin_instance {
            let has_partition = skin.borrow().partition_count.is_some();
            if tool_mode {
                if !has_partition {
                    consistency = 0;
                }
            } else if !has_partition {
                consistency = 0;
            } else if let Some(flags) = renderer_flags {
                if flags & 2 == 0 {
                    consistency = 0;
                }
            }
        }
        // 最終設定: ジオメトリデータは無条件に参照される。
        self.geometry_data
            .as_ref()
            .unwrap()
            .borrow_mut()
            .set_data_consistency(consistency);
    }

    /// 表示前処理（補助関数版）: レンダラへプロパティ状態への参照を
    /// 渡し、コントローラ列の表示前イテレーションを回す。
    pub fn on_pre_display(&mut self, renderer: &mut RendererState) {
        renderer.property_state_token = &self.property_state as *const PropertyState as usize;
        if !self.av.controllers.is_empty() {
            for controller in &mut self.av.controllers {
                controller.on_pre_display();
            }
        }
    }

    /// 表示前処理（直接走査版）: レンダラへプロパティ状態への参照を
    /// 渡し、コントローラ列を直接たどって表示前コールを発行する。
    pub fn on_pre_display_walk(&mut self, renderer: &mut RendererState) {
        renderer.property_state_token = &self.property_state as *const PropertyState as usize;
        let mut index = 0;
        while index < self.av.controllers.len() {
            self.av.controllers[index].on_pre_display();
            index += 1;
        }
    }

    /// 複製後処理: 基底処理 → スキンインスタンスの複製差し替え →
    /// シェーダの複製（厳密型は新規作成、それ以外は共有してアタッチし
    /// プロパティ状態を適用する）。ジオメトリデータ自体は基底処理で
    /// 共有される。
    pub fn process_clone(&mut self, process: &mut CloningProcess) {
        // 基底処理: ジオメトリデータの共有を複製先へ反映する
        let clone_rc = match process.clone_map.get(&self.av.object_id) {
            Some(CloneEntry::Geometry(rc)) => rc.clone(),
            _ => return,
        };
        {
            let mut clone = clone_rc.borrow_mut();
            clone.geometry_data = self.geometry_data.clone();
        }
        if let Some(skin) = &self.skin_instance {
            let skin_id = skin.borrow().object_id;
            let mapped = match process.clone_map.get(&skin_id) {
                Some(CloneEntry::SkinInstance(rc)) => Some(rc.clone()),
                _ => None,
            };
            if let Some(existing) = mapped {
                clone_rc.borrow_mut().skin_instance = Some(existing);
            } else {
                let cloned_skin = skin.borrow().clone_via(process);
                clone_rc.borrow_mut().skin_instance = Some(cloned_skin);
                skin.borrow().process_clone(process);
            }
        }
        if let Some(shader) = &self.shader {
            let (is_exact, object_id, rtti_name, name, file_name) = {
                let shader_state = shader.borrow();
                (
                    shader_state.is_exact_d3d_shader_interface,
                    shader_state.object_id,
                    shader_state.rtti_name.clone(),
                    shader_state.name.clone(),
                    shader_state.file_name.clone(),
                )
            };
            if is_exact {
                let fresh = Rc::new(RefCell::new(ShaderState {
                    object_id,
                    rtti_name,
                    is_exact_d3d_shader_interface: true,
                    name: file_name.clone(),
                    file_name,
                    selected_magic_item: name,
                    attach_count: 0,
                }));
                clone_rc.borrow_mut().shader = Some(fresh);
            } else {
                clone_rc.borrow_mut().shader = Some(shader.clone());
                let clone_id = clone_rc.borrow().av.object_id;
                shader.borrow_mut().attach(clone_id);
                let state = self.property_state.clone();
                clone_rc.borrow_mut().av.apply_property_state(&state);
            }
        }
    }

    /// リンク解決: 基底処理の後、読み込み済みオブジェクト列から
    /// ジオメトリデータとスキンインスタンスを取り出して差し替える。
    /// 2 回の取り出しはどちらも無条件に代入される: キューが空なら
    /// フィールドは空になり、型の合わないオブジェクトが来た場合も
    /// フィールドは上書きされる（原典はポインタをそのままキャスト
    /// 代入する。型の合わないポインタは所有モデルでは表せないため、
    /// その場合は空として上書きする）。
    pub fn link_object(&mut self, stream: &mut StreamState) {
        self.av.link_object(stream);
        self.geometry_data = match stream.get_loaded_object() {
            Some(LoadedObject::GeometryData(data)) => Some(data),
            _ => None,
        };
        self.skin_instance = match stream.get_loaded_object() {
            Some(LoadedObject::SkinInstance(skin)) => Some(skin),
            _ => None,
        };
    }

    /// 保存: 基底保存 → ジオメトリデータのリンク ID → スキン
    /// インスタンスのリンク ID → マテリアル数 → 有効マテリアル番号 →
    /// データ変更フラグ。
    pub fn save_binary(&self, stream: &mut SaveStreamState) {
        self.av.save_binary(stream);
        stream.save_link_id(
            self.geometry_data
                .as_ref()
                .map(|data| data.borrow().object_id),
        );
        stream.save_link_id(
            self.skin_instance
                .as_ref()
                .map(|skin| skin.borrow().object_id),
        );
        stream.write_u32(self.materials.len() as u32);
        stream.write_u32(self.active_material);
        stream.write_u8(self.data_dirty as u8);
    }

    /// ビューア表示文字列: 基底分 → クラス見出し → ジオメトリデータ →
    /// シェーダ（あれば型名）→ スキンパーティション数（あれば）。
    pub fn get_viewer_strings(&self, strings: &mut Vec<String>) {
        self.av.append_viewer_strings(strings);
        strings.push(format!("--- {} ---", crate::GEOMETRY_RUNTIME_TYPE.name));
        let data_address = self
            .geometry_data
            .as_ref()
            .map(|data| Rc::as_ptr(data) as *const () as usize)
            .unwrap_or(0);
        strings.push(format!("GeomData = {}", format_pointer(data_address)));
        if let Some(shader) = &self.shader {
            let shader = shader.borrow();
            if shader.rtti_name.is_empty() {
                strings.push("shader = NULL".to_string());
            } else {
                strings.push(format!("shader = {}", shader.rtti_name));
            }
        }
        if let Some(skin) = &self.skin_instance {
            let skin = skin.borrow();
            if let Some(count) = skin.partition_count {
                strings.push(format!("skin partitions = {}", count));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_type_record_is_the_camera_record_with_parent_chain() {
        let record = NiGeometry::rtti_name();
        assert_eq!(record.name, "NiCamera");
        let av_object = record.parent.expect("parent record");
        assert_eq!(av_object.name, "NiAVObject");
        let object_net = av_object.parent.expect("parent record");
        assert_eq!(object_net.name, "NiObjectNET");
        let object = object_net.parent.expect("parent record");
        assert_eq!(object.name, "NiObject");
        assert!(object.parent.is_none());
        // ジオメトリ自身のレコードとは別のレコードである。
        assert!(!std::ptr::eq(record, &crate::GEOMETRY_RUNTIME_TYPE));
        assert_eq!(crate::GEOMETRY_RUNTIME_TYPE.name, "NiGeometry");
    }

    #[test]
    fn float_g_format_matches_c_style() {
        assert_eq!(format_float_g(0.0), "0");
        assert_eq!(format_float_g(1.0), "1");
        assert_eq!(format_float_g(2.5), "2.5");
        assert_eq!(format_float_g(-0.5), "-0.5");
        assert_eq!(format_float_g(0.0001), "0.0001");
        assert_eq!(format_float_g(0.00001), "1e-005");
        assert_eq!(format_float_g(100000.0), "100000");
        assert_eq!(format_float_g(1000000.0), "1e+006");
        assert_eq!(format_float_g(1234567.0), "1.23457e+006");
    }

    #[test]
    fn viewer_strings_match_expected_sequence() {
        let mut geometry = NiGeometry::default();
        geometry.av.net.name = "TestGeom".to_string();
        geometry.av.flags = 0b1011;
        geometry.av.local_transform = NiTransform {
            rotation: Mat3::IDENTITY,
            translation: Vec3::new(1.0, 2.0, 3.0),
            scale: 2.0,
        };
        geometry.av.world_transform = NiTransform {
            rotation: Mat3::IDENTITY,
            translation: Vec3::new(4.0, 5.0, 6.0),
            scale: 3.0,
        };
        geometry.av.world_bound = NiBound {
            center: Vec3::new(7.0, 8.0, 9.0),
            radius: 10.0,
        };
        let data = Rc::new(RefCell::new(GeometryDataState::default()));
        let data_address = Rc::as_ptr(&data) as *const () as usize;
        geometry.geometry_data = Some(data);
        let shader = Rc::new(RefCell::new(ShaderState {
            rtti_name: "SomeShader".to_string(),
            ..ShaderState::default()
        }));
        geometry.shader = Some(shader);
        geometry.skin_instance = Some(Rc::new(RefCell::new(SkinInstanceState {
            object_id: 0,
            partition_count: Some(4),
            screen_bound: NiBound::default(),
        })));
        let self_address = &geometry.av as *const AvObjectState as usize;
        let mut strings = Vec::new();
        geometry.get_viewer_strings(&mut strings);
        let expected = vec![
            "--- NiObject ---".to_string(),
            format!("this = {:08X}", self_address),
            "m_uiRefCount = 0".to_string(),
            "--- NiObjectNET ---".to_string(),
            "m_kName = TestGeom".to_string(),
            "--- NiAVObject ---".to_string(),
            "m_bAppCulled = true".to_string(),
            "m_localTranslate = (1,2,3)".to_string(),
            "m_localRotate = ((1,0,0),(0,1,0),(0,0,1))".to_string(),
            "m_fLocalScale = 2".to_string(),
            "m_worldTranslate = (4,5,6)".to_string(),
            "m_worldRotate = ((1,0,0),(0,1,0),(0,0,1))".to_string(),
            "m_worldScale = 3".to_string(),
            "WorldBound = (7, 8, 9) , 10".to_string(),
            "SelUpdate = true".to_string(),
            "SelUpdateTransforms = false".to_string(),
            "SelUpdateRigid = false".to_string(),
            "SelUpdatePropControllers = true".to_string(),
            "--- NiGeometry ---".to_string(),
            format!("GeomData = {:08X}", data_address),
            "shader = SomeShader".to_string(),
            "skin partitions = 4".to_string(),
        ];
        assert_eq!(strings, expected);
    }

    #[test]
    fn viewer_strings_conditional_entries_and_null_fallbacks() {
        let mut geometry = NiGeometry::default();
        geometry.av.flags = (1 << 11) | (1 << 10);
        let shader = Rc::new(RefCell::new(ShaderState::default()));
        geometry.shader = Some(shader);
        let mut strings = Vec::new();
        geometry.get_viewer_strings(&mut strings);
        assert!(strings.contains(&"m_kName = NULL".to_string()));
        let culled_index = strings
            .iter()
            .position(|entry| entry == "m_bAppCulled = false")
            .expect("culled entry");
        assert_eq!(strings[culled_index + 1], "AlwaysDraw = true");
        assert!(strings.contains(&"No Decals = true".to_string()));
        assert!(strings.contains(&"GeomData = 00000000".to_string()));
        assert!(strings.contains(&"shader = NULL".to_string()));
        assert!(!strings.iter().any(|entry| entry.starts_with("skin partitions")));
    }

    #[test]
    fn viewer_strings_empty_property_list_has_no_property_lines() {
        let state = AvObjectState::default();
        let mut strings = Vec::new();
        state.append_viewer_strings(&mut strings);
        assert!(
            !strings
                .iter()
                .any(|entry| entry.starts_with("NiProperty ="))
        );
    }

    #[test]
    fn viewer_strings_same_property_twice_repeats_identical_line() {
        let property = Rc::new(Property {
            property_type: 0,
            rtti: &crate::PROPERTY_RUNTIME_TYPE,
        });
        let mut state = AvObjectState::default();
        state.properties.push(Rc::clone(&property));
        state.properties.push(Rc::clone(&property));
        let mut strings = Vec::new();
        state.append_viewer_strings(&mut strings);
        let expected = format!(
            "NiProperty = {:08X}",
            Rc::as_ptr(&property) as *const () as usize
        );
        let lines: Vec<&String> = strings
            .iter()
            .filter(|entry| entry.starts_with("NiProperty ="))
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], &expected);
        assert_eq!(lines[1], &expected);
    }

    #[test]
    fn viewer_strings_distinct_properties_of_same_class_have_distinct_pointers() {
        let first = Rc::new(Property {
            property_type: 0,
            rtti: &crate::PROPERTY_RUNTIME_TYPE,
        });
        let second = Rc::new(Property {
            property_type: 0,
            rtti: &crate::PROPERTY_RUNTIME_TYPE,
        });
        let mut state = AvObjectState::default();
        state.properties.push(Rc::clone(&first));
        state.properties.push(Rc::clone(&second));
        let mut strings = Vec::new();
        state.append_viewer_strings(&mut strings);
        let lines: Vec<&String> = strings
            .iter()
            .filter(|entry| entry.starts_with("NiProperty ="))
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines[0],
            &format!(
                "NiProperty = {:08X}",
                Rc::as_ptr(&first) as *const () as usize
            )
        );
        assert_eq!(
            lines[1],
            &format!(
                "NiProperty = {:08X}",
                Rc::as_ptr(&second) as *const () as usize
            )
        );
        assert_ne!(lines[0], lines[1]);
    }

    #[test]
    fn viewer_strings_property_lines_sit_between_controller_and_collision_entries() {
        let property = Rc::new(Property {
            property_type: 0,
            rtti: &crate::PROPERTY_RUNTIME_TYPE,
        });
        let mut state = AvObjectState::default();
        state.properties.push(property);
        state.collision_object = Some(Rc::new(RefCell::new(CollisionObjectState::default())));
        let mut strings = Vec::new();
        state.append_viewer_strings(&mut strings);
        let controller_index = strings
            .iter()
            .position(|entry| entry.starts_with("SelUpdatePropControllers ="))
            .expect("controller entry");
        let property_index = strings
            .iter()
            .position(|entry| entry.starts_with("NiProperty ="))
            .expect("property entry");
        let collision_index = strings
            .iter()
            .position(|entry| entry.starts_with("m_spCollisionObject ="))
            .expect("collision entry");
        assert!(controller_index < property_index);
        assert!(property_index < collision_index);
    }
}
