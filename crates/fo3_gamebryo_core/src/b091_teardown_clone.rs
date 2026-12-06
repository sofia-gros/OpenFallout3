//! 破棄・複製（clone）系の下書き。

use crate::b091_refcore::RefObjCore;

/// 構築時のゼロ初期化（ledger-G345:237）:
/// vtable トークンを置き、8 つのフィールドを 0 にする。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZeroInitObject {
    /// vtable トークン。
    pub vtable_token: usize,
    /// フィールド列。
    pub fields: [i32; 8],
}

impl ZeroInitObject {
    /// 構築する。
    pub fn new(vtable_token: usize) -> Self {
        Self { vtable_token, fields: [0; 8] }
    }
}

/// 6 ポインタの解放（ledger-G345:238）:
/// vtable トークンを置き直し、6 つのポインタを順に解放シームへ渡す。
pub fn free_six_pointers(
    vtable_slot: &mut usize,
    vtable_token: usize,
    pointers: [usize; 6],
    mut free: impl FnMut(usize),
) {
    *vtable_slot = vtable_token;
    for p in pointers {
        free(p);
    }
}

/// ジオメトリデータ破棄（ledger-G345:277）:
/// 旧ポインタを先に読み、vtable を置き、解放列を順に実行し、
/// 条件付き解放 4 件の後、ジオメトリ破棄シームを呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeometryTeardown {
    /// 各ポインタフィールド。
    pub ptrs: [usize; 9],
    /// vtable トークンが置かれたか。
    pub vtable_replaced: bool,
}

impl GeometryTeardown {
    /// フィールド順: [0]=先読み解放, [1..3]=無条件解放列,
    /// [4],[5]=メモリ解放, [6],[7],[8]=条件付き解放の対象外含む。
    /// トレース順は free(4c), free(54), dealloc(58), free(5c), dealloc(60),
    /// dealloc(44 if), dealloc(48 if), free(64 if), free(68 if) のため
    /// 入力はその順序の 9 要素として受け取る。
    pub fn teardown(
        &mut self,
        mut free: impl FnMut(usize),
        mut dealloc: impl FnMut(usize),
        mut destroy_geometry: impl FnMut(),
    ) {
        let old = self.ptrs[0];
        self.vtable_replaced = true;
        free(old);
        free(self.ptrs[1]);
        dealloc(self.ptrs[2]);
        free(self.ptrs[3]);
        dealloc(self.ptrs[4]);
        if self.ptrs[5] != 0 {
            dealloc(self.ptrs[5]);
        }
        if self.ptrs[6] != 0 {
            dealloc(self.ptrs[6]);
        }
        if self.ptrs[7] != 0 {
            free(self.ptrs[7]);
        }
        if self.ptrs[8] != 0 {
            free(self.ptrs[8]);
        }
        destroy_geometry();
    }
}

/// 文字列スタブ破棄（ledger-G345:279）:
/// vtable を置き、スタブシームを呼び、保持ポインタが空 sentinel と
/// 異なれば解放関数シームを呼び、vtable を基底へ戻し、グローバルへも呼ぶ。
pub fn teardown_string_stub(
    held: usize,
    empty_sentinel: usize,
    global_token: usize,
    mut call_stub: impl FnMut(),
    mut set_vtable: impl FnMut(u8),
    mut free_fn: impl FnMut(usize),
) {
    set_vtable(1);
    call_stub();
    if held != empty_sentinel {
        free_fn(held);
    }
    set_vtable(2);
    free_fn(global_token);
}

/// リンク ID 集合への登録（ledger-G345:280）:
/// 基底 vtable と参照 0 で初期化し、グローバルカウンタを加算し、
/// vtable を差し替え、ハンドルを空トークンで初期化してから複製し、
/// 容量不足なら倍増（0 なら 1）して再確保シームを呼び、末尾へ追加する。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkRegistry {
    /// 登録済みオブジェクト識別子列。
    pub entries: Vec<i32>,
    /// 容量。
    pub capacity: u32,
}

impl LinkRegistry {
    /// 登録する。`realloc(capacity)` が再確保シーム。
    pub fn register(
        &mut self,
        object_id: i32,
        mut realloc: impl FnMut(u32),
    ) {
        if self.entries.len() as u32 == self.capacity {
            let new_capacity = if self.capacity > 0 {
                self.capacity + self.capacity
            } else {
                1
            };
            self.capacity = new_capacity;
            realloc(new_capacity);
        }
        self.entries.push(object_id);
    }
}

/// 新規オブジェクトの基底初期化（ledger-G345:280 の前半）:
/// vtable トークン列と参照カウント・ハンドルの初期状態を返す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredObject {
    /// vtable 段階（0=基底, 1=派生）。
    pub vtable_stage: u8,
    /// 参照カウント。
    pub ref_count: i32,
    /// ハンドル値。
    pub handle_value: usize,
}

impl RegisteredObject {
    /// 構築する。グローバル加算シームを 1 回呼ぶ。
    pub fn new(source_handle: usize, mut increment_global: impl FnMut()) -> Self {
        let mut obj = Self { vtable_stage: 0, ref_count: 0, handle_value: 0 };
        increment_global();
        obj.vtable_stage = 1;
        obj.handle_value = source_handle;
        obj
    }
}

/// 方向光の複製（ledger-G345:286）:
/// 基底複製シームの後、6 つの浮動小数フィールドを順に複製する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DirectionalLightFields {
    /// フィールド列 (fc, 100, 104, 108, 10c, 110)。
    pub fields: [f32; 6],
}

impl DirectionalLightFields {
    /// 複製する。
    pub fn clone_to(&self, dst: &mut Self, mut base_clone: impl FnMut(&Self, &mut Self)) {
        base_clone(self, dst);
        for i in 0..6 {
            dst.fields[i] = self.fields[i];
        }
    }
}

/// カリングプロパティの複製 1（ledger-G345:287）:
/// 基底複製シームの後、オフセット 0x18 の u16 を複製する。
pub fn clone_culling_u16(
    src: &[u8],
    dst: &mut [u8],
    mut base_clone: impl FnMut(&[u8], &mut [u8]),
) {
    base_clone(src, dst);
    dst[0x18] = src[0x18];
    dst[0x19] = src[0x19];
}

/// バイナリ追加データの複製（ledger-G345:291）:
/// 基底複製シームの後、オフセット 0x0c のポインタを複製する。
pub fn clone_binary_extra_ptr(
    src_ptr: usize,
    dst: &mut usize,
    mut base_clone: impl FnMut(),
) {
    base_clone();
    *dst = src_ptr;
}

/// カリングプロパティの複製 2（ledger-G345:292）:
/// 基底複製シームの後、3 つのフィールドを順に複製する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CullingFields {
    /// フィールド 18。
    pub f18: i32,
    /// フィールド 1c。
    pub f1c: i32,
    /// フィールド 20。
    pub f20: i32,
}

impl CullingFields {
    /// 複製する。
    pub fn clone_to(&self, dst: &mut Self, mut base_clone: impl FnMut(&Self, &mut Self)) {
        base_clone(self, dst);
        dst.f18 = self.f18;
        dst.f1c = self.f1c;
        dst.f20 = self.f20;
    }
}

/// 参照の借用確認用ダミー（型整合のため）。
pub fn _unused(_: &RefObjCore) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_six_order() {
        let mut slot = 0;
        let mut freed = Vec::new();
        free_six_pointers(&mut slot, 55, [1, 2, 3, 4, 5, 6], |p| freed.push(p));
        assert_eq!(slot, 55);
        assert_eq!(freed, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn geometry_teardown_conditions() {
        let mut g = GeometryTeardown { ptrs: [10, 11, 12, 13, 14, 0, 16, 0, 18], vtable_replaced: false };
        let events = std::cell::RefCell::new(Vec::new());
        g.teardown(|p| events.borrow_mut().push(("f", p)), |p| events.borrow_mut().push(("d", p)), || events.borrow_mut().push(("g", 0)));
        assert_eq!(*events.borrow(), vec![
            ("f", 10), ("f", 11), ("d", 12), ("f", 13), ("d", 14),
            ("d", 16), ("f", 18), ("g", 0),
        ]);
        assert!(g.vtable_replaced);
    }

    #[test]
    fn registry_growth() {
        let mut reg = LinkRegistry::default();
        let mut caps = Vec::new();
        for i in 0..3 {
            reg.register(i, |c| caps.push(c));
        }
        assert_eq!(reg.entries, vec![0, 1, 2]);
        assert_eq!(caps, vec![1, 2, 4]);
        assert_eq!(reg.capacity, 4);
    }

    #[test]
    fn clone_fields() {
        let src = DirectionalLightFields { fields: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0] };
        let mut dst = DirectionalLightFields::default();
        src.clone_to(&mut dst, |_, _| {});
        assert_eq!(dst.fields, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let c = CullingFields { f18: 1, f1c: 2, f20: 3 };
        let mut cd = CullingFields::default();
        c.clone_to(&mut cd, |_, _| {});
        assert_eq!(cd, c);
    }

    #[test]
    fn string_stub_sentinel() {
        let mut freed = Vec::new();
        let mut stages = Vec::new();
        teardown_string_stub(100, 100, 999, || {}, |s| stages.push(s), |p| freed.push(p));
        assert_eq!(freed, vec![999]);
        teardown_string_stub(50, 100, 999, || {}, |s| stages.push(s), |p| freed.push(p));
        assert_eq!(freed, vec![999, 50, 999]);
        assert_eq!(stages, vec![1, 2, 1, 2]);
    }
}
