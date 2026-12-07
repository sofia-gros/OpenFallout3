//! リージョンデータの保存・読み込み・比較。正典根拠:
//! vv-117/canon/0048ece0.txt, 0048ed40.txt, 0048ee70.txt, 0048ef90.txt。
//! チャンクタグは LE デコードで確認した: 0x44475258 = 'XRGD',
//! 0x42475258 = 'XRGB'。

/// チャンクタグ 'XRGD'。
pub const TAG_XRGD: u32 = 0x44475258;
/// チャンクタグ 'XRGB'。
pub const TAG_XRGB: u32 = 0x42475258;

/// リージョン要素 (7 ワード = 28 バイト)。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RegionElem {
    /// ワード列 (先頭が unk00)。
    pub words: [u32; 7],
}

impl RegionElem {
    /// unk04..unk18 (ワード 1..6) をバイトスワップする。
    pub fn swap_tail(&mut self) {
        for w in self.words[1..7].iter_mut() {
            *w = w.swap_bytes();
        }
    }
    /// バイト列として書き出す。
    pub fn to_bytes(&self) -> [u8; 28] {
        let mut out = [0u8; 28];
        for (i, w) in self.words.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        out
    }
    /// バイト列から読み込む。
    pub fn from_bytes(b: &[u8]) -> RegionElem {
        let mut words = [0u32; 7];
        for (i, w) in words.iter_mut().enumerate() {
            *w = u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap());
        }
        RegionElem { words }
    }
}

/// グローバル保存ストリームのモデル (読み取り原語)。
pub trait SaveStream {
    /// buf を満たすよう読む。
    fn read_bytes(&mut self, buf: &mut [u8]);
}

/// 要素配列 (先頭バイトが件数)。
pub struct RegionArray {
    /// 件数。
    pub count: u8,
    /// 要素列。
    pub items: Vec<RegionElem>,
}

/// 正典 0048ece0: グローバルストリームから 1 バイトの件数を読み、
/// 件数分の要素を確保して count * 28 バイトを読み込む。
pub fn region_array_load(arr: &mut RegionArray, stream: &mut dyn SaveStream) {
    let mut c = [0u8; 1];
    stream.read_bytes(&mut c);
    arr.count = c[0];
    let n = arr.count as usize;
    let mut bytes = vec![0u8; n * 28];
    stream.read_bytes(&mut bytes);
    arr.items = (0..n).map(|i| RegionElem::from_bytes(&bytes[i * 28..i * 28 + 28])).collect();
}

/// チャンク書き込み先のモデル。
pub trait ChunkWriter {
    /// タグ付きでバイト列を書く (要素配列用)。
    fn write_chunk(&mut self, tag: u32, data: &[u8]);
    /// タグ付きで点 (float 3 個) を書く。
    fn write_point(&mut self, tag: u32, point: &[f32; 3], count: u32);
}

/// リージョン所有者のモデル (件数・要素列・点)。
pub struct RegionOwner {
    /// 件数。
    pub count: u8,
    /// 要素列。
    pub entries: Vec<RegionElem>,
    /// 代表点。
    pub point: [f32; 3],
}

/// 正典 0048ed40: 件数があれば、スワップフラグが立つとき要素の
/// unk04..unk18 をスワップしてから 'XRGD' チャンクへ書き、書き終わったら
/// 再度スワップして元に戻す。点がグローバル基準点と異なれば 'XRGB'
/// チャンクへ点を書く (個数 3)。
pub fn region_data_save(
    owner: &mut RegionOwner,
    swap_flag: bool,
    global_point: &[f32; 3],
    writer: &mut dyn ChunkWriter,
) {
    if owner.count != 0 {
        if swap_flag {
            for e in owner.entries.iter_mut() {
                e.swap_tail();
            }
        }
        let mut bytes = Vec::with_capacity(owner.count as usize * 28);
        for e in owner.entries.iter().take(owner.count as usize) {
            bytes.extend_from_slice(&e.to_bytes());
        }
        writer.write_chunk(TAG_XRGD, &bytes);
        if swap_flag {
            for e in owner.entries.iter_mut() {
                e.swap_tail();
            }
        }
    }
    if owner.point != *global_point {
        writer.write_point(TAG_XRGB, &owner.point, 3);
    }
}

/// リージョンファイルのモデル (チャンク読み取り)。
pub trait RegionFile {
    /// 次のチャンク ID を読む。
    fn next_chunk_id(&mut self) -> u32;
    /// 現在チャンクのサイズ (ファイル +0x25c)。
    fn chunk_size(&self) -> u32;
    /// バイトスワップ済みファイルかどうか (+0x299)。
    fn swapped(&self) -> bool;
    /// buf を満たすよう読む。
    fn read_bytes(&mut self, buf: &mut [u8]);
}

/// 草データ配列のモデル。
pub struct GrassArray {
    /// 件数。
    pub count: u8,
    /// 要素列。
    pub data: Vec<RegionElem>,
    /// 末尾 3 ワード (+0x08..)。
    pub tail: [u32; 3],
}

/// 正典 0048ee70: チャンクが 'XRGD' なら count = (u8)(size / 28) とし、
/// size % count == 0 のときだけ要素を読み込み、スワップファイルなら
/// 各要素の unk04..unk18 をスワップする。剰余があれば m_count = 0。
/// 続けて次のチャンクを読み、それが 'XRGB' なら 12 バイトを末尾へ
/// 読み (必要ならスワップして) true を返す。それ以外は最初の成否。
/// 注: count が 0 になる size では正典は 0 除算で落ちる。本実装でも
/// 剰余演算がそのまま panic する (正典クラッシュの特殊扱い対象として
/// メモに記録)。
pub fn grass_array_load(arr: &mut GrassArray, file: &mut dyn RegionFile) -> bool {
    let mut ok = false;
    if file.next_chunk_id() == TAG_XRGD {
        let size = file.chunk_size();
        let count = (size / 28) as u8;
        arr.count = count;
        if size % (count as u32) == 0 {
            let n = count as usize;
            let mut bytes = vec![0u8; size as usize];
            file.read_bytes(&mut bytes);
            arr.data = (0..n)
                .map(|i| RegionElem::from_bytes(&bytes[i * 28..i * 28 + 28]))
                .collect();
            if file.swapped() {
                for e in arr.data.iter_mut() {
                    e.swap_tail();
                }
            }
            ok = true;
        } else {
            arr.count = 0;
        }
    }
    if file.next_chunk_id() == TAG_XRGB {
        let mut bytes = [0u8; 12];
        file.read_bytes(&mut bytes);
        for i in 0..3 {
            arr.tail[i] = u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        }
        if file.swapped() {
            for w in arr.tail.iter_mut() {
                *w = w.swap_bytes();
            }
        }
        return true;
    }
    ok
}

/// 正典 0048ef90: 「異なるか」の判定。相手が無ければ true、件数が
/// 違えば true、代表点が違えば true、要素列の memcmp が一致するか
/// 件数 0 なら false、それ以外は true を返す。代表点の比較は
/// 正典ブロック外の点比較ヘルパーによるため、ここでは同種の点に
/// 対する成分単位の != (0048ed40 の点型で定義された演算と同形) を使う。
pub fn region_data_differs(a: &RegionArray, a_point: &[f32; 3], other: Option<(&RegionArray, &[f32; 3])>) -> bool {
    let (b, b_point) = match other {
        None => return true,
        Some(x) => x,
    };
    let count = a.count;
    if count != b.count {
        return true;
    }
    if a_point[0] != b_point[0] || a_point[1] != b_point[1] || a_point[2] != b_point[2] {
        return true;
    }
    if count == 0 {
        return false;
    }
    for i in 0..count as usize {
        if a.items[i] != b.items[i] {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MemStream {
        data: Vec<u8>,
        pos: usize,
    }
    impl SaveStream for MemStream {
        fn read_bytes(&mut self, buf: &mut [u8]) {
            buf.copy_from_slice(&self.data[self.pos..self.pos + buf.len()]);
            self.pos += buf.len();
        }
    }

    #[test]
    fn array_load_reads_count_then_items() {
        let mut bytes = vec![2u8];
        let e = RegionElem { words: [1, 2, 3, 4, 5, 6, 7] };
        bytes.extend_from_slice(&e.to_bytes());
        bytes.extend_from_slice(&e.to_bytes());
        let mut s = MemStream { data: bytes, pos: 0 };
        let mut arr = RegionArray { count: 0, items: vec![] };
        region_array_load(&mut arr, &mut s);
        assert_eq!(arr.count, 2);
        assert_eq!(arr.items[1].words[6], 7);
    }

    struct RecWriter {
        chunks: Vec<(u32, Vec<u8>)>,
        points: Vec<(u32, [f32; 3], u32)>,
    }
    impl ChunkWriter for RecWriter {
        fn write_chunk(&mut self, tag: u32, data: &[u8]) {
            self.chunks.push((tag, data.to_vec()));
        }
        fn write_point(&mut self, tag: u32, point: &[f32; 3], count: u32) {
            self.points.push((tag, *point, count));
        }
    }

    #[test]
    fn save_swaps_around_write_and_restores() {
        let e = RegionElem { words: [0, 0x01020304, 0, 0, 0, 0, 0] };
        let mut owner = RegionOwner { count: 1, entries: vec![e], point: [1.0, 2.0, 3.0] };
        let mut w = RecWriter { chunks: vec![], points: vec![] };
        region_data_save(&mut owner, true, &[0.0, 0.0, 0.0], &mut w);
        assert_eq!(w.chunks.len(), 1);
        assert_eq!(w.chunks[0].0, TAG_XRGD);
        // 書き込みバイトはスワップ済み (0x01020304 → 0x04030201、LE で 01 02 03 04)
        assert_eq!(&w.chunks[0].1[4..8], &[0x01, 0x02, 0x03, 0x04]);
        // 所有者側は元に戻っている
        assert_eq!(owner.entries[0].words[1], 0x01020304);
        assert_eq!(w.points.len(), 1);
        assert_eq!(w.points[0].0, TAG_XRGB);
        // 点が基準と同じなら書かない
        let mut owner2 = RegionOwner { count: 0, entries: vec![], point: [0.0; 3] };
        let mut w2 = RecWriter { chunks: vec![], points: vec![] };
        region_data_save(&mut owner2, false, &[0.0; 3], &mut w2);
        assert!(w2.chunks.is_empty() && w2.points.is_empty());
    }

    struct FakeFile {
        chunks: Vec<u32>,
        idx: usize,
        size: u32,
        swapped: bool,
        data: Vec<u8>,
        pos: usize,
    }
    impl RegionFile for FakeFile {
        fn next_chunk_id(&mut self) -> u32 {
            let c = self.chunks[self.idx];
            self.idx += 1;
            c
        }
        fn chunk_size(&self) -> u32 {
            self.size
        }
        fn swapped(&self) -> bool {
            self.swapped
        }
        fn read_bytes(&mut self, buf: &mut [u8]) {
            buf.copy_from_slice(&self.data[self.pos..self.pos + buf.len()]);
            self.pos += buf.len();
        }
    }

    #[test]
    fn grass_load_xrgd_then_xrgb() {
        let e = RegionElem { words: [9, 1, 2, 3, 4, 5, 6] };
        let mut data = e.to_bytes().to_vec();
        data.extend_from_slice(&[10, 0, 0, 0, 20, 0, 0, 0, 30, 0, 0, 0]);
        let mut f = FakeFile {
            chunks: vec![TAG_XRGD, TAG_XRGB],
            idx: 0,
            size: 28,
            swapped: false,
            data,
            pos: 0,
        };
        let mut arr = GrassArray { count: 0, data: vec![], tail: [0; 3] };
        assert!(grass_array_load(&mut arr, &mut f));
        assert_eq!(arr.count, 1);
        assert_eq!(arr.data[0].words[0], 9);
        assert_eq!(arr.tail, [10, 20, 30]);
    }

    #[test]
    fn grass_load_bad_remainder_zeroes_count() {
        // size=30 → count=1, 30%1==0 なので読み込む。size=57 → count=2, 57%2=1 で失敗。
        let mut f = FakeFile {
            chunks: vec![TAG_XRGD, 0],
            idx: 0,
            size: 57,
            swapped: false,
            data: vec![0; 64],
            pos: 0,
        };
        let mut arr = GrassArray { count: 9, data: vec![], tail: [0; 3] };
        assert!(!grass_array_load(&mut arr, &mut f));
        assert_eq!(arr.count, 0);
    }

    #[test]
    fn differs_cases() {
        let a = RegionArray { count: 1, items: vec![RegionElem::default()] };
        let b = RegionArray { count: 1, items: vec![RegionElem::default()] };
        let p = [1.0, 2.0, 3.0];
        assert!(!region_data_differs(&a, &p, Some((&b, &p))));
        assert!(region_data_differs(&a, &p, None));
        let c = RegionArray { count: 2, items: vec![] };
        assert!(region_data_differs(&a, &p, Some((&c, &p))));
    }
}
