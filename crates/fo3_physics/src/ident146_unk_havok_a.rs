//! IDENT146 スタンドイン保持の下書き（ident146_unk_havok_a）。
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

/// VA 0x008f8400: setter: *(char*)(this+0xbe) = arg
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/havok/physics/dynamics/motion/hkpmotion.cpp（台帳 ledger-G289.tsv 行 8）
pub struct Standin8f8400 { storage: Vec<u8>, }
impl Standin8f8400 {
    /// 全ゼロ初期化した保持領域（191 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 191], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x008f8400）: setter: *(char*)(this+0xbe) = arg
    pub fn set_i8_at_0xbe(&mut self, value: i8) {
        self.storage[0xbe] = value as u8;
    }
}

/// VA 0x009021e0: init-like: *(int*)(this+0) = 70; return this
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/havok/physics/dynamics/world/hkpworld.cpp（台帳 ledger-G294.tsv 行 12）
pub struct Standin9021e0 { storage: Vec<u8>, }
impl Standin9021e0 {
    /// 全ゼロ初期化した保持領域（4 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 4], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x009021e0）: init-like: *(int*)(this+0) = 70; return this
    pub fn init_first_i32_to_70(&mut self) -> &mut Self {
        write_i32(&mut self.storage, 0, 70);
        self
    }
}

/// VA 0x00902500: getter: return *(int*)(this+0x18c)
/// 原典の仮名は `Obj902500`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00900000_o2.cpp（台帳 ledger-G025.tsv 行 27）
pub struct Standin902500 { storage: Vec<u8>, }
impl Standin902500 {
    /// 全ゼロ初期化した保持領域（400 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 400], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00902500）: getter: return *(int*)(this+0x18c)
    pub fn get_i32_at_0x18c(&self) -> i32 {
        read_i32(&self.storage, 0x18c)
    }
}

/// VA 0x0090b210: getter: return (unsigned short at +0x9c) + (int at +0xa8)
/// 原典の仮名は `O90b210`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00900000_o2.cpp（台帳 ledger-G025.tsv 行 127）
pub struct Standin90b210 { storage: Vec<u8>, }
impl Standin90b210 {
    /// 全ゼロ初期化した保持領域（172 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 172], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0090b210）: getter: return (unsigned short at +0x9c) + (int at +0xa8)
    pub fn sum_u16_at_0x9c_and_i32_at_0xa8(&self) -> i32 {
        read_u16(&self.storage, 0x9c) as i32 + read_i32(&self.storage, 0xa8)
    }
}

/// VA 0x0090c750: setter: *(float*)(this+0x84) = arg
/// 原典の仮名は `O90c750`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00900000_o2.cpp（台帳 ledger-G025.tsv 行 148）
pub struct Standin90c750 { storage: Vec<u8>, }
impl Standin90c750 {
    /// 全ゼロ初期化した保持領域（136 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 136], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0090c750）: setter: *(float*)(this+0x84) = arg
    pub fn set_f32_at_0x84(&mut self, value: f32) {
        write_f32(&mut self.storage, 0x84, value);
    }
}

/// VA 0x0090c760: setter: *(float*)(this+0x88) = arg
/// 原典の仮名は `O90c760`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00900000_o2.cpp（台帳 ledger-G025.tsv 行 149）
pub struct Standin90c760 { storage: Vec<u8>, }
impl Standin90c760 {
    /// 全ゼロ初期化した保持領域（140 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 140], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0090c760）: setter: *(float*)(this+0x88) = arg
    pub fn set_f32_at_0x88(&mut self, value: f32) {
        write_f32(&mut self.storage, 0x88, value);
    }
}

/// VA 0x00919ef0: getter: return *(int*)(this+0x10)
/// 原典の仮名は `FnvShapeGetter`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/havok/physics/collide/shape/deprecated/multisphere/hkpmultisphereshape.cpp（台帳 ledger-G236.tsv 行 2）
pub struct Standin919ef0 { storage: Vec<u8>, }
impl Standin919ef0 {
    /// 全ゼロ初期化した保持領域（20 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 20], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00919ef0）: getter: return *(int*)(this+0x10)
    pub fn get_i32_at_0x10(&self) -> i32 {
        read_i32(&self.storage, 0x10)
    }
}

/// VA 0x0091dd50: twin function: return (int*)((char*)pThis + 0x74)
/// 原典の仮名は `literally`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00ca0000_o2.cpp（台帳 ledger-G348.tsv 行 288）
pub struct Standin91dd50 { storage: Vec<u8>, }
impl Standin91dd50 {
    /// 全ゼロ初期化した保持領域（120 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 120], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0091dd50）: twin function: return (int*)((char*)pThis + 0x74)
    pub fn field_bytes_at_0x74(&self) -> &[u8] {
        &self.storage[0x74..]
    }
}

/// VA 0x0091dda0: getter: return (char*)this + 16
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00ca0000_o2.cpp（台帳 ledger-G348.tsv 行 289）
pub struct Standin91dda0 { storage: Vec<u8>, }
impl Standin91dda0 {
    /// 全ゼロ初期化した保持領域（20 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 20], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0091dda0）: getter: return (char*)this + 16
    pub fn field_bytes_at_0x10(&self) -> &[u8] {
        &self.storage[0x10..]
    }
}

/// VA 0x0091ddd0: getter: return *(void**)(this+0x30)
/// 原典の仮名は RESIDUE.md に記載（識別子規則のため本ファイルには書かない）。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00ca0000_o2.cpp（台帳 ledger-G348.tsv 行 290）
pub struct Standin91ddd0 { storage: Vec<u8>, }
impl Standin91ddd0 {
    /// 全ゼロ初期化した保持領域（56 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 56], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0091ddd0）: getter: return *(void**)(this+0x30)
    pub fn get_word_at_0x30(&self) -> usize {
        read_usize(&self.storage, 0x30)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_va008f8400() {
    let mut o = Standin8f8400::new(); o.set_i8_at_0xbe(-9);
    assert_eq!(o.storage()[0xbe], 0xf7);
    }
    #[test]
    fn row_va009021e0() {
    let mut o = Standin9021e0::new(); let r = o.init_first_i32_to_70();
    assert_eq!(read_i32(r.storage(), 0), 70);
    }
    #[test]
    fn row_va00902500() {
    let mut s = vec![0u8; 0x190]; s[0x18c..0x190].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin902500::from_storage(s).get_i32_at_0x18c(), -12345);
    }
    #[test]
    fn row_va0090b210() {
    let mut s = vec![0u8; 0xac]; s[0x9c..0x9e].copy_from_slice(&100u16.to_le_bytes()); s[0xa8..0xac].copy_from_slice(&(-23i32).to_le_bytes());
    assert_eq!(Standin90b210::from_storage(s).sum_u16_at_0x9c_and_i32_at_0xa8(), 77);
    }
    #[test]
    fn row_va0090c750() {
    let mut o = Standin90c750::new(); o.set_f32_at_0x84(1.25);
    assert_eq!(read_f32(o.storage(), 0x84), 1.25);
    }
    #[test]
    fn row_va0090c760() {
    let mut o = Standin90c760::new(); o.set_f32_at_0x88(1.25);
    assert_eq!(read_f32(o.storage(), 0x88), 1.25);
    }
    #[test]
    fn row_va00919ef0() {
    let mut s = vec![0u8; 0x14]; s[0x10..0x14].copy_from_slice(&(-12345i32).to_le_bytes());
    assert_eq!(Standin919ef0::from_storage(s).get_i32_at_0x10(), -12345);
    }
    #[test]
    fn row_va0091dd50() {
    let mut s = vec![0u8; 0x78]; s[0x74] = 0xab;
    assert_eq!(Standin91dd50::from_storage(s).field_bytes_at_0x74()[0], 0xab);
    }
    #[test]
    fn row_va0091dda0() {
    let mut s = vec![0u8; 0x14]; s[0x10] = 0xab;
    assert_eq!(Standin91dda0::from_storage(s).field_bytes_at_0x10()[0], 0xab);
    }
    #[test]
    fn row_va0091ddd0() {
    let mut s = vec![0u8; 0x38]; s[0x30..0x38].copy_from_slice(&0x1122334455667788usize.to_le_bytes());
    assert_eq!(Standin91ddd0::from_storage(s).get_word_at_0x30(), 0x1122334455667788);
    }
}
