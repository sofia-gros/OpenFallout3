//! IDENT146 スタンドイン保持の下書き（ident146_unk_game_c）。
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

/// VA 0x0076b210: method: calls VA 0x0076ac80 の関数() on this
/// 原典の仮名は `C_0076b210`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3twins/small_11060551_11.cpp（台帳 ledger-G041.tsv 行 47）
pub struct Standin76b210 { storage: Vec<u8>, }
impl Standin76b210 {
    /// 全ゼロ初期化した保持領域（16 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 16], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0076b210）: method: calls VA 0x0076ac80 の関数() on this
    pub fn invoke_callee_ignoring_arg(&mut self, _ignored: i32, callee: &mut dyn FnMut(&mut Self)) {
        callee(self);
    }
}

/// VA 0x0076be70: returns &sub070c — address of the member subobject at +0x70c
/// 原典の仮名は `StandIn`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00760000_o2.cpp（台帳 ledger-G020.tsv 行 171）
pub struct Standin76be70 { storage: Vec<u8>, }
impl Standin76be70 {
    /// 全ゼロ初期化した保持領域（1808 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1808], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0076be70）: returns &sub070c — address of the member subobject at +0x70c
    pub fn field_bytes_at_0x70c(&self) -> &[u8] {
        &self.storage[0x70c..]
    }
}

/// VA 0x0076c8e0: getter: return *(int*)(this+0x5b4) > 0
/// 原典の仮名は `O_76c8e0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00760000_o2.cpp（台帳 ledger-G020.tsv 行 179）
pub struct Standin76c8e0 { storage: Vec<u8>, }
impl Standin76c8e0 {
    /// 全ゼロ初期化した保持領域（1464 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1464], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0076c8e0）: getter: return *(int*)(this+0x5b4) > 0
    pub fn is_positive_i32_at_0x5b4(&self) -> bool {
        read_i32(&self.storage, 0x5b4) > 0
    }
}

/// VA 0x0076cc00: setter: *(char*)(this+0x6b8) = arg
/// 原典の仮名は `O_0076cc00`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00760000_o2.cpp（台帳 ledger-G020.tsv 行 184）
pub struct Standin76cc00 { storage: Vec<u8>, }
impl Standin76cc00 {
    /// 全ゼロ初期化した保持領域（1721 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1721], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0076cc00）: setter: *(char*)(this+0x6b8) = arg
    pub fn set_i8_at_0x6b8(&mut self, value: i8) {
        self.storage[0x6b8] = value as u8;
    }
}

/// VA 0x0076d290: getter: return *(char*)(this+0x634) != 0
/// 原典の仮名は `O_76d290`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00760000_o2.cpp（台帳 ledger-G020.tsv 行 203）
pub struct Standin76d290 { storage: Vec<u8>, }
impl Standin76d290 {
    /// 全ゼロ初期化した保持領域（1589 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1589], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0076d290）: getter: return *(char*)(this+0x634) != 0
    pub fn is_nonzero_i8_at_0x634(&self) -> bool {
        self.storage[0x634] as i8 != 0
    }
}

/// VA 0x0076db40: setter: *(unsigned char*)(this+0x7a4) = 0
/// 原典の仮名は `StandIn_76db40`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00760000_o2.cpp（台帳 ledger-G020.tsv 行 222）
pub struct Standin76db40 { storage: Vec<u8>, }
impl Standin76db40 {
    /// 全ゼロ初期化した保持領域（1957 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 1957], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0076db40）: setter: *(unsigned char*)(this+0x7a4) = 0
    pub fn set_byte_at_0x7a4_to_0(&mut self) {
        self.storage[0x7a4] = 0;
    }
}

/// VA 0x0078bd80: getter: return (char*)this + 128
/// 原典の仮名は `CpuObject`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/staging/blk_00de0000_o2.cpp（台帳 ledger-G351.tsv 行 7）
pub struct Standin78bd80 { storage: Vec<u8>, }
impl Standin78bd80 {
    /// 全ゼロ初期化した保持領域（132 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 132], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x0078bd80）: getter: return (char*)this + 128
    pub fn field_bytes_at_0x80(&self) -> &[u8] {
        &self.storage[0x80..]
    }
}

/// VA 0x00798580: getter: return *(int*)(*(void**)(this+0x9c) + 0x68) — int at +0x68 of the inner object pointed to at +0x9c
/// 原典の仮名は `O_798580`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00780000_o2.cpp（台帳 ledger-S019.tsv 行 257）
pub struct Standin798580 { storage: Vec<u8>, inner: Vec<u8>, }
impl Standin798580 {
    /// 全ゼロ初期化した保持領域（164 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 164], inner: Vec::new(), } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, inner: Vec::new(), } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 内側オブジェクトのバイト列を設定する（原典ではポインタ先が内側オブジェクト）。
    pub fn set_inner(&mut self, inner: Vec<u8>) { self.inner = inner; }
    /// 本体（VA 0x00798580）: getter: return *(int*)(*(void**)(this+0x9c) + 0x68) — int at +0x68 of the inner object pointed to at +0x9c
    pub fn get_i32_via_inner_at_0x68(&self) -> i32 {
        read_i32(&self.inner, 0x68)
    }
}

/// VA 0x00799400: setter: flags[index] = 0, flags = byte array at +0x140
/// 原典の仮名は `Obj`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00780000_o2.cpp（台帳 ledger-S019.tsv 行 287）
pub struct Standin799400 { storage: Vec<u8>, }
impl Standin799400 {
    /// 全ゼロ初期化した保持領域（336 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 336], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x00799400）: setter: flags[index] = 0, flags = byte array at +0x140
    pub fn clear_flag_at_index(&mut self, index: u8) {
        self.storage[0x140 + index as usize] = 0;
    }
}

/// VA 0x007995a0: getter: return *(char*)(*(void**)(this+0x9c)) — first byte of the inner object
/// 原典の仮名は `O_7995a0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00780000_o2.cpp（台帳 ledger-S019.tsv 行 291）
pub struct Standin7995a0 { storage: Vec<u8>, inner: Vec<u8>, }
impl Standin7995a0 {
    /// 全ゼロ初期化した保持領域（164 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 164], inner: Vec::new(), } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, inner: Vec::new(), } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 内側オブジェクトのバイト列を設定する（原典ではポインタ先が内側オブジェクト）。
    pub fn set_inner(&mut self, inner: Vec<u8>) { self.inner = inner; }
    /// 本体（VA 0x007995a0）: getter: return *(char*)(*(void**)(this+0x9c)) — first byte of the inner object
    pub fn get_first_i8_via_inner(&self) -> i8 {
        self.inner[0] as i8
    }
}

/// VA 0x007995b0: getter: return *(int*)(*(void**)(this+0x9c) + 0x74)
/// 原典の仮名は `O_7995b0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_00780000_o2.cpp（台帳 ledger-S019.tsv 行 292）
pub struct Standin7995b0 { storage: Vec<u8>, inner: Vec<u8>, }
impl Standin7995b0 {
    /// 全ゼロ初期化した保持領域（164 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 164], inner: Vec::new(), } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, inner: Vec::new(), } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 内側オブジェクトのバイト列を設定する（原典ではポインタ先が内側オブジェクト）。
    pub fn set_inner(&mut self, inner: Vec<u8>) { self.inner = inner; }
    /// 本体（VA 0x007995b0）: getter: return *(int*)(*(void**)(this+0x9c) + 0x74)
    pub fn get_i32_via_inner_at_0x74(&self) -> i32 {
        read_i32(&self.inner, 0x74)
    }
}

/// VA 0x007a65e0: getter: return グローバル（アドレス 0x00f6fe2c）[this->idx] — global table indexed by the int member at +0x04
/// 原典の仮名は `O_7a65e0`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007a0000_o2.cpp（台帳 ledger-S020.tsv 行 80）
pub struct Standin7a65e0 { storage: Vec<u8>, }
impl Standin7a65e0 {
    /// 全ゼロ初期化した保持領域（8 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 8], } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 本体（VA 0x007a65e0）: getter: return グローバル（アドレス 0x00f6fe2c）[this->idx] — global table indexed by the int member at +0x04
    pub fn get_from_global_table_by_index_at_0x4(&self, table: &[i32]) -> i32 {
        table[read_i32(&self.storage, 0x4) as usize]
    }
}

/// VA 0x007ab510: getter: return *(int*)(*(void**)(this+0x04) + 0xbc)
/// 原典の仮名は `O_7ab510`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007a0000_o2.cpp（台帳 ledger-S020.tsv 行 179）
pub struct Standin7ab510 { storage: Vec<u8>, inner: Vec<u8>, }
impl Standin7ab510 {
    /// 全ゼロ初期化した保持領域（12 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 12], inner: Vec::new(), } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, inner: Vec::new(), } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 内側オブジェクトのバイト列を設定する（原典ではポインタ先が内側オブジェクト）。
    pub fn set_inner(&mut self, inner: Vec<u8>) { self.inner = inner; }
    /// 本体（VA 0x007ab510）: getter: return *(int*)(*(void**)(this+0x04) + 0xbc)
    pub fn get_i32_via_inner_at_0xbc(&self) -> i32 {
        read_i32(&self.inner, 0xbc)
    }
}

/// VA 0x007ab520: getter: return *(int*)(*(void**)(this+0x04) + 0xc0)
/// 原典の仮名は `O_7ab520`。所属クラスは未確定であり、本型は原典と同じスタンドイン保持である。
/// 出典ファイル: src/f3staging/f3blk_007a0000_o2.cpp（台帳 ledger-S020.tsv 行 180）
pub struct Standin7ab520 { storage: Vec<u8>, inner: Vec<u8>, }
impl Standin7ab520 {
    /// 全ゼロ初期化した保持領域（12 バイト）を作る。
    pub fn new() -> Self { Self { storage: vec![0; 12], inner: Vec::new(), } }
    /// 既存のバイト列を保持領域として取り込む（テスト・接続用）。
    pub fn from_storage(storage: Vec<u8>) -> Self { Self { storage, inner: Vec::new(), } }
    /// 保持領域のバイト列を見る。
    pub fn storage(&self) -> &[u8] { &self.storage }
    /// 内側オブジェクトのバイト列を設定する（原典ではポインタ先が内側オブジェクト）。
    pub fn set_inner(&mut self, inner: Vec<u8>) { self.inner = inner; }
    /// 本体（VA 0x007ab520）: getter: return *(int*)(*(void**)(this+0x04) + 0xc0)
    pub fn get_i32_via_inner_at_0xc0(&self) -> i32 {
        read_i32(&self.inner, 0xc0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_va0076b210() {
    use std::cell::Cell; let calls = Cell::new(0);
    let mut o = Standin76b210::new(); o.invoke_callee_ignoring_arg(123, &mut |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    }
    #[test]
    fn row_va0076be70() {
    let mut s = vec![0u8; 0x710]; s[0x70c] = 0xab;
    assert_eq!(Standin76be70::from_storage(s).field_bytes_at_0x70c()[0], 0xab);
    }
    #[test]
    fn row_va0076c8e0() {
    let mut s = vec![0u8; 0x5b8]; s[0x5b4..0x5b8].copy_from_slice(&3i32.to_le_bytes());
    assert!(Standin76c8e0::from_storage(s).is_positive_i32_at_0x5b4());
    let mut s = vec![0u8; 0x5b8]; s[0x5b4..0x5b8].copy_from_slice(&0i32.to_le_bytes());
    assert!(!Standin76c8e0::from_storage(s).is_positive_i32_at_0x5b4());
    }
    #[test]
    fn row_va0076cc00() {
    let mut o = Standin76cc00::new(); o.set_i8_at_0x6b8(-9);
    assert_eq!(o.storage()[0x6b8], 0xf7);
    }
    #[test]
    fn row_va0076d290() {
    let mut s = vec![0u8; 0x635]; s[0x634] = 0xff;
    assert!(Standin76d290::from_storage(s).is_nonzero_i8_at_0x634());
    assert!(!Standin76d290::new().is_nonzero_i8_at_0x634());
    }
    #[test]
    fn row_va0076db40() {
    let mut o = Standin76db40::new(); o.set_byte_at_0x7a4_to_0();
    assert_eq!(o.storage()[0x7a4], 0);
    }
    #[test]
    fn row_va0078bd80() {
    let mut s = vec![0u8; 0x84]; s[0x80] = 0xab;
    assert_eq!(Standin78bd80::from_storage(s).field_bytes_at_0x80()[0], 0xab);
    }
    #[test]
    fn row_va00798580() {
    let mut o = Standin798580::new(); let mut inner = vec![0u8; 0x6c]; inner[0x68..0x6c].copy_from_slice(&987654i32.to_le_bytes()); o.set_inner(inner);
    assert_eq!(o.get_i32_via_inner_at_0x68(), 987654);
    }
    #[test]
    fn row_va00799400() {
    let mut s = vec![0xffu8; 0x150]; let mut o = Standin799400::from_storage(s); o.clear_flag_at_index(3);
    assert_eq!(o.storage()[0x143], 0); assert_eq!(o.storage()[0x142], 0xff);
    }
    #[test]
    fn row_va007995a0() {
    let mut o = Standin7995a0::new(); o.set_inner(vec![0x80u8]);
    assert_eq!(o.get_first_i8_via_inner(), -128);
    }
    #[test]
    fn row_va007995b0() {
    let mut o = Standin7995b0::new(); let mut inner = vec![0u8; 0x78]; inner[0x74..0x78].copy_from_slice(&987654i32.to_le_bytes()); o.set_inner(inner);
    assert_eq!(o.get_i32_via_inner_at_0x74(), 987654);
    }
    #[test]
    fn row_va007a65e0() {
    let mut s = vec![0u8; 8]; s[4..8].copy_from_slice(&2i32.to_le_bytes());
    assert_eq!(Standin7a65e0::from_storage(s).get_from_global_table_by_index_at_0x4(&[10, 20, 30]), 30);
    }
    #[test]
    fn row_va007ab510() {
    let mut o = Standin7ab510::new(); let mut inner = vec![0u8; 0xc0]; inner[0xbc..0xc0].copy_from_slice(&987654i32.to_le_bytes()); o.set_inner(inner);
    assert_eq!(o.get_i32_via_inner_at_0xbc(), 987654);
    }
    #[test]
    fn row_va007ab520() {
    let mut o = Standin7ab520::new(); let mut inner = vec![0u8; 0xc4]; inner[0xc0..0xc4].copy_from_slice(&987654i32.to_le_bytes()); o.set_inner(inner);
    assert_eq!(o.get_i32_via_inner_at_0xc0(), 987654);
    }
}
