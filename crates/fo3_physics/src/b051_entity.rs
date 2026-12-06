//! 物理実体まわりの小さな振る舞い群の下書き。
//!
//! 範囲ディスパッチ、登録通知、形状キー参照、島の状態取得、
//! キー配列検索と、レイアウトだけが判明している構造の保持を表す。

/// 範囲を作って仮想呼び出しシームへ渡す。範囲の両端は同じ実体フィールド値。
pub fn dispatch_with_range(field18: f32, a0: i32, a1: i32, sink: &mut dyn FnMut(i32, i32, (f32, f32), u32)) {
    let range = (field18, field18);
    sink(a0, a1, range, 1);
}

/// 2つの保持対象が両方ある場合だけ、対象の識別子を通知シームへ渡す。
pub fn notify_if_both_present(first: Option<i32>, second: Option<i32>, self_id: i32, sink: &mut dyn FnMut(i32, i32)) {
    if let (Some(target), Some(_)) = (first, second) {
        sink(target, self_id);
    }
}

/// エントリ一覧ビューのレイアウト（部分着地：レイアウトのみ判明）。
#[derive(Clone, Debug)]
pub struct EntryListView {
    /// 先行パディング（124要素）。
    pub padding: [i32; 124],
    /// エントリ一覧。
    pub entries: Vec<usize>,
}

/// 島の状態値。島が無ければ 0、あればフラグの第2〜3ビット。
pub fn island_state(island_flags: Option<u8>) -> u8 {
    match island_flags {
        None => 0,
        Some(flags) => (flags >> 2) & 3,
    }
}

/// 状態バイトを出力へ書く。元が無ければ 0、あればフラグの第2〜3ビット。
pub fn write_state_byte(source_flags: Option<u8>, out: &mut u8) -> u8 {
    *out = island_state(source_flags);
    *out
}

/// 形状キー表の分割参照。分割位置未満は主表の 12 要素おき先頭、
/// 以上は副表の差分位置を返す。
pub fn shape_key_entry(index: i32, split: u16, primary: &[i32], secondary: &[i32]) -> i32 {
    if index < split as i32 {
        primary[((index + index * 2) * 4) as usize]
    } else {
        secondary[(index - split as i32) as usize]
    }
}

/// リスナ集合のレイアウト（部分着地：レイアウトのみ判明）。
#[derive(Clone, Debug, Default)]
pub struct ListenerSets {
    /// 有効化リスナ数。
    pub activation_listeners: usize,
    /// 実体リスナ数。
    pub entity_listeners: usize,
}

/// 配列解放シームを要素サイズ付きで呼ぶ。
pub fn free_array(array_id: usize, elem_size: i32, sink: &mut dyn FnMut(usize, i32)) {
    sink(array_id, elem_size);
}

/// キーと値の対。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyValue {
    /// キー。
    pub key: i32,
    /// 値。
    pub value: i32,
}

/// キー配列を先頭から線形検索し、一致する値を返す。無ければ 0。
pub fn find_key_value(items: &[KeyValue], key: i32) -> i32 {
    for item in items {
        if item.key == key {
            return item.value;
        }
    }
    0
}

impl Default for EntryListView {
    /// 全ゼロのパディングと空の一覧で初期化する。
    fn default() -> Self {
        EntryListView { padding: [0; 124], entries: Vec::new() }
    }
}

impl Default for WorldLayout {
    /// 全ゼロで初期化する。
    fn default() -> Self {
        WorldLayout { padding: [0; 0x21], critical_operations_lock_count: 0 }
    }
}

/// 呼び出し側の二重検索（同じ検索を2回行い、結果を上書きする）。
#[allow(unused_assignments)]
pub fn caller_double_lookup(items: &[KeyValue], key: i32) -> i32 {
    let mut out = find_key_value(items, key);
    out = find_key_value(items, key);
    out
}

/// 実体ビューのレイアウト（部分着地：先頭フィールド列のみ判明）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EntityViewLayout {
    /// 先頭フィールド列。
    pub fields: [i32; 14],
}

/// 世界のレイアウト（部分着地：クリティカル操作ロック数だけが意味を持つ）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldLayout {
    /// 先行フィールド（0x21要素）。
    pub padding: [i32; 0x21],
    /// クリティカル操作ロック数。
    pub critical_operations_lock_count: i32,
}

/// 形状情報の仮想インタフェース（部分着地：先頭2スロットのみ判明）。
pub trait ShapeInfo {
    /// スロット0。
    fn vfn_00(&mut self);
    /// スロット4。
    fn vfn_04(&self) -> i32;
}

/// 世界本体のレイアウト（部分着地：フィールド列のみ判明）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldBodyLayout {
    /// フィールド列。
    pub fields: [i32; 16],
}

/// スレッド局所領域のレイアウト（部分着地：フィールド列のみ判明）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TlsLayout {
    /// フィールド列。
    pub fields: [i32; 18],
}

/// プールのレイアウト（部分着地：フィールド列のみ判明）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PoolLayout {
    /// フィールド列。
    pub fields: [u32; 12],
}

#[cfg(test)]
#[path = "b051_entity_tests.rs"]
mod tests;
