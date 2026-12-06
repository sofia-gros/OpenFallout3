//! 圧縮サンプル型高さフィールドのクラス補助（B013 残り分）。

/// バイトフラグ値。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ByteFlag(pub u8);

/// フラグ保持体。
pub struct FlagHolder {
    /// 保持フラグ。
    pub flag: u8,
}

impl FlagHolder {
    /// 保持フラグをそのまま返す。
    pub fn byte_flag(&self) -> ByteFlag {
        ByteFlag(self.flag)
    }
}

/// テーブル保持体。
pub struct TableHolder {
    /// テーブル値列。
    pub table: Vec<u16>,
    /// 行歩幅。
    pub row_stride: i32,
    /// 拡大係数。
    pub scale: f32,
    /// 加算値。
    pub offset: f32,
}

impl TableHolder {
    /// テーブル値へ拡大と加算を適用して返す。
    ///
    /// 位置は「行歩幅×行＋列」。
    pub fn table_value(&self, col: i32, row: i32) -> f32 {
        let v = self.table[(self.row_stride * row + col) as usize];
        (v as f32) * self.scale + self.offset
    }
}

/// 解放管理のシーム。
pub trait ReleaseManager {
    /// 領域を解放する。
    fn release(&mut self, ptr: i32, size: usize);
    /// オブジェクトを破棄する。
    fn destroy(&mut self, ptr: i32, kind: u16);
}

/// 破棄対象の状態。
#[derive(Debug, Clone, PartialEq)]
pub struct DestructibleState {
    /// 領域ポインタ値。
    pub region: i32,
    /// 容量状態（最上位ビットで解放省略、残りが要素数）。
    pub capacity_state: u32,
    /// 種別値。
    pub kind: u16,
    /// 基底破棄済みか。
    pub base_destroyed: bool,
}

/// 破棄処理（部分着地）。
///
/// 順序: 容量状態の最上位ビットが立っていなければ要素数の 2 倍サイズで
/// 解放し、領域と容量状態をリセットし、基底破棄（シーム相当の印）を
/// 行い、フラグの第 1 ビットが立っていれば破棄を呼ぶ。戻り値は対象自身
/// を表す真値。
pub fn destroy_heightfield_class(
    state: &mut DestructibleState,
    self_ptr: i32,
    flags: u32,
    manager: &mut dyn ReleaseManager,
) -> bool {
    if state.capacity_state & 0x8000_0000 == 0 {
        manager.release(state.region, ((state.capacity_state & 0x3fff_ffff) * 2) as usize);
    }
    state.region = 0;
    state.capacity_state = 0x8000_0000;
    state.base_destroyed = true;
    if flags & 1 != 0 {
        manager.destroy(self_ptr, state.kind);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn flag_and_table() {
        assert_eq!(FlagHolder { flag: 3 }.byte_flag(), ByteFlag(3));
        let t = TableHolder { table: vec![0, 10, 20, 30], row_stride: 2, scale: 0.5, offset: 1.0 };
        // 位置 2*1+1=3 → 30*0.5+1=16。
        assert_eq!(t.table_value(1, 1), 16.0);
    }

    struct Mgr {
        log: RefCell<Vec<String>>,
    }
    impl ReleaseManager for Mgr {
        fn release(&mut self, p: i32, s: usize) {
            self.log.borrow_mut().push(format!("rel{p}:{s}"));
        }
        fn destroy(&mut self, p: i32, k: u16) {
            self.log.borrow_mut().push(format!("des{p}:{k}"));
        }
    }

    #[test]
    fn destroy_order() {
        let mgr = Mgr { log: RefCell::new(vec![]) };
        let mut mgr = mgr;
        let mut state = DestructibleState { region: 8, capacity_state: 5, kind: 2, base_destroyed: false };
        assert!(destroy_heightfield_class(&mut state, 100, 1, &mut mgr));
        assert_eq!(*mgr.log.borrow(), vec!["rel8:10", "des100:2"]);
        assert_eq!(state.region, 0);
        assert_eq!(state.capacity_state, 0x8000_0000);
        assert!(state.base_destroyed);
    }
}
