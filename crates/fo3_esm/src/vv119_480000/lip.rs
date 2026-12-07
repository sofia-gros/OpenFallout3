//! リップシンク表まわり。正典根拠: vv-117/canon/0048ba20.txt, 0048bb10.txt,
//! 0048be80.txt, 0048c130.txt, 0048c280.txt, 0048bd00.txt、および正典ファイル
//! 本体 (f3blk_00480000_o2.cpp 行 3003 付近) のゼロラン展開関数の定義。
//! チャンネル重み表の実値は台帳データ行 (audit/chunks/ledger-G012.tsv 行 418、
//! 実行ファイル .rdata から抽出された 16 個の f32) による。

/// チャンネル重み表 (16 チャンネル分)。
pub const CHANNEL_WEIGHTS: [f32; 16] = [
    0.7, 0.95, 0.0, 0.0, 0.0, 0.4, 0.4, 0.0, 0.6, 0.0, 0.0, 0.6, 0.95, 0.2, 0.2, 0.4,
];

/// 1 フレーム分の float 数 (音素 16 + 汎用 17)。
const FRAME_FLOATS: usize = 33;

/// リップシンク表。正典のコンストラクタ (0048ba20) どおり、単一ブロックを
/// 確保してゼロ初期化し、音素行 (16 float) と汎用行 (17 float) を
/// インターリーブ配置する。ブロック確保量は count * 0x110 float。
pub struct LipTable {
    /// フレーム数。
    pub count: u32,
    /// 開始オフセット (サンプル時の index から引く基準値)。
    pub base: i32,
    block: Vec<f32>,
}

impl LipTable {
    /// 正典 0048ba20: count と value を保持し、count * 0x110 float の単一
    /// ブロックをゼロ初期化する。行 i の音素は block[33*i..33*i+16]、
    /// 汎用は block[33*i+16..33*i+33]。
    pub fn new(count: u32, value: i32) -> LipTable {
        LipTable { count, base: value, block: vec![0.0; count as usize * 0x110] }
    }

    /// フレーム i の音素行 (16 チャンネル)。
    pub fn phoneme_row(&self, i: u32) -> &[f32] {
        let o = i as usize * FRAME_FLOATS;
        &self.block[o..o + 16]
    }

    /// フレーム i の音素行 (可変)。
    pub fn phoneme_row_mut(&mut self, i: u32) -> &mut [f32] {
        let o = i as usize * FRAME_FLOATS;
        &mut self.block[o..o + 16]
    }

    /// フレーム i の汎用行 (17 チャンネル)。
    pub fn generic_row(&self, i: u32) -> &[f32] {
        let o = i as usize * FRAME_FLOATS + 16;
        &self.block[o..o + 17]
    }

    /// フレーム i の汎用行 (可変)。
    pub fn generic_row_mut(&mut self, i: u32) -> &mut [f32] {
        let o = i as usize * FRAME_FLOATS + 16;
        &mut self.block[o..o + 17]
    }

    /// 正典 0048bb10: 重み付き argmax チャンネルの平滑化サンプル (単一 float)。
    /// idx = index - base、範囲外は 0.0。bestIdx は j = 0..16 の
    /// At(idx, j) * 重み[j] の argmax (厳密 > でのみ更新)。
    /// value は中央部で 5 フレーム平均、端で 2 フレーム平均、それ以外は単一値。
    /// 戻り値は 重み[bestIdx] * value。
    /// 丸め位置 (バイナリで確認): 5 フレーム和・2 フレーム和は x87 拡張精度
    /// のまま累積され (中間の f32 格納なし)、倍精度定数 5.0 での除算 /
    /// 0.5 の乗算まで拡張精度で評価され、f32 への格納は最後の 1 回だけ。
    /// argmax の積も拡張精度のまま、f32 格納済みの best と比較される
    /// (best への代入時のみ f32 へ丸まる)。本実装は f64 を拡張精度の
    /// モデルとして使い、部分和・積を f32 へ丸めない。
    pub fn sample_weighted(&self, index: i32) -> f32 {
        let idx = index - self.base;
        if idx < 0 || idx as u32 >= self.count {
            return 0.0;
        }
        let i = idx as u32;
        let at = |frame: u32, ch: usize| self.phoneme_row(frame)[ch];
        // best は f32 格納される変数: 初期積は代入時に f32 へ丸まる。
        let mut best: f32 = ((at(i, 0) as f64) * (CHANNEL_WEIGHTS[0] as f64)) as f32;
        let mut best_idx: usize = 0;
        for j in 1..16usize {
            // 積は拡張精度 (f64) のまま f32 の best と比較する。
            let v: f64 = (at(i, j) as f64) * (CHANNEL_WEIGHTS[j] as f64);
            if v > best as f64 {
                best = v as f32;
                best_idx = j;
            }
        }
        let value: f32;
        if idx > 1 && (idx as u32) < self.count.wrapping_sub(2) {
            // 加算順は正典どおり: idx-1, idx, idx+1, idx-2, idx+2。
            // 和は拡張精度で累積し、/ 5.0 (倍精度定数) の後に 1 回だけ f32 化。
            let sum: f64 = (at(i - 1, best_idx) as f64)
                + (at(i, best_idx) as f64)
                + (at(i + 1, best_idx) as f64)
                + (at(i - 2, best_idx) as f64)
                + (at(i + 2, best_idx) as f64);
            value = (sum / 5.0) as f32;
        } else if idx > 0 {
            value = ((((at(i - 1, best_idx) as f64) + (at(i, best_idx) as f64)) * 0.5)) as f32;
        } else if (idx as u32) < self.count.wrapping_sub(1) {
            value = ((((at(i + 1, best_idx) as f64) + (at(i, best_idx) as f64)) * 0.5)) as f32;
        } else {
            value = at(i, best_idx);
        }
        ((CHANNEL_WEIGHTS[best_idx] as f64) * (value as f64)) as f32
    }
}

/// 正典 0048be80: バッファから表を構築する。先頭 u32 がフレーム数、
/// 次の i32 が開始オフセット。以後フレーム毎に音素 16 + 汎用 17 float を
/// 読み、汎用 ch14/15/16 へ 3 つの音声設定値を乗算する (設定値の読み取りは
/// 倍精度で行われ、格納時に f32 へ戻る)。count > 1_000_000、または途中で
/// バッファが尽きた場合は生成途中の表を破棄して失敗 (None) を返す。
pub fn build_table_from_buffer(buf: &[u8], settings: [f32; 3]) -> Option<LipTable> {
    if buf.is_empty() || buf.len() < 4 {
        return None;
    }
    let rd32 = |o: usize| u32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
    let count = rd32(0);
    if count > 1_000_000 || buf.len() < 8 {
        return None;
    }
    let second = rd32(4) as i32;
    let mut offset = 8usize;
    let mut table = LipTable::new(count, second);
    for i in 0..count {
        for j in 0..16 {
            if offset + 4 > buf.len() {
                return None;
            }
            let v = f32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap());
            table.phoneme_row_mut(i)[j] = v;
            offset += 4;
        }
        for j in 0..17 {
            if offset + 4 > buf.len() {
                return None;
            }
            let v = f32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap());
            table.generic_row_mut(i)[j] = v;
            offset += 4;
        }
        for (k, ch) in [14usize, 15, 16].iter().enumerate() {
            let cur = table.generic_row(i)[*ch];
            table.generic_row_mut(i)[*ch] = ((settings[k] as f64) * (cur as f64)) as f32;
        }
    }
    Some(table)
}

/// バイトストリームの読み取り原語 (正典のストリーム Read: 読んだ分だけ
/// 位置が進む)。戻り値は実際に読めたバイト数。
pub trait LipByteStream {
    /// 最大 buf.len() バイト読み、読めたバイト数を返す。
    fn read(&mut self, buf: &mut [u8]) -> u32;
}

/// 正典のゼロラン展開関数 (正典ファイル本体 行 3003 の定義、本レーン対象
/// 0048c130 が呼ぶ外部ヘルパー)。size は入力側の残量カウンタで、リテラル
/// 1 バイトで 1、ゼロラン (0 バイト + u16 LE 回数) で 3 減る。読み取りに
/// 失敗したら false を返して止まる。size の減算は符号なしの回り込み。
pub fn decompress_zero_runs(stream: &mut dyn LipByteStream, out: &mut Vec<u8>, size: u32) -> bool {
    let mut size = size;
    let mut result = true;
    while size > 0 {
        let mut value = [0u8; 1];
        if stream.read(&mut value) == 0 {
            result = false;
            break;
        }
        if value[0] != 0 {
            out.push(value[0]);
            size = size.wrapping_sub(1);
        } else {
            let mut run_bytes = [0u8; 2];
            stream.read(&mut run_bytes);
            let run = u16::from_le_bytes(run_bytes) as usize;
            out.resize(out.len() + run, 0);
            size = size.wrapping_sub(3);
        }
    }
    result
}

/// 正典 0048c130 が使う多相ストリームのモデル。仮想関数の対応:
/// seekable = 位置リセット可能な開封検査、total_size = 全長取得、
/// read = 順次読み、read_block = 現在位置からの一括読み、
/// reset = グローバル位置へのシークバック、close = 終了処理。
pub trait LipStream: LipByteStream {
    /// 開封・シーク可否の検査。
    fn seekable(&mut self) -> bool;
    /// ストリーム全長。
    fn total_size(&mut self) -> u32;
    /// 現在位置から buf を満たすよう読む一括読み。
    fn read_block(&mut self, buf: &mut [u8]);
    /// 記録されたグローバル位置へ戻す。
    fn reset(&mut self);
    /// 終了処理。
    fn close(&mut self);
}

/// 正典 0048c130: ストリームから表を読み込む。ヘッダ第 1 語が 1 でない
/// ときはペイロードを事前走査してゼロラン展開後のサイズを数え
/// (非 0 バイト = 1、0 バイト + u16 LE = その回数)、ヘッダを
/// size = 展開後サイズ / magic = 1 / flag = 1 に書き換えてシークバック
/// する。確保量は hdr.size + 0x10 で、ペイロード長の厳密一致チェックは
/// ない。その後 0048be80 で表を構築する。
/// 注: 正典ブロック内の展開関数の宣言は 4 引数だが、正典ファイル本体の
/// 定義 (行 3003) は 3 引数 (stream, out, size) であり、本実装は定義側の
/// 本体トレースに従う。
pub fn load_table_from_stream(
    stream: Option<&mut dyn LipStream>,
    settings: [f32; 3],
) -> Option<LipTable> {
    let s = stream?;
    if s.seekable() {
        let mut size2 = s.total_size();
        let mut hdr = [0u8; 12];
        s.read(&mut hdr);
        let mut magic = u32::from_le_bytes(hdr[0..4].try_into().unwrap());
        let mut size_field = u32::from_le_bytes(hdr[4..8].try_into().unwrap());
        let flag = u32::from_le_bytes(hdr[8..12].try_into().unwrap());
        let mut flag = flag;
        if magic != 1 {
            size2 = size2.wrapping_sub(1);
            s.reset();
            let mut buf = vec![0u8; size2 as usize];
            s.read_block(&mut buf);
            let mut n: u32 = 0;
            let mut p = 0usize;
            while p < buf.len() {
                if buf[p] != 0 {
                    n = n.wrapping_add(1);
                    p += 1;
                } else {
                    p += 1;
                    // 末尾で u16 が欠ける場合は正典ではバッファ外読み (未定義
                    // 動作) になるため、欠けたバイトは 0 として数える。
                    let lo = if p < buf.len() { buf[p] } else { 0 };
                    let hi = if p + 1 < buf.len() { buf[p + 1] } else { 0 };
                    n = n.wrapping_add(u16::from_le_bytes([lo, hi]) as u32);
                    p += 2;
                }
            }
            size_field = n;
            magic = 1;
            flag = 1;
            s.reset();
        } else {
            size2 = size2.wrapping_sub(0xc);
        }
        let _ = magic;
        // 確保量は正典どおり hdr.size + 0x10 (分岐式の両辺が同じ値になる
        // 正典の形はメモに記録)。モデルでは Vec が肩代わりする。
        let _alloc_size = size_field.wrapping_add(0x10);
        let mut buf2: Vec<u8> = Vec::new();
        if flag & 1 != 0 {
            decompress_zero_runs(s, &mut buf2, size2);
        } else {
            buf2 = vec![0u8; size_field as usize];
            s.read_block(&mut buf2);
        }
        // 正典は解析関数へ常に hdr.size (size_field) を解析サイズとして渡す
        // (復号後の実バイト数ではない)。モデルでは解析対象バッファを
        // size_field バイトに切り詰め、不足分は確保バッファの残りとして
        // 0 で埋めたものとして扱い、その長さを bound にする。
        let mut parse_buf = buf2;
        parse_buf.resize(size_field as usize, 0);
        let result = build_table_from_buffer(&parse_buf, settings);
        s.close();
        return result;
    }
    s.close();
    None
}

/// アーカイブゲートのモデル (正典 0048c280 が使う外部アーカイブ層)。
pub trait ArchiveGate {
    /// 対象を開けるかどうかの検査。
    fn check(&mut self, obj: u32, a: u32, b: u32, c: i32) -> i32;
    /// 対象を開いてストリームを返す。
    fn open(&mut self, obj: u32, a: u32, b: u32, c: u32) -> Box<dyn LipStream>;
}

/// 正典 0048c280: ホルダの対象が非 null、ゲートが存在し、ゲート検査
/// (obj, 0, 0, -1) が非 0 のときだけ (obj, 0, 0x2800, 0x10) で開き、
/// ストリーム読み込み (0048c130) の結果を返す。それ以外は失敗。
pub fn open_table_via_gate(
    holder_obj: u32,
    gate: Option<&mut dyn ArchiveGate>,
    settings: [f32; 3],
) -> Option<LipTable> {
    if holder_obj != 0 {
        if let Some(gate) = gate {
            if gate.check(holder_obj, 0, 0, -1) != 0 {
                let mut stream = gate.open(holder_obj, 0, 0x2800, 0x10);
                return load_table_from_stream(Some(stream.as_mut()), settings);
            }
        }
    }
    None
}

/// 顔適用先のモデル (正典 0048bd00 の仮想関数群: 適用量設定、音素バッファ
/// 適用、汎用バッファ適用、チャンネル量設定)。
pub trait FaceTarget {
    /// 適用量の設定 (値, 0, 1, 1, 1, 0)。
    fn set_amount(&mut self, v: f32, a: i32, b: i32, c: i32, d: i32, e: i32);
    /// 音素バッファ (0x40 バイト) の適用。scale は 1/30 固定。
    fn apply_phoneme(&mut self, buf: &[u32; 16], scale: f32);
    /// 汎用バッファ (0x44 バイト) の適用。scale は 1/30 固定。
    fn apply_generic(&mut self, buf: &[u32; 17], scale: f32);
    /// チャンネル量の設定。
    fn set_channel_amount(&mut self, channel: i32, amount: f32, flag: i32);
}

/// 正典 0048bd00: 表を顔オブジェクトへ適用する。対象が null なら false。
/// base が負のとき a = (-base) * (1/30)、そうでなければ 0 とし、
/// v = min(a, 0.2) を適用量として設定する。次にフレーム毎に音素バッファ
/// (0x40 バイト) と汎用バッファ (0x44 バイト) を複写して scale 1/30 で
/// 適用し、amount > 0 ならチャンネル 0 と 2 へ amount を設定する。
pub fn apply_table_to_face(table: &LipTable, obj: Option<&mut dyn FaceTarget>, amount: f32) -> bool {
    let obj = match obj {
        None => return false,
        Some(o) => o,
    };
    let a: f32 = if table.base < 0 {
        (-table.base) as f32 * (1.0f32 / 30.0f32)
    } else {
        0.0
    };
    let v = if a > 0.2 { 0.2 } else { a };
    obj.set_amount(v, 0, 1, 1, 1, 0);
    for i in 0..table.count {
        let mut buf1 = [0u32; 16];
        for (j, x) in table.phoneme_row(i).iter().enumerate() {
            buf1[j] = x.to_bits();
        }
        let mut buf2 = [0u32; 17];
        for (j, x) in table.generic_row(i).iter().enumerate() {
            buf2[j] = x.to_bits();
        }
        obj.apply_phoneme(&buf1, 1.0f32 / 30.0f32);
        obj.apply_generic(&buf2, 1.0f32 / 30.0f32);
    }
    if amount > 0.0 {
        obj.set_channel_amount(0, amount, 1);
        obj.set_channel_amount(2, amount, 1);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_layout_interleaved_zeroed() {
        let t = LipTable::new(2, -5);
        assert_eq!(t.count, 2);
        assert_eq!(t.base, -5);
        assert_eq!(t.block.len(), 2 * 0x110);
        assert!(t.block.iter().all(|v| *v == 0.0));
        assert_eq!(t.phoneme_row(1).len(), 16);
        assert_eq!(t.generic_row(1).len(), 17);
    }

    #[test]
    fn sample_argmax_and_edges() {
        let mut t = LipTable::new(4, 0);
        // フレーム 1: ch1 (重み 0.95) が最大になるよう設定
        t.phoneme_row_mut(1)[1] = 1.0;
        t.phoneme_row_mut(0)[1] = 0.5;
        t.phoneme_row_mut(2)[1] = 0.5;
        // idx=1 は端の 2 フレーム平均: (0.5+1.0)*0.5=0.75、戻り 0.95*0.75
        let v = t.sample_weighted(1);
        assert!((v - 0.95 * 0.75).abs() < 1e-6);
        // 範囲外
        assert_eq!(t.sample_weighted(-1), 0.0);
        assert_eq!(t.sample_weighted(4), 0.0);
        // base の効き方: idx=0 かつ count=2 では端の 2 フレーム平均になる
        let mut t2 = LipTable::new(2, 10);
        t2.phoneme_row_mut(0)[12] = 2.0;
        assert!((t2.sample_weighted(10) - 0.95 * 1.0).abs() < 1e-6);
        // count=1 では単一値
        let mut t3 = LipTable::new(1, 10);
        t3.phoneme_row_mut(0)[12] = 2.0;
        assert!((t3.sample_weighted(10) - 0.95 * 2.0).abs() < 1e-6);
    }

    #[test]
    fn build_scales_generic_tail() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&(-3i32).to_le_bytes());
        for j in 0..16 {
            buf.extend_from_slice(&(j as f32).to_le_bytes());
        }
        for j in 0..17 {
            buf.extend_from_slice(&(100.0 + j as f32).to_le_bytes());
        }
        let t = build_table_from_buffer(&buf, [2.0, 3.0, 4.0]).unwrap();
        assert_eq!(t.base, -3);
        assert_eq!(t.generic_row(0)[14], 228.0);
        assert_eq!(t.generic_row(0)[15], 345.0);
        assert_eq!(t.generic_row(0)[16], 464.0);
        // 途中切断は破棄して失敗
        let truncated = &buf[..buf.len() - 4];
        assert!(build_table_from_buffer(truncated, [1.0; 3]).is_none());
        // count 上限
        let mut bad = Vec::new();
        bad.extend_from_slice(&1_000_001u32.to_le_bytes());
        bad.extend_from_slice(&0i32.to_le_bytes());
        assert!(build_table_from_buffer(&bad, [1.0; 3]).is_none());
    }

    struct SliceStream {
        data: Vec<u8>,
        pos: usize,
        closed: bool,
    }
    impl LipByteStream for SliceStream {
        fn read(&mut self, buf: &mut [u8]) -> u32 {
            let n = buf.len().min(self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            n as u32
        }
    }
    impl LipStream for SliceStream {
        fn seekable(&mut self) -> bool {
            true
        }
        fn total_size(&mut self) -> u32 {
            self.data.len() as u32
        }
        fn read_block(&mut self, buf: &mut [u8]) {
            self.read(buf);
        }
        fn reset(&mut self) {
            self.pos = 0;
        }
        fn close(&mut self) {
            self.closed = true;
        }
    }

    #[test]
    fn load_raw_stream_path() {
        // magic=1, flag=0 の生ペイロード経路
        let mut payload = Vec::new();
        payload.extend_from_slice(&1u32.to_le_bytes());
        payload.extend_from_slice(&0i32.to_le_bytes());
        for _ in 0..33 {
            payload.extend_from_slice(&0.5f32.to_le_bytes());
        }
        let mut data = Vec::new();
        data.extend_from_slice(&1u32.to_le_bytes()); // magic
        data.extend_from_slice(&(payload.len() as u32).to_le_bytes()); // size
        data.extend_from_slice(&0u32.to_le_bytes()); // flag
        data.extend_from_slice(&payload);
        let mut s = SliceStream { data, pos: 0, closed: false };
        let t = load_table_from_stream(Some(&mut s), [1.0; 3]).unwrap();
        assert_eq!(t.count, 1);
        assert_eq!(t.phoneme_row(0)[0], 0.5);
        assert!(s.closed);
    }

    #[test]
    fn sample_extended_precision_accumulation() {
        // 5 フレーム和が f32 累積では落ちる桁を含むケース:
        // 順序どおり 16777216 + 1 + 1 + 1 + 1。f32 では各 +1 が丸めで消え
        // 和は 16777216 になるが、拡張精度では 16777220 になり /5 = 3355444。
        let mut t = LipTable::new(5, 0);
        t.phoneme_row_mut(1)[1] = 16777216.0;
        t.phoneme_row_mut(2)[1] = 1.0;
        t.phoneme_row_mut(3)[1] = 1.0;
        t.phoneme_row_mut(0)[1] = 1.0;
        t.phoneme_row_mut(4)[1] = 1.0;
        let expected = ((0.95f64) * (3355444.0f64)) as f32;
        assert_eq!(t.sample_weighted(2), expected);
    }

    #[test]
    fn load_rle_parse_bound_is_header_size() {
        // magic=1, flag=1 の RLE 経路。ペイロードは 1 フレーム表 (140 バイト)。
        let mut payload = Vec::new();
        payload.extend_from_slice(&1u32.to_le_bytes());
        payload.extend_from_slice(&0i32.to_le_bytes());
        for _ in 0..33 {
            payload.extend_from_slice(&0.5f32.to_le_bytes());
        }
        // ゼロラン符号化: 非 0 はリテラル、0 の連続は 0 + u16 回数。
        let mut encoded = Vec::new();
        let mut i = 0usize;
        while i < payload.len() {
            if payload[i] != 0 {
                encoded.push(payload[i]);
                i += 1;
            } else {
                let mut run = 0usize;
                while i < payload.len() && payload[i] == 0 {
                    run += 1;
                    i += 1;
                }
                encoded.push(0);
                encoded.extend_from_slice(&(run as u16).to_le_bytes());
            }
        }
        let make_stream = |hdr_size: u32| {
            let mut data = Vec::new();
            data.extend_from_slice(&1u32.to_le_bytes());
            data.extend_from_slice(&hdr_size.to_le_bytes());
            data.extend_from_slice(&1u32.to_le_bytes());
            data.extend_from_slice(&encoded);
            SliceStream { data, pos: 0, closed: false }
        };
        // hdr.size が復号長より小さい場合、正典は hdr.size で切り詰めて
        // 解析するため表は作れない (復号長で解析すれば成功してしまう)。
        let mut s = make_stream(10);
        assert!(load_table_from_stream(Some(&mut s), [1.0; 3]).is_none());
        assert!(s.closed);
        // hdr.size が復号長と一致すれば成功する。
        let mut s2 = make_stream(payload.len() as u32);
        let t = load_table_from_stream(Some(&mut s2), [1.0; 3]).unwrap();
        assert_eq!(t.count, 1);
        assert_eq!(t.phoneme_row(0)[0], 0.5);
    }

    #[test]
    fn decompress_runs() {
        struct S {
            data: Vec<u8>,
            pos: usize,
        }
        impl LipByteStream for S {
            fn read(&mut self, buf: &mut [u8]) -> u32 {
                let n = buf.len().min(self.data.len() - self.pos);
                buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
                self.pos += n;
                n as u32
            }
        }
        // 'A', 0ランx3, 'B' → 入力 1+3+1 = 5 バイト
        let mut s = S { data: vec![b'A', 0, 3, 0, b'B'], pos: 0 };
        let mut out = Vec::new();
        assert!(decompress_zero_runs(&mut s, &mut out, 5));
        assert_eq!(out, vec![b'A', 0, 0, 0, b'B']);
    }
}
