//! 第一群その3: 大域代入・連鎖初期化・入力処理など。
//! 未同定の呼び先・大域値は seam として受け取る。
use super::m01::TableState;

/// 0x00aa5d10: 生成 seam の結果を大域スロットへ代入する。
pub fn global_assign_new(slot: &mut Option<u32>, create: &mut dyn FnMut() -> u32) {
    *slot = Some(create());
}

/// 0x00aa6460: 先行 seam を呼び、次に対象のスロット seam を呼び、0 を返す。
pub fn pre_then_slot(before: &mut dyn FnMut(), slot: &mut dyn FnMut()) -> i32 {
    before();
    slot();
    0
}

/// 0x00ab08a0: 生成し、固定の大域文字列値で名前設定 seam を呼び、生成物を返す。
pub fn create_named_fixed_a(
    fixed_name: u32,
    create: &mut dyn FnMut() -> u32,
    set_name: &mut dyn FnMut(u32),
) -> u32 {
    let obj = create();
    set_name(fixed_name);
    obj
}

/// 0x00ab0ca0: 比較 seam の結果を反転して返す。
pub fn negate_seam(other: u32, compare: &mut dyn FnMut(u32) -> bool) -> bool {
    !compare(other)
}

/// 連鎖初期化の状態（0x00ab5d60）。
pub type ChainState = TableState;

/// 0x00ab5d60 の本体: 初期化 seam へ 0 を渡し、テーブルを差し替え、自分を返す。
pub trait ChainInit {
    fn chain_init(&mut self, table_id: u32, init: &mut dyn FnMut(i32)) -> u32;
}

impl ChainInit for TableState {
    fn chain_init(&mut self, table_id: u32, init: &mut dyn FnMut(i32)) -> u32 {
        init(0);
        self.table = table_id;
        self.table
    }
}

/// 0x00ab7440: 入力処理 seam を呼び、入力サイズが16未満なら追加 seam を呼ぶ。
pub fn process_input(size: u32, process: &mut dyn FnMut(), small: &mut dyn FnMut()) {
    process();
    if size < 16 {
        small();
    }
}

/// 0x00aa97b0: 引数の値を先に設定 seam へ渡し、次に値と第2引数を通過 seam へ渡す。
pub fn value_then_pass(
    value: f32,
    second: u32,
    set_value: &mut dyn FnMut(f32),
    pass: &mut dyn FnMut(f32, u32),
) {
    set_value(value);
    pass(value, second);
}

/// 0x00aa97e0: 入力の値を先に設定 seam へ渡し、次に入力値とフラグを基底 seam へ渡す。
pub fn value_then_base_input(
    value: f32,
    flag: i32,
    set_value: &mut dyn FnMut(f32),
    base: &mut dyn FnMut(f32, i32),
) {
    set_value(value);
    base(value, flag);
}

/// 追加データの配列基底つき構築結果（0x00ab07b0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExtraConstructed {
    pub max_size: u16,
    pub grow_by: u16,
    pub size: u16,
    pub effective_size: u16,
}

/// 0x00ab07b0: 配列基底を (上限0, 増加1, 個数0, 実効0) で構築し、
/// 大域の固定文字列値で名前設定 seam を呼ぶ。
pub fn construct_extra(global_name: u32, set_name: &mut dyn FnMut(u32)) -> ExtraConstructed {
    let obj = ExtraConstructed { max_size: 0, grow_by: 1, size: 0, effective_size: 0 };
    set_name(global_name);
    obj
}

/// 0x00ab4100: 値がある場合だけメンバ seam へその値を渡す。
pub fn guarded_member_call(value: Option<u32>, call: &mut dyn FnMut(u32)) {
    if let Some(v) = value {
        call(v);
    }
}
