//! リスト走査系の下書き群。リンクリストは順序を保つスライスで写す。

/// 合計走査用の項目（述語はトレース内の項目メソッド相当をフィールド化）。
#[derive(Clone, Copy, Debug)]
pub struct WalkItem {
    /// 数えない条件（トレースの否定述語が真）。
    pub blocked: bool,
    /// flag が 0 のときに数えない条件。
    pub low: bool,
    /// 加算値。
    pub count: i32,
}

/// 項目列を走査し、blocked でない項目について、flag!=0 か low でない場合に count を加算。
pub fn sum_counts(items: &[WalkItem], flag: bool) -> i32 {
    let mut total = 0;
    for it in items {
        if !it.blocked {
            if flag || !it.low {
                total += it.count;
            }
        }
    }
    total
}

/// 述語（フィールド）が真の項目があれば true。
pub fn any_flagged(flags: &[bool]) -> bool {
    for f in flags {
        if *f {
            return true;
        }
    }
    false
}

/// (数えるか, 値) の列で、数える項目だけ合計する。
pub fn total_counted(items: &[(bool, i32)]) -> i32 {
    let mut total = 0;
    for (counted, value) in items {
        if *counted {
            total += value;
        }
    }
    total
}

/// 0 以上の値が初めて現れたらそれを返し、最後まで無ければ -1 のまま返す。
/// （トレースは result<0 の間だけ走査を続ける do-while 形）
pub fn first_nonnegative(values: &[i32]) -> i32 {
    let mut result = -1;
    for v in values {
        if result >= 0 {
            break;
        }
        if *v >= 0 {
            result = *v;
        }
    }
    result
}

/// 0 でない値が初めて現れたらそれを返し、無ければ 0。
pub fn first_nonzero(values: &[i32]) -> i32 {
    for v in values {
        if *v != 0 {
            return *v;
        }
    }
    0
}

/// (居るか, high 述語) の列で、highOnly を渡した述語が真になる項目があれば true。
/// ここでは述語結果をフィールドで受ける。
pub fn any_high(items: &[(bool, bool)]) -> bool {
    for (present, high) in items {
        if !present {
            break;
        }
        if *high {
            return true;
        }
    }
    false
}

/// グループ列から (key 一致グループ内での item の位置) を返す。無ければ -1。
/// key==0 または item なし（呼び出し側で表現）の場合は呼び出し前に弾く前提で、
/// ここでも key==0 は -1 を返す。
pub fn group_index_of<T: PartialEq>(groups: &[(i32, &[T])], key: i32, item: &T) -> i32 {
    if key != 0 {
        for (gkey, items) in groups {
            if *gkey == key {
                let mut index = 0;
                for it in *items {
                    if it == item {
                        return index;
                    }
                    index += 1;
                }
                return -1;
            }
        }
    }
    -1
}

/// グループ列のいずれかの項目のキーが key と一致すれば true。
pub fn group_contains_key(groups: &[(i32, &[i32])], key: i32) -> bool {
    let mut found = false;
    for (_, items) in groups {
        for e in *items {
            if *e == key {
                found = true;
            }
        }
    }
    found
}

/// key 一致グループの index 番目の項目。範囲外・不一致は None。
pub fn group_item_at<'a, T>(groups: &[(i32, &'a [T])], key: i32, index: i32) -> Option<&'a T> {
    if key == 0 || index == -1 {
        return None;
    }
    for (gkey, items) in groups {
        if *gkey == key {
            let mut i = 0;
            for it in *items {
                if i == index {
                    return Some(it);
                }
                i += 1;
            }
            return None;
        }
    }
    None
}

/// 訪問先の出力状態。
#[derive(Clone, Copy, Debug)]
pub struct VisitOut<T> {
    pub count: i32,
    pub target: i32,
    pub selected: Option<T>,
}

/// 訪問カウント。item と value が両方あれば、count==target のときに selected へ入れ、
/// count を増やす。末尾でもう 1 回無条件に count を増やす（トレースの二重加算を保存）。
pub fn visit_count<T: Copy>(item_value: &Option<&Option<T>>, out: &mut VisitOut<T>) {
    if let Some(value) = item_value {
        if let Some(v) = value {
            if out.count == out.target {
                out.selected = Some(*v);
            }
            out.count += 1;
        }
    }
    out.count += 1;
}

/// リスト照合の状態。
#[derive(Clone, Copy, Debug)]
pub struct ListMatch {
    pub key: i32,
    pub seen: i32,
    pub saved: i32,
}

/// ノード訪問。ノードなし（None）なら何もしない。値が 0 なら戻る。
/// key と一致したら seen を saved へ写し、最後に seen を増やす。
pub fn visit_list_match(node_value: Option<i32>, state: &mut ListMatch) {
    let value = match node_value {
        None => return,
        Some(v) => v,
    };
    if value == 0 {
        return;
    }
    if value == state.key {
        state.saved = state.seen;
    }
    state.seen += 1;
}

/// 位置とカウンタの組（位置コピー＋カウント加算の形）。
#[derive(Clone, Copy, Debug, Default)]
pub struct PositionCounter {
    pub position: crate::b124_block46::geom::Point3,
    pub count: i32,
}

/// 位置を写し、カウンタを 1 増やす。
pub fn set_position_and_count(state: &mut PositionCounter, value: &crate::b124_block46::geom::Point3) {
    state.position = *value;
    state.count += 1;
}

/// 子が居てその子フラグが真なら、相手のカウンタを 1 増やす。
pub fn count_if_child_flag(child_flag: Option<bool>, counter: &mut i32) {
    if let Some(true) = child_flag {
        *counter += 1;
    }
}

/// ノードへのキーと値束の格納。
pub fn set_node_fields<K, V>(node: &mut (K, V), key: K, values: V) {
    node.0 = key;
    node.1 = values;
}

/// ホルダの先頭リーフ値。1 回だけ辿る（トレースは do-while を 1 回で抜ける形）。
/// ノードなし・リーフなし・値なし（述語シーム結果 0 相当）のいずれかで 0 のまま。
pub fn holder_first_leaf_value(node: Option<Option<i32>>) -> i32 {
    let mut result = 0;
    if let Some(leaf) = node {
        if let Some(v) = leaf {
            if v != 0 {
                result = v;
            }
        }
    }
    result
}

/// 参照カウンタ付き項目の登録（参照増＋末尾追加の順序をクロージャで写す）。
pub fn register_with_refcount<T: Clone>(
    item: &T,
    inc_ref: impl Fn(&T),
    list: &mut Vec<T>,
) {
    inc_ref(item);
    list.push(item.clone());
}
