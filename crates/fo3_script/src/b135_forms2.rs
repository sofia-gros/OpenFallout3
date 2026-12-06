//! B135: フォーム系の比較・コピー・リスト操作群（b135_forms の分割後半）。


/// 00547d50 の比較対象（16 フィールド全一致で true）。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct LightingData {
    pub s00: i16,
    pub s02: i16,
    pub s04: i16,
    pub b06: u8,
    pub f08: f32,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    pub f2c: f32,
    pub f30: f32,
    pub f34: f32,
}

/// 00547d50: 全フィールドが短絡順に一致すれば true。
pub fn lighting_data_eq(a: &LightingData, o: &LightingData) -> bool {
    let mut result = false;
    if a.s00 == o.s00
        && a.s02 == o.s02
        && a.s04 == o.s04
        && a.b06 == o.b06
        && a.f08 == o.f08
        && a.f0c == o.f0c
        && a.f10 == o.f10
        && a.f14 == o.f14
        && a.f18 == o.f18
        && a.f1c == o.f1c
        && a.f20 == o.f20
        && a.f24 == o.f24
        && a.f28 == o.f28
        && a.f2c == o.f2c
        && a.f30 == o.f30
        && a.f34 == o.f34
    {
        result = true;
    }
    result
}

/// 00547e60 の比較対象（11 フィールド全一致で true）。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct EquivData {
    pub s00: i16,
    pub s02: i16,
    pub f04: f32,
    pub f08: f32,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub f24: f32,
}

/// 00547e60: トレースの評価順（00,02,1C,20,24,10,14,18,04,08,0C）で全一致なら true。
pub fn equiv_data_eq(a: &EquivData, o: &EquivData) -> bool {
    let mut eq = false;
    if a.s00 == o.s00
        && a.s02 == o.s02
        && a.f1c == o.f1c
        && a.f20 == o.f20
        && a.f24 == o.f24
        && a.f10 == o.f10
        && a.f14 == o.f14
        && a.f18 == o.f18
        && a.f04 == o.f04
        && a.f08 == o.f08
        && a.f0c == o.f0c
    {
        eq = true;
    }
    eq
}

/// 00541c40 / 0054a240 / 0055e320: text があれば text、無ければ既定文字列（シーム）。
pub fn text_or_default<'a>(text: Option<&'a str>, default: &'a str) -> &'a str {
    if let Some(t) = text {
        return t;
    }
    default
}

/// 00543ad0: leveledList だけをコピーした新規オブジェクト相当（モデルでは値コピー）。
pub fn clone_leveled_list(leveled_list: usize) -> usize {
    leveled_list
}

/// 00542a60: 15 要素を順に解放（モデルでは Option を取り出す）し 0 を書く。
pub fn clear_items_542a60(items: &mut [Option<usize>; 15]) {
    for i in 0..15 {
        if items[i].is_some() {
            items[i] = None; // delete 相当
        }
        items[i] = None;
    }
}

/// 00542a20: kind が一致する最初の item を返す（無ければ 0）。
pub fn find_item_by_kind(items: &[Option<(i32, usize)>; 15], kind: i32) -> usize {
    let mut result = 0usize;
    for i in 0..15 {
        if let Some(item) = items[i] {
            if item.0 == kind {
                result = item.1;
                break;
            }
        }
    }
    result
}

/// 00541d80 のエントリ。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct IdFlagsEntry {
    pub id: u16,
    pub flags: u8,
}

/// 00541d80: id 一致エントリの flags を書き、全エントリの flags の OR を集約する
/// （集約値は原典ではローカル変数止まりで外部へは出ない）。
pub fn set_flags_by_id(entries: &mut [IdFlagsEntry], id: u16, flags: u8) {
    let mut aggregate = 0u8;
    for e in entries.iter_mut() {
        if e.id == id {
            e.flags = flags;
        }
        aggregate |= e.flags;
    }
    let _ = aggregate;
}
