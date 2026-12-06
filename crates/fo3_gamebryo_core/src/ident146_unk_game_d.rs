//! IDENT146 スタンドイン保持の下書き（ident146_unk_game_d）。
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

/// VA 0x007c3280: method: calls VA 0x007c2870 の関数(); return this
/// 原典の仮名は `Owner`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007c0000_o2.cpp（台帳 ledger-G021.tsv 行 33）
pub struct Standin7c3280 { storage: Vec<u8>, }
impl Standin7c3280 {
    /// 全ゼロ初期化した保持領域（100 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 100], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// VA 0x007c2870 の初期化列を原典の順序どおり適用し、自身を返す。
    /// グローバル3点（アドレス 0x0108ec68／0x0108ec6c／0x0108ec70 の i32）は seam 引数で受ける。
    pub fn apply_callee_init_and_return_self(&mut self, global_ec68: i32, global_ec6c: i32, global_ec70: i32) -> &mut Self {
        write_i32(&mut self.storage, 0x14, 0);
        write_i32(&mut self.storage, 0x0, 0);
        write_i32(&mut self.storage, 0x18, 0);
        write_i32(&mut self.storage, 0x4, 0);
        write_i32(&mut self.storage, 0x1c, 0);
        write_i32(&mut self.storage, 0x8, 0);
        write_i32(&mut self.storage, 0x20, 0);
        write_i32(&mut self.storage, 0xc, 73);
        write_i32(&mut self.storage, 0x24, 0);
        write_i32(&mut self.storage, 0x10, -1);
        write_i32(&mut self.storage, 0x28, 0);
        write_i32(&mut self.storage, 0x2c, 0);
        write_i32(&mut self.storage, 0x38, global_ec68);
        write_i32(&mut self.storage, 0x3c, global_ec6c);
        write_i32(&mut self.storage, 0x40, global_ec70);
        write_i32(&mut self.storage, 0x44, global_ec68);
        write_i32(&mut self.storage, 0x48, global_ec6c);
        write_i32(&mut self.storage, 0x4c, global_ec70);
        write_i32(&mut self.storage, 0x34, 0);
        write_i32(&mut self.storage, 0x5c, 0);
        write_i32(&mut self.storage, 0x30, 0);
        write_i32(&mut self.storage, 0x50, 0);
        write_i32(&mut self.storage, 0x54, 0);
        write_i32(&mut self.storage, 0x58, 0);
        write_i32(&mut self.storage, 0x60, 0);
        self
    }
}

/// VA 0x007ddb80: setter: *(char*)(this+0x76) = arg
/// 原典の仮名は `O_7ddb80`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007c0000_o2.cpp（台帳 ledger-G021.tsv 行 328）
pub struct Standin7ddb80 { storage: Vec<u8>, }
impl Standin7ddb80 {
    /// 全ゼロ初期化した保持領域（119 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 119], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x007ddb80）: setter: *(char*)(this+0x76) = arg
    pub fn set_i8_at_0x76(&mut self, value: i8) {
        self.storage[0x76] = value as u8;
    }
}

/// VA 0x007eb080: getter: return *(int*)(this+0xb0)
/// 原典の仮名は `O_007eb080`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007e0000_o2.cpp（台帳 ledger-G022.tsv 行 125）
pub struct Standin7eb080 { storage: Vec<u8>, }
impl Standin7eb080 {
    /// 全ゼロ初期化した保持領域（180 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 180], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x007eb080）: getter: return *(int*)(this+0xb0)
    pub fn get_i32_at_0xb0(&self) -> i32 {
        read_i32(&self.storage, 0xb0)
    }
}

/// VA 0x007f1400: getter: return *(float*)(this+0x8c)
/// 原典の仮名は `Obj_7f1400`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007e0000_o2.cpp（台帳 ledger-G022.tsv 行 221）
pub struct Standin7f1400 { storage: Vec<u8>, }
impl Standin7f1400 {
    /// 全ゼロ初期化した保持領域（144 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 144], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x007f1400）: getter: return *(float*)(this+0x8c)
    pub fn get_f32_at_0x8c(&self) -> f32 {
        read_f32(&self.storage, 0x8c)
    }
}

/// VA 0x007f3270: setter: *(int*)(this+0x84) += arg
/// 原典の仮名は `O_7f3270`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007e0000_o2.cpp（台帳 ledger-G022.tsv 行 255）
pub struct Standin7f3270 { storage: Vec<u8>, }
impl Standin7f3270 {
    /// 全ゼロ初期化した保持領域（136 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 136], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x007f3270）: setter: *(int*)(this+0x84) += arg
    pub fn add_i32_at_0x84(&mut self, value: i32) {
        let cur = read_i32(&self.storage, 0x84);
        write_i32(&mut self.storage, 0x84, cur.wrapping_add(value));
    }
}

/// VA 0x007faff0: setter: byte at +0x21 = 1
/// 原典の仮名は `S_007faff0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007e0000_o2.cpp（台帳 ledger-G022.tsv 行 314）
pub struct Standin7faff0 { storage: Vec<u8>, }
impl Standin7faff0 {
    /// 全ゼロ初期化した保持領域（34 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 34], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x007faff0）: setter: byte at +0x21 = 1
    pub fn set_byte_at_0x21_to_1(&mut self) {
        self.storage[0x21] = 1;
    }
}

/// VA 0x00811470: getter: return *(float*)(this+0x1c)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00e20000_o2.cpp（台帳 ledger-G351.tsv 行 350）
pub struct Standin811470 { storage: Vec<u8>, }
impl Standin811470 {
    /// 全ゼロ初期化した保持領域（32 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 32], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00811470）: getter: return *(float*)(this+0x1c)
    pub fn get_f32_at_0x1c(&self) -> f32 {
        read_f32(&self.storage, 0x1c)
    }
}

/// VA 0x00811480: getter: return (char*)this + 32
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/gamebryo2.2/corelibs/nicollision/niintersector.cpp（台帳 ledger-G063.tsv 行 132）
pub struct Standin811480 { storage: Vec<u8>, }
impl Standin811480 {
    /// 全ゼロ初期化した保持領域（36 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 36], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00811480）: getter: return (char*)this + 32
    pub fn field_bytes_at_0x20(&self) -> &[u8] {
        &self.storage[0x20..]
    }
}

/// VA 0x0082a040: setter: *(int*)(this+0x3b8) = arg
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/gamebryo2.2/corelibs/nimain/niskindata.cpp（台帳 ledger-G069.tsv 行 50）
pub struct Standin82a040 { storage: Vec<u8>, }
impl Standin82a040 {
    /// 全ゼロ初期化した保持領域（956 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 956], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0082a040）: setter: *(int*)(this+0x3b8) = arg
    pub fn set_i32_at_0x3b8(&mut self, value: i32) {
        write_i32(&mut self.storage, 0x3b8, value);
    }
}

/// VA 0x00830ca0: getter: return *(int*)(this+0x2c) (argument ignored)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00a60000_o2.cpp（台帳 ledger-G345.tsv 行 147）
pub struct Standin830ca0 { storage: Vec<u8>, }
impl Standin830ca0 {
    /// 全ゼロ初期化した保持領域（48 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 48], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00830ca0）: getter: return *(int*)(this+0x2c) (argument ignored)
    pub fn get_i32_at_0x2c(&self, _ignored: i32) -> i32 {
        let _ = _ignored;
        read_i32(&self.storage, 0x2c)
    }
}

/// VA 0x0083cb50: getter: return *(unsigned short*)(this+0x26)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00a60000_o2.cpp（台帳 ledger-G345.tsv 行 168）
pub struct Standin83cb50 { storage: Vec<u8>, }
impl Standin83cb50 {
    /// 全ゼロ初期化した保持領域（40 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 40], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0083cb50）: getter: return *(unsigned short*)(this+0x26)
    pub fn get_u16_at_0x26(&self) -> u16 {
        read_u16(&self.storage, 0x26)
    }
}

/// VA 0x008404e0: fastcall with explicit self: return *(int*)(self+0x4c)
/// 原典の仮名は `a`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/gamebryo2.2/corelibs/nimain/nitristripsdata_o2_variant.cpp（台帳 ledger-G069.tsv 行 213）
pub struct Standin8404e0 { storage: Vec<u8>, }
impl Standin8404e0 {
    /// 全ゼロ初期化した保持領域（80 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 80], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x008404e0）: fastcall with explicit self: return *(int*)(self+0x4c)
    pub fn get_i32_at_0x4c_from_self_bytes(self_bytes: &[u8]) -> i32 {
        read_i32(self_bytes, 0x4c)
    }
}

/// VA 0x00850cc0: init-like: *(unsigned short*)(this+0) = 0; return this
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00a80000_o2.cpp（台帳 ledger-G345.tsv 行 243）
pub struct Standin850cc0 { storage: Vec<u8>, }
impl Standin850cc0 {
    /// 全ゼロ初期化した保持領域（2 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 2], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00850cc0）: init-like: *(unsigned short*)(this+0) = 0; return this
    pub fn init_first_u16_to_0(&mut self) -> &mut Self {
        self.storage[0..2].copy_from_slice(&0u16.to_le_bytes());
        self
    }
}

/// VA 0x0086b750: getter: return *(unsigned char*)(this+0x08) != 0
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00aa0000_o2.cpp（台帳 ledger-G345.tsv 行 324）
pub struct Standin86b750 { storage: Vec<u8>, }
impl Standin86b750 {
    /// 全ゼロ初期化した保持領域（9 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 9], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0086b750）: getter: return *(unsigned char*)(this+0x08) != 0
    pub fn is_nonzero_u8_at_0x8(&self) -> bool {
        self.storage[0x8] != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_va007c3280() {
    let mut o = Standin7c3280::from_storage(vec![0xffu8; 0x64]);
    o.apply_callee_init_and_return_self(11, 22, 33);
    assert_eq!(read_i32(o.storage(), 0x0c), 0x49);
    assert_eq!(read_i32(o.storage(), 0x10), -1);
    assert_eq!(read_i32(o.storage(), 0x38), 11);
    assert_eq!(read_i32(o.storage(), 0x3c), 22);
    assert_eq!(read_i32(o.storage(), 0x40), 33);
    assert_eq!(read_i32(o.storage(), 0x44), 11);
    assert_eq!(read_i32(o.storage(), 0x00), 0);
    assert_eq!(read_i32(o.storage(), 0x60), 0);
    }
    #[test]
    fn row_va007ddb80() {
    let mut o = Standin7ddb80::new(); o.set_i8_at_0x76(-9);
    assert_eq!(o.storage()[0x76], 0xf7);
    }
    #[test]
    fn row_va007eb080() {
    let mut s = vec![0u8; 0xb4]; s[0xb0..0xb4].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin7eb080::from_storage(s).get_i32_at_0xb0(), -12345);
    }
    #[test]
    fn row_va007f1400() {
    let mut s = vec![0u8; 0x90]; s[0x8c..0x90].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin7f1400::from_storage(s).get_f32_at_0x8c(), -2.5);
    }
    #[test]
    fn row_va007f3270() {
    let mut s = vec![0u8; 0x88]; s[0x84..0x88].copy_from_slice(&10i32.to_le_bytes());
    let mut o = Standin7f3270::from_storage(s); o.add_i32_at_0x84(-4);
    assert_eq!(read_i32(o.storage(), 0x84), 6);
    }
    #[test]
    fn row_va007faff0() {
    let mut o = Standin7faff0::new(); o.set_byte_at_0x21_to_1();
    assert_eq!(o.storage()[0x21], 1);
    }
    #[test]
    fn row_va00811470() {
    let mut s = vec![0u8; 0x20]; s[0x1c..0x20].copy_from_slice(&(-2.5f32).to_le_bytes());
    assert_eq!(Standin811470::from_storage(s).get_f32_at_0x1c(), -2.5);
    }
    #[test]
    fn row_va00811480() {
    let mut s = vec![0u8; 0x24]; s[0x20] = 0xab;
    assert_eq!(Standin811480::from_storage(s).field_bytes_at_0x20()[0], 0xab);
    }
    #[test]
    fn row_va0082a040() {
    let mut o = Standin82a040::new(); o.set_i32_at_0x3b8(424242);
    assert_eq!(read_i32(o.storage(), 0x3b8), 424242);
    }
    #[test]
    fn row_va00830ca0() {
    let mut s = vec![0u8; 0x30]; s[0x2c..0x30].copy_from_slice(&777i32.to_le_bytes());
    assert_eq!(Standin830ca0::from_storage(s).get_i32_at_0x2c(999), 777);
    }
    #[test]
    fn row_va0083cb50() {
    let mut s = vec![0u8; 0x28]; s[0x26..0x28].copy_from_slice(&60000u16.to_le_bytes());
    assert_eq!(Standin83cb50::from_storage(s).get_u16_at_0x26(), 60000);
    }
    #[test]
    fn row_va008404e0() {
    let mut s = vec![0u8; 0x50]; s[0x4c..0x50].copy_from_slice(&31415i32.to_le_bytes());
    assert_eq!(Standin8404e0::get_i32_at_0x4c_from_self_bytes(&s), 31415);
    }
    #[test]
    fn row_va00850cc0() {
    let mut s = vec![0xffu8; 2]; let mut o = Standin850cc0::from_storage(s); let r = o.init_first_u16_to_0();
    assert_eq!(r.storage()[0..2], [0, 0]);
    }
    #[test]
    fn row_va0086b750() {
    let mut s = vec![0u8; 0x9]; s[0x8] = 7;
    assert!(Standin86b750::from_storage(s).is_nonzero_u8_at_0x8());
    assert!(!Standin86b750::new().is_nonzero_u8_at_0x8());
    }
}
