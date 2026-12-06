//! IDENT146 スタンドイン保持の下書き（ident146_unk_havok_b）。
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

/// VA 0x0091dde0: getter (real method name Get): return *(int*)(this+0x30)
/// 原典の仮名は `GetterCAC990`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00ca0000_o2.cpp（台帳 ledger-G348.tsv 行 291）
pub struct Standin91dde0 { storage: Vec<u8>, }
impl Standin91dde0 {
    /// 全ゼロ初期化した保持領域（52 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 52], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0091dde0）: getter (real method name Get): return *(int*)(this+0x30)
    pub fn get_i32_at_0x30(&self) -> i32 {
        read_i32(&self.storage, 0x30)
    }
}

/// VA 0x00959c80: fastcall with explicit self: *(float*)(self+0xf8) = arg
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00cc0000_o2.cpp（台帳 ledger-G349.tsv 行 150）
pub struct Standin959c80 { storage: Vec<u8>, }
impl Standin959c80 {
    /// 全ゼロ初期化した保持領域（252 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 252], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00959c80）: fastcall with explicit self: *(float*)(self+0xf8) = arg
    pub fn set_f32_at_0xf8_on_self_bytes(self_bytes: &mut [u8], value: f32) {
        write_f32(self_bytes, 0xf8, value);
    }
}

/// VA 0x00959f80: getter: return *(int*)(this+0xe0)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00cc0000_o2.cpp（台帳 ledger-G349.tsv 行 153）
pub struct Standin959f80 { storage: Vec<u8>, }
impl Standin959f80 {
    /// 全ゼロ初期化した保持領域（228 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 228], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00959f80）: getter: return *(int*)(this+0xe0)
    pub fn get_i32_at_0xe0(&self) -> i32 {
        read_i32(&self.storage, 0xe0)
    }
}

/// VA 0x0095a000: twin getter: return *(int*)(this+0xe8)
/// 原典の仮名は `F3Twin_0095a000`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00cc0000_o2.cpp（台帳 ledger-G349.tsv 行 155）
pub struct Standin95a000 { storage: Vec<u8>, }
impl Standin95a000 {
    /// 全ゼロ初期化した保持領域（236 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 236], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0095a000）: twin getter: return *(int*)(this+0xe8)
    pub fn get_i32_at_0xe8(&self) -> i32 {
        read_i32(&self.storage, 0xe8)
    }
}

/// VA 0x009b0620: twin getter: return the int field `value` of the base stand-in
/// 原典の仮名は `F3Twin_009b0620`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00d40000_o2.cpp（台帳 ledger-G349.tsv 行 328）
pub struct Standin9b0620 { storage: Vec<u8>, }
impl Standin9b0620 {
    /// 全ゼロ初期化した保持領域（24 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 24], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x009b0620）: twin getter: return the int field `value` of the base stand-in
    pub fn get_i32_at_0x14(&self) -> i32 {
        read_i32(&self.storage, 0x14)
    }
}

/// VA 0x009e27e0: twin getter: return the float field `value` of the base stand-in
/// 原典の仮名は `F3Twin_009e27e0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00d40000_o2.cpp（台帳 ledger-G349.tsv 行 364）
pub struct Standin9e27e0 { storage: Vec<u8>, }
impl Standin9e27e0 {
    /// 全ゼロ初期化した保持領域（28 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 28], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x009e27e0）: twin getter: return the float field `value` of the base stand-in
    pub fn get_f32_at_0x18(&self) -> f32 {
        read_f32(&self.storage, 0x18)
    }
}

/// VA 0x009e5240: twin function, fastcall with explicit self: return *(float*)(self+0x14)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00d40000_o2.cpp（台帳 ledger-G349.tsv 行 371）
pub struct Standin9e5240 { storage: Vec<u8>, }
impl Standin9e5240 {
    /// 全ゼロ初期化した保持領域（24 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 24], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x009e5240）: twin function, fastcall with explicit self: return *(float*)(self+0x14)
    pub fn get_f32_at_0x14_from_self_bytes(self_bytes: &[u8], _ignored: i32) -> f32 {
        read_f32(self_bytes, 0x14)
    }
}

/// VA 0x00a6abc0: twin getter: return *(int*)(this+0x9c)
/// 原典の仮名は `F3Twin_00a6abc0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00de0000_o2.cpp（台帳 ledger-G351.tsv 行 119）
pub struct StandinA6abc0 { storage: Vec<u8>, }
impl StandinA6abc0 {
    /// 全ゼロ初期化した保持領域（160 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 160], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00a6abc0）: twin getter: return *(int*)(this+0x9c)
    pub fn get_i32_at_0x9c(&self) -> i32 {
        read_i32(&self.storage, 0x9c)
    }
}

/// VA 0x00a811f0: twin getter: return the int field `value` of the base stand-in
/// 原典の仮名は `F3Twin_00a811f0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00d40000_o2.cpp（台帳 ledger-G349.tsv 行 400）
pub struct StandinA811f0 { storage: Vec<u8>, }
impl StandinA811f0 {
    /// 全ゼロ初期化した保持領域（24 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 24], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00a811f0）: twin getter: return the int field `value` of the base stand-in
    pub fn get_i32_at_0x14(&self) -> i32 {
        read_i32(&self.storage, 0x14)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_va0091dde0() {
    let mut s = vec![0u8; 0x34]; s[0x30..0x34].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin91dde0::from_storage(s).get_i32_at_0x30(), -12345);
    }
    #[test]
    fn row_va00959c80() {
    let mut s = vec![0u8; 0xfc]; Standin959c80::set_f32_at_0xf8_on_self_bytes(&mut s, 9.5);
    assert_eq!(read_f32(&s, 0xf8), 9.5);
    }
    #[test]
    fn row_va00959f80() {
    let mut s = vec![0u8; 0xe4]; s[0xe0..0xe4].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin959f80::from_storage(s).get_i32_at_0xe0(), -12345);
    }
    #[test]
    fn row_va0095a000() {
    let mut s = vec![0u8; 0xec]; s[0xe8..0xec].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin95a000::from_storage(s).get_i32_at_0xe8(), -12345);
    }
    #[test]
    fn row_va009b0620() {
    let mut s = vec![0u8; 0x18]; s[0x14..0x18].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin9b0620::from_storage(s).get_i32_at_0x14(), -12345);
    }
    #[test]
    fn row_va009e27e0() {
    let mut s = vec![0u8; 0x1c]; s[0x18..0x1c].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin9e27e0::from_storage(s).get_f32_at_0x18(), -2.5);
    }
    #[test]
    fn row_va009e5240() {
    let mut s = vec![0u8; 0x18]; s[0x14..0x18].copy_from_slice(&0.75f32.to_le_bytes());
    assert_eq!(Standin9e5240::get_f32_at_0x14_from_self_bytes(&s, 0), 0.75);
    }
    #[test]
    fn row_va00a6abc0() {
    let mut s = vec![0u8; 0xa0]; s[0x9c..0xa0].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(StandinA6abc0::from_storage(s).get_i32_at_0x9c(), -12345);
    }
    #[test]
    fn row_va00a811f0() {
    let mut s = vec![0u8; 0x18]; s[0x14..0x18].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(StandinA811f0::from_storage(s).get_i32_at_0x14(), -12345);
    }
}
