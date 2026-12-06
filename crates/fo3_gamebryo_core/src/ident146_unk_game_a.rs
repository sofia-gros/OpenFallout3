//! IDENT146 スタンドイン保持の下書き（ident146_unk_game_a）。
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

/// VA 0x00422880: getter: return (int)(unsigned short at +0x0e)
/// 原典の仮名は `S_00422880`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00420000_o2.cpp（台帳 ledger-S002.tsv 行 70）
pub struct Standin422880 { storage: Vec<u8>, }
impl Standin422880 {
    /// 全ゼロ初期化した保持領域（16 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 16], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00422880）: getter: return (int)(unsigned short at +0x0e)
    pub fn get_u16_at_0xe_widened(&self) -> i32 {
        read_u16(&self.storage, 0xe) as i32
    }
}

/// VA 0x004343d0: getter: return *(int*)(this+0xb8)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00420000_o2.cpp（台帳 ledger-S002.tsv 行 462）
pub struct Standin4343d0 { storage: Vec<u8>, }
impl Standin4343d0 {
    /// 全ゼロ初期化した保持領域（188 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 188], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004343d0）: getter: return *(int*)(this+0xb8)
    pub fn get_i32_at_0xb8(&self) -> i32 {
        read_i32(&self.storage, 0xb8)
    }
}

/// VA 0x0043c5f0: getter (const): return *(unsigned int*)(this+0x174)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00420000_o2.cpp（台帳 ledger-S002.tsv 行 576）
pub struct Standin43c5f0 { storage: Vec<u8>, }
impl Standin43c5f0 {
    /// 全ゼロ初期化した保持領域（376 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 376], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0043c5f0）: getter (const): return *(unsigned int*)(this+0x174)
    pub fn get_u32_at_0x174(&self) -> u32 {
        read_u32(&self.storage, 0x174)
    }
}

/// VA 0x004750a0: getter: return (int)(short at +0x00)
/// 原典の仮名は `S_004750a0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00460000_o2.cpp（台帳 ledger-G011.tsv 行 244）
pub struct Standin4750a0 { storage: Vec<u8>, }
impl Standin4750a0 {
    /// 全ゼロ初期化した保持領域（2 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 2], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004750a0）: getter: return (int)(short at +0x00)
    pub fn get_i16_at_0x0_widened(&self) -> i32 {
        read_i16(&self.storage, 0x0) as i32
    }
}

/// VA 0x004750b0: getter: return (int)(short at +0x02)
/// 原典の仮名は `S_004750b0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00460000_o2.cpp（台帳 ledger-G011.tsv 行 245）
pub struct Standin4750b0 { storage: Vec<u8>, }
impl Standin4750b0 {
    /// 全ゼロ初期化した保持領域（4 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 4], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004750b0）: getter: return (int)(short at +0x02)
    pub fn get_i16_at_0x2_widened(&self) -> i32 {
        read_i16(&self.storage, 0x2) as i32
    }
}

/// VA 0x004bc700: getter: return (int)(byte at +0x11d)
/// 原典の仮名は `Stub004bc700`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004a0000_o2.cpp（台帳 ledger-S004.tsv 行 579）
pub struct Standin4bc700 { storage: Vec<u8>, }
impl Standin4bc700 {
    /// 全ゼロ初期化した保持領域（286 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 286], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004bc700）: getter: return (int)(byte at +0x11d)
    pub fn get_u8_at_0x11d_widened(&self) -> i32 {
        self.storage[0x11d] as i32
    }
}

/// VA 0x004bc710: getter: return (int)(unsigned char at +0x101)
/// 原典の仮名は `StandIn`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004a0000_o2.cpp（台帳 ledger-S004.tsv 行 580）
pub struct Standin4bc710 { storage: Vec<u8>, }
impl Standin4bc710 {
    /// 全ゼロ初期化した保持領域（258 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 258], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004bc710）: getter: return (int)(unsigned char at +0x101)
    pub fn get_u8_at_0x101_widened(&self) -> i32 {
        self.storage[0x101] as i32
    }
}

/// VA 0x004c0150: getter: return the float field of the object (wave-2 offset +0x28)
/// 原典の仮名は `S_004c0150`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004c0000_o2.cpp（台帳 ledger-S005.tsv 行 4）
pub struct Standin4c0150 { storage: Vec<u8>, }
impl Standin4c0150 {
    /// 全ゼロ初期化した保持領域（44 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 44], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004c0150）: getter: return the float field of the object (wave-2 offset +0x28)
    pub fn get_f32_at_0x28(&self) -> f32 {
        read_f32(&self.storage, 0x28)
    }
}

/// VA 0x004c0160: getter: return the float field (wave-2 offset +0x3c)
/// 原典の仮名は `S_004c0160`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004c0000_o2.cpp（台帳 ledger-S005.tsv 行 5）
pub struct Standin4c0160 { storage: Vec<u8>, }
impl Standin4c0160 {
    /// 全ゼロ初期化した保持領域（64 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 64], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004c0160）: getter: return the float field (wave-2 offset +0x3c)
    pub fn get_f32_at_0x3c(&self) -> f32 {
        read_f32(&self.storage, 0x3c)
    }
}

/// VA 0x004c0170: getter: return the float field (wave-2 offset +0x38)
/// 原典の仮名は `S_004c0170`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004c0000_o2.cpp（台帳 ledger-S005.tsv 行 6）
pub struct Standin4c0170 { storage: Vec<u8>, }
impl Standin4c0170 {
    /// 全ゼロ初期化した保持領域（60 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 60], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004c0170）: getter: return the float field (wave-2 offset +0x38)
    pub fn get_f32_at_0x38(&self) -> f32 {
        read_f32(&self.storage, 0x38)
    }
}

/// VA 0x004d2b10: getter: return (int)(unsigned char at +0x1c)
/// 原典の仮名は `S_004d2b10`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004c0000_o2.cpp（台帳 ledger-S005.tsv 行 191）
pub struct Standin4d2b10 { storage: Vec<u8>, }
impl Standin4d2b10 {
    /// 全ゼロ初期化した保持領域（29 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 29], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004d2b10）: getter: return (int)(unsigned char at +0x1c)
    pub fn get_u8_at_0x1c_widened(&self) -> i32 {
        self.storage[0x1c] as i32
    }
}

/// VA 0x004d2b20: getter: return the char field at +0x1f
/// 原典の仮名は `S_004d2b20`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。所有側は使用箇所から確定しているが、このフィールドの意味は未確定（発明しない）。フィールド名はオフセット基準の記述名。
/// 出典ファイル: src/f3staging/f3blk_004c0000_o2.cpp（台帳 ledger-S005.tsv 行 192）
pub struct Standin4d2b20 { storage: Vec<u8>, }
impl Standin4d2b20 {
    /// 全ゼロ初期化した保持領域（32 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 32], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004d2b20）: getter: return the char field at +0x1f
    pub fn get_i8_at_0x1f(&self) -> i8 {
        self.storage[0x1f] as i8
    }
}

/// VA 0x004d3f10: getter (const): return (unsigned char at +0xd0)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004c0000_o2.cpp（台帳 ledger-S005.tsv 行 252）
pub struct Standin4d3f10 { storage: Vec<u8>, }
impl Standin4d3f10 {
    /// 全ゼロ初期化した保持領域（209 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 209], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004d3f10）: getter (const): return (unsigned char at +0xd0)
    pub fn get_u8_at_0xd0(&self) -> u8 {
        self.storage[0xd0]
    }
}

/// VA 0x004d5110: getter: return *(int*)(this+0xd4)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_004c0000_o2.cpp（台帳 ledger-S005.tsv 行 286）
pub struct Standin4d5110 { storage: Vec<u8>, }
impl Standin4d5110 {
    /// 全ゼロ初期化した保持領域（216 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 216], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x004d5110）: getter: return *(int*)(this+0xd4)
    pub fn get_i32_at_0xd4(&self) -> i32 {
        read_i32(&self.storage, 0xd4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_va00422880() {
    let mut s = vec![0u8; 0x10]; s[0xe..0x10].copy_from_slice(&54321u16.to_le_bytes());
    assert_eq!(Standin422880::from_storage(s).get_u16_at_0xe_widened(), 54321);
    }
    #[test]
    fn row_va004343d0() {
    let mut s = vec![0u8; 0xbc]; s[0xb8..0xbc].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin4343d0::from_storage(s).get_i32_at_0xb8(), -12345);
    }
    #[test]
    fn row_va0043c5f0() {
    let mut s = vec![0u8; 0x178]; s[0x174..0x178].copy_from_slice(&4000000000u32.to_le_bytes());
    assert_eq!(Standin43c5f0::from_storage(s).get_u32_at_0x174(), 4000000000);
    }
    #[test]
    fn row_va004750a0() {
    let mut s = vec![0u8; 0x2]; s[0x0..0x2].copy_from_slice(&(-300i16).to_le_bytes());
    assert_eq!(Standin4750a0::from_storage(s).get_i16_at_0x0_widened(), -300);
    }
    #[test]
    fn row_va004750b0() {
    let mut s = vec![0u8; 0x4]; s[0x2..0x4].copy_from_slice(&(-300i16).to_le_bytes());
    assert_eq!(Standin4750b0::from_storage(s).get_i16_at_0x2_widened(), -300);
    }
    #[test]
    fn row_va004bc700() {
    let mut s = vec![0u8; 0x11e]; s[0x11d] = 173;
    assert_eq!(Standin4bc700::from_storage(s).get_u8_at_0x11d_widened(), 173);
    }
    #[test]
    fn row_va004bc710() {
    let mut s = vec![0u8; 0x102]; s[0x101] = 173;
    assert_eq!(Standin4bc710::from_storage(s).get_u8_at_0x101_widened(), 173);
    }
    #[test]
    fn row_va004c0150() {
    let mut s = vec![0u8; 0x2c]; s[0x28..0x2c].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin4c0150::from_storage(s).get_f32_at_0x28(), -2.5);
    }
    #[test]
    fn row_va004c0160() {
    let mut s = vec![0u8; 0x40]; s[0x3c..0x40].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin4c0160::from_storage(s).get_f32_at_0x3c(), -2.5);
    }
    #[test]
    fn row_va004c0170() {
    let mut s = vec![0u8; 0x3c]; s[0x38..0x3c].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin4c0170::from_storage(s).get_f32_at_0x38(), -2.5);
    }
    #[test]
    fn row_va004d2b10() {
    let mut s = vec![0u8; 0x1d]; s[0x1c] = 173;
    assert_eq!(Standin4d2b10::from_storage(s).get_u8_at_0x1c_widened(), 173);
    }
    #[test]
    fn row_va004d2b20() {
    let mut s = vec![0u8; 0x20]; s[0x1f] = 0xfb;
    assert_eq!(Standin4d2b20::from_storage(s).get_i8_at_0x1f(), -5);
    }
    #[test]
    fn row_va004d3f10() {
    let mut s = vec![0u8; 0xd1]; s[0xd0] = 200;
    assert_eq!(Standin4d3f10::from_storage(s).get_u8_at_0xd0(), 200);
    }
    #[test]
    fn row_va004d5110() {
    let mut s = vec![0u8; 0xd8]; s[0xd4..0xd8].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin4d5110::from_storage(s).get_i32_at_0xd4(), -12345);
    }
}
