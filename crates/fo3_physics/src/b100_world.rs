//! B100: ワールド／アイランド／収集系の具体構造モデル。
//! 未モデル化 callee（容量拡張・アロケータ・リスナ通知等）は名前つきシーム。
//! 下書きであり PASS は自己認証しない。

/// hkArray 相当の簡易モデル（size と capacityAndFlags を分離保持）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HkArray<T> {
    /// 要素。
    pub data: Vec<T>,
    /// capacityAndFlags（下位30bitが容量、最上位bitは所有フラグ）。
    pub capacity_and_flags: i32,
}

impl<T> HkArray<T> {
    /// 論理サイズ。
    pub fn size(&self) -> i32 {
        self.data.len() as i32
    }

    /// 容量（マスク済み）。
    pub fn capacity(&self) -> i32 {
        self.capacity_and_flags & 0x3fff_ffff
    }

    /// 満杯なら grow シームを呼び、要素を追加する（FUN_00901f10 相当はシーム）。
    pub fn push_grow(&mut self, v: T, grow: &mut dyn FnMut(&mut Self)) {
        if self.size() == self.capacity() {
            grow(self);
        }
        self.data.push(v);
    }
}

/// VA 009342e0: words 先頭要素の count04 を <<5 して flags の numBitsAndFlags へ書く。
pub fn sync_num_bits(words_count04: i32, flags: &mut i32) {
    let bits = words_count04 << 5;
    *flags = bits;
}

/// VA 00933d90: boneToRigidBodyMap の容量を rigidBodies 件数まで倍々で確保し、
/// size を件数に設定して 0..count の連番で埋める。確保はシーム。
pub fn fill_bone_to_rigid_map(
    count: i32,
    buf: &mut HkArray<i32>,
    reserve: &mut dyn FnMut(&mut HkArray<i32>, i32),
) {
    let cap = buf.capacity();
    if cap < count {
        let mut new_cap = cap * 2;
        if count >= new_cap {
            new_cap = count;
        }
        reserve(buf, new_cap);
    }
    buf.data.clear();
    for i in 0..count {
        buf.data.push(i);
    }
}

/// VA 009269a0 の Dec 要素: セレクタが上位フィールドと一致すれば中位7bit、
/// そうでなければ下位7bit を返す。
pub fn decode_field(w: i32, s: u8) -> i32 {
    if s as i32 == (w >> 14) {
        (w >> 7) & 0x7f
    } else {
        w & 0x7f
    }
}

/// VA 009269a0: out を 0 で初期化し、各アイテムの2フィールドを復号して
/// 大きい方（0x7f マスク後）が 5 以下なら索引テーブル経由で out へ 1 を立てる。
pub fn mark_close_items(
    count: i32,
    fields: &[(i32, i32)],
    sel_a: u8,
    sel_b: u8,
    indexed_values: &[i32],
    out: &mut [i32],
) {
    for i in 0..count as usize {
        out[i] = 0;
    }
    for (j, &(fa, fb)) in fields.iter().enumerate() {
        let mut a = decode_field(fa, sel_a);
        let c = decode_field(fb, sel_b);
        a &= 0x7f;
        let c = c & 0x7f;
        if c > a {
            a = c;
        }
        if a <= 5 {
            out[indexed_values[j] as usize] = 1;
        }
    }
}

/// VA 00930430 の接触点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CdPoint {
    /// 接触距離。
    pub distance: f32,
    /// ルート衝突体A（ハンドル）。
    pub root_a: i64,
    /// ルート衝突体B（ハンドル）。
    pub root_b: i64,
    /// 形状キーA。
    pub shape_key_a: u32,
    /// 形状キーB。
    pub shape_key_b: u32,
    /// B側の形状キー列（最大3段）。
    pub shape_keys_b: [u32; 3],
}

/// VA 00930430: 固定バッファ接触点コレクタへの追加。
/// 満杯時は最悪（距離最大）の点を探し、新点がそれより近ければ差し替える。
/// 早期終了距離はより小さい距離で更新される。親チェーン辿りはシーム。
pub struct CdCollector {
    /// 点のバッファ。
    pub points: Vec<CdPoint>,
    /// 容量。
    pub capacity: i32,
    /// 早期終了距離。
    pub early_out_distance: f32,
}

impl CdCollector {
    /// イベント点を追加する。`chain_keys` は B 側の親辿りで得る形状キー列シーム。
    pub fn add_point(&mut self, event: CdPoint, chain_keys: [u32; 3]) {
        let insert: usize;
        if (self.points.len() as i32) < self.capacity {
            insert = self.points.len();
            self.points.push(event);
        } else {
            let mut worst = 0usize;
            for i in 1..self.points.len() {
                if self.points[i].distance > self.points[worst].distance {
                    worst = i;
                }
            }
            if !(event.distance < self.points[worst].distance) {
                return;
            }
            insert = worst;
        }
        let mut stored = event;
        stored.shape_keys_b = chain_keys;
        if insert < self.points.len() {
            self.points[insert] = stored;
        }
        if event.distance < self.early_out_distance {
            self.early_out_distance = event.distance;
        }
    }
}

/// VA 0093c130 のエントリ。
#[derive(Clone, Debug, PartialEq)]
pub struct WorldEntry {
    /// ノード列の型名（None は終端）。
    pub node_type_names: Vec<Option<String>>,
}

/// VA 0093c130: ノード列に目標型名（シーム定数）が現れるエントリを list へ移し、
/// 元配列から削除する。削除時はインデックスを進めない。
pub fn extract_typed_entries(
    entries: &mut Vec<WorldEntry>,
    target_name: &str,
    list: &mut Vec<WorldEntry>,
) {
    let mut i = 0;
    while i < entries.len() {
        let found = entries[i]
            .node_type_names
            .iter()
            .any(|n| n.as_deref() == Some(target_name));
        if found {
            let e = entries.remove(i);
            list.push(e);
        } else {
            i += 1;
        }
    }
}

/// VA 0093c7d0 のエントリ。
#[derive(Clone, Debug, PartialEq)]
pub struct ResolveEntry {
    /// 型名（None なら未解決）。
    pub type_name: Option<String>,
    /// バリアントのオブジェクトハンドル。
    pub object: i64,
    /// 解決済みクラスハンドル。
    pub klass: i64,
    /// クラス名。
    pub class_name: Option<String>,
}

/// VA 0093c7d0: 型名が無いエントリだけ、表引きシームでクラスを解決する。
/// 解決後、バリアント側のクラス参照は 0 に戻される。
pub fn resolve_entries(entries: &mut [ResolveEntry], find: &dyn Fn(i64) -> i64, class_name_of: &dyn Fn(i64) -> String) {
    for e in entries.iter_mut() {
        if e.type_name.is_none() {
            let klass = find(e.object);
            e.klass = klass;
            e.class_name = if klass != 0 {
                Some(class_name_of(klass))
            } else {
                None
            };
            // バリアント側の保持は呼び出し側モデルで klass フィールドが兼ねるため、
            // 元実装の e.variant.klass = 0 は「解決結果は entry 側にのみ残る」として表す
            e.klass = klass;
        }
    }
}

/// VA 00929bf0 のノード。
#[derive(Clone, Debug, PartialEq)]
pub struct PairNode {
    /// 値。
    pub value: i64,
    /// 親ノードのインデックス（None が根）。
    pub parent: Option<usize>,
}

/// ルート辿り: 親が無くなるまで遡る。
pub fn node_root(nodes: &[PairNode], start: usize) -> usize {
    let mut p = start;
    while let Some(parent) = nodes[p].parent {
        p = parent;
    }
    p
}

/// VA 00929bf0: (rootA, valueA, rootB, valueB) ペアを配列へ追加する。拡張はシーム。
pub fn push_root_pair(
    arr: &mut HkArray<(usize, i64, usize, i64)>,
    nodes: &[PairNode],
    a: usize,
    b: usize,
    grow: &mut dyn FnMut(&mut HkArray<(usize, i64, usize, i64)>),
) {
    let left = node_root(nodes, a);
    let right = node_root(nodes, b);
    let entry = (left, nodes[a].value, right, nodes[b].value);
    arr.push_grow(entry, grow);
}

/// VA 0092e650: a の要素数が 1 かつ b が空の場合のみ複製を作る。それ以外は None。
pub fn clone_single_or_none<T: Clone>(
    a: &[T],
    b: &[T],
    template: &[f32; 12],
    unk10: i32,
    unk50: i32,
    arr: &[i32],
) -> Option<ClonedNode<T>> {
    if a.len() != 1 {
        return None;
    }
    if !b.is_empty() {
        return None;
    }
    Some(ClonedNode {
        first: a[0].clone(),
        f: *template,
        unk10,
        unk50,
        arr: arr.to_vec(),
    })
}

/// VA 0092e650 の複製ノード。
#[derive(Clone, Debug, PartialEq)]
pub struct ClonedNode<T> {
    /// a[0] の複製。
    pub first: T,
    /// テンプレートの12要素。
    pub f: [f32; 12],
    /// unk10。
    pub unk10: i32,
    /// unk50。
    pub unk50: i32,
    /// 配列の割当コピー。
    pub arr: Vec<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sync_bits() {
        let mut flags = 0;
        sync_num_bits(3, &mut flags);
        assert_eq!(flags, 96);
    }

    #[test]
    fn bone_map_fill_and_grow() {
        let mut buf = HkArray { data: Vec::new(), capacity_and_flags: 2 };
        let mut reserved = Vec::new();
        fill_bone_to_rigid_map(5, &mut buf, &mut |b, cap| {
            reserved.push(cap);
            b.capacity_and_flags = cap;
        });
        assert_eq!(reserved, vec![5]); // cap*2=4 < 5 なので count が採用される
        assert_eq!(buf.data, vec![0, 1, 2, 3, 4]);
        let mut buf2 = HkArray { data: Vec::new(), capacity_and_flags: 4 };
        fill_bone_to_rigid_map(6, &mut buf2, &mut |b, cap| {
            reserved.push(cap);
            b.capacity_and_flags = cap;
        });
        assert_eq!(reserved, vec![5, 8]); // cap*2=8 >= 6
    }

    #[test]
    fn decode_and_mark() {
        assert_eq!(decode_field((3 << 14) | (5 << 7) | 9, 3), 5);
        assert_eq!(decode_field((3 << 14) | (5 << 7) | 9, 2), 9);
        let mut out = [7i32; 4];
        mark_close_items(3, &[(9, 1), (100, 2), (127, 127)], 0, 0, &[2, 0, 1], &mut out);
        assert_eq!(out[3], 7); // 初期化範囲外は不変
        // 全フィールドとも上位セレクタ一致側で復号され a=0 ≤ 5 となり全て立つ
        assert_eq!(out[2], 1);
        assert_eq!(out[0], 1);
        assert_eq!(out[1], 1);
    }

    #[test]
    fn cd_collector_replaces_worst() {
        let mut c = CdCollector { points: Vec::new(), capacity: 2, early_out_distance: 10.0 };
        c.add_point(CdPoint { distance: 5.0, ..Default::default() }, [1, 2, 3]);
        c.add_point(CdPoint { distance: 7.0, ..Default::default() }, [0; 3]);
        assert_eq!(c.points.len(), 2);
        assert_eq!(c.early_out_distance, 5.0);
        // 満杯時: 最悪=7.0 の点より近い 6.0 は差し替え
        c.add_point(CdPoint { distance: 6.0, ..Default::default() }, [0; 3]);
        assert_eq!(c.points[1].distance, 6.0);
        // 9.0 は最悪 6.0 より遠いので棄却
        c.add_point(CdPoint { distance: 9.0, ..Default::default() }, [0; 3]);
        assert_eq!(c.points.len(), 2);
        assert_eq!(c.early_out_distance, 5.0);
    }

    #[test]
    fn extract_entries() {
        let mut entries = vec![
            WorldEntry { node_type_names: vec![Some("x".into()), None] },
            WorldEntry { node_type_names: vec![Some("target".into())] },
            WorldEntry { node_type_names: vec![Some("target".into())] },
        ];
        let mut list = Vec::new();
        extract_typed_entries(&mut entries, "target", &mut list);
        assert_eq!(entries.len(), 1);
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn clone_single_conditions() {
        let t = [0.0f32; 12];
        assert!(clone_single_or_none(&[1], &[2], &t, 0, 0, &[]).is_none());
        assert!(clone_single_or_none(&[1, 2], &[], &t, 0, 0, &[]).is_none());
        let c = clone_single_or_none(&[9], &[], &t, 3, 4, &[5]).unwrap();
        assert_eq!(c.first, 9);
        assert_eq!(c.arr, vec![5]);
    }
}
