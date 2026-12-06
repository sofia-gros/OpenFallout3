//! B011 ドラフト: ラグドール定義の読み込み。
//!
//! 根拠はステップ1監査台帳の要素トレース。チャンク供給と副作用は
//! トレイトとして受け取り、意味を発明しない。

/// ラグドール定義の読み込み (台帳 G042:34、判定 divergent の行)。
/// 先頭チャンク種別が 0x63 でなければ false。チャンクループで各種別を処理し、
/// ファイル終端判定が偽になったら抜ける。最後に true を返す。
pub trait RagdollChunkSource {
    /// 現在のチャンク種別を返す
    fn chunk_type(&mut self) -> u32;
    /// チャンクサイズ
    fn chunk_size(&mut self) -> u32;
    /// バイト列を読み取る
    fn read_bytes(&mut self, buf: &mut [u8]);
    /// 4バイト値を読む
    fn read_value(&mut self) -> u32;
    /// エンディアン変換が必要か
    fn endian_conversion_required(&self) -> bool;
    /// 次チャンクへ進めるか (原典の継続判定)
    fn advance(&mut self) -> bool;
}

/// ラグドール読み込みの副作用受け口。
pub trait RagdollLoadSink {
    /// EDID の設定
    fn set_editor_id(&mut self, bytes: &[u8]);
    /// OBND の読み込み
    fn load_obnd(&mut self, src: &mut dyn RagdollChunkSource);
    /// モデルの読み込み
    fn load_model(&mut self, src: &mut dyn RagdollChunkSource);
    /// DATA の各値の適用 (foot, leg, head, grab と5つの真偽)
    fn apply_data(&mut self, foot: u16, leg: u16, head: u16, grab: u16, flags: [bool; 5]);
    /// XNAM の設定
    fn set_xnam(&mut self, value: u32);
    /// TNAM の設定
    fn set_tnam(&mut self, value: u32);
    /// RAFD の格納 (バイト列)
    fn store_rafd(&mut self, bytes: &[u8]);
    /// RAFB の格納 (16ビット列)
    fn store_rafb(&mut self, values: &[u16]);
    /// RAPS の格納 (バイト列)
    fn store_raps(&mut self, bytes: &[u8]);
    /// ANAM の設定
    fn set_aname(&mut self, bytes: &[u8]);
}

/// ラグドール読み込み本体。
pub fn ragdoll_load<S: RagdollChunkSource, K: RagdollLoadSink>(
    source: &mut S,
    sink: &mut K,
    prepare: &mut dyn FnMut(&mut S),
    rafb_count: usize,
) -> bool {
    if source.chunk_type() != 0x63 {
        return false;
    }
    prepare(source);
    loop {
        let chunk = source.chunk_type();
        if chunk == 0 {
            break;
        }
        match chunk {
            0x4449_4445 => {
                // EDID
                let size = source.chunk_size() as usize;
                let mut id = vec![0u8; size];
                source.read_bytes(&mut id[..size.min(512)]);
                sink.set_editor_id(&id);
            }
            0x444e_424f => sink.load_obnd(source),
            0x4c44_4f4d | 0x5444_4f4d => sink.load_model(source),
            0x4154_4144 => {
                // DATA: u16 x4 + bool x5 の保存レイアウト
                let mut buf = [0u8; 13];
                source.read_bytes(&mut buf);
                let get16 = |o: usize| u16::from_le_bytes([buf[o], buf[o + 1]]);
                let mut values = (get16(0), get16(2), get16(4), get16(6));
                let mut flags = [buf[8] != 0, buf[9] != 0, buf[10] != 0, buf[11] != 0, buf[12] != 0];
                if source.endian_conversion_required() {
                    values = (
                        values.0.swap_bytes(),
                        values.1.swap_bytes(),
                        values.2.swap_bytes(),
                        values.3.swap_bytes(),
                    );
                    let _ = &mut flags;
                }
                sink.apply_data(values.0, values.1, values.2, values.3, flags);
            }
            0x4d41_4e58 => {
                let v = source.read_value();
                sink.set_xnam(v);
            }
            0x4d41_4e54 => {
                let v = source.read_value();
                sink.set_tnam(v);
            }
            0x4446_4152 => {
                let mut buf = vec![0u8; source.chunk_size() as usize];
                source.read_bytes(&mut buf);
                sink.store_rafd(&buf);
            }
            0x4246_4152 => {
                // RAFB: 保持列の要素数 (rafb_count) x2 バイトを読む。
                let count = rafb_count;
                let mut buf = vec![0u8; count * 2];
                source.read_bytes(&mut buf);
                let mut values: Vec<u16> = buf
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                if source.endian_conversion_required() {
                    for v in values.iter_mut() {
                        *v = v.swap_bytes();
                    }
                }
                sink.store_rafb(&values);
            }
            0x5350_4152 => {
                let mut buf = vec![0u8; source.chunk_size() as usize];
                source.read_bytes(&mut buf);
                sink.store_raps(&buf);
            }
            0x4d41_4e41 => {
                let size = source.chunk_size() as usize;
                let mut name = vec![0u8; size];
                source.read_bytes(&mut name);
                sink.set_aname(&name);
            }
            _ => {}
        }
        if !source.advance() {
            break;
        }
    }
    true
}

