//! 初期化・状態変更の下書き。

/// 型タグと零化されるデータ領域。
pub struct Init0180 {
    pub tag: u32,
    pub data: [u8; 4],
}

/// 型タグ 0x65 を置き、データ領域を零化する。
pub fn va004c0180(s: &mut Init0180) {
    s.tag = 0x65;
    s.data = [0; 4];
}

/// 種別と時刻設定配列。
pub struct Init3190 {
    pub kind: u32,
    pub settings: [u8; 8],
}

/// 種別 0x36 を置き、配列を零化してから要素5へ 0x3f を立てる。
pub fn va004c3190(s: &mut Init3190) {
    s.kind = 0x36;
    s.settings = [0; 8];
    s.settings[5] |= 0x3f;
}

/// リセット対象の3フィールド。
pub struct Reset2d60 {
    pub field: u32,
    pub word: u32,
    pub flags: u32,
}

/// フィールドとワードを 0 にし、フラグへ 0x3f を立てる。
pub fn va004c2d60(s: &mut Reset2d60) {
    s.field = 0;
    s.word = 0;
    s.flags |= 0x3f;
}

/// 初期値群（5バイト）。
pub struct Init2ad0 {
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub dd: u8,
    pub e: u8,
}

/// 0, 2, 0x1e, 0x1e, 0x1e の順で初期化する。
pub fn va004d2ad0() -> Init2ad0 {
    Init2ad0 { a: 0, b: 2, c: 0x1e, dd: 0x1e, e: 0x1e }
}

/// 色初期化対象。
pub struct Init2ca0 {
    pub tag: u32,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub unk: u8,
    pub flags: u32,
}

/// 基底初期化シームを呼び、色 0x1e とフラグ 2 を置く。
pub fn va004d2ca0(base_init: impl Fn(i32)) -> Init2ca0 {
    base_init(1);
    Init2ca0 { tag: 0x12, red: 0x1e, green: 0x1e, blue: 0x1e, unk: 0, flags: 2 }
}

/// 構築されるノード。
pub struct Node620 {
    pub f0: i32,
    pub f1: i32,
    pub f2: i32,
    pub f3: i32,
    pub f4: i32,
    pub f5: i32,
}

/// 引数を e,a,b,c,d の順に格納し、末尾を 0 にする。
pub fn va004ca620(a: i32, b: i32, c: i32, d: i32, e: i32) -> Node620 {
    Node620 { f0: e, f1: a, f2: b, f3: c, f4: d, f5: 0 }
}

/// 3フィールド保持体。
#[derive(Clone, Copy)]
pub struct Holder9180 {
    pub a: i32,
    pub b: i32,
    pub c: i32,
}

/// 3フィールドを相手からコピーする。
pub fn va004d9180(this: &mut Holder9180, o: &Holder9180) {
    this.a = o.a;
    this.b = o.b;
    this.c = o.c;
}

/// 識別子を置いてから保持値を割り当てる。
pub fn va004ddf20(holder: &mut Holder9180, id: i32, value: &Holder9180) {
    holder.a = id;
    holder.b = value.b;
    holder.c = value.c;
}

/// 0x20 ビット対象。
pub struct Flag3340 {
    pub flags: u32,
}

/// ビットを立て／落とし、その後に必ずシームへ 2 を渡す。
pub fn va004d3340(s: &mut Flag3340, enabled: bool, notify: impl Fn(u32)) {
    if enabled {
        s.flags |= 0x20;
    } else {
        s.flags &= 0xdf;
    }
    notify(2);
}

/// 0x40 ビット対象。
pub struct Flag3360 {
    pub flags: u32,
}

/// ビットを立て／落とし、その後に必ず変更通知シームへ 2 を渡す。
pub fn va004d3360(s: &mut Flag3360, enable: bool, notify: impl Fn(u32)) {
    if enable {
        s.flags |= 0x40;
    } else {
        s.flags &= !0x40;
    }
    notify(2);
}

/// 0x400 ビット対象。
pub struct Flag3bc0 {
    pub flags: u32,
}

/// 現在値を読み、ビットを立てた値／落とした値を書き戻す。
pub fn va004d3bc0(s: &mut Flag3bc0, enabled: bool) {
    let value = s.flags;
    if enabled {
        s.flags = value | 0x400;
    } else {
        s.flags = value & 0xffff_fbff;
    }
}

/// テーブル合計: 範囲内かつ行があれば6値合計し、1 から引く。
pub fn va004c9540(group: u8, slot: u16, row: impl Fn(u8, u16) -> Option<[f32; 6]>) -> f32 {
    let mut total = 0.0f32;
    if group < 4 && slot < 0x121 {
        if let Some(w) = row(group, slot) {
            let mut sum = 0.0f32;
            for i in 0..6 {
                sum += w[i];
            }
            total = sum;
        }
    }
    1.0f32 - total
}

/// テーブル単値: 範囲内かつ行があればその要素、無ければ 0。
pub fn va004c95d0(group: u8, slot: u16, index: u16, row: impl Fn(u8, u16) -> Option<[f32; 6]>) -> f32 {
    let mut total = 0.0f32;
    if group < 4 && slot < 0x121 && index < 6 {
        if let Some(w) = row(group, slot) {
            total = w[index as usize];
        }
    }
    total
}

/// 行が存在すれば全スロット分を単値取得シームで合計する。
pub fn va004c9910(group: u8, c: u16, row_exists: impl Fn(u8, u16) -> bool, get: impl Fn(u8, u16, u16) -> f32) -> f32 {
    let mut total = 0.0f32;
    if row_exists(group, c) {
        for i in 0..0x121u16 {
            total += get(group, i, c);
        }
    }
    total
}

/// テーブル書込: 正値なら書込、非正値なら行があれば 0 を書く。
pub fn va004c9630(table: Option<&mut [Option<[[f32; 6]; 0x121]>; 4]>, a: u8, b: u16, c: u16, val: f32) {
    if a < 4 && b < 0x121 && c < 6 {
        if let Some(t) = table {
            if val > 0.0f32 {
                if let Some(row) = &mut t[a as usize] {
                    row[b as usize][c as usize] = val;
                }
            } else if t[a as usize].is_some() {
                if let Some(row) = &mut t[a as usize] {
                    row[b as usize][c as usize] = 0.0f32;
                }
            }
        }
    }
}

/// 対象差し替え: フラグが無く現在値と異なる時だけ、旧値へ通知して差し替える。
pub fn va004d35c0<T: PartialEq>(flags24: u32, current: &mut Option<T>, target: Option<T>, notify_old: impl Fn(&T)) {
    if flags24 & 1 == 0 {
        if *current != target {
            if let Some(cur) = &*current {
                notify_old(cur);
            }
            *current = target;
        }
    }
}

/// 有効化で値を 0.005 にする対象。
pub struct Activate4bb0 {
    pub active: u8,
    pub value: f32,
}

/// スロットシームを呼び、値を置いて有効化し、データへ値を書く。
pub fn va004c4bb0(s: &mut Activate4bb0, data: &mut Activate4bb0, slot: impl Fn()) {
    slot();
    let value = 0.005f32;
    let current = data;
    s.active = 1;
    current.value = value;
}

/// 参照カウントを減らし、0 になったら仮想テーブルを零化シームへ渡す。
pub fn va004d32c0(refs: &mut i32, vtbl: i32, exchange: impl Fn(i32, i32) -> i32) {
    *refs -= 1;
    if *refs == 0 {
        exchange(0, vtbl);
    }
}
