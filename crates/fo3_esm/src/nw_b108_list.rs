// B108 下書き: 汎用リスト・パーセント・型キャスト・小物コンストラクタ群。
// 下書き最大化フェーズのため PASS 主張はしない。未モデル化 callee は名前つきシームで分離。

/// 連結リスト節点（item と next のみをモデル化）。
pub struct ListNode<T> {
    pub item: Option<T>,
    pub next: Option<Box<ListNode<T>>>,
}

impl<T> ListNode<T> {
    pub fn new(item: Option<T>) -> Self {
        Self { item, next: None }
    }
}

/// VA 0049fa20: item を持つ節点の数を数える（リスト先頭から辿る）。
pub fn list_count_items<T>(head: &ListNode<T>) -> i32 {
    let mut count = 0i32;
    let mut node = Some(head);
    while let Some(n) = node {
        if n.item.is_some() {
            count += 1;
        }
        node = n.next.as_deref();
    }
    count
}

/// キー付きエントリ（slot0c がキー）。
#[derive(Clone, Copy)]
pub struct KeyedEntry {
    pub key: i32,
    pub value: i32,
}

/// VA 0049fa60: キーが一致する最初のエントリを返す。エントリ無しの節点は読み飛ばす。
pub fn list_find_by_key<'a>(
    mut node: Option<&'a ListNode<KeyedEntry>>,
    key: i32,
) -> Option<&'a KeyedEntry> {
    while let Some(n) = node {
        if let Some(entry) = &n.item {
            if entry.key == key {
                return Some(entry);
            }
        }
        node = n.next.as_deref();
    }
    None
}

/// VA 0049faa0: 先頭から Process を呼び、false が返るまで辿る。
/// 空リストは true。途中で false になればその false を返す。
pub fn chain_process_all<T>(
    mut node: Option<&ListNode<T>>,
    process: &mut dyn FnMut(&T) -> bool,
) -> bool {
    let mut result = true;
    while let Some(n) = node {
        match &n.item {
            None => return true,
            Some(item) => {
                result = process(item);
                if !result {
                    return result;
                }
            }
        }
        node = n.next.as_deref();
    }
    result
}

/// パーセント値ホルダ（VA 0049e960 の対象）。
#[derive(Clone, Copy, Default)]
pub struct PercentValue {
    pub value: u8,
    pub flag: bool,
}

/// VA 0049e960: 100 以下なら格納して true、超えたら false で無変更。
pub fn percent_set(holder: &mut PercentValue, percent: u8) -> bool {
    if percent <= 100 {
        holder.value = percent;
        return true;
    }
    false
}

/// バイト設定（flag と percent）。
#[derive(Clone, Copy)]
pub struct ByteSettings {
    pub flag: bool,
    pub percent: u8,
}

/// VA 0049e9b0: 設定適用。None は false。flag は percent 検査より先にコピーされる。
/// percent が 100 超なら percent は無変更で false。
pub fn settings_apply(owner: &mut PercentValue, settings: Option<&ByteSettings>) -> bool {
    let settings = match settings {
        Some(s) => s,
        None => return false,
    };
    owner.flag = settings.flag;
    let value = settings.percent;
    if value <= 100 {
        owner.value = value;
        return true;
    }
    false
}

/// 型 ID を持つオブジェクト（型キャスト群の対象）。
pub struct TypedObject {
    pub type_id: i32,
    pub payload: i32,
}

fn typed_cast(object: Option<&TypedObject>, wanted: i32) -> Option<&TypedObject> {
    match object {
        Some(o) if o.type_id == wanted => Some(o),
        _ => None,
    }
}

/// VA 0049fea0: 型 2 へのキャスト。
pub fn cast_type2(object: Option<&TypedObject>) -> Option<&TypedObject> {
    typed_cast(object, 2)
}
/// VA 0049fed0: 型 3 へのキャスト。
pub fn cast_type3(object: Option<&TypedObject>) -> Option<&TypedObject> {
    typed_cast(object, 3)
}
/// VA 0049ff00: 型 4 へのキャスト。
pub fn cast_type4(object: Option<&TypedObject>) -> Option<&TypedObject> {
    typed_cast(object, 4)
}
/// VA 0049ff30: 型 5 へのキャスト。
pub fn cast_type5(object: Option<&TypedObject>) -> Option<&TypedObject> {
    typed_cast(object, 5)
}
/// VA 0049ff60: 型 6 へのキャスト。
pub fn cast_type6(object: Option<&TypedObject>) -> Option<&TypedObject> {
    typed_cast(object, 6)
}
/// VA 0049ff90: 型 7 へのキャスト。
pub fn cast_type7(object: Option<&TypedObject>) -> Option<&TypedObject> {
    typed_cast(object, 7)
}

/// VA 0049cb90: バージョンで変わる構造体サイズ。0x71 未満なら 12+12、それ以外は 8+12。
pub fn versioned_size(version: u32) -> u32 {
    let mut size = 8u32;
    if version < 0x71 {
        size = 12;
    }
    size + 12
}

/// VA 0049fd10: リージョンデータ管理者のコンストラクタ（フィールドは 0）。
pub fn region_data_manager_new() -> i32 {
    0
}

/// VA 0049e9e0（部分着地）: 要素を 1 つ確保するコンストラクタ。確保はシーム。
pub fn single_item_new<T>(make: &mut dyn FnMut(i32) -> T) -> T {
    make(1)
}

/// VA 0049fa40: 型付きペアのコンストラクタ（first/second は 0、type は引数）。
#[derive(Clone, Copy)]
pub struct TypedPair {
    pub first: i32,
    pub second: i32,
    pub kind: u8,
}

/// VA 0049fa40 の本体。
pub fn typed_pair_new(value: u8) -> TypedPair {
    TypedPair { first: 0, second: 0, kind: value }
}

/// VA 0049e8b0: 3 フィールドのコンストラクタ（0, 0x32, 0）。
#[derive(Clone, Copy)]
pub struct TripleInit {
    pub first: i32,
    pub value: i32,
    pub second: i32,
}

/// VA 0049e8b0 の本体。
pub fn triple_init_new() -> TripleInit {
    TripleInit { first: 0, value: 0x32, second: 0 }
}

/// VA 0049e8d0: コピーコンストラクタ（first, third, second の順にコピー）。
pub fn triple_copy(other: &TripleInit) -> TripleInit {
    let first = other.first;
    let third = other.value;
    let second = other.second;
    TripleInit { first, value: third, second }
}

/// VA 00493220: 2 つのゼロ点2 と 1 つのゼロ点3 で初期化するコンストラクタ。
#[derive(Clone, Copy, Default)]
pub struct Point23Init {
    pub p2a: [f32; 2],
    pub p2b: [f32; 2],
    pub p3: [f32; 3],
}

/// VA 00493220 の本体（ゼロ定数は正典のゼロ点グローバル）。
pub fn point23_init_new() -> Point23Init {
    Point23Init::default()
}

/// VA 00493cf0: 全フィールドを 0 にして自分を返す初期化。
#[derive(Clone, Copy, Default)]
pub struct StandInInit {
    pub b0: u8,
    pub b1: u8,
    pub b2: u8,
    pub v4: i32,
    pub v8: i32,
    pub vc: i32,
}
