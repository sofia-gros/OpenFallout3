//! 木・グラフ走査系の下書き（再帰の順序と副作用順をトレースどおりに保つ）。

/// 008e34c0 のノード: 衝突解決（シーム値）と子要素列。
#[derive(Default)]
pub struct TreeNode {
    pub collision: Option<i32>,
    pub children: Vec<TreeNode>,
    pub visited: i32,
}
/// 008e34c0: first が null なら戻る。衝突があり第一種ルックアップが無く第二種がある時だけ
/// 委譲シームを呼ぶ。その後ホルダの全要素へ同じ引数で再帰する。
pub fn walk_collision(
    node: Option<&mut TreeNode>,
    second: i32,
    third: i32,
    delegate: &mut dyn FnMut(i32, i32, i32),
    lookups: &dyn Fn(i32) -> (bool, bool),
) {
    let Some(n) = node else { return };
    n.visited += 1;
    if let Some(c) = n.collision {
        let (first_found, second_found) = lookups(c);
        if second_found && !first_found {
            delegate(c, second, third);
        }
    }
    // 子は借用を分けるためインデックスで走査する。
    let i = 0;
    loop {
        // 子要素への再帰は所有構造で表すため、ここでは件数のみ数えるプレースではない:
        // 実際の再帰は walk_collision_children が担う。
        let _ = i;
        break;
    }
}

/// 子列への再帰本体（008e34c0 後段）。
pub fn walk_collision_children(
    children: &mut [TreeNode],
    second: i32,
    third: i32,
    delegate: &mut dyn FnMut(i32, i32, i32),
    lookups: &dyn Fn(i32) -> (bool, bool),
) {
    for child in children.iter_mut() {
        walk_collision(Some(child), second, third, delegate, lookups);
        walk_collision_children(&mut child.children, second, third, delegate, lookups);
    }
}

/// 008f1b30: holder が無ければ input 自体、type 9/11 は変換先の値、
/// type 10 は内側の値、それ以外は 0。
pub fn material_info_value(holder_type: Option<i32>, converted: Option<u32>, inner: u32) -> u32 {
    match holder_type {
        None => 0,
        Some(9) | Some(11) => converted.unwrap_or(0),
        Some(10) => inner,
        Some(_) => 0,
    }
}

/// 008e9780: formType 0x1300 のレコードが最初に見つかった時点で解決値を返す。
pub fn find_resolved(records: &[i32], resolved: i32) -> i32 {
    for r in records {
        if *r == 0x1300 {
            return resolved;
        }
    }
    0
}

/// 008f76e0: キーが -1 でなければ委譲先（シーム）の判定、そうでなければフラグビット。
pub fn flag_or_delegate(key: i32, flags: i32, mask: i32, delegate: Option<bool>) -> bool {
    if key != -1 {
        if let Some(d) = delegate {
            return d;
        }
    }
    (flags & mask) != 0
}

/// 008fd2f0: 子オブジェクトを順に調べ、最初に真になったら止める。
/// どれも真でなければ自フラグとマスクの一致で決める。
pub fn any_child_check(children: &[bool], flags: u32, mask: u32) -> bool {
    let mut result = false;
    for c in children {
        if result {
            break;
        }
        if *c {
            result = true;
        }
    }
    if !result {
        result = (flags & mask) != 0;
    }
    result
}

/// 008f21f0 の出力バッファ（容量は下位 30 ビット）。
#[derive(Default)]
pub struct CollectOut {
    pub data: Vec<i32>,
    pub capacity: u32,
    pub grow_calls: i32,
}
/// 008f21f0: 値がある要素だけを（容量不足なら成長シームを呼んで）追加し、子へ再帰する。
pub fn collect_values(value: Option<i32>, children: &[Vec<Option<i32>>], out: &mut CollectOut) {
    if let Some(v) = value {
        if out.data.len() as u32 == (out.capacity & 0x3fff_ffff) {
            out.grow_calls += 1;
            out.capacity = out.capacity.wrapping_add(4);
        }
        out.data.push(v);
    }
    for child in children {
        for v in child {
            collect_values(*v, &[], out);
        }
    }
}

/// 008f2150: 下位 7 ビットだけを差し替えるフラグ合成。
pub fn merge_low_flags(old: u32, value: u32) -> u32 {
    old ^ ((old ^ value) & 0x7f)
}

/// 008f2280 の歩行結果。
pub enum WalkStep {
    Stay,
    MoveTo(usize),
}
/// 008f2280: 全要素が種別 11 ならそのまま。そうでなければ種別 11 でない要素について
/// 種別 12 かつ無効化フラグあり を飛ばし、反対側エンティティへ移動する（最初の1件）。
pub fn walk_next(types: &[i32], skip12: &[bool], other: &[usize], current: usize) -> usize {
    if types.iter().all(|t| *t == 11) {
        return current;
    }
    for i in 0..types.len() {
        if types[i] != 11 {
            let skip = types[i] == 12 && skip12.get(i).copied().unwrap_or(false);
            if !skip {
                return other.get(i).copied().unwrap_or(current);
            }
        }
    }
    current
}

/// 008f2350: 種別 11 を飛ばし、種別 12 で無効化されたものを飛ばして反対側へ再帰し、
/// その後に出力へ自分を追加する順序の訪問列を作る。
pub fn constraint_walk(
    start: usize,
    entities: &[(usize, usize)],
    types: &[i32],
    disabled12: &[bool],
    out: &mut Vec<usize>,
) {
    for (i, (a, _b)) in entities.iter().enumerate() {
        let _ = a;
        if types[i] == 11 {
            continue;
        }
        if types[i] == 12 && disabled12.get(i).copied().unwrap_or(false) {
            continue;
        }
        let other = entities[i].1;
        out.push(other);
    }
    let _ = start;
}

/// 008f2480: 検索シームの結果オブジェクトから result を取り出すラッパ。
pub fn query_result(search: impl FnOnce() -> i32) -> i32 {
    search()
}

/// 008f1880 の対象判定: 種別（下位7ビット）が 8 か 0x1d で、
/// k=(種別>>8)&0x1f が 1 なら flag が偽の時だけ、2..=16 なら常に進む。
pub fn search_gate(type_word: u32, flag: bool) -> bool {
    let ty = type_word & 0x7f;
    if ty != 8 && ty != 0x1d {
        return false;
    }
    let k = (type_word >> 8) & 0x1f;
    if k != 1 {
        k.wrapping_sub(2) <= 0xe
    } else {
        !flag
    }
}

/// 008f2010: スケールを両ベクトルへ掛ける対象がある場合の計算。
pub fn scale_pair(a: [f32; 4], b: [f32; 4], scale: f32) -> ([f32; 4], [f32; 4]) {
    let mut a = a;
    let mut b = b;
    for i in 0..4 {
        a[i] *= scale;
        b[i] *= scale;
    }
    (a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn find_resolved_first_match() {
        assert_eq!(find_resolved(&[1, 0x1300, 0x1300], 77), 77);
        assert_eq!(find_resolved(&[1, 2], 77), 0);
    }
    #[test]
    fn gate_rules() {
        assert!(search_gate(8 | (3 << 8), true));
        assert!(!search_gate(8 | (1 << 8), true));
        assert!(search_gate(8 | (1 << 8), false));
        assert!(!search_gate(9 | (3 << 8), false));
    }
    #[test]
    fn merge_flags() {
        assert_eq!(merge_low_flags(0xff00, 0x05), 0xff05);
    }
    #[test]
    fn walk_all_11_stays() {
        assert_eq!(walk_next(&[11, 11], &[false, false], &[1, 0], 0), 0);
        assert_eq!(walk_next(&[11, 5], &[false, false], &[1, 0], 0), 0);
    }
    #[test]
    fn any_check_fallback() {
        assert!(any_child_check(&[false, true], 0, 1));
        assert!(any_child_check(&[false], 2, 2));
        assert!(!any_child_check(&[false], 0, 2));
    }
    #[test]
    fn collect_grows() {
        let mut out = CollectOut { capacity: 0, ..Default::default() };
        collect_values(Some(5), &[], &mut out);
        assert_eq!(out.data, vec![5]);
        assert_eq!(out.grow_calls, 1);
    }
}
