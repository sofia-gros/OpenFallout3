//! 効果まわりの下書き群 (後半: テクスチャ選択・ピクセル・連結・ストリーム・走査)。

/// テクスチャ候補。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexCandidate {
    /// 幅。
    pub width: u32,
    /// 高さ。
    pub height: u32,
    /// 形式コードを持つ内部オブジェクト (無ければ0扱い)。
    pub format: Option<u32>,
}

/// 描画対象オブジェクト。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderTarget {
    /// 幅。
    pub width: u32,
    /// 高さ。
    pub height: u32,
    /// バッファの形式コード (内部オブジェクト経由、無ければ0)。
    pub buffer_format: Option<u32>,
    /// 予備ターゲット。
    pub fallback: TexCandidate,
    /// 種別判定対象に一致するか。
    pub is_kind: bool,
}

/// 候補テクスチャが使えるか判定し、使えなければ処理シームへ委ねる。
/// 戻り値: 候補をそのまま使う場合はその候補、委ねた場合はシーム結果。
pub fn select_texture(
    obj: &RenderTarget,
    other: Option<&TexCandidate>,
    process: impl FnOnce(TexCandidate) -> TexCandidate,
) -> TexCandidate {
    if !obj.is_kind {
        if let Some(o) = other {
            if o.width >= obj.width && o.height >= obj.height {
                let fmt = o.format.unwrap_or(0);
                let buf_fmt = obj.buffer_format.unwrap_or(0);
                if fmt == buf_fmt {
                    return *o;
                }
            }
        }
        let buf = TexCandidate { width: obj.width, height: obj.height, format: obj.buffer_format };
        return process(buf);
    }
    let target = obj.fallback;
    if let Some(o) = other {
        if o.width >= target.width && o.height >= target.height {
            return *o;
        }
    }
    process(target)
}

/// ピクセルデータ (ミップマップ付き)。
pub struct PixelData {
    /// ミップマップ段数。
    pub levels: u32,
    /// 段ごとの幅。
    pub widths: Vec<u32>,
    /// 段ごとの高さ。
    pub heights: Vec<u32>,
    /// 段ごとのバイトオフセット。
    pub offsets: Vec<usize>,
    /// ピクセル列 (RGBA 4バイト/画素)。
    pub pixels: Vec<u8>,
    /// 改訂番号。
    pub revision: u32,
}

/// 各ミップ段で、段番号に応じたチャンネルを0xFFで塗る。
/// 段1: ch0 / 段2: ch1 / 段3: ch2 / 段4: ch1,ch0 / 段5: ch1,ch2 / 段6: ch2,ch0。
/// それ以外の段では何も書かない。最後に改訂番号を増やす。
pub fn paint_mipmap_channels(data: &mut PixelData) {
    for i in 1..data.levels {
        let w = data.widths[i as usize];
        let h = data.heights[i as usize];
        let base = data.offsets[i as usize];
        let stride = (w * 4) as usize;
        for y in 0..h {
            let mut row_offset = y as usize * stride;
            for _x in 0..w {
                let channels: &[usize] = match i - 1 {
                    0 => &[0],
                    1 => &[1],
                    2 => &[2],
                    3 => &[1, 0],
                    4 => &[1, 2],
                    5 => &[2, 0],
                    _ => &[],
                };
                for &ch in channels {
                    data.pixels[base + row_offset + ch] = 0xff;
                }
                row_offset += 4;
            }
        }
    }
    data.revision += 1;
}

/// 名前でテクスチャを設定する対象。
pub struct NamedTexture {
    /// オフセット0x60のテクスチャスロット。
    pub texture_slot: usize,
    /// オフセット0x64の名前ポインタ (0なら後段なし)。
    pub name_ptr: usize,
}

impl NamedTexture {
    /// 基底呼び出しの後、名前が有ればテクスチャ取得シームを呼ぶ。
    pub fn set_texture_by_name(
        &self,
        arg: i32,
        base_call: impl FnOnce(i32),
        get_texture: impl FnOnce(usize, bool, usize, bool, bool),
    ) {
        base_call(arg);
        if self.name_ptr != 0 {
            get_texture(self.name_ptr, true, self.texture_slot, false, false);
        }
    }
}

/// 連結ノード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainNode {
    /// 識別子。
    pub id: usize,
    /// 次ノードの添字 (無ければNone)。
    pub next: Option<usize>,
}

/// ノード列から番兵を探し、見つかれば (または両方探した後に) コールバックする。
/// 1回目で番兵Aを探し、無ければ最初から番兵Bを探す。どちらでも最後はコールバック。
/// 先頭オブジェクトが無い場合は何もしない。
pub fn dispatch_chain_callback(
    head: Option<usize>,
    nodes: &[ChainNode],
    sentinel_a: usize,
    sentinel_b: usize,
    value: i32,
    callback: impl FnOnce(usize, i32, i32),
) {
    let Some(start) = head else { return };
    let find = |sentinel: usize| -> bool {
        let mut cur = Some(start);
        while let Some(idx) = cur {
            let node = &nodes[idx];
            if node.id == sentinel {
                return true;
            }
            cur = node.next;
        }
        false
    };
    if !find(sentinel_a) {
        let _ = find(sentinel_b);
    }
    callback(start, 0, value);
}

/// ストリーム読み込みシーム。
pub trait StreamSeams {
    /// 基底読み込み。
    fn base_load(&mut self);
    /// 生バイト読み込み (宛先フィールド名, バイト数)。
    fn read_raw(&mut self, field: &'static str, bytes: usize);
    /// 値読み取り。
    fn read_value(&mut self, v: &mut u32);
    /// 内部オブジェクトへの値設定。
    fn apply_value(&mut self, v: u32);
    /// 値による後処理。
    fn post_value(&mut self, v: u32);
}

/// ストリームからフィールド群を読む。版数が0x1F以上なら追加4フィールドも読む。
pub fn load_from_stream<S: StreamSeams>(s: &mut S, stream_version: u32) {
    s.base_load();
    s.read_raw("m6c", 4);
    let mut v = 0u32;
    s.read_value(&mut v);
    s.apply_value(v);
    s.post_value(v);
    if stream_version >= 0x1f {
        s.read_raw("m70", 4);
        s.read_raw("m74", 4);
        s.read_raw("m78", 4);
        s.read_raw("m7c", 4);
    }
}

/// 走査対象オブジェクト。
#[derive(Clone, Copy)]
pub struct SweepObject {
    /// 仮想呼び出しシーム。
    pub call: fn(),
}

/// テーブル群を走査して仮想呼び出しを行う。
/// 第1表は有効フラグが有る時だけ、要素数0x270/4=156、呼び出しは表の各非空要素へ。
/// 第2表は常時、要素数0x340/4=208。最後に自身の後処理シームを呼ぶ。
pub fn sweep_tables(
    enabled: bool,
    table1: &[Option<SweepObject>],
    table2: &[Option<SweepObject>],
    self_call: impl FnOnce(),
) {
    if enabled {
        for obj in table1.iter().take(0x270 / 4).flatten() {
            (obj.call)();
        }
    }
    for obj in table2.iter().take(0x340 / 4).flatten() {
        (obj.call)();
    }
    self_call();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn texture_select() {
        let obj = RenderTarget {
            width: 10,
            height: 10,
            buffer_format: Some(7),
            fallback: TexCandidate { width: 4, height: 4, format: None },
            is_kind: false,
        };
        let other = TexCandidate { width: 16, height: 16, format: Some(7) };
        assert_eq!(select_texture(&obj, Some(&other), |t| t), other);
        let small = TexCandidate { width: 2, height: 2, format: Some(7) };
        let via = select_texture(&obj, Some(&small), |t| TexCandidate { width: 99, ..t });
        assert_eq!(via.width, 99);
    }
    #[test]
    fn mipmap_paint() {
        let mut d = PixelData {
            levels: 3,
            widths: vec![2, 2, 1],
            heights: vec![2, 1, 1],
            offsets: vec![0, 16, 24],
            pixels: vec![0u8; 32],
            revision: 0,
        };
        paint_mipmap_channels(&mut d);
        // 段1 (i=1): ch0
        assert_eq!(d.pixels[16], 0xff);
        assert_eq!(d.pixels[17], 0);
        // 段2 (i=2): ch1
        assert_eq!(d.pixels[24 + 1], 0xff);
        assert_eq!(d.revision, 1);
    }
    #[test]
    fn chain_callback() {
        let nodes = vec![
            ChainNode { id: 10, next: Some(1) },
            ChainNode { id: 20, next: None },
        ];
        let hit = RefCell::new(0);
        dispatch_chain_callback(Some(0), &nodes, 20, 99, 7, |_, z, v| {
            assert_eq!((z, v), (0, 7));
            *hit.borrow_mut() += 1;
        });
        assert_eq!(*hit.borrow(), 1);
    }
    #[test]
    fn stream_load_order() {
        struct Rec(Vec<String>);
        impl StreamSeams for Rec {
            fn base_load(&mut self) {
                self.0.push("base".into());
            }
            fn read_raw(&mut self, f: &'static str, _b: usize) {
                self.0.push(f.into());
            }
            fn read_value(&mut self, v: &mut u32) {
                *v = 3;
                self.0.push("read".into());
            }
            fn apply_value(&mut self, _v: u32) {
                self.0.push("apply".into());
            }
            fn post_value(&mut self, _v: u32) {
                self.0.push("post".into());
            }
        }
        let mut r = Rec(vec![]);
        load_from_stream(&mut r, 0x20);
        assert_eq!(r.0, vec!["base", "m6c", "read", "apply", "post", "m70", "m74", "m78", "m7c"]);
        let mut r2 = Rec(vec![]);
        load_from_stream(&mut r2, 0x10);
        assert_eq!(r2.0.len(), 5);
    }
}
