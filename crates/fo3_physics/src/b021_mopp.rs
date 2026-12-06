//! B021 ドラフト: MOPP コード生成器のバッファ管理。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// スレッドヒープのシーム（台帳 G308:2）。
pub struct ThreadHeapSeams {
    /// ヒープトークンの取得
    pub heap_token: fn() -> usize,
    /// 確保
    pub allocate: fn(usize, i32) -> usize,
}

/// コードバッファ（台帳 G308:2）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CodeBuffer {
    /// データトークン
    pub data: usize,
    /// 論理サイズ
    pub logical_size: i32,
    /// 使用量
    pub used: i32,
}

/// コードバッファの構築（台帳 G308:2）。
/// スレッドヒープから指定サイズを確保し、使用量を 0 にする。
pub fn build_code_buffer(seams: &ThreadHeapSeams, size: i32) -> CodeBuffer {
    let heap = (seams.heap_token)();
    let data = (seams.allocate)(heap, size);
    CodeBuffer {
        data,
        logical_size: size,
        used: 0,
    }
}

/// バッファスタック（台帳 G308:3）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferStack {
    /// 容量（カーソル位置）
    pub capacity: i32,
    /// バッファ
    pub buffer: Vec<u8>,
}

/// スタックヒープのシーム（台帳 G308:3）。
pub struct StackHeapSeams {
    /// TLS ヒープの取得
    pub heap: fn() -> usize,
    /// 確保
    pub allocate: fn(usize, i32, u32) -> Vec<u8>,
    /// 解放
    pub free: fn(usize, usize),
    /// 旧バッファのトークン
    pub old_buffer_token: usize,
}

/// バッファの拡張（台帳 G308:3）。
/// 容量を 2 倍にし、新バッファの前半を 0xcd で埋め、後半へ旧
/// バッファを写し、旧バッファを解放して差し替える。
pub fn grow_buffer(stack: &mut BufferStack, seams: &StackHeapSeams) {
    let new_capacity = stack.capacity * 2;
    let heap = (seams.heap)();
    let mut new_buffer = (seams.allocate)(heap, new_capacity, 0x28);
    let cursor = stack.capacity as usize;
    for byte in new_buffer.iter_mut().take(cursor) {
        *byte = 0xcd;
    }
    new_buffer[cursor..cursor + stack.buffer.len()].copy_from_slice(&stack.buffer);
    let old_token = seams.old_buffer_token;
    stack.capacity *= 2;
    let heap2 = (seams.heap)();
    (seams.free)(heap2, old_token);
    stack.buffer = new_buffer;
}

/// インデックス値列の受け先（台帳 G308:60）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct IndexedValues {
    /// データ
    pub data: Vec<u8>,
}

/// アセンブラ（台帳 G308:60）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CodeAssembler {
    /// オフセット 0x08 の基底トークン
    pub base_at_0x08: usize,
    /// オフセット 0x0c の件数
    pub count_at_0x0c: i32,
    /// オフセット 0x10 の終端トークン
    pub end_at_0x10: usize,
}

/// バッファの引き渡し（台帳 G308:60）。
/// 新しい受け先を用意し、末尾側の n バイトを写して旧バッファを
/// モニタ経由で解放し、カウンタ類をトレース通りに更新する。
pub fn take_buffer(
    assembler: &mut CodeAssembler,
    source: &[u8],
    free_with_monitor: fn(usize, usize),
    monitor_token: usize,
) -> IndexedValues {
    let n = assembler.count_at_0x0c;
    let mut values = IndexedValues {
        data: vec![0; n as usize],
    };
    let start = (assembler.end_at_0x10 as i32 - assembler.count_at_0x0c) as usize;
    values
        .data
        .copy_from_slice(&source[start..start + n as usize]);
    let old_buffer = assembler.end_at_0x10;
    free_with_monitor(monitor_token, old_buffer);
    assembler.end_at_0x10 = 0;
    assembler.count_at_0x0c = 0;
    assembler.base_at_0x08 = n as usize;
    values
}

/// 破棄用テーブルトークン（台帳 G308:61）。
pub const DESTROY_TABLE_TOKEN: usize = 0x010e_a5b4;
/// 基本テーブルトークン（台帳 G308:61）。
pub const MOPP_BASE_TABLE_TOKEN: usize = 0x0102_e388;

/// 破棄対象（台帳 G308:61）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DestroyableObject {
    /// テーブルトークン
    pub vtable: usize,
    /// オフセット 0x10 のバッファトークン
    pub buffer_at_0x10: usize,
}

/// スレッドメモリのシーム（台帳 G308:61）。
pub struct ThreadMemorySeams {
    /// スレッドメモリの取得
    pub thread_memory: fn() -> usize,
    /// アドレスから値を読む
    pub read_ptr: fn(usize) -> usize,
    /// 解放
    pub free: fn(usize, usize),
    /// バッファの消去
    pub clear_buffer: fn(usize),
}

/// オブジェクトの破棄（台帳 G308:61）。
/// テーブルを破棄用へ替え、バッファがあればスレッドメモリの
/// アロケータで解放し、バッファを消去してテーブルを基本へ戻す。
pub fn destroy_object(object: &mut DestroyableObject, seams: &ThreadMemorySeams) {
    let p = object.buffer_at_0x10;
    object.vtable = DESTROY_TABLE_TOKEN;
    if p != 0 {
        let q = (seams.thread_memory)();
        let allocator = (seams.read_ptr)(q + 0x10);
        (seams.free)(allocator, p);
    }
    let s = (seams.thread_memory)();
    let t = (seams.read_ptr)(s + 0x10);
    (seams.clear_buffer)(t);
    object.vtable = MOPP_BASE_TABLE_TOKEN;
}

/// 削除デストラクタ（台帳 G308:62）。
/// 破棄を行い、フラグの 1 が立っていればアロケータへ自身を渡す。
/// 戻り値は自身のトークン。
pub fn deleting_destructor(
    object: &mut DestroyableObject,
    seams: &ThreadMemorySeams,
    self_token: usize,
    self_size: usize,
    flags: u32,
    invoke_allocator: fn(usize, usize, usize),
) -> usize {
    destroy_object(object, seams);
    if flags & 1 != 0 {
        let holder = (seams.thread_memory)();
        invoke_allocator(holder, self_token, self_size);
    }
    self_token
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grow_doubles_and_fills() {
        let seams = StackHeapSeams {
            heap: || 1,
            allocate: |_h, size, _k| vec![0; size as usize],
            free: |_h, _t| {},
            old_buffer_token: 0,
        };
        let mut stack = BufferStack {
            capacity: 4,
            buffer: vec![1, 2, 3, 4],
        };
        grow_buffer(&mut stack, &seams);
        assert_eq!(stack.capacity, 8);
        assert_eq!(&stack.buffer[0..4], &[0xcd; 4]);
        assert_eq!(&stack.buffer[4..8], &[1, 2, 3, 4]);
    }

    #[test]
    fn code_buffer_init() {
        let seams = ThreadHeapSeams {
            heap_token: || 9,
            allocate: |_h, _s| 0x777,
        };
        let buffer = build_code_buffer(&seams, 128);
        assert_eq!(buffer.data, 0x777);
        assert_eq!(buffer.logical_size, 128);
        assert_eq!(buffer.used, 0);
    }
}
