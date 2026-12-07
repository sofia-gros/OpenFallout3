//! パーティクル粒子データによるメッシュ更新と書き出し・後リンクの下書き。

use std::cell::RefCell;
use std::rc::Rc;

use super::b058_mesh_update::{MeshObj, MeshUpdateModifier};
use crate::b058_point3_extra::StrList;

/// 粒子情報 1 件。
#[derive(Debug, Clone, Copy, Default)]
pub struct ParticleInfo {
    /// X 値（更新時刻として使われる）。
    pub x_value: f32,
}

/// 粒子データ一式。
#[derive(Debug, Default)]
pub struct MeshParticleData {
    /// 回転角列（任意）。
    pub rotation_angles: Option<Vec<f32>>,
    /// 回転軸列（任意）。
    pub rotation_axes: Option<Vec<[f32; 3]>>,
    /// 頂点位置列。
    pub vertices: Vec<[f32; 3]>,
    /// 半径列。
    pub radii: Vec<f32>,
    /// サイズ列。
    pub sizes: Vec<f32>,
    /// 粒子情報列。
    pub infos: Vec<ParticleInfo>,
    /// 有効頂点数。
    pub active_vertices: u16,
}

/// 軸と角度から回転行列（行優先 9 要素）を作る。
pub fn axis_angle_rotation(angle: f32, x: f32, y: f32, z: f32) -> [f32; 9] {
    let c = angle.cos();
    let s = angle.sin();
    let t = 1.0 - c;
    [
        t * x * x + c, t * x * y - s * z, t * x * z + s * y,
        t * x * y + s * z, t * y * y + c, t * y * z - s * x,
        t * x * z - s * y, t * y * z + s * x, t * z * z + c,
    ]
}

/// 粒子ごとのメッシュ更新: 各有効頂点について平行移動を設定し、回転角と
/// 回転軸の両方があれば回転を設定し、半径×サイズの絶対値をスケールにし、
/// 粒子情報の X 値を時刻として下向き更新を呼ぶ。
pub fn update_meshes_from_particles(data: &MeshParticleData, meshes: &mut [Option<Rc<RefCell<MeshObj>>>]) {
    for i in 0..data.active_vertices as usize {
        let info = data.infos[i];
        let mesh = match &meshes[i] {
            Some(m) => m.clone(),
            None => continue,
        };
        let mut m = mesh.borrow_mut();
        m.translate = data.vertices[i];
        if let (Some(angles), Some(axes)) = (&data.rotation_angles, &data.rotation_axes) {
            m.rotate = axis_angle_rotation(angles[i], axes[i][0], axes[i][1], axes[i][2]);
        }
        m.scale = (data.radii[i] * data.sizes[i]).abs();
        m.downward_updates.push((info.x_value, true));
    }
}

/// バイナリ書き出し先の記録。
#[derive(Debug, Default)]
pub struct BinarySink {
    /// 現在オフセット。
    pub offset: usize,
    /// 書き出されたバイト列。
    pub bytes: Vec<u8>,
}

impl BinarySink {
    /// データを書き、書き込んだバイト数を返す。
    pub fn write_data(&mut self, data: &[u8]) -> usize {
        self.bytes.extend_from_slice(data);
        data.len()
    }
}

/// ストリーム書き出し: 基底シーム→メッシュ数を 4 バイトで書く
/// （オフセットは書き込み量だけ進む）→全スロットを順に登録する
/// （空スロットも登録呼び出しの対象。そのまま記録する）。
pub fn write_mesh_update(
    modifier: &MeshUpdateModifier,
    base: &mut dyn FnMut(),
    sink: &mut BinarySink,
    registered: &mut Vec<Option<u32>>,
) {
    base();
    let mesh_count = modifier.meshes.len() as u32;
    sink.offset += sink.write_data(&mesh_count.to_le_bytes());
    for m in &modifier.meshes {
        registered.push(m.as_ref().map(|m| m.borrow().id));
    }
}

/// 後リンク処理の入力。
#[derive(Debug)]
pub struct PostLinkData {
    /// ファイルバージョン。
    pub file_version: u32,
    /// ロード時にプールを埋めるかどうか。
    pub fill_pools_on_load: u8,
    /// 生成数。
    pub generation_count: usize,
    /// 子要素リサイズの記録。
    pub resize_children_calls: Vec<usize>,
}

/// 後リンク: 基底シームの後、バージョンが 0x0A010000 以下なら子要素を
/// シーン件数にリサイズして終了。プール埋めが無効なら終了。そうでなければ
/// 生成数まで走査し、範囲内かつ存在するメッシュについて埋め処理シームを呼ぶ。
pub fn post_link(
    modifier: &MeshUpdateModifier,
    data: &mut PostLinkData,
    base: &mut dyn FnMut(),
    fill: &mut dyn FnMut(usize, &Rc<RefCell<MeshObj>>),
) {
    base();
    if data.file_version <= 0x0A01_0000 {
        data.resize_children_calls.push(modifier.scene_objects.len());
        return;
    }
    if data.fill_pools_on_load == 0 {
        return;
    }
    let mut index = 0usize;
    while index < data.generation_count {
        if index < modifier.scene_max_size {
            if let Some(Some(mesh)) = modifier.scene_objects.get(index) {
                fill(index, mesh);
            }
        }
        index += 1;
    }
}

/// 要素への参照埋め: 対象要素があれば、その要素数だけソース取得シームを
/// 繰り返し、参照を増やして格納シームへ渡し、減らす（0 なら削除記録）。
pub fn fill_element_references(
    element_count: usize,
    next_ref: &mut dyn FnMut() -> Option<Rc<RefCell<MeshObj>>>,
    store: &mut dyn FnMut(usize, Option<Rc<RefCell<MeshObj>>>),
) {
    let mut i = 0usize;
    if element_count == 0 {
        return;
    }
    loop {
        let p = next_ref();
        if let Some(o) = &p {
            o.borrow().ref_obj.borrow_mut().inc_ref();
        }
        store(i, p.clone());
        if let Some(o) = &p {
            o.borrow().ref_obj.borrow_mut().dec_ref();
        }
        i += 1;
        if i >= element_count {
            break;
        }
    }
}

/// 破棄: 一時領域を解放シームへ渡し、基底破棄シームを呼び、フラグ bit0 が
/// 立っていればサイズ 0x28 で削除する。グローバル参照へ切り替えたことを記録する。
pub fn destroy_if_flagged(
    flags: u32,
    free_temp: &mut dyn FnMut(),
    base_destroy: &mut dyn FnMut(),
) -> (bool, usize) {
    free_temp();
    base_destroy();
    if flags & 1 != 0 {
        (true, 0x28)
    } else {
        (false, 0)
    }
}

/// モディファイアを新規生成する（ファクトリ）。
pub fn create_mesh_update_modifier() -> MeshUpdateModifier {
    MeshUpdateModifier::default()
}

/// ノードの複製: 新規生成シームの後、メンバコピーシームで移す。
pub fn clone_node(
    source: &MeshUpdateModifier,
    copy_member: &dyn Fn(&MeshUpdateModifier, &mut MeshUpdateModifier),
) -> MeshUpdateModifier {
    let mut clone = MeshUpdateModifier::default();
    copy_member(source, &mut clone);
    clone
}

/// グローバルセルの表現。
#[derive(Debug)]
pub struct GlobalCell {
    /// セルの識別値。
    pub token: u32,
}

static GLOBAL_CELL: GlobalCell = GlobalCell { token: 1 };

/// グローバルセルへの参照を返す。
pub fn mesh_update_global() -> &'static GlobalCell {
    &GLOBAL_CELL
}

/// 文字列追加: 基底シームの後、グローバルを変換した文字列識別子を一覧へ追加する
/// （容量不足なら size + grow まで拡張する）。
pub fn append_mesh_update_string(
    list: &mut StrList,
    base: &mut dyn FnMut(&mut StrList),
    transform_global: &dyn Fn(&GlobalCell) -> u32,
) {
    base(list);
    let s = transform_global(mesh_update_global());
    list.append(s);
}

