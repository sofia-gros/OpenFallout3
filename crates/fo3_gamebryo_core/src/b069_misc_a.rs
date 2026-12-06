//! B069: ファイル読み・ハッシュ表・経過時間・パス正規化などのユーティリティ群。

/// ファイル読みシーム: バッファへ size 分読み、読んだ量を返す。
pub trait FileReadSeam {
    /// 指定量を読み取る
    fn file_read(&mut self, buffer: &mut [u8], size: usize) -> usize;
}

/// ファイルデータ読み: ファイルオブジェクトの読み取りへそのまま転送する。
pub fn read_file_data(file: &mut dyn FileReadSeam, buffer: &mut [u8], size: usize) -> usize {
    file.file_read(buffer, size)
}

/// オブジェクト読み転送: 対象オブジェクトの内部読み取りへ転送する。
pub fn forward_read(object: &mut dyn FileReadSeam, buffer: &mut [u8], size: usize) -> usize {
    file_read_dispatch(object, buffer, size)
}

fn file_read_dispatch(object: &mut dyn FileReadSeam, buffer: &mut [u8], size: usize) -> usize {
    object.file_read(buffer, size)
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct StringMapItem {
    pub key: Option<String>,
    pub val: Option<String>,
}

/// （解放は呼び出し側のアロケータシームが行う）。
pub fn destroy_string_map_item(item: &mut StringMapItem) -> bool {
    item.key = None;
    item.val = None;
    true
}

#[derive(Debug)]
pub struct HashNode {
    pub key: u32,
    /// 次ノードのインデックス
    pub next: Option<usize>,
}

#[derive(Default, Debug)]
pub struct HashTableBase {
    pub buckets: Vec<Option<usize>>,
    pub nodes: Vec<Option<HashNode>>,
    pub count: usize,
}

impl HashTableBase {
    /// 先頭一致と後続一致で同じ外し方をする。無ければ false。
    pub fn remove_key(&mut self, key: &u32) -> bool {
        let value = *key;
        if self.buckets.is_empty() { return false; }
        let bucket = (value as usize) % self.buckets.len();
        let mut link_bucket = true;
        let mut link_node: Option<usize> = None;
        let mut node_idx = self.buckets[bucket];
        while let Some(idx) = node_idx {
            let (nkey, nnext) = match &self.nodes[idx] {
                Some(n) => (n.key, n.next),
                None => break,
            };
            if value == nkey {
                if link_bucket {
                    self.buckets[bucket] = nnext;
                } else if let Some(li) = link_node {
                    if let Some(ln) = &mut self.nodes[li] { ln.next = nnext; }
                }
                self.nodes[idx] = None;
                self.count -= 1;
                return true;
            }
            link_bucket = false;
            link_node = Some(idx);
            node_idx = nnext;
        }
        false
    }
}

/// グローバル破棄対象への仮想呼び出しシーム:
/// 対象が存在すれば、その仮想関数表 +0x20 の関数を呼ぶ。
pub fn call_global_vfunc20(target_present: bool, call: &mut dyn FnMut()) {
    if target_present {
        call();
    }
}

#[derive(Default, Debug)]
pub struct NamedValue {
    pub name: String,
    pub current_value: u32,
    pub data: ByteBuffer,
}

/// バイトバッファ（容量と実体）。
#[derive(Default, Debug)]
pub struct ByteBuffer {
    pub capacity: usize,
    pub data: Option<Vec<u8>>,
}

impl ByteBuffer {
    /// サイズ変更してコピーする: 容量が不足すれば既存を解放して
    /// 新サイズを容量とし、未確保なら確保し、データがあれば
    /// 新サイズ分を複写する。
    pub fn resize_and_copy(&mut self, new_size: usize, data: Option<&[u8]>) {
        if self.capacity < new_size {
            self.data = None;
            self.capacity = new_size;
        }
        if self.data.is_none() {
            self.data = Some(vec![0; self.capacity]);
        }
        if let Some(src) = data {
            if let Some(dst) = &mut self.data {
                let n = new_size.min(src.len()).min(dst.len());
                dst[..n].copy_from_slice(&src[..n]);
            }
        }
    }
}

/// サイズとデータでバッファを resize_and_copy する。
pub fn named_value_new(name: &str, value: u32, size: usize, data: Option<&[u8]>) -> NamedValue {
    let mut nv = NamedValue { name: name.to_string(), current_value: value, data: ByteBuffer::default() };
    nv.data.resize_and_copy(size, data);
    nv
}

/// 空の構築子を持つ単純構造（構築で何もしない）。
#[derive(Default, Debug, PartialEq, Eq)]
pub struct EmptyConstructed {
    pub unused: u32,
}

/// 性能カウンタのシーム。
pub trait PerfClock {
    fn frequency(&mut self) -> i64;
    /// 現在カウンタを取得する
    fn counter(&mut self) -> i64;
}

/// 経過秒の計算状態。
#[derive(Default)]
pub struct ElapsedTimer {
    pub needs_init: bool,
    pub start_counter: i64,
    pub frequency: i64,
}

pub fn get_elapsed_seconds(timer: &mut ElapsedTimer, clock: &mut dyn PerfClock) -> f32 {
    if timer.needs_init {
        timer.frequency = clock.frequency();
        timer.start_counter = clock.counter();
        timer.needs_init = false;
    }
    let current = clock.counter();
    let diff = current - timer.start_counter;
    diff as f32 / timer.frequency as f32
}

/// パス区切り正規化: 前方スラッシュをバックスラッシュへ変え、
/// 連続する区切りは（先頭 2 文字目までを除き）詰める。
/// 終端にヌル相当の切り詰めを行い、結果の長さを返す形で文字列を書き換える。
pub fn normalize_path_separators(path: &mut Vec<u8>) {
    let len = path.iter().position(|&c| c == 0).unwrap_or(path.len());
    let mut last_was_sep = false;
    let mut dest = 0usize;
    for ui in 0..len {
        let mut c = path[ui];
        if c == b'/' { c = b'\\'; }
        let is_sep = c == b'\\';
        if !is_sep || !last_was_sep || ui <= 1 {
            path[dest] = c;
            last_was_sep = is_sep;
            dest += 1;
        }
    }
    path.truncate(dest);
}

/// デバイスディスパッチの記録。
#[derive(Debug, PartialEq, Eq)]
pub struct DispatchRecord {
    pub value: i32,
    pub command: i32,
    pub args: [i32; 5],
}

/// 値設定ディスパッチ: 値 0 は 1 に直し、コマンド 4 で
/// 固定引数 (1, 1, 0, -1, 0) とともにデバイスへ送る。
pub fn dispatch_value(value: i32) -> DispatchRecord {
    let adjusted = if value == 0 { 1 } else { value };
    DispatchRecord { value: adjusted, command: 4, args: [1, 1, 0, -1, 0] }
}

/// システム情報ブロック（8 バイト確保分）。
#[derive(Debug, PartialEq)]
pub struct SystemInfoBlock {
    pub processors: u32,
    pub frequency_f: f32,
}

pub fn init_system_info(alloc_ok: bool, processors: u32, frequency: i64) -> Option<SystemInfoBlock> {
    if alloc_ok {
        Some(SystemInfoBlock { processors, frequency_f: frequency as f32 })
    } else {
        None
    }
}

/// システム情報の破棄: 保存ブロックを解放対象として取り出す。
pub fn deinit_system_info(block: &mut Option<SystemInfoBlock>) -> bool {
    block.take().is_some()
}

/// リセット可能なオブジェクト。
#[derive(Default, Debug, PartialEq, Eq)]
pub struct ResettableObject {
    pub field_1c: u32,
    pub field_20: u32,
    pub field_24: u32,
    pub vtable_id: u32,
}

pub const RESET_VTABLE_ID: u32 = 0x010a_2490;

/// オブジェクトリセット: 基底リセットシームを呼び、3 フィールドを
pub fn reset_object(obj: &mut ResettableObject, base_reset: &mut dyn FnMut()) -> bool {
    base_reset();
    obj.field_20 = 0;
    obj.field_24 = 0;
    obj.field_1c = 0;
    obj.vtable_id = RESET_VTABLE_ID;
    true
}

/// バッファのバイト順入替: sizes 列を繰り返し適用しながら進む。
/// サイズ 2 は 2 バイト反転、4 は 4 バイト反転、8 は 8 バイト反転、
/// 16 と 64 は 4 バイト単位の塊として塊順序を反転する。
/// 各ステップで done と位置をサイズ分進める。
pub fn swap_buffer_by_sizes(buffer: &mut [u8], sizes: &[u32]) {
    if sizes.is_empty() { return; }
    let length = buffer.len();
    let mut done = 0usize;
    let mut pos = 0usize;
    while done < length {
        for &size in sizes {
            let sz = size as usize;
            if pos + sz <= buffer.len() {
                match size {
                    2 | 4 | 8 => buffer[pos..pos + sz].reverse(),
                    16 | 64 => {
                        let chunks = sz / 4;
                        for i in 0..chunks / 2 {
                            let a = pos + i * 4;
                            let b = pos + (chunks - 1 - i) * 4;
                            for k in 0..4 {
                                buffer.swap(a + k, b + k);
                            }
                        }
                    }
                    _ => {}
                }
            }
            done += sz;
            pos += sz;
            if done >= length { break; }
        }
    }
}

/// 処理状態シーム: 一時バッファを受けて結果コードを返す。
pub trait ProcessingState {
    /// バッファを処理する
    fn process(&mut self, buffer: &[u8]) -> u32;
}

/// データ処理: サイズ 0 なら 0。一時バッファへ複写し、
/// バイト順入替を適用してから状態シームへ渡し、その結果を返す。
pub fn process_data(state: &mut dyn ProcessingState, data: &[u8], sizes: &[u32], counts_as_sizes: bool) -> u32 {
    if data.is_empty() { return 0; }
    let mut buffer = data.to_vec();
    let _ = counts_as_sizes;
    swap_buffer_by_sizes(&mut buffer, sizes);
    state.process(&buffer)
}

/// 文字列前進カウンタ。
#[derive(Default)]
pub struct CharAdvancer {
    pub position: u32,
}

impl CharAdvancer {
    /// 1 文字ずつ変換シームへ渡して前進する: 終端でなければ
    /// 各文字について変換結果を累積し、結果が 1 でないか
    /// 終端に達したら止める。変換が 1 を返した文字数を返す。
    pub fn advance_chars(&mut self, s: &[u8], convert: &mut dyn FnMut(u8) -> u32) -> u32 {
        let mut count = 0u32;
        if s.first().copied().unwrap_or(0) != 0 {
            let mut i = 0usize;
            loop {
                let r = convert(s[i]);
                self.position += r;
                i += 1;
                if r != 1 { break; }
                count += 1;
                if i >= s.len() || s[i] == 0 { break; }
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct FakeFile;
    impl FileReadSeam for FakeFile {
        fn file_read(&mut self, buffer: &mut [u8], size: usize) -> usize {
            let n = size.min(buffer.len());
            for b in &mut buffer[..n] { *b = 7; }
            n
        }
    }
    #[test]
    fn read_forward() {
        let mut buf = [0u8; 4];
        assert_eq!(read_file_data(&mut FakeFile, &mut buf, 3), 3);
        assert_eq!(buf, [7, 7, 7, 0]);
    }
    #[test]
    fn hash_remove() {
        let mut t = HashTableBase { buckets: vec![None, None], nodes: vec![Some(HashNode { key: 4, next: Some(1) }), Some(HashNode { key: 6, next: None })], count: 2 };
        t.buckets[0] = Some(0);
        assert!(t.remove_key(&6));
        assert_eq!(t.count, 1);
        assert!(!t.remove_key(&99));
        assert!(t.remove_key(&4));
    }
    #[test]
    fn resize_copy() {
        let mut b = ByteBuffer::default();
        b.resize_and_copy(3, Some(&[1, 2, 3, 4]));
        assert_eq!(b.data, Some(vec![1, 2, 3]));
        assert_eq!(b.capacity, 3);
    }
    #[test]
    fn normalize_path() {
        let mut p = b"a//b///c".to_vec();
        normalize_path_separators(&mut p);
        assert_eq!(p, b"a\\b\\c".to_vec());
        let mut p2 = b"//server/share".to_vec();
        normalize_path_separators(&mut p2);
        // 先頭 2 文字目までは連続区切りを保持する
        assert_eq!(p2, b"\\\\server\\share".to_vec());
    }
    #[test]
    fn swap_sizes() {
        let mut buf = vec![1u8, 2, 3, 4];
        swap_buffer_by_sizes(&mut buf, &[2]);
        assert_eq!(buf, vec![2, 1, 4, 3]);
        let mut buf = vec![1u8, 2, 3, 4];
        swap_buffer_by_sizes(&mut buf, &[4]);
        assert_eq!(buf, vec![4, 3, 2, 1]);
    }
    #[test]
    fn elapsed_and_dispatch() {
        struct Clock;
        impl PerfClock for Clock {
            fn frequency(&mut self) -> i64 { 100 }
            fn counter(&mut self) -> i64 { 250 }
        }
        let mut t = ElapsedTimer { needs_init: true, ..Default::default() };
        // 初回: 基準 250、現在 250 で 0 秒
        assert_eq!(get_elapsed_seconds(&mut t, &mut Clock), 0.0);
        assert_eq!(dispatch_value(0).value, 1);
        assert_eq!(dispatch_value(5).command, 4);
    }
    #[test]
    fn advance_count() {
        let mut a = CharAdvancer::default();
        let n = a.advance_chars(b"abc", &mut |_| 1);
        assert_eq!(n, 3);
        assert_eq!(a.position, 3);
    }
}
