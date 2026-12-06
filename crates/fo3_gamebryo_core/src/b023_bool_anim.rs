//! B023 ドラフト: 真偽アニメーションデータと真偽タイムライン補間器
//! (キー集合の管理・等値比較・部分範囲抽出・保存・時刻評価) 。
//!
//! 各関数は原典の計算トレースをそのまま写す。キー補間や要素比較表
//! など未モデル化の被呼び出しは継ぎ目 (クロージャ引数) とする。

/// キー種別: 補間なし。
pub const KEY_TYPE_NO_INTERP: u32 = 0;
/// キャッシュ無効マーカー。
pub const BOOL_CACHE_INVALID: u8 = 0xff;

/// 真偽キーデータの状態。
#[derive(Debug, Clone, PartialEq)]
pub struct BoolDataState {
    /// キー配列 (バイト列)。
    pub key_array: Option<Vec<u8>>,
    /// キー個数。
    pub num_keys: u32,
    /// 要求種別。
    pub request_type: u32,
    /// キー要素サイズ。
    pub key_data_size: u8,
    /// 要素間隔。
    pub stride: u8,
}

impl BoolDataState {
    /// キー列の圧縮: 継ぎ目へ (5, 要求種別, キー配列, 個数, 開始時刻,
    /// 最大距離) を渡し、返されたキー配列を保持し直す。
    pub fn compact_keys<Update>(&mut self, start_time: f32, max_distance: f32, mut update: Update)
    where
        Update: FnMut(u32, u32, &[u8], u32, f32, f32) -> Vec<u8>,
    {
        let current = self.key_array.clone().unwrap_or_default();
        let replaced = update(
            5,
            self.request_type,
            &current,
            self.num_keys,
            start_time,
            max_distance,
        );
        self.key_array = Some(replaced);
    }

    /// 等値比較: 同一判定→個数→種別→間隔の順に比べ、全て一致したら
    /// 種別ごとの要素比較を間隔ずつ進めて行う。
    pub fn equals<IsSame, Cmp>(&self, other: &Self, mut is_same: IsSame, mut elem_cmp: Cmp) -> bool
    where
        IsSame: FnMut(&Self, &Self) -> bool,
        Cmp: FnMut(u32, &[u8], &[u8]) -> bool,
    {
        if !is_same(self, other) {
            return false;
        }
        if self.num_keys != other.num_keys {
            return false;
        }
        if self.request_type != other.request_type {
            return false;
        }
        if self.stride != other.stride {
            return false;
        }
        let this_data = self.key_array.as_deref().unwrap_or(&[]);
        let other_data = other.key_array.as_deref().unwrap_or(&[]);
        for index in 0..self.num_keys {
            let off = self.stride as usize * index as usize;
            if !elem_cmp(self.request_type, &this_data[off..], &other_data[off..]) {
                return false;
            }
        }
        true
    }

    /// キー列の設定: 既存配列があれば種別の削除関数で破棄する。
    /// 新しいキー列と個数があればサイズを取得して保持し、無ければ
    /// 個数 0・配列なし・種別は補間なし・サイズ 0 へ戻す。
    pub fn set_keys<Delete, KeySize>(
        &mut self,
        keys: Option<Vec<u8>>,
        num_keys: u32,
        key_type: u32,
        mut delete: Delete,
        mut key_size: KeySize,
    ) where
        Delete: FnMut(u32, &[u8]),
        KeySize: FnMut(u32) -> u8,
    {
        if let Some(old) = &self.key_array {
            delete(self.request_type, old);
        }
        if let (Some(keys), true) = (keys, num_keys > 0) {
            self.key_data_size = key_size(key_type);
            self.key_array = Some(keys);
            self.num_keys = num_keys;
            self.request_type = key_type;
        } else {
            self.num_keys = 0;
            self.key_array = None;
            self.request_type = KEY_TYPE_NO_INTERP;
            self.key_data_size = 0;
        }
    }

    /// 二進保存: 基底保存→個数→(個数があれば) 種別とキー書き込み表。
    pub fn save<Write>(&self, log: &mut Vec<String>, mut write: Write)
    where
        Write: FnMut(&mut Vec<String>, &str),
    {
        write(log, "base");
        write(log, &format!("count:{}", self.num_keys));
        if self.num_keys > 0 {
            write(log, &format!("type:{}", self.request_type));
            write(log, "keys");
        }
    }
}

/// 参照カウント表 (部分範囲抽出のモデル)。
#[derive(Debug, Default)]
pub struct RefPool {
    /// オブジェクトごとの参照カウント。
    pub counts: Vec<i32>,
}

impl RefPool {
    fn inc(&mut self, id: usize) {
        self.counts[id] += 1;
    }
    fn dec(&mut self, id: usize) {
        self.counts[id] -= 1;
    }
}

/// 部分範囲の抽出: 原本を取得し、キー個数があれば範囲抽出結果を
/// 複写先へ設定し、出力先の参照を差し替える。参照カウントの
/// 増減は原典の順序 (複写の保持→差し替え→複写の解放→原本の解放)
/// どおりに行う。
#[allow(clippy::too_many_arguments)]
pub fn extract_bool_subrange<Create, Extract>(
    state: &BoolDataState,
    pool: &mut RefPool,
    copies: &mut [BoolDataState],
    output: &mut Option<usize>,
    start_time: f32,
    end_time: f32,
    mut create: Create,
    mut extract: Extract,
) where
    Create: FnMut() -> Option<usize>,
    Extract: FnMut(u32, u32, &[u8], u32, f32, f32) -> (Vec<u8>, u32),
{
    let original = create();
    let copy = original;
    if let Some(copy_id) = copy {
        pool.inc(copy_id);
    }
    if state.num_keys > 0 {
        let (keys, count) = extract(
            5,
            state.request_type,
            state.key_array.as_deref().unwrap_or(&[]),
            state.num_keys,
            start_time,
            end_time,
        );
        if let Some(copy_id) = copy {
            let dest = &mut copies[copy_id];
            dest.key_array = Some(keys);
            dest.num_keys = count;
            dest.request_type = state.request_type;
        }
    }
    let previous = *output;
    if previous != copy {
        if let Some(prev_id) = previous {
            pool.dec(prev_id);
        }
        *output = copy;
        if let Some(copy_id) = copy {
            pool.inc(copy_id);
        }
    }
    if let Some(copy_id) = copy {
        pool.dec(copy_id);
    }
    if let Some(orig_id) = original {
        pool.dec(orig_id);
    }
}

/// 文字列配列の状態 (閲覧用文字列の追加先)。
#[derive(Debug, Clone, PartialEq)]
pub struct ViewerStrings {
    /// 要素数。
    pub size: usize,
    /// 容量。
    pub capacity: usize,
    /// 増加量。
    pub grow_by: usize,
    /// 要素。
    pub items: Vec<String>,
}

impl ViewerStrings {
    /// 末尾追加: 容量が不足していれば (増加量 + 現在位置) へ広げて
    /// から現在位置へ書く。
    pub fn push_grow(&mut self, value: String) {
        let index = self.size;
        if index >= self.capacity {
            self.capacity = self.grow_by + index;
        }
        if self.items.len() <= index {
            self.items.resize(index + 1, String::new());
        }
        self.items[index] = value;
        self.size = index + 1;
    }
}

/// 閲覧用文字列の追加: 先行エントリ追加の継ぎ目→大域名文字列→
/// キー個数フィールド文字列、の順に末尾追加する。
pub fn append_bool_viewer_strings<Prepend, GlobalString, FormatField>(
    state: &BoolDataState,
    strings: &mut ViewerStrings,
    mut prepend: Prepend,
    mut global_string: GlobalString,
    mut format_field: FormatField,
) where
    Prepend: FnMut(&mut ViewerStrings),
    GlobalString: FnMut() -> String,
    FormatField: FnMut(&str, u32) -> String,
{
    prepend(strings);
    let first = global_string();
    strings.push_grow(first);
    let second = format_field("m_uiNumKeys", state.num_keys);
    strings.push_grow(second);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_data() -> BoolDataState {
        BoolDataState {
            key_array: Some(vec![1, 0, 1, 0]),
            num_keys: 2,
            request_type: 3,
            key_data_size: 2,
            stride: 2,
        }
    }

    #[test]
    fn compact_and_set_keys() {
        let mut state = sample_data();
        state.compact_keys(0.5, 2.0, |kind, ty, keys, n, s, d| {
            assert_eq!((kind, ty, n), (5, 3, 2));
            assert_eq!(keys, &[1, 0, 1, 0]);
            assert!((s - 0.5).abs() < 1e-6 && (d - 2.0).abs() < 1e-6);
            vec![9]
        });
        assert_eq!(state.key_array, Some(vec![9]));
        let mut deleted = Vec::new();
        state.set_keys(
            Some(vec![5, 6]),
            1,
            7,
            |ty, old| deleted.push((ty, old.to_vec())),
            |_| 4,
        );
        assert_eq!(deleted, vec![(3, vec![9])]);
        assert_eq!(
            (state.num_keys, state.request_type, state.key_data_size),
            (1, 7, 4)
        );
        state.set_keys(None, 0, 7, |_, _| {}, |_| 4);
        assert_eq!(
            (state.num_keys, state.request_type, state.key_data_size),
            (0, KEY_TYPE_NO_INTERP, 0)
        );
        assert_eq!(state.key_array, None);
    }

    #[test]
    fn equals_checks() {
        let a = sample_data();
        let b = sample_data();
        assert!(a.equals(&b, |_, _| true, |_, x, y| x[0] == y[0]));
        let mut c = sample_data();
        c.num_keys = 3;
        assert!(!a.equals(&c, |_, _| true, |_, _, _| true));
        assert!(!a.equals(&b, |_, _| false, |_, _, _| true));
        assert!(!a.equals(&b, |_, _| true, |_, _, _| false));
    }

    #[test]
    fn save_and_viewer_strings() {
        let state = sample_data();
        let mut log = Vec::new();
        state.save(&mut log, |log, s| log.push(s.to_string()));
        assert_eq!(log, vec!["base", "count:2", "type:3", "keys"]);
        let mut strings = ViewerStrings {
            size: 0,
            capacity: 1,
            grow_by: 2,
            items: Vec::new(),
        };
        append_bool_viewer_strings(
            &state,
            &mut strings,
            |_| {},
            || "global".to_string(),
            |name, n| format!("{name}={n}"),
        );
        assert_eq!(
            strings.items,
            vec!["global".to_string(), "m_uiNumKeys=2".to_string()]
        );
        assert_eq!(strings.size, 2);
    }

    #[test]
    fn extract_subrange_refcounts() {
        let state = sample_data();
        let mut pool = RefPool { counts: vec![0, 0] };
        let mut copies = vec![
            BoolDataState {
                key_array: None,
                num_keys: 0,
                request_type: 0,
                key_data_size: 0,
                stride: 0
            };
            2
        ];
        let mut output = Some(1usize);
        pool.counts[0] = 1;
        pool.counts[1] = 1;
        extract_bool_subrange(
            &state,
            &mut pool,
            &mut copies,
            &mut output,
            0.0,
            1.0,
            || Some(0),
            |_, _, _, _, _, _| (vec![7], 1),
        );
        assert_eq!(output, Some(0));
        // 旧出力は解放され、新出力は差し替え保持のみ残る。
        assert_eq!(pool.counts[1], 0);
        assert_eq!(pool.counts[0], 1);
        assert_eq!(copies[0].num_keys, 1);
    }
}
