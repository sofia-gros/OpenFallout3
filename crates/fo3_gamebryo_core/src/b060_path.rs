//! パス補間器まわりの下書き（チャネル参照・範囲・キー探索・基底評価・複製・ストリーム入出力）。
//! 配置先: crates/fo3_gamebryo_core/src/b060_path.rs（後半は b060_path2.rs）

/// チャネルデータの各オフセット値（+0x08 / +0x0C / +0x10 / +0x14 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChannelData {
    /// +0x08 のポインタ先相当の値。
    pub value_at_08: i32,
    /// +0x0C（ポインタを int 配列とみたときの 3 番目）。
    pub value_at_0c: i32,
    /// +0x10 の値。
    pub value_at_10: i32,
    /// +0x14 のバイト値。
    pub byte_at_14: u8,
}

/// 2 つのチャネルスロット（+0x18 と +0x1C）を持つ殻。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathShell {
    /// スロット 0（+0x18）。
    pub slot0: Option<ChannelData>,
    /// スロット 1（+0x1C）。
    pub slot1: Option<ChannelData>,
}

/// 添字が奇数のときだけ削除する（G061:16）。基底クリーンアップを先に呼び、奇数なら削除し、削除したかを返す。
pub fn destroy_if_odd(index: i16, cleanup: impl FnOnce(), delete: impl FnOnce()) -> bool {
    cleanup();
    if index & 1 != 0 {
        delete();
        return true;
    }
    false
}

/// チャネル番号から内部添字へ変換する（G061:231）。0→1、1→0、それ以外→6。
pub fn channel_index(channel: u16) -> i32 {
    if channel == 0 {
        return 1;
    }
    if channel == 1 {
        0
    } else {
        6
    }
}

impl PathShell {
    fn slot(&self, index: i16) -> Option<ChannelData> {
        match index {
            0 => self.slot0,
            1 => self.slot1,
            _ => None,
        }
    }
    /// スロット先の +0x08 値を返す（G061:232）。スロットが無い・対象が無ければ 0。
    pub fn channel_value_at_08(&self, index: i16) -> i32 {
        self.slot(index).map(|p| p.value_at_08).unwrap_or(0)
    }
    /// スロット先の +0x10 値を返す（G061:233）。
    pub fn value_by_index(&self, index: i16) -> i32 {
        self.slot(index).map(|p| p.value_at_10).unwrap_or(0)
    }
    /// スロット先の +0x0C 値を返す（G061:234）。
    pub fn value_at_0c(&self, index: i16) -> i32 {
        self.slot(index).map(|p| p.value_at_0c).unwrap_or(0)
    }
    /// スロット先の +0x14 バイトを返す（G061:235）。
    pub fn byte_by_index(&self, index: u16) -> u8 {
        let s = if index == 0 {
            self.slot0
        } else if index == 1 {
            self.slot1
        } else {
            None
        };
        s.map(|p| p.byte_at_14).unwrap_or(0)
    }
}

/// 範囲計算（G061:236）。初期 min/max を置き、キー数が正で先頭・末尾が存在すれば広げ、
/// 両端が番兵値と一致すれば 0 に戻す。
pub fn compute_range(
    init_min: f32,
    init_max: f32,
    key_count: i32,
    first: Option<f32>,
    last: Option<f32>,
    sentinel_min: f64,
    sentinel_max: f64,
) -> (f32, f32) {
    let (mut mn, mut mx) = (init_min, init_max);
    if key_count > 0 {
        if let (Some(f), Some(l)) = (first, last) {
            if f < mn {
                mn = f;
            }
            if l > mx {
                mx = l;
            }
            if (mn as f64) == sentinel_min && (mx as f64) == sentinel_max {
                mn = 0.0;
                mx = 0.0;
            }
        }
    }
    (mn, mx)
}

/// スロット 1 のデータへ開始時刻と最大距離を転送する（G061:237）。無ければ何もしない。
pub fn forward_range_to_slot1(slot1_present: bool, start: f32, max_dist: f32, sink: impl FnOnce(f32, f32)) {
    if slot1_present {
        sink(start, max_dist);
    }
}

/// 複製処理（G061:238）: 基底→パス対象→割合対象の順に、各々存在すれば複製処理を呼ぶ。
pub fn process_clone_path(
    order: &mut Vec<&'static str>,
    has_path: bool,
    has_pct: bool,
) {
    order.push("base");
    if has_path {
        order.push("path");
    }
    if has_pct {
        order.push("pct");
    }
}

/// 要素ヘッダ（型・要素サイズ・要素配列）。
pub struct ElementHeader<'a> {
    /// 型添字。
    pub type_index: i32,
    /// 要素サイズ。
    pub element_size: u8,
    /// 要素配列のバイト列。
    pub base: &'a [u8],
}

/// 補間関数の型（時刻、要素 A、要素 B、出力）。
pub type ElementFn = fn(f32, &[u8], &[u8], &mut [u8]);

/// 要素補間のディスパッチ（G061:240）。ヘッダが無ければ型 0・サイズ 0・基底なしで表を呼ぶ。
pub fn dispatch_element(
    time: f32,
    header: Option<&ElementHeader<'_>>,
    index_a: i32,
    index_b: i32,
    data: &mut [u8],
    table: &[ElementFn],
) {
    let (ty, size, base): (i32, usize, &[u8]) = match header {
        Some(h) => (h.type_index, h.element_size as usize, h.base),
        None => (0, 0, &[]),
    };
    let off_a = size * index_a as usize;
    let off_b = size * index_b as usize;
    let a = base.get(off_a..off_a + size).unwrap_or(&[]);
    let b = base.get(off_b..off_b + size).unwrap_or(&[]);
    table[ty as usize](time, a, b, data);
}

