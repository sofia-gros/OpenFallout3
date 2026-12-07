//! 背の高い草シェーダプロパティまわり（生成・文字列読み込み・
//! ポインタマップ・草グループの取得生成・インスタンス配置）の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// 草プロパティの最小モデル（生成だけが対象）。
#[derive(Debug, Default)]
pub struct TallGrassProperty {
    /// 読み込んだ文字列。
    pub text: String,
}

/// 草プロパティを生成する。
pub fn create_tall_grass_property() -> TallGrassProperty {
    TallGrassProperty::default()
}

/// ストリームから文字列を読み込む。
///
/// 基底読み込みシーム → ストリーム文字列読み込みシーム（バッファを
/// 返す）→ 文字列へ設定 → バッファ解放シーム、の順。
pub fn read_string_from_stream<Base, Read, Free>(
    holder: &mut TallGrassProperty,
    base: Base,
    read: Read,
    free: Free,
) where
    Base: FnOnce(&mut TallGrassProperty),
    Read: FnOnce() -> String,
    Free: FnOnce(),
{
    base(holder);
    let buffer = read();
    holder.text = buffer;
    free();
}

/// 配列ホルダ（キー→草キャッシュの表）。
#[derive(Debug, Default)]
pub struct ArrayHolder {
    /// キーからキャッシュ添字への対応。
    pub entries: HashMap<usize, usize>,
    /// キャッシュ本体。
    pub caches: Vec<GrassCache>,
}

impl ArrayHolder {
    /// キーに対応するキャッシュ添字を引く。
    pub fn get_at(&self, key: usize) -> Option<usize> {
        self.entries.get(&key).copied()
    }
    /// キーへキャッシュを登録する。
    pub fn create(&mut self, key: usize, cache: GrassCache) -> usize {
        let idx = self.caches.len();
        self.caches.push(cache);
        self.entries.insert(key, idx);
        idx
    }
}

/// プロセス全体で 1 つの配列ホルダを返す（原典の静的オブジェクト）。
pub fn get_array_holder() -> &'static Mutex<ArrayHolder> {
    static HOLDER: OnceLock<Mutex<ArrayHolder>> = OnceLock::new();
    HOLDER.get_or_init(|| Mutex::new(ArrayHolder::default()))
}

/// ポインタマップのエントリ。
#[derive(Debug)]
struct MapEntry {
    /// キー文字列。
    key: String,
    /// 値トークン。
    value: usize,
    /// 次エントリの添字。
    next: Option<usize>,
}

/// 文字列キー→値トークンのポインタマップ。
#[derive(Debug)]
pub struct PointerMap {
    /// バケット先頭の添字。
    buckets: Vec<Option<usize>>,
    /// エントリ置き場。
    entries: Vec<MapEntry>,
    /// キーを保持するか（false のとき既存キーを差し替える）。
    pub preserve_key: bool,
}

impl PointerMap {
    /// バケット数を指定して生成する。
    pub fn new(bucket_count: usize) -> Self {
        PointerMap {
            buckets: vec![None; bucket_count.max(1)],
            entries: Vec::new(),
            preserve_key: false,
        }
    }
    /// 登録済みエントリ数。
    pub fn count(&self) -> usize {
        self.entries.len()
    }
    /// キーを引く。
    pub fn get(&self, key: &str, hash: usize) -> Option<usize> {
        let mut cur = self.buckets[hash % self.buckets.len()];
        while let Some(i) = cur {
            let e = &self.entries[i];
            if e.key == key {
                return Some(e.value);
            }
            cur = e.next;
        }
        None
    }
    /// キーへ値を設定する。
    ///
    /// ハッシュ（シーム）でバケットを決め、鎖をたどって同じキーが
    /// あれば値を差し替え（保持フラグが無ければキーも差し替え）て
    /// 終了。無ければ新規エントリ（確保シーム相当）を鎖の先頭へ
    /// つなぎ、件数を増やす。
    pub fn insert(&mut self, key: &str, value: usize, hash_of: impl Fn(&str) -> usize) {
        let bucket = hash_of(key) % self.buckets.len();
        let mut cur = self.buckets[bucket];
        while let Some(i) = cur {
            if self.entries[i].key == key {
                if !self.preserve_key {
                    self.entries[i].key = key.to_string();
                }
                self.entries[i].value = value;
                return;
            }
            cur = self.entries[i].next;
        }
        let idx = self.entries.len();
        self.entries.push(MapEntry {
            key: key.to_string(),
            value,
            next: self.buckets[bucket],
        });
        self.buckets[bucket] = Some(idx);
    }
}

/// 草パラメータブロックの読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct GrassParamBlock {
    /// オフセット 4 の単語（キャッシュキー）。
    pub word_at_04: usize,
    /// 先頭 0x20 バイト（キャッシュへ複写される）。
    pub raw: [u8; 0x20],
    /// ばらつき係数（オフセット 0x10）。
    pub spread_factor: f32,
    /// 第 3 値（角度ばらつきの倍率、オフセット 0x0C の浮動小数）。
    pub third_value: f32,
}

/// 草グループのモデル。
#[derive(Debug, Clone)]
pub struct GrassGroup {
    /// 第 1 値。
    pub first_value: u16,
    /// 第 2 値。
    pub second_value: u16,
    /// セル座標ペア。
    pub cell: [i32; 2],
    /// 残量。
    pub remaining: u16,
    /// 複写された設定。
    pub settings: [u8; 0x20],
    /// ノードへ取り付ける対象トークン。
    pub node_object: usize,
    /// 配置済みインスタンス。
    pub instances: Vec<([f32; 4], usize)>,
    /// 範囲更新回数。
    pub bounds_updates: u32,
}

/// 草キャッシュのモデル。
#[derive(Debug, Clone)]
pub struct GrassCache {
    /// キャッシュ済みジオメトリのトークン。
    pub cached_geometry: usize,
    /// 複写されたパラメータ。
    pub raw: [u8; 0x20],
    /// グループ一覧（リスト順）。
    pub groups: Vec<GrassGroup>,
}

/// 草グループの取得または生成を行うシーム集。
pub struct GrassGroupSeams<'a> {
    /// パラメータからキャッシュ済みジオメトリを引く。
    pub lookup_geometry: &'a dyn Fn(&GrassParamBlock) -> Option<usize>,
    /// 新規グループを作る（ジオメトリ, セルX, セルY, 予備）。
    pub create_group: &'a dyn Fn(usize, i32, i32, i32) -> GrassGroup,
    /// グループをノードへ取り付ける。
    pub attach: &'a mut dyn FnMut(usize),
    /// 生成カウンタ（生成のたびに増える全体値）。
    pub created_counter: &'a mut u32,
}

/// 草グループを取得するか、無ければ作る（残量だけを返す公開版）。
///
/// 内部処理（`get_or_create_grass_group_located`）の戻り値から残量
/// だけを取り出す。ジオメトリが引けなければ 0 を返す。
pub fn get_or_create_grass_group(
    holder: &mut ArrayHolder,
    param: &GrassParamBlock,
    cell_x: i32,
    cell_y: i32,
    seams: &mut GrassGroupSeams,
) -> u16 {
    match get_or_create_grass_group_located(holder, param, cell_x, cell_y, seams) {
        Some((_, _, remaining)) => remaining,
        None => 0,
    }
}

/// 草グループを取得するか、無ければ作り、その所在を返す。
///
/// キャッシュ済みジオメトリが無ければ `None`（グループ無し）。
/// キャッシュが無ければ作って登録する（パラメータ先頭 0x20 バイ
/// トを複写）。グループ一覧をたどり、第 1 値≠第 2 値でセル座標が
/// 一致するものを探す。見つからないか残量 0 なら旧グループを捨
/// てて新規生成し、カウンタを増やし、設定を複写してリストとノー
/// ドへ登録する。戻り値は（キャッシュ添字, グループ添字, 残量）
/// で、呼び出し側は再検索せずこのグループそのものを使う。
pub fn get_or_create_grass_group_located(
    holder: &mut ArrayHolder,
    param: &GrassParamBlock,
    cell_x: i32,
    cell_y: i32,
    seams: &mut GrassGroupSeams,
) -> Option<(usize, usize, u16)> {
    let geometry = (seams.lookup_geometry)(param)?;
    let cache_idx = match holder.get_at(param.word_at_04) {
        Some(i) => i,
        None => holder.create(
            param.word_at_04,
            GrassCache {
                cached_geometry: geometry,
                raw: param.raw,
                groups: Vec::new(),
            },
        ),
    };
    let mut found: Option<usize> = None;
    for (i, g) in holder.caches[cache_idx].groups.iter().enumerate() {
        if g.second_value != g.first_value && g.cell[0] == cell_x && g.cell[1] == cell_y {
            found = Some(i);
            break;
        }
    }
    let needs_new = match found {
        None => true,
        Some(i) => holder.caches[cache_idx].groups[i].remaining == 0,
    };
    if needs_new {
        if let Some(i) = found {
            holder.caches[cache_idx].groups.remove(i);
        }
        let mut group = (seams.create_group)(geometry, cell_x, cell_y, 0);
        *seams.created_counter += 1;
        group.settings = param.raw;
        let node_object = group.node_object;
        holder.caches[cache_idx].groups.push(group);
        (seams.attach)(node_object);
        let last = holder.caches[cache_idx].groups.len() - 1;
        let remaining = holder.caches[cache_idx].groups[last].remaining;
        return Some((cache_idx, last, remaining));
    }
    let group_idx = found.unwrap();
    let remaining = holder.caches[cache_idx].groups[group_idx].remaining;
    Some((cache_idx, group_idx, remaining))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_map_insert_and_replace() {
        let mut map = PointerMap::new(4);
        map.insert("alpha", 10, |_| 1);
        map.insert("beta", 20, |_| 1);
        assert_eq!(map.get("alpha", 1), Some(10));
        assert_eq!(map.count(), 2);
        map.insert("alpha", 30, |_| 1);
        assert_eq!(map.get("alpha", 1), Some(30));
        assert_eq!(map.count(), 2);
    }

    #[test]
    fn read_string_order() {
        let mut holder = create_tall_grass_property();
        let order = std::cell::RefCell::new(Vec::new());
        read_string_from_stream(
            &mut holder,
            |_| order.borrow_mut().push(1),
            || {
                order.borrow_mut().push(2);
                "grass".to_string()
            },
            || order.borrow_mut().push(3),
        );
        assert_eq!(holder.text, "grass");
        assert_eq!(*order.borrow(), vec![1, 2, 3]);
    }

    #[test]
    fn grass_group_create_and_reuse() {
        let mut holder = ArrayHolder::default();
        let param = GrassParamBlock {
            word_at_04: 42,
            raw: [7; 0x20],
            spread_factor: 0.5,
            third_value: 2.0,
        };
        let mut counter = 0u32;
        let mut attached = Vec::new();
        let lookup = |_: &GrassParamBlock| Some(99usize);
        let create = |_: usize, x: i32, y: i32, _: i32| GrassGroup {
            first_value: 1,
            second_value: 2,
            cell: [x, y],
            remaining: 5,
            settings: [0; 0x20],
            node_object: 1234,
            instances: Vec::new(),
            bounds_updates: 0,
        };
        let (r, r2) = {
            let mut seams = GrassGroupSeams {
                lookup_geometry: &lookup,
                create_group: &create,
                attach: &mut |token| attached.push(token),
                created_counter: &mut counter,
            };
            let r = get_or_create_grass_group(&mut holder, &param, 3, 4, &mut seams);
            // 2 回目は既存グループを再利用する。
            let r2 = get_or_create_grass_group(&mut holder, &param, 3, 4, &mut seams);
            (r, r2)
        };
        assert_eq!(r, 5);
        assert_eq!(r2, 5);
        assert_eq!(counter, 1);
        assert_eq!(attached, vec![1234]);
    }

    #[test]
    fn grass_group_no_geometry_returns_zero() {
        let mut holder = ArrayHolder::default();
        let param = GrassParamBlock {
            word_at_04: 1,
            raw: [0; 0x20],
            spread_factor: 0.0,
            third_value: 0.0,
        };
        let mut counter = 0u32;
        let lookup = |_: &GrassParamBlock| None;
        let create = |_: usize, _: i32, _: i32, _: i32| unreachable!();
        let mut seams = GrassGroupSeams {
            lookup_geometry: &lookup,
            create_group: &create,
            attach: &mut |_| {},
            created_counter: &mut counter,
        };
        assert_eq!(get_or_create_grass_group(&mut holder, &param, 0, 0, &mut seams), 0);
    }
}
