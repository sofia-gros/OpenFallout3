//! 16 バイト境界アライン確保、フラグ初期化、ペア要素の書き込み、
//! 2 段間接ルックアップ、シングルトンの遅延取得、定数ブロックの
//! 初期化など、レイアウトに密着した小さな行群。
//!
//! 部分着地: 仮想関数テーブル差し替えを伴う 3 行は、テーブル実体が
//! 後段接続のため、差し替え先を名前つきシームとして残し、
//! 「テーブル設定 → 初期化シーム呼び出し」の順序だけを着地させる。

use std::alloc::{alloc, Layout};

/// 16 バイト境界に揃えた領域を確保する。
///
/// 手順: 要求サイズ + 16 バイトを確保し、切り上げで揃えた位置まで
/// 前進させ、前進量を直前の 1 バイトへ記録して、その位置を返す。
/// 確保に失敗した場合は null を返す。
///
/// # Safety
/// 戻り値の解放は、記録された前進量を使って元の確保先頭へ戻して
/// から行うこと。
pub unsafe fn aligned_alloc_16(size: usize) -> *mut u8 {
    let layout = match Layout::from_size_align(size + 16, 1) {
        Ok(l) => l,
        Err(_) => return std::ptr::null_mut(),
    };
    let raw = alloc(layout);
    if raw.is_null() {
        return raw;
    }
    let pad = 16 - ((raw as usize) & 15);
    let aligned = raw.add(pad);
    *aligned.sub(1) = pad as u8;
    aligned
}

/// フラグ対の保持体。未初期化フラグと初期化済みフラグを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagPair {
    /// 値フィールド（初期化で 1 が立つ）。
    pub value_flag: u8,
    /// 初期化済みフラグ。
    pub initialized_flag: u8,
}

impl FlagPair {
    /// 初期化済みでなければ、値 → 初期化済みの順に両方へ 1 を立てる。
    pub fn initialize_once(&mut self) {
        if self.initialized_flag == 0 {
            self.value_flag = 1;
            self.initialized_flag = 1;
        }
    }
}

/// 浮動小数のペア要素列。
#[derive(Clone, Debug, Default)]
pub struct FloatPairTable {
    /// (a, b) の要素列。
    pub entries: Vec<(f32, f32)>,
}

impl FloatPairTable {
    /// 要素 `index` へ (a, b) をそのまま書き込む。
    pub fn store_pair(&mut self, index: usize, a: f32, b: f32) {
        self.entries[index] = (a, b);
    }
}

/// 2 段間接ルックアップ。中間テーブルが負なら 0、そうでなければ
/// 値テーブルの該当要素を返す。
pub fn chained_lookup(mid_table: &[i32], value_table: &[i32], index: usize) -> i32 {
    let j = mid_table[index];
    if j < 0 {
        return 0;
    }
    value_table[j as usize]
}

/// シングルトン保持体。内部ポインタがあればそれを、無ければ
/// 既定シングルトンの識別子を返す。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SingletonHolder {
    /// 内部ポインタ（0 = 未設定）。
    pub pointer: usize,
    /// 既定シングルトンの識別子。
    pub fallback: usize,
}

impl SingletonHolder {
    /// 内部ポインタ優先で取得する。
    pub fn get_or_fallback(&self) -> usize {
        if self.pointer != 0 {
            self.pointer
        } else {
            self.fallback
        }
    }
}

/// 4 つの真偽フラグからなる定数ブロック。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagBlock {
    /// フラグ A。
    pub a: bool,
    /// フラグ B。
    pub b: bool,
    /// フラグ C。
    pub c: bool,
    /// フラグ D。
    pub d: bool,
}

impl FlagBlock {
    /// (false, true, false, true) の順序で一括代入する。
    pub fn init_constants(&mut self) {
        self.a = false;
        self.b = true;
        self.c = false;
        self.d = true;
    }
}

/// 真偽フィールド 1 つの保持体。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoolField {
    /// 真偽フィールド。
    pub flag: u8,
}

impl BoolField {
    /// フィールドが 0 かどうかを返す。
    pub fn is_zero(&self) -> bool {
        self.flag == 0
    }
}

/// インデックスを 1 つ進め、上限以上なら -1 に落として返す。
pub fn advance_index(index: i32, count: i32) -> i32 {
    let mut i = index;
    i += 1;
    if i >= count {
        i = -1;
    }
    i
}

/// テーブル差し替え初期化のシーム。差し替えと初期化呼び出しを担う。
pub trait VtableInit {
    /// テーブルを設定する。
    fn set_vtable(&mut self, table_id: u32);
    /// 初期化処理を呼ぶ。
    fn run_init(&mut self);
}

/// テーブルを設定してから初期化を呼ぶ（初期化行その 1）。
pub fn vtable_init_first(target: &mut dyn VtableInit, table_id: u32) {
    target.set_vtable(table_id);
    target.run_init();
}

/// テーブルを設定してから初期化を呼ぶ（初期化行その 2）。
pub fn vtable_init_second(target: &mut dyn VtableInit, table_id: u32) {
    target.set_vtable(table_id);
    target.run_init();
}

/// テーブルを設定してから初期化を呼ぶ（初期化行その 3）。
pub fn vtable_init_third(target: &mut dyn VtableInit, table_id: u32) {
    target.set_vtable(table_id);
    target.run_init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligned_alloc_records_pad_and_aligns() {
        unsafe {
            let p = aligned_alloc_16(32);
            assert!(!p.is_null());
            assert_eq!((p as usize) & 15, 0);
            let pad = *p.sub(1) as usize;
            assert!((1..=16).contains(&pad));
            let raw = p.sub(pad);
            std::alloc::dealloc(raw, Layout::from_size_align(48, 1).unwrap());
        }
    }

    #[test]
    fn flag_pair_initializes_once_in_order() {
        let mut flags = FlagPair::default();
        flags.initialize_once();
        assert_eq!((flags.value_flag, flags.initialized_flag), (1, 1));
        flags.value_flag = 9;
        flags.initialize_once();
        assert_eq!(flags.value_flag, 9);
    }

    #[test]
    fn chained_lookup_negative_mid_returns_zero() {
        assert_eq!(chained_lookup(&[2, -1], &[10, 20, 30], 0), 30);
        assert_eq!(chained_lookup(&[2, -1], &[10, 20, 30], 1), 0);
    }

    #[test]
    fn singleton_and_flag_block_and_index_rules() {
        assert_eq!(
            SingletonHolder {
                pointer: 0,
                fallback: 77
            }
            .get_or_fallback(),
            77
        );
        assert_eq!(
            SingletonHolder {
                pointer: 5,
                fallback: 77
            }
            .get_or_fallback(),
            5
        );
        let mut block = FlagBlock::default();
        block.init_constants();
        assert_eq!(
            (block.a, block.b, block.c, block.d),
            (false, true, false, true)
        );
        assert!(BoolField { flag: 0 }.is_zero());
        assert!(!BoolField { flag: 3 }.is_zero());
        assert_eq!(advance_index(0, 3), 1);
        assert_eq!(advance_index(2, 3), -1);
    }
}
