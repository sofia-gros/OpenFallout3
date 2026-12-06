//! IDENT146 スタンドイン保持の下書き（ident146_unk_game_b）。
//!
//! 根拠: 原典の各 VA におけるバイト検証済み本体（IDENT146 再確認 classified.json）。
//! 各保持型は原典の仮名に対応するスタンドインであり、実在クラスへの対応づけはしていない（所属未確定）。

fn read_i32(b: &[u8], o: usize) -> i32 { i32::from_le_bytes(b[o..o+4].try_into().unwrap()) }
fn read_u32(b: &[u8], o: usize) -> u32 { u32::from_le_bytes(b[o..o+4].try_into().unwrap()) }
fn read_f32(b: &[u8], o: usize) -> f32 { f32::from_le_bytes(b[o..o+4].try_into().unwrap()) }
fn read_i16(b: &[u8], o: usize) -> i16 { i16::from_le_bytes(b[o..o+2].try_into().unwrap()) }
fn read_u16(b: &[u8], o: usize) -> u16 { u16::from_le_bytes(b[o..o+2].try_into().unwrap()) }
fn read_usize(b: &[u8], o: usize) -> usize { usize::from_le_bytes(b[o..o+8].try_into().unwrap()) }
fn write_i32(b: &mut [u8], o: usize, v: i32) { b[o..o+4].copy_from_slice(&v.to_le_bytes()); }
fn write_f32(b: &mut [u8], o: usize, v: f32) { b[o..o+4].copy_from_slice(&v.to_le_bytes()); }

/// VA 0x005010d0: getter: return *(float*)(this+0xc8)
/// 原典の仮名は `WorldSpace1313`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00500000_o2.cpp（台帳 ledger-S007.tsv 行 19）
pub struct Standin5010d0 { storage: Vec<u8>, }
impl Standin5010d0 {
    /// 全ゼロ初期化した保持領域（204 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 204], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x005010d0）: getter: return *(float*)(this+0xc8)
    pub fn get_f32_at_0xc8(&self) -> f32 {
        read_f32(&self.storage, 0xc8)
    }
}

/// VA 0x005010e0: getter: return *(float*)(this+0xcc)
/// 原典の仮名は `WorldSpace1314`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00500000_o2.cpp（台帳 ledger-S007.tsv 行 20）
pub struct Standin5010e0 { storage: Vec<u8>, }
impl Standin5010e0 {
    /// 全ゼロ初期化した保持領域（208 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 208], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x005010e0）: getter: return *(float*)(this+0xcc)
    pub fn get_f32_at_0xcc(&self) -> f32 {
        read_f32(&self.storage, 0xcc)
    }
}

/// VA 0x00501200: getter: return *(int*)(this+0x70)
/// 原典の仮名は `S_00501200`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00500000_o2.cpp（台帳 ledger-S007.tsv 行 32）
pub struct Standin501200 { storage: Vec<u8>, }
impl Standin501200 {
    /// 全ゼロ初期化した保持領域（116 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 116], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00501200）: getter: return *(int*)(this+0x70)
    pub fn get_i32_at_0x70(&self) -> i32 {
        read_i32(&self.storage, 0x70)
    }
}

/// VA 0x005429f0: getter: return &m — address of the int at +0x34
/// 原典の仮名は `S_005429f0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00540000_o2.cpp（台帳 ledger-S009.tsv 行 40）
pub struct Standin5429f0 { storage: Vec<u8>, }
impl Standin5429f0 {
    /// 全ゼロ初期化した保持領域（56 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 56], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x005429f0）: getter: return &m — address of the int at +0x34
    pub fn field_bytes_at_0x34(&self) -> &[u8] {
        &self.storage[0x34..]
    }
}

/// VA 0x0054b770: getter: return (int)(short at +0x10)
/// 原典の仮名は `S_0054b770`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00540000_o2.cpp（台帳 ledger-S009.tsv 行 262）
pub struct Standin54b770 { storage: Vec<u8>, }
impl Standin54b770 {
    /// 全ゼロ初期化した保持領域（18 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 18], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0054b770）: getter: return (int)(short at +0x10)
    pub fn get_i16_at_0x10_widened(&self) -> i32 {
        read_i16(&self.storage, 0x10) as i32
    }
}

/// VA 0x0054bd60: getter: return *(char*)(this+0x28)
/// 原典の仮名は `S_0054bd60`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00540000_o2.cpp（台帳 ledger-S009.tsv 行 281）
pub struct Standin54bd60 { storage: Vec<u8>, }
impl Standin54bd60 {
    /// 全ゼロ初期化した保持領域（41 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 41], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0054bd60）: getter: return *(char*)(this+0x28)
    pub fn get_i8_at_0x28(&self) -> i8 {
        self.storage[0x28] as i8
    }
}

/// VA 0x0054bef0: getter: return (int)(unsigned char at +0x10)
/// 原典の仮名は `S_0054bef0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00540000_o2.cpp（台帳 ledger-S009.tsv 行 289）
pub struct Standin54bef0 { storage: Vec<u8>, }
impl Standin54bef0 {
    /// 全ゼロ初期化した保持領域（17 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 17], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0054bef0）: getter: return (int)(unsigned char at +0x10)
    pub fn get_u8_at_0x10_widened(&self) -> i32 {
        self.storage[0x10] as i32
    }
}

/// VA 0x0055c780: getter: return (int)(unsigned char at +0x60)
/// 原典の仮名は `S_0055c780`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00540000_o2.cpp（台帳 ledger-S009.tsv 行 534）
pub struct Standin55c780 { storage: Vec<u8>, }
impl Standin55c780 {
    /// 全ゼロ初期化した保持領域（97 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 97], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0055c780）: getter: return (int)(unsigned char at +0x60)
    pub fn get_u8_at_0x60_widened(&self) -> i32 {
        self.storage[0x60] as i32
    }
}

/// VA 0x005acce0: getter: return (int)(signed char at +0x00) — a state code compared against 0/2/... at call sites
/// 原典の仮名は `S_005acce0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_005a0000_o2.cpp（台帳 ledger-S012.tsv 行 238）
pub struct Standin5acce0 { storage: Vec<u8>, }
impl Standin5acce0 {
    /// 全ゼロ初期化した保持領域（1 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x005acce0）: getter: return (int)(signed char at +0x00) — a state code compared against 0/2/... at call sites
    pub fn get_i8_at_0x0_widened(&self) -> i32 {
        self.storage[0x0] as i8 as i32
    }
}

/// VA 0x005ad6b0: getter: return (int)(unsigned char at +0x00) — a type-tag byte read as `etype` at call sites
/// 原典の仮名は `S_005ad6b0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_005a0000_o2.cpp（台帳 ledger-S012.tsv 行 266）
pub struct Standin5ad6b0 { storage: Vec<u8>, }
impl Standin5ad6b0 {
    /// 全ゼロ初期化した保持領域（1 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x005ad6b0）: getter: return (int)(unsigned char at +0x00) — a type-tag byte read as `etype` at call sites
    pub fn get_u8_at_0x0_widened(&self) -> i32 {
        self.storage[0x0] as i32
    }
}

/// VA 0x005b8e30: getter (const): return *(unsigned int*)(this+0xfc)
/// 原典の仮名は `FieldOwner005b8e30`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_005a0000_o2.cpp（台帳 ledger-S012.tsv 行 412）
pub struct Standin5b8e30 { storage: Vec<u8>, }
impl Standin5b8e30 {
    /// 全ゼロ初期化した保持領域（256 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 256], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x005b8e30）: getter (const): return *(unsigned int*)(this+0xfc)
    pub fn get_u32_at_0xfc(&self) -> u32 {
        read_u32(&self.storage, 0xfc)
    }
}

/// VA 0x0061e7a0: getter: return *(char*)(this+0x21)
/// 原典の仮名は `S_0061e7a0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00600000_o2.cpp（台帳 ledger-S013.tsv 行 640）
pub struct Standin61e7a0 { storage: Vec<u8>, }
impl Standin61e7a0 {
    /// 全ゼロ初期化した保持領域（34 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 34], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0061e7a0）: getter: return *(char*)(this+0x21)
    pub fn get_i8_at_0x21(&self) -> i8 {
        self.storage[0x21] as i8
    }
}

/// VA 0x006ce2b0: getter: return *(unsigned char*)(this+0x248)
/// 原典の仮名は `Owner6ce2b0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_006c0000_o2.cpp（台帳 ledger-S016.tsv 行 230）
pub struct Standin6ce2b0 { storage: Vec<u8>, }
impl Standin6ce2b0 {
    /// 全ゼロ初期化した保持領域（585 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 585], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x006ce2b0）: getter: return *(unsigned char*)(this+0x248)
    pub fn get_u8_at_0x248(&self) -> u8 {
        self.storage[0x248]
    }
}

/// VA 0x00765430: getter: return *(float*)(this+0x640) (with a setter pair at the same offset)
/// 原典の仮名は `S_00765430`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00760000_o2.cpp（台帳 ledger-G020.tsv 行 60）
pub struct Standin765430 { storage: Vec<u8>, }
impl Standin765430 {
    /// 全ゼロ初期化した保持領域（1604 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1604], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00765430）: getter: return *(float*)(this+0x640) (with a setter pair at the same offset)
    pub fn get_f32_at_0x640(&self) -> f32 {
        read_f32(&self.storage, 0x640)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_va005010d0() {
    let mut s = vec![0u8; 0xcc]; s[0xc8..0xcc].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin5010d0::from_storage(s).get_f32_at_0xc8(), -2.5);
    }
    #[test]
    fn row_va005010e0() {
    let mut s = vec![0u8; 0xd0]; s[0xcc..0xd0].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin5010e0::from_storage(s).get_f32_at_0xcc(), -2.5);
    }
    #[test]
    fn row_va00501200() {
    let mut s = vec![0u8; 0x74]; s[0x70..0x74].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin501200::from_storage(s).get_i32_at_0x70(), -12345);
    }
    #[test]
    fn row_va005429f0() {
    let mut s = vec![0u8; 0x38]; s[0x34] = 0xab;
    assert_eq!(Standin5429f0::from_storage(s).field_bytes_at_0x34()[0], 0xab);
    }
    #[test]
    fn row_va0054b770() {
    let mut s = vec![0u8; 0x12]; s[0x10..0x12].copy_from_slice(&(-300i16).to_le_bytes());
    assert_eq!(Standin54b770::from_storage(s).get_i16_at_0x10_widened(), -300);
    }
    #[test]
    fn row_va0054bd60() {
    let mut s = vec![0u8; 0x29]; s[0x28] = 0xfb;
    assert_eq!(Standin54bd60::from_storage(s).get_i8_at_0x28(), -5);
    }
    #[test]
    fn row_va0054bef0() {
    let mut s = vec![0u8; 0x11]; s[0x10] = 173;
    assert_eq!(Standin54bef0::from_storage(s).get_u8_at_0x10_widened(), 173);
    }
    #[test]
    fn row_va0055c780() {
    let mut s = vec![0u8; 0x61]; s[0x60] = 173;
    assert_eq!(Standin55c780::from_storage(s).get_u8_at_0x60_widened(), 173);
    }
    #[test]
    fn row_va005acce0() {
    let mut s = vec![0u8; 0x1]; s[0x0] = 0xfe;
    assert_eq!(Standin5acce0::from_storage(s).get_i8_at_0x0_widened(), -2);
    }
    #[test]
    fn row_va005ad6b0() {
    let mut s = vec![0u8; 0x1]; s[0x0] = 173;
    assert_eq!(Standin5ad6b0::from_storage(s).get_u8_at_0x0_widened(), 173);
    }
    #[test]
    fn row_va005b8e30() {
    let mut s = vec![0u8; 0x100]; s[0xfc..0x100].copy_from_slice(&4000000000u32.to_le_bytes());
    assert_eq!(Standin5b8e30::from_storage(s).get_u32_at_0xfc(), 4000000000);
    }
    #[test]
    fn row_va0061e7a0() {
    let mut s = vec![0u8; 0x22]; s[0x21] = 0xfb;
    assert_eq!(Standin61e7a0::from_storage(s).get_i8_at_0x21(), -5);
    }
    #[test]
    fn row_va006ce2b0() {
    let mut s = vec![0u8; 0x249]; s[0x248] = 200;
    assert_eq!(Standin6ce2b0::from_storage(s).get_u8_at_0x248(), 200);
    }
    #[test]
    fn row_va00765430() {
    let mut s = vec![0u8; 0x644]; s[0x640..0x644].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin765430::from_storage(s).get_f32_at_0x640(), -2.5);
    }
}
