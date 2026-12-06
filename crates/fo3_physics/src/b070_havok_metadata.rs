//! B070 下書き: クラスメタデータの名前/マップ参照と累積器の確保初期化。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。検証は後段フェーズ。

use super::b070_havok_copies::Vec4;

// ---------------------------------------------------------------------------
// G030:410-416 クラスメタデータの名前/マップ参照
// ---------------------------------------------------------------------------

/// 名前→値の表 (要素1件の走査が元仕様)。
pub struct NameValueTable<'a> {
    /// (名前, 値) の列。
    pub entries: &'a [(&'a str, i32)],
}

/// 名前で表を引く。先頭1件だけを照合し、一致すれば値を書いて true を返す。
pub fn lookup_class_value(table: &NameValueTable, name: &str, value_out: &mut i32) -> bool {
    for i in 0..1 {
        if i >= table.entries.len() {
            break;
        }
        if table.entries[i].0 == name {
            *value_out = table.entries[i].1;
            return true;
        }
    }
    false
}

/// 親チェーンを辿ってクラス値を引く (G030:411)。
///
/// 各ノードで名前参照を試し、失敗したら親へ進む。全て失敗したら
/// 最終判定シームの真偽で 1 か 2 を返す (部分着地)。
pub fn lookup_class_value_in_chain(
    nodes: &[&str],
    table: &NameValueTable,
    final_flag: &dyn Fn() -> bool,
) -> i32 {
    let mut result = 0i32;
    for name in nodes {
        if lookup_class_value(table, name, &mut result) {
            return result;
        }
    }
    if final_flag() {
        1
    } else {
        2
    }
}

/// マップのモデル (インデックス探索と値の読み書きを分離)。
pub struct MetadataMap {
    /// ハッシュ剰余 (有効インデックスの上限)。
    pub hash_mod: i32,
    /// 値の列。
    pub values: Vec<i32>,
}

impl MetadataMap {
    /// キーからインデックスを求めるシーム付き探索 (ここでは線形探索で代用記録)。
    pub fn index_of(&self, key: i32) -> i32 {
        // 元はハッシュ探索。ここでは値列の添字とキーが一致する単純モデル。
        if key >= 0 && (key as usize) < self.values.len() {
            key
        } else {
            self.hash_mod + 1
        }
    }
}

/// 要素をマップから取り除く (G030:413)。インデックスが上限以下なら除去シームを呼ぶ。
pub fn metadata_remove(index: i32, last: i32, remove_at: &dyn Fn(i32)) -> bool {
    if index <= last {
        remove_at(index);
        true
    } else {
        false
    }
}

/// マップへ値を設定する (G030:414)。範囲内なら既存位置へ、そうでなければ挿入シーム。
pub fn metadata_set(
    map: &mut MetadataMap,
    key: i32,
    value: i32,
    insert: &dyn Fn(&mut MetadataMap, i32, i32),
) {
    let i = map.index_of(key);
    if i <= map.hash_mod {
        map.values[i as usize] = value;
    } else {
        insert(map, key, value);
    }
}

/// マップから値を読む (G030:415)。範囲内なら値を書いて true。
pub fn metadata_get(map: &MetadataMap, key: i32, out: &mut i32) -> bool {
    let i = map.index_of(key);
    if i <= map.hash_mod {
        *out = map.values[i as usize];
        return true;
    }
    false
}

/// 親チェーンを辿るマップ参照 (G030:416)。
///
/// 各キーでマップを引いて当たればその値を返し、尽きたら
/// 名前参照シーム (G030:411 相当) へ委ねる (部分着地)。
pub fn metadata_get_in_chain(
    map: &MetadataMap,
    keys: &[i32],
    fallback: &dyn Fn() -> i32,
) -> i32 {
    for &k in keys {
        let i = map.index_of(k);
        if i <= map.hash_mod {
            return map.values[i as usize];
        }
    }
    fallback()
}

// ---------------------------------------------------------------------------
// G030:419 累積器の確保と初期化 (中核部分)
// ---------------------------------------------------------------------------

/// 確保される元要素。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AccumSrcElem {
    /// フラグ 00 (初期化で 1)。
    pub f00: u8,
    /// フラグ 01 (初期化で 1)。
    pub f01: u8,
    /// ベクトル 0x10。
    pub v10: Vec4,
    /// ベクトル 0x20。
    pub v20: Vec4,
    /// ベクトル 0x30。
    pub v30: Vec4,
    /// ベクトル 0x40。
    pub v40: Vec4,
    /// ベクトル 0x50。
    pub v50: Vec4,
    /// ベクトル 0x60。
    pub v60: Vec4,
    /// ベクトル 0x70。
    pub v70: Vec4,
}

/// 書き出し先要素。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AccumDstElem {
    /// ベクトル a。
    pub a: Vec4,
    /// ベクトル b。
    pub b: Vec4,
}

/// アイテムごとのオフセット (f90) を計算する式: 基準差 + 添字 * 0x80。
pub fn accum_item_offset(base_diff: isize, index: usize) -> isize {
    base_diff + index as isize * 0x80
}

/// 新規要素の初期化値を適用する (フラグを 1 にし、全ベクトルを零にする)。
pub fn init_accum_src_elem(e: &mut AccumSrcElem) {
    e.f00 = 1;
    e.f01 = 1;
    e.v30 = [0.0; 4];
    e.v10 = [0.0; 4];
    e.v20 = [0.0; 4];
    e.v40 = [0.0; 4];
    e.v50 = [0.0; 4];
    e.v60 = [0.0; 4];
    e.v70 = [0.0; 4];
}

/// 元要素列から先要素へ v40/v50 を移し、元を零に戻す (トレース後半のループ)。
pub fn drain_accum_src(src: &mut [AccumSrcElem], dst: &mut [AccumDstElem]) {
    for i in 0..src.len().min(dst.len()) {
        dst[i].a = src[i].v40;
        dst[i].b = src[i].v50;
        src[i].v40 = [0.0; 4];
        src[i].v50 = [0.0; 4];
    }
}

#[cfg(test)]
    #[test]
    fn lookup_first_entry_only() {
        let table = NameValueTable {
            entries: &[("alpha", 11), ("beta", 22)],
        };
        let mut out = 0;
        assert!(lookup_class_value(&table, "alpha", &mut out));
        assert_eq!(out, 11);
        // 2件目は走査対象外 (走査は1件のみ)。
        assert!(!lookup_class_value(&table, "beta", &mut out));
    }

    #[test]
    fn chain_lookup_falls_back_to_flag() {
        let table = NameValueTable {
            entries: &[("alpha", 11)],
        };
        assert_eq!(lookup_class_value_in_chain(&["x", "y"], &table, &|| true), 1);
        assert_eq!(lookup_class_value_in_chain(&["x", "y"], &table, &|| false), 2);
        assert_eq!(lookup_class_value_in_chain(&["alpha"], &table, &|| false), 11);
    }

    #[test]
    fn accum_offset_and_drain() {
        assert_eq!(accum_item_offset(0, 3), 0x180);
        assert_eq!(accum_item_offset(16, 1), 16 + 0x80);
        let mut src = [AccumSrcElem {
            v40: [1.0; 4],
            v50: [2.0; 4],
            ..Default::default()
        }];
        let mut dst = [AccumDstElem::default()];
        drain_accum_src(&mut src, &mut dst);
        assert_eq!(dst[0].a, [1.0; 4]);
        assert_eq!(src[0].v40, [0.0; 4]);
    }

    #[test]
    fn metadata_map_roundtrip() {
        let mut map = MetadataMap {
            hash_mod: 5,
            values: vec![0; 6],
        };
        metadata_set(&mut map, 3, 77, &|_m, _k, _v| panic!("insert should not run"));
        let mut out = 0;
        assert!(metadata_get(&map, 3, &mut out));
        assert_eq!(out, 77);
        assert!(!metadata_get(&map, 9, &mut out));
    }
