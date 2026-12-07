//! パーティクルシステムのメッシュ更新モディファイアの下書き。
//!
//! メッシュ列の複製・登録・等価比較・後リンク処理、参照配列の末尾取り出し、
//! 粒子ごとのメッシュ姿勢更新、ストリーム書き出し、破棄などを行う。

use std::cell::RefCell;
use std::rc::Rc;

use crate::b058_point3_interp::{new_shared_ref, SharedRef};

/// メッシュオブジェクトの記録。
#[derive(Debug, Default)]
pub struct MeshObj {
    /// 参照カウント記録。
    pub ref_obj: RefObjAlias,
    /// 識別子（等価比較用）。
    pub id: u32,
    /// 複製処理が呼ばれた回数。
    pub process_clone_calls: u32,
    /// 登録が呼ばれた回数。
    pub register_calls: u32,
    /// 開始処理が呼ばれた回数。
    pub start_calls: u32,
    /// フラグ値。
    pub flags: u32,
    /// ターゲット設定先オフセットの記録。
    pub target_offset: Option<usize>,
    /// 平行移動。
    pub translate: [f32; 3],
    /// 回転行列（行優先 9 要素）。
    pub rotate: [f32; 9],
    /// スケール。
    pub scale: f32,
    /// 下向き更新の記録（時刻と有効フラグ）。
    pub downward_updates: Vec<(f32, bool)>,
    /// 破棄されたか。
    pub destroyed: bool,
}

/// 参照記録の別名（循環参照回避のための薄いラッパ）。
pub type RefObjAlias = SharedRef;

/// 共有メッシュを作成する。
pub fn new_mesh(id: u32) -> Rc<RefCell<MeshObj>> {
    Rc::new(RefCell::new(MeshObj {
        ref_obj: new_shared_ref(1),
        id,
        ..Default::default()
    }))
}

/// 参照配列: 末尾取り出しの対象。
#[derive(Debug, Default)]
pub struct RefArray {
    /// スロット列。
    pub entries: Vec<Option<Rc<RefCell<MeshObj>>>>,
    /// 有効サイズ。
    pub size: usize,
    /// 保持数。
    pub count: usize,
}

impl RefArray {
    /// 末尾取り出し: サイズが 0 なら空を返す。末尾要素を取り、参照を増やしてから
    /// スロットの旧要素の参照を減らし（0 なら削除）、スロットを空にする。
    /// 要素が存在した場合のみ保持数を減らす。
    pub fn pop_back(&mut self) -> Option<Rc<RefCell<MeshObj>>> {
        if self.size == 0 {
            return None;
        }
        self.size -= 1;
        let object = self.entries[self.size].clone();
        if let Some(o) = &object {
            o.borrow().ref_obj.borrow_mut().inc_ref();
        }
        let old = self.entries[self.size].take();
        if let Some(o) = &old {
            o.borrow().ref_obj.borrow_mut().dec_ref();
        }
        if object.is_some() {
            self.count -= 1;
        }
        object
    }
}

/// メッシュ更新モディファイア本体。
#[derive(Debug, Default)]
pub struct MeshUpdateModifier {
    /// メッシュ列。
    pub meshes: Vec<Option<Rc<RefCell<MeshObj>>>>,
    /// シーンオブジェクト列。
    pub scene_objects: Vec<Option<Rc<RefCell<MeshObj>>>>,
    /// シーンオブジェクト列の最大サイズ。
    pub scene_max_size: usize,
}

impl MeshUpdateModifier {
    /// 複製処理: 基底シームの後、各メッシュ（存在するものだけ）へ複製処理を伝える。
    pub fn process_clone(&self, base: &mut dyn FnMut()) {
        base();
        for m in &self.meshes {
            if let Some(m) = m {
                m.borrow_mut().process_clone_calls += 1;
            }
        }
    }

    /// 登録処理: 基底シームが失敗したら false。各メッシュを登録して true。
    pub fn register_streamables(&self, base: &mut dyn FnMut() -> bool) -> bool {
        if !base() {
            return false;
        }
        for m in &self.meshes {
            if let Some(m) = m {
                m.borrow_mut().register_calls += 1;
            }
        }
        true
    }

    /// 等価比較: 基底シーム→件数一致→各要素の有無と等価シームを確認する。
    pub fn is_equal(
        &self,
        dest: &MeshUpdateModifier,
        base: &dyn Fn(&MeshUpdateModifier) -> bool,
    ) -> bool {
        if !base(dest) {
            return false;
        }
        if self.scene_objects.len() != dest.scene_objects.len() {
            return false;
        }
        for (i, m) in self.scene_objects.iter().enumerate() {
            let d = &dest.scene_objects[i];
            match (m, d) {
                (Some(a), Some(b)) => {
                    if a.borrow().id != b.borrow().id {
                        return false;
                    }
                }
                (None, None) => {}
                _ => return false,
            }
        }
        true
    }

    /// 指定位置のメッシュ差し替え: 範囲内なら旧要素を返し、範囲外なら
    /// 拡張挿入して空を返す。
    pub fn set_mesh_at(
        &mut self,
        index: usize,
        mesh: Option<Rc<RefCell<MeshObj>>>,
    ) -> Option<Rc<RefCell<MeshObj>>> {
        if index < self.scene_objects.len() {
            let prev = self.scene_objects[index].clone();
            self.scene_objects[index] = mesh;
            prev
        } else {
            while self.scene_objects.len() <= index {
                self.scene_objects.push(None);
            }
            self.scene_objects[index] = mesh;
            None
        }
    }

    /// 複製: 基底シームの後、各シーンオブジェクトを複製シームで作り差し替える。
    pub fn clone_into(
        &self,
        dest: &mut MeshUpdateModifier,
        base: &mut dyn FnMut(&mut MeshUpdateModifier),
        make_clone: &dyn Fn(&Rc<RefCell<MeshObj>>) -> Rc<RefCell<MeshObj>>,
    ) {
        base(dest);
        for i in 0..self.scene_objects.len() {
            if let Some(m) = &self.scene_objects[i] {
                let clone = make_clone(m);
                dest.set_mesh_at(i, Some(clone));
            }
        }
    }
}

/// 参照ソースのシーム。
pub trait ReferenceSource {
    /// 基底コピー処理。
    fn base_copy(&mut self);
    /// 要素数。
    fn count(&self) -> usize;
    /// 次のオブジェクトを取り出す。
    fn next_object(&mut self) -> Option<Rc<RefCell<MeshObj>>>;
}

/// 参照コンテナ: ソースから参照列をコピーする。基底→件数取得→配列リサイズ
/// シーム→各要素について参照を増やして格納し、減らして（0 なら削除）進む。
pub fn copy_references_from_source(
    source: &mut dyn ReferenceSource,
    array: &mut Vec<Option<Rc<RefCell<MeshObj>>>>,
    resize: &mut dyn FnMut(&mut Vec<Option<Rc<RefCell<MeshObj>>>>, usize),
) {
    source.base_copy();
    let count = source.count();
    resize(array, count);
    for index in 0..count {
        let object = source.next_object();
        if let Some(o) = &object {
            o.borrow().ref_obj.borrow_mut().inc_ref();
        }
        if index < array.len() {
            array[index] = object.clone();
        } else {
            array.push(object.clone());
        }
        if let Some(o) = &object {
            o.borrow().ref_obj.borrow_mut().dec_ref();
        }
    }
}

/// メッシュハンドル取得: 索引が範囲外なら空を返し、対象スロットの
/// プールが無ければ空を返す。そうでなければそのプールの末尾取り出し
/// 結果を返す。
pub fn get_mesh_handle(
    pools: &mut [Option<RefArray>],
    index: usize,
) -> Option<Rc<RefCell<MeshObj>>> {
    if index >= pools.len() {
        return None;
    }
    let pool = pools[index].as_mut()?;
    pool.pop_back()
}

/// メッシュの取り付け: 参照表からメッシュ番号を引き、上限を超えたら
/// 最終要素に丸める。ハンドルが無ければソースから複製シームで作る。
/// 対象へフラグ設定と開始処理を行い、受け皿シームへ取り付けてから
/// ターゲット設定を行い、参照解放シームの結果が 0 なら破棄する。
#[allow(clippy::too_many_arguments)]
pub fn attach_mesh(
    lookup_indices: &[u16],
    element_count: usize,
    source_meshes: &[Option<Rc<RefCell<MeshObj>>>],
    handle: Option<Rc<RefCell<MeshObj>>>,
    clone_source: &dyn Fn(&Rc<RefCell<MeshObj>>) -> Rc<RefCell<MeshObj>>,
    sink_attach: &mut dyn FnMut(u16, &Rc<RefCell<MeshObj>>),
    target_base_offset: usize,
    release_ref: &mut dyn FnMut(&Rc<RefCell<MeshObj>>) -> i32,
    us_index: u16,
) {
    let mut us_mesh = lookup_indices[us_index as usize];
    if us_mesh as usize >= element_count {
        us_mesh = (element_count - 1) as u16;
    }
    let pk_out = match handle {
        Some(h) => Some(h),
        None => match &source_meshes[us_mesh as usize] {
            Some(src) => Some(clone_source(src)),
            None => None,
        },
    };
    if let Some(mesh) = pk_out {
        {
            let mut m = mesh.borrow_mut();
            m.flags |= 1;
            m.start_calls += 1;
        }
        sink_attach(us_index, &mesh);
        mesh.borrow_mut().target_offset = Some(target_base_offset + 0x9c);
        if release_ref(&mesh) == 0 {
            mesh.borrow_mut().destroyed = true;
        }
    }
}

