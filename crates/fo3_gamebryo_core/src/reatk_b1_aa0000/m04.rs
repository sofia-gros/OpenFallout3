//! 第一群その4: ストリーム読み書き・参照配列消去・削除つき破棄など。
//! 未同定の呼び先は seam として受け取る。
use super::m01::TableState;

/// 書き込みバッファ（0x00ab9310 / 0x00aadaf0 共通形）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WriteBuffer {
    pub position: u32,
}

/// デカール読み取りの seam 群（0x00ab96c0）。
pub struct DecalOps<'a> {
    pub base: &'a mut dyn FnMut(),
    pub read_u16: &'a mut dyn FnMut() -> u16,
    pub create_box: &'a mut dyn FnMut() -> usize,
    pub read_points: &'a mut dyn FnMut(bool, u16),
}

/// 0x00ab96c0: 基底読み取りを行い、個数を読み、個数の回数だけ
/// 「箱生成→その個数読み→第1点列読み→第2点列読み」を繰り返す。読んだ個数を返す。
pub fn decal_read(ops: &mut DecalOps) -> usize {
    (ops.base)();
    let count = (ops.read_u16)();
    let mut i = 0u16;
    while i < count {
        let _box_id = (ops.create_box)();
        let group_count = (ops.read_u16)();
        (ops.read_points)(false, group_count);
        (ops.read_points)(true, group_count);
        i += 1;
    }
    count as usize
}

/// 0x00ab42f0: 項目がある場合だけリスト追加 seam へ渡す。
pub fn guarded_list_add(item: Option<u32>, add: &mut dyn FnMut(u32)) {
    if let Some(v) = item {
        add(v);
    }
}

/// 0x00ab7ca0: 生成し、固定の大域文字列値で名前設定 seam を呼び、生成物を返す。
pub fn create_named_fixed_b(
    fixed_name: u32,
    create: &mut dyn FnMut() -> u32,
    set_name: &mut dyn FnMut(u32),
) -> u32 {
    let obj = create();
    set_name(fixed_name);
    obj
}

/// 0x00ab9310: 基底保存 seam を呼び、値を4バイトで書き、位置へ書き込み戻り値を加える。
pub fn save_value(
    buffer: &mut WriteBuffer,
    value: u32,
    base: &mut dyn FnMut(),
    write: &mut dyn FnMut(u32, u32) -> u32,
) {
    base();
    let written = write(value, 4);
    buffer.position += written;
}

/// 参照配列（0x00aaab30）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefArray {
    pub slots: Vec<Option<u32>>,
    pub effective_size: u32,
}

impl RefArray {
    /// 0x00aaab30: 全スロットを順に空にし（存在した要素は解放 seam へ渡す）、
    /// 個数と実効個数を 0 にする。
    pub fn clear(&mut self, release: &mut dyn FnMut(u32)) {
        for slot in self.slots.iter_mut() {
            if let Some(id) = slot.take() {
                release(id);
            }
        }
        self.effective_size = 0;
    }
}

/// 0x00aadaf0: 基底読み取り seam、ベクトル読み取り seam の順に呼び、
/// 値を4バイト読み、位置へ読み取り戻り値を加える。戻り値は読み取り戻り値。
pub fn load_value(
    buffer: &mut WriteBuffer,
    base: &mut dyn FnMut(),
    vector: &mut dyn FnMut(),
    read: &mut dyn FnMut(u32) -> u32,
) -> u32 {
    base();
    vector();
    let got = read(4);
    buffer.position += got;
    got
}

/// 0x00ab5db0 の本体: テーブル差し替え→基底破棄→フラグ bit0 があれば
/// サイズ 0xac で削除 seam を呼ぶ。自分（テーブル値）を返す。
pub trait ScalarDeleting {
    fn scalar_deleting(
        &mut self,
        table_id: u32,
        flags: u32,
        base: &mut dyn FnMut(),
        delete: &mut dyn FnMut(u32),
    ) -> u32;
}

impl ScalarDeleting for TableState {
    fn scalar_deleting(
        &mut self,
        table_id: u32,
        flags: u32,
        base: &mut dyn FnMut(),
        delete: &mut dyn FnMut(u32),
    ) -> u32 {
        self.table = table_id;
        base();
        if flags & 1 != 0 {
            delete(0xac);
        }
        self.table
    }
}

/// 0x00aa6080: 生成し、固定の大域文字列値で名前設定 seam を呼び、生成物を返す。
pub fn create_named_fixed_c(
    fixed_name: u32,
    create: &mut dyn FnMut() -> u32,
    set_name: &mut dyn FnMut(u32),
) -> u32 {
    let obj = create();
    set_name(fixed_name);
    obj
}

/// 0x00aab2b0: フラグ bit0 が立っていない場合だけ基底 seam へ (a, b) を転送する。
pub fn flag_clear_forward(flags: u8, a: i32, b: i32, forward: &mut dyn FnMut(i32, i32)) {
    if flags & 1 == 0 {
        forward(a, b);
    }
}
