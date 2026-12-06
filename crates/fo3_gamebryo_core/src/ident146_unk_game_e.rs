//! IDENT146 スタンドイン保持の下書き（ident146_unk_game_e）。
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

/// VA 0x0089ffa0: getter-with-side-effect: byte at +0x21 = 1; return *(void**)(this+0x10)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00aa0000_o2.cpp（台帳 ledger-G345.tsv 行 344）
pub struct Standin89ffa0 { storage: Vec<u8>, }
impl Standin89ffa0 {
    /// 全ゼロ初期化した保持領域（34 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 34], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0089ffa0）: getter-with-side-effect: byte at +0x21 = 1; return *(void**)(this+0x10)
    pub fn mark_byte_at_0x21_and_get_word_at_0x10(&mut self) -> usize {
        self.storage[0x21] = 1;
        read_usize(&self.storage, 0x10)
    }
}

/// VA 0x0090afa0: getter: return &field — address of the int at +0x98
/// 原典の仮名は `Obj90afa0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00900000_o2.cpp（台帳 ledger-G025.tsv 行 122）
pub struct Standin90afa0 { storage: Vec<u8>, }
impl Standin90afa0 {
    /// 全ゼロ初期化した保持領域（156 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 156], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0090afa0）: getter: return &field — address of the int at +0x98
    pub fn field_bytes_at_0x98(&self) -> &[u8] {
        &self.storage[0x98..]
    }
}

/// VA 0x0090afb0: getter: return &field — address of the int at +0x98
/// 原典の仮名は `O0090afb0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00900000_o2.cpp（台帳 ledger-G025.tsv 行 123）
pub struct Standin90afb0 { storage: Vec<u8>, }
impl Standin90afb0 {
    /// 全ゼロ初期化した保持領域（156 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 156], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0090afb0）: getter: return &field — address of the int at +0x98
    pub fn field_bytes_at_0x98(&self) -> &[u8] {
        &self.storage[0x98..]
    }
}

/// VA 0x0090afc0: getter: return &field — address of the int at +0xa0
/// 原典の仮名は `O0090afc0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00900000_o2.cpp（台帳 ledger-G025.tsv 行 124）
pub struct Standin90afc0 { storage: Vec<u8>, }
impl Standin90afc0 {
    /// 全ゼロ初期化した保持領域（164 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 164], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0090afc0）: getter: return &field — address of the int at +0xa0
    pub fn field_bytes_at_0xa0(&self) -> &[u8] {
        &self.storage[0xa0..]
    }
}

/// VA 0x0093e450: getter: return const int& at +0x08
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/gamebryo2.2/corelibs/nimain/nitexture.cpp（台帳 ledger-G069.tsv 行 436）
pub struct Standin93e450 { storage: Vec<u8>, }
impl Standin93e450 {
    /// 全ゼロ初期化した保持領域（12 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 12], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0093e450）: getter: return const int& at +0x08
    pub fn field_bytes_at_0x8(&self) -> &[u8] {
        &self.storage[0x8..]
    }
}

/// VA 0x0095b0b0: getter: return *(float*)(this+0x1c)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/gamebryo2.2/corelibs/nicollision/niintersector.cpp（台帳 ledger-G063.tsv 行 183）
pub struct Standin95b0b0 { storage: Vec<u8>, }
impl Standin95b0b0 {
    /// 全ゼロ初期化した保持領域（32 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 32], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0095b0b0）: getter: return *(float*)(this+0x1c)
    pub fn get_f32_at_0x1c(&self) -> f32 {
        read_f32(&self.storage, 0x1c)
    }
}

/// VA 0x00ab3dc0: getter: return (int)(unsigned short at +0x48)
/// 原典の仮名は `S_00ab3dc0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00aa0000_o2.cpp（台帳 ledger-S021.tsv 行 362）
pub struct StandinAb3dc0 { storage: Vec<u8>, }
impl StandinAb3dc0 {
    /// 全ゼロ初期化した保持領域（74 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 74], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00ab3dc0）: getter: return (int)(unsigned short at +0x48)
    pub fn get_u16_at_0x48_widened(&self) -> i32 {
        read_u16(&self.storage, 0x48) as i32
    }
}

/// VA 0x00bb45c0: getter: return (int)(char at +0x3c) — used at call sites as an enable flag (`mgr->FUN() && level >= ...`)
/// 原典の仮名は `S_00bb45c0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。所有側は使用箇所から確定しているが、このフィールドの意味は未確定（発明しない）。フィールド名はオフセット基準の記述名。
/// 出典ファイル: src/f3staging/f3blk_00ba0000_o2.cpp（台帳 ledger-S022.tsv 行 312）
pub struct StandinBb45c0 { storage: Vec<u8>, }
impl StandinBb45c0 {
    /// 全ゼロ初期化した保持領域（61 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 61], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00bb45c0）: getter: return (int)(char at +0x3c) — used at call sites as an enable flag (`mgr->FUN() && level >= ...`)
    pub fn get_i8_at_0x3c(&self) -> i8 {
        self.storage[0x3c] as i8
    }
}

/// VA 0x00be7480: getter: return *(int*)(this+0x14278)
/// 原典の仮名は `S`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00be0000_o2.cpp（台帳 ledger-S024.tsv 行 149）
pub struct StandinBe7480 { storage: Vec<u8>, }
impl StandinBe7480 {
    /// 全ゼロ初期化した保持領域（82556 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 82556], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00be7480）: getter: return *(int*)(this+0x14278)
    pub fn get_i32_at_0x14278(&self) -> i32 {
        read_i32(&self.storage, 0x14278)
    }
}

/// VA 0x00be81b0: getter: return *(int*)(this+0x1b08)
/// 原典の仮名は `S`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00be0000_o2.cpp（台帳 ledger-S024.tsv 行 170）
pub struct StandinBe81b0 { storage: Vec<u8>, }
impl StandinBe81b0 {
    /// 全ゼロ初期化した保持領域（6924 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 6924], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00be81b0）: getter: return *(int*)(this+0x1b08)
    pub fn get_i32_at_0x1b08(&self) -> i32 {
        read_i32(&self.storage, 0x1b08)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_va0089ffa0() {
    let mut s = vec![0u8; 0x22]; s[0x10..0x18].copy_from_slice(&55usize.to_le_bytes());
    let mut o = Standin89ffa0::from_storage(s); assert_eq!(o.mark_byte_at_0x21_and_get_word_at_0x10(), 55); assert_eq!(o.storage()[0x21], 1);
    }
    #[test]
    fn row_va0090afa0() {
    let mut s = vec![0u8; 0x9c]; s[0x98] = 0xab;
    assert_eq!(Standin90afa0::from_storage(s).field_bytes_at_0x98()[0], 0xab);
    }
    #[test]
    fn row_va0090afb0() {
    let mut s = vec![0u8; 0x9c]; s[0x98] = 0xab;
    assert_eq!(Standin90afb0::from_storage(s).field_bytes_at_0x98()[0], 0xab);
    }
    #[test]
    fn row_va0090afc0() {
    let mut s = vec![0u8; 0xa4]; s[0xa0] = 0xab;
    assert_eq!(Standin90afc0::from_storage(s).field_bytes_at_0xa0()[0], 0xab);
    }
    #[test]
    fn row_va0093e450() {
    let mut s = vec![0u8; 0xc]; s[0x8] = 0xab;
    assert_eq!(Standin93e450::from_storage(s).field_bytes_at_0x8()[0], 0xab);
    }
    #[test]
    fn row_va0095b0b0() {
    let mut s = vec![0u8; 0x20]; s[0x1c..0x20].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin95b0b0::from_storage(s).get_f32_at_0x1c(), -2.5);
    }
    #[test]
    fn row_va00ab3dc0() {
    let mut s = vec![0u8; 0x4a]; s[0x48..0x4a].copy_from_slice(&54321u16.to_le_bytes());
    assert_eq!(StandinAb3dc0::from_storage(s).get_u16_at_0x48_widened(), 54321);
    }
    #[test]
    fn row_va00bb45c0() {
    let mut s = vec![0u8; 0x3d]; s[0x3c] = 0xfb;
    assert_eq!(StandinBb45c0::from_storage(s).get_i8_at_0x3c(), -5);
    }
    #[test]
    fn row_va00be7480() {
    let mut s = vec![0u8; 0x1427c]; s[0x14278..0x1427c].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(StandinBe7480::from_storage(s).get_i32_at_0x14278(), -12345);
    }
    #[test]
    fn row_va00be81b0() {
    let mut s = vec![0u8; 0x1b0c]; s[0x1b08..0x1b0c].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(StandinBe81b0::from_storage(s).get_i32_at_0x1b08(), -12345);
    }
}
