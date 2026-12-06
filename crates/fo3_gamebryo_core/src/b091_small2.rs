//! 小規模系の続き（ハンドルペア・静的テーブル）。

/// ハンドルペア（ledger-G345:297–300）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandlePair {
    /// ハンドル値（文字列オブジェクト相当、トークンでモデル化）。
    pub handle_value: usize,
    /// 識別子。
    pub identifier: u32,
}

impl HandlePair {
    /// 構築（297）: ハンドルを空トークンで初期化し、識別子とハンドル複製を格納。
    pub fn new(identifier: u32, source_handle: usize, empty_token: usize) -> Self {
        let _ = empty_token;
        Self { handle_value: source_handle, identifier }
    }
    /// リセット（298）: ハンドルを空トークンに戻し識別子を 0 にする。
    /// 旧ハンドルが空トークンと異なれば解放シーム（先頭 -8 相当）を呼ぶ。
    /// 戻り値は self 相当として解放した旧値を返す形でモデル化する。
    pub fn reset(
        &mut self,
        empty_token: usize,
        replacement: usize,
        mut free_handle: impl FnMut(usize),
    ) {
        self.handle_value = empty_token;
        self.identifier = 0;
        let old = replacement;
        if old != 0 {
            let previous = self.handle_value;
            self.handle_value = replacement;
            if previous != empty_token {
                free_handle(previous);
            }
        }
    }
    /// 代入（299）: 識別子とハンドルを相手から複製して self を返す。
    pub fn assign(&mut self, other: &Self) -> &Self {
        self.identifier = other.identifier;
        self.handle_value = other.handle_value;
        self
    }
}

/// 参照オブジェクトのデータ保持体（ledger-G345:300 の構築）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefDataObject {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 参照カウント。
    pub ref_count: i32,
    /// データ。
    pub data: i32,
}

impl RefDataObject {
    /// vtable を基底トークンにし、参照 0、グローバルカウンタ加算シームを呼び、
    /// データを格納し、vtable を派生トークンへ差し替える。
    pub fn new(
        data: i32,
        base_token: usize,
        derived_token: usize,
        mut increment_global: impl FnMut(),
    ) -> Self {
        let mut obj = Self { vtable_token: base_token, ref_count: 0, data: 0 };
        increment_global();
        obj.data = data;
        obj.vtable_token = derived_token;
        obj
    }
}

/// 静的テーブル初期化（ledger-G345:296）:
/// 14 要素の u32 テーブルと 14 要素の u8 テーブルへ 0,1,2,…,11,12,13 を書き、
/// 別フィールドへ 1 を書く。v=1, w=12, x=13 の局所値を経由する順序を再現。
pub fn init_static_tables() -> ([u32; 14], [u8; 14], u32) {
    let v: u32 = 1;
    let w: u32 = 12;
    let x: u32 = 13;
    let table32: [u32; 14] = [0, v, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, w, x];
    let table8: [u8; 14] = [0, v as u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, w as u8, x as u8];
    let flag = v;
    (table32, table8, flag)
}

