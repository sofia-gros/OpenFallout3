//! B014 下書き: キー配列の読み込み、スキン重み構築、BMP 読み込み、
//! レコードセット書き出し、参照クエリ等の大きめの計算群。
//!
//! 純計算の部分は台帳トレースどおり、ストリームや確保は名前つきシーム。

/// ストリームから 1 要素を読み込むキー要素のシーム。
pub trait KeyLoad<S> {
    /// ストリームから自分のデータを読み込む。
    fn load_key(&mut self, stream: &mut S);
}

/// キー配列の構築: count 個を既定構築し、先頭から順に読み込む。
pub fn load_key_array<K: Default + KeyLoad<S>, S>(stream: &mut S, count: usize) -> Vec<K> {
    let mut keys: Vec<K> = (0..count).map(|_| K::default()).collect();
    for key in keys.iter_mut() {
        key.load_key(stream);
    }
    keys
}

/// 要素配列の確保（既定構築で埋める）。
pub fn allocate_array<T: Default>(count: usize) -> Vec<T> {
    (0..count).map(|_| T::default()).collect()
}

/// スキンの骨ごとの重み表。
#[derive(Debug, Clone, PartialEq)]
pub struct SkinBone {
    /// (頂点添字, 重み) の列。
    pub weights: Vec<(usize, f32)>,
}

/// 頂点ごとの重みエントリ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightEntry {
    /// 骨の添字。
    pub bone_index: usize,
    /// 重み。
    pub weight: f32,
}

/// 頂点ごとの重み配列を構築する。
///
/// 骨 i の各重みを、その頂点の配列へ (i, 重み) として追加する。
/// 空の配列が 1 つでもあれば全体を破棄して None。
/// 各配列は正規化シームを 2 回ずつ適用する（元の二重呼び出しどおり）。
pub fn build_vertex_weights(
    vertex_count: usize,
    bones: &[SkinBone],
    normalize: &mut dyn FnMut(&mut Vec<WeightEntry>),
) -> Option<Vec<Vec<WeightEntry>>> {
    let mut arrays: Vec<Vec<WeightEntry>> = (0..vertex_count).map(|_| Vec::new()).collect();
    for (i, bone) in bones.iter().enumerate() {
        for &(vertex, weight) in &bone.weights {
            arrays[vertex].push(WeightEntry { bone_index: i, weight });
        }
    }
    for array in arrays.iter_mut() {
        if array.is_empty() {
            return None;
        }
        normalize(array);
        normalize(array);
    }
    Some(arrays)
}

/// 保持項目の並び（インデックス／変化フラグ算出の対象）。
pub trait HolderEntry {
    /// 出力インデックス。
    fn index(&self) -> u16;
    /// 他方が自分のソート済み部分集合を含むか。
    fn contains_sorted_subset(&self, other: &Self) -> bool;
    /// 件数。
    fn count(&self) -> usize;
}

/// 保持項目列から (インデックス列, 変化列) を作る。
///
/// 先頭の変化は常に 1。前の項目の部分集合を含み件数が同じなら変化 0、
/// そうでなければ 1。
pub fn build_index_change_arrays<H: HolderEntry>(holders: &[H]) -> (Vec<u16>, Vec<u8>) {
    let mut indices = Vec::with_capacity(holders.len());
    let mut changes = Vec::with_capacity(holders.len());
    for (i, current) in holders.iter().enumerate() {
        indices.push(current.index());
        if i == 0 {
            changes.push(1);
        } else {
            let previous = &holders[i - 1];
            if current.contains_sorted_subset(previous) && current.count() == previous.count() {
                changes.push(0);
            } else {
                changes.push(1);
            }
        }
    }
    (indices, changes)
}

/// レコードセットの書き出しシーム。
pub trait RecordWriter {
    /// ヘッダを書く。
    fn write_header(&mut self, root: usize) -> i32;
    /// セット開始を書く。
    fn begin_set(&mut self, root: usize, category: i32, version: i32) -> i32;
    /// レコードを書く。
    fn write_record(&mut self, root: usize, record: &RecordEntry) -> i32;
    /// リンクを書く。
    fn write_link(&mut self, root: usize, kind: i32, first: usize, second: usize) -> i32;
}

/// レコード 1 件。
#[derive(Debug, Clone, PartialEq)]
pub struct RecordEntry {
    /// 種別。
    pub kind: i32,
    /// グループ。
    pub group: i32,
    /// プロパティ。
    pub property: i32,
    /// 設定。
    pub setting: i32,
    /// フラグ。
    pub flags: i32,
    /// 添付先。
    pub attachment: usize,
    /// 添付種別。
    pub attachment_kind: i32,
    /// リンク列 (first, second)。
    pub links: Vec<(usize, usize)>,
}

/// レコードセット。
#[derive(Debug, Clone, PartialEq)]
pub struct RecordSet {
    /// ルート。
    pub root: usize,
    /// カテゴリ。
    pub category: i32,
    /// バージョン。
    pub version: i32,
    /// レコード列。
    pub records: Vec<RecordEntry>,
}

/// 「ファイルが無い」エラーコード（成功扱いに変換される）。
pub const FILE_NOT_FOUND_CODE: i32 = 0x8007_0002u32 as i32;

/// レコードセット書き出し本体。
///
/// セットが無ければ 1。ヘッダを書き、include ならセット開始 →
/// 各レコードとそのリンクを順に書き、負の結果で中断する。
/// 最後に FILE_NOT_FOUND_CODE は 0 へ変換する。
pub fn write_record_set<W: RecordWriter>(
    source: Option<&RecordSet>,
    writer: &mut W,
    include_records: bool,
) -> i32 {
    let source = match source {
        Some(s) => s,
        None => return 1,
    };
    let mut result = writer.write_header(source.root);
    if include_records {
        result = writer.begin_set(source.root, source.category, source.version);
        if result >= 0 {
            'records: for record in &source.records {
                result = writer.write_record(source.root, record);
                if result < 0 {
                    break;
                }
                for &(first, second) in &record.links {
                    result = writer.write_link(source.root, record.kind, first, second);
                    if result < 0 {
                        break 'records;
                    }
                }
            }
        }
    }
    if result == FILE_NOT_FOUND_CODE {
        0
    } else {
        result
    }
}

/// 追加データの連鎖探索シーム。
pub trait ExtraChain {
    /// 種別 ID で追加データを引く。
    fn get_typed(&self, id: u32) -> Option<usize>;
    /// 保持者を引く。
    fn holder(&self) -> Option<&dyn ExtraHolder>;
}

/// 追加データの保持者シーム。
pub trait ExtraHolder {
    /// 保持者の親を引く。
    fn parent(&self) -> Option<&dyn ExtraChain>;
}

/// 追加データ探索: 自分の追加リストを種別 0x2a で引き、無ければ
/// 保持者を引き、その親へ登って同じ探索を繰り返す。
///
/// 親を引く呼び出しは 2 回行う: 1 回目で有無を判定し、
/// 2 回目の結果を使って再帰する。
pub fn find_extra_recursive(chain: &dyn ExtraChain) -> Option<usize> {
    let result = chain.get_typed(0x2a);
    if result.is_some() {
        return result;
    }
    if let Some(holder) = chain.holder() {
        if holder.parent().is_some() {
            let parent = holder.parent();
            if let Some(parent) = parent {
                return find_extra_recursive(parent);
            }
        }
    }
    None
}

/// 参照クエリの出力。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct RefrQueryOut {
    /// 結果値。
    pub value: i32,
    /// 値 4。
    pub field04: i32,
    /// 基底ポインタ相当。
    pub base: usize,
    /// 結果コード。
    pub code: i32,
    /// 値 0x10。
    pub field10: i32,
}

/// 参照クエリの要求。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RefrQueryReq {
    /// 照合値 8。
    pub match_value: usize,
    /// 分岐コード 0x0c。
    pub branch: i32,
}

/// 参照クエリの下位情報シーム。
pub trait RefrQuerySeam {
    /// 基底ポインタ相当 (ebp)。
    fn base_ptr(&self) -> usize;
    /// ケース 1 の追加条件。
    fn case1_extra(&self) -> bool;
    /// 照合用 ID。
    fn query_id(&self) -> usize;
    /// ケース 6 の成否。
    fn case6_check(&self) -> bool;
}

/// 参照クエリ本体: 出力の初期化 → 要求の分岐コードで処理する。
///
/// コード 1 は追加条件でフラグを立てて 3・5 へ合流。3・5 は照合値が
/// ID と一致するかフラグがあれば結果（コード 6）を書く。6 は照合値が
/// 基底と一致すれば結果（コード 8 か 9）を書く。それ以外は何もしない。
pub fn refr_query(
    out: &mut RefrQueryOut,
    req: Option<&RefrQueryReq>,
    seam: &dyn RefrQuerySeam,
    global_value: i32,
) {
    out.value = 0;
    let req = match req {
        Some(r) => r,
        None => return,
    };
    let ebp = seam.base_ptr();
    let mut flag = false;
    match req.branch {
        1 => {
            if seam.case1_extra() {
                flag = true;
            }
            if req.match_value == seam.query_id() || flag {
                out.value = global_value;
                out.base = ebp;
                out.code = 6;
                out.field04 = 0;
                out.field10 = 0;
            }
        }
        3 | 5 => {
            if req.match_value == seam.query_id() || flag {
                out.value = global_value;
                out.base = ebp;
                out.code = 6;
                out.field04 = 0;
                out.field10 = 0;
            }
        }
        6 => {
            if req.match_value == ebp {
                out.value = global_value;
                let r = seam.case6_check();
                out.base = ebp;
                out.code = if r { 8 } else { 9 };
                out.field04 = 0;
                out.field10 = 0;
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_array_loads_in_order() {
        #[derive(Default, PartialEq, Debug)]
        struct Key(i32);
        impl KeyLoad<Vec<i32>> for Key {
            fn load_key(&mut self, stream: &mut Vec<i32>) {
                self.0 = stream.remove(0);
            }
        }
        let mut stream = vec![5, 6, 7];
        let keys = load_key_array::<Key, _>(&mut stream, 3);
        assert_eq!(keys, vec![Key(5), Key(6), Key(7)]);
    }

    #[test]
    fn vertex_weights_build_and_empty() {
        let bones = vec![
            SkinBone { weights: vec![(0, 0.5), (1, 1.0)] },
            SkinBone { weights: vec![(0, 0.5)] },
        ];
        let mut calls = 0;
        let built = build_vertex_weights(2, &bones, &mut |_| calls += 1);
        assert!(built.is_some());
        assert_eq!(calls, 4); // 2 配列 × 2 回
        let built = built.unwrap();
        assert_eq!(built[0].len(), 2);
        assert_eq!(built[1][0].bone_index, 0);
        let empty = build_vertex_weights(3, &bones, &mut |_| {});
        assert!(empty.is_none());
    }

    #[test]
    fn record_set_write_order() {
        struct Writer(Vec<String>);
        impl RecordWriter for Writer {
            fn write_header(&mut self, _r: usize) -> i32 { self.0.push("h".into()); 0 }
            fn begin_set(&mut self, _r: usize, _c: i32, _v: i32) -> i32 { self.0.push("b".into()); 0 }
            fn write_record(&mut self, _r: usize, _rec: &RecordEntry) -> i32 { self.0.push("r".into()); 0 }
            fn write_link(&mut self, _r: usize, _k: i32, _f: usize, _s: usize) -> i32 { self.0.push("l".into()); 0 }
        }
        let set = RecordSet {
            root: 1,
            category: 2,
            version: 3,
            records: vec![RecordEntry {
                kind: 1, group: 0, property: 0, setting: 0, flags: 0,
                attachment: 0, attachment_kind: 0, links: vec![(1, 2), (3, 4)],
            }],
        };
        let mut w = Writer(Vec::new());
        assert_eq!(write_record_set(Some(&set), &mut w, true), 0);
        assert_eq!(w.0, vec!["h", "b", "r", "l", "l"]);
        assert_eq!(write_record_set(None, &mut w, true), 1);
    }

    #[test]
    fn refr_query_branches() {
        struct Seam;
        impl RefrQuerySeam for Seam {
            fn base_ptr(&self) -> usize { 77 }
            fn case1_extra(&self) -> bool { true }
            fn query_id(&self) -> usize { 55 }
            fn case6_check(&self) -> bool { false }
        }
        let mut out = RefrQueryOut::default();
        refr_query(&mut out, Some(&RefrQueryReq { match_value: 1, branch: 1 }), &Seam, 42);
        assert_eq!(out.code, 6);
        assert_eq!(out.value, 42);
        assert_eq!(out.base, 77);
        let mut out2 = RefrQueryOut::default();
        refr_query(&mut out2, Some(&RefrQueryReq { match_value: 77, branch: 6 }), &Seam, 42);
        assert_eq!(out2.code, 9);
    }


}
