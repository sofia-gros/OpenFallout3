//! B023 ドラフト: 追加データコントローラ (対象設定・リンク・
//! 等価判定・一致判定・複写・文字列追加) 。
//!
//! 各関数は原典の計算トレースをそのまま写す。未モデル化の
//! 被呼び出しは継ぎ目 (クロージャ引数) とする。

/// 追加データコントローラの状態。
#[derive(Debug, Clone, PartialEq)]
pub struct ExtraDataControllerState {
    /// 第 1 参照 (オフセット 0x2c 相当)。
    pub ref2c: Option<u32>,
    /// 第 2 参照 (オフセット 0x38 相当)。
    pub name_ref: Option<String>,
    /// 第 3 参照 (オフセット 0x3c 相当)。
    pub ref3c: Option<RefCounted>,
    /// 対象フラグ値 (オフセット 0x38 相当の比較用)。
    pub flag_value: u32,
}

/// 参照カウント付きオブジェクト。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefCounted {
    /// オブジェクトタグ。
    pub tag: u32,
    /// 参照カウント。
    pub ref_count: i32,
}

/// 対象設定: 旧参照を解放 (0 になったら削除) して消し、基底の
/// 対象設定を呼び、第 1 参照があれば追加データ再読込を呼ぶ。
pub fn set_extra_data_target<SetTarget, Refresh>(
    state: &mut ExtraDataControllerState,
    mut set_target: SetTarget,
    mut refresh: Refresh,
    delete_log: &mut Vec<u32>,
) where
    SetTarget: FnMut(),
    Refresh: FnMut(),
{
    if let Some(mut old) = state.ref3c {
        old.ref_count -= 1;
        if old.ref_count == 0 {
            delete_log.push(old.tag);
        }
        state.ref3c = None;
    }
    set_target();
    if state.ref2c.is_some() {
        refresh();
    }
}

/// リンク処理: 基底リンクを呼び、第 1 参照があれば再読込を呼ぶ。
pub fn link_extra_data<Link, Refresh>(
    state: &ExtraDataControllerState,
    mut link: Link,
    mut refresh: Refresh,
) where
    Link: FnMut(),
    Refresh: FnMut(),
{
    link();
    if state.ref2c.is_some() {
        refresh();
    }
}

/// 等価判定: 互換判定が真で、第 3 参照の有無が一致し、両方あれば
/// その等値が真で、最後に第 2 参照タグが一致すれば真。
pub fn extra_data_is_equivalent<Compatible, Equal>(
    a_flag: Option<u32>,
    b_flag: Option<u32>,
    a_value: u32,
    b_value: u32,
    mut compatible: Compatible,
    mut equal: Equal,
) -> bool
where
    Compatible: FnMut() -> bool,
    Equal: FnMut(u32, u32) -> bool,
{
    if !compatible() {
        return false;
    }
    if (a_flag.is_some() && b_flag.is_none()) || (a_flag.is_none() && b_flag.is_some()) {
        return false;
    }
    if let (Some(x), Some(y)) = (a_flag, b_flag) {
        if !equal(x, y) {
            return false;
        }
    }
    b_value == a_value
}

/// 候補との一致判定: 種別判定が真で、フラグ対象が無効値でなく、
/// 候補要素を解決した先の先頭がフラグ対象と一致する要素があれば真。
pub fn has_matching_item<HasType, Resolve>(
    flag_target: u32,
    invalid_target: u32,
    elements: &[u16],
    mut has_type: HasType,
    mut resolve: Resolve,
) -> bool
where
    HasType: FnMut() -> bool,
    Resolve: FnMut(u16) -> u32,
{
    if !has_type() {
        return false;
    }
    if flag_target == invalid_target {
        return false;
    }
    for &element in elements {
        if resolve(element) == flag_target {
            return true;
        }
    }
    false
}

/// 追加データの複写処理: 引数を基底複写の継ぎ目へ渡し、元先頭の
/// オブジェクト経由で自分を取り込む。第 1 参照が自分と相手の両方に
/// あれば、第 3 参照についても取り込みと入れ子複写を行う。
pub fn process_extra_data_clone<Prepare, Fetch, Nested>(
    state: &ExtraDataControllerState,
    arg: &mut Option<(u32, bool)>,
    mut prepare: Prepare,
    mut fetch: Fetch,
    mut nested: Nested,
) where
    Prepare: FnMut(&mut Option<(u32, bool)>),
    Fetch: FnMut(&ExtraDataControllerState, &mut Option<(u32, bool)>),
    Nested: FnMut(&mut Option<(u32, bool)>),
{
    prepare(arg);
    fetch(state, arg);
    if state.ref2c.is_some() {
        if let Some((_, other_has_ref)) = *arg {
            if other_has_ref {
                fetch(state, arg);
                nested(arg);
            }
        }
    }
}

/// 閲覧用文字列への追加データ名の追加: 基底追加の継ぎ目→大域名
/// 文字列→「追加データ名」フィールド文字列の順に末尾追加する。
pub fn append_extra_data_strings<Prepend, GlobalString, FormatField>(
    name: Option<&str>,
    strings: &mut Vec<String>,
    capacities: &mut (usize, usize, usize),
    mut prepend: Prepend,
    mut global_string: GlobalString,
    mut format_field: FormatField,
) where
    Prepend: FnMut(&mut Vec<String>),
    GlobalString: FnMut() -> String,
    FormatField: FnMut(&str, Option<&str>) -> String,
{
    prepend(strings);
    let first = global_string();
    push_with_growth(strings, capacities, first);
    let second = format_field("Extra Data Name", name);
    push_with_growth(strings, capacities, second);
}

/// 容量管理付き末尾追加。
fn push_with_growth(
    strings: &mut Vec<String>,
    capacities: &mut (usize, usize, usize),
    value: String,
) {
    let (size, capacity, grow_by) = capacities;
    let index = *size;
    if index >= *capacity {
        *capacity = *grow_by + index;
    }
    strings.push(value);
    *size = index + 1;
    let _ = (size, capacity, grow_by);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extra_data_target_and_link() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let mut state = ExtraDataControllerState {
            ref2c: Some(1),
            name_ref: None,
            ref3c: Some(RefCounted {
                tag: 7,
                ref_count: 1,
            }),
            flag_value: 0,
        };
        let log = Rc::new(RefCell::new(Vec::new()));
        let (l1, l2) = (log.clone(), log.clone());
        let mut deleted = Vec::new();
        set_extra_data_target(
            &mut state,
            move || l1.borrow_mut().push("set"),
            move || l2.borrow_mut().push("refresh"),
            &mut deleted,
        );
        assert_eq!(deleted, vec![7]);
        assert_eq!(*log.borrow(), vec!["set", "refresh"]);
        assert_eq!(state.ref3c, None);
        let log2 = Rc::new(RefCell::new(Vec::new()));
        let (m1, m2) = (log2.clone(), log2.clone());
        link_extra_data(
            &state,
            move || m1.borrow_mut().push("link"),
            move || m2.borrow_mut().push("refresh"),
        );
        assert_eq!(*log2.borrow(), vec!["link", "refresh"]);
    }

    #[test]
    fn extra_data_equivalent_and_matching() {
        assert!(extra_data_is_equivalent(
            Some(1),
            Some(1),
            5,
            5,
            || true,
            |a, b| a == b
        ));
        assert!(!extra_data_is_equivalent(
            Some(1),
            None,
            5,
            5,
            || true,
            |a, b| a == b
        ));
        assert!(!extra_data_is_equivalent(
            Some(1),
            Some(2),
            5,
            5,
            || true,
            |a, b| a == b
        ));
        assert!(!extra_data_is_equivalent(
            None,
            None,
            5,
            6,
            || true,
            |a, b| a == b
        ));
        assert!(has_matching_item(3, 99, &[1, 2], || true, |e| e as u32 + 1));
        assert!(!has_matching_item(99, 99, &[1, 2], || true, |e| e as u32));
        assert!(!has_matching_item(
            3,
            99,
            &[1, 2],
            || false,
            |e| e as u32 + 1
        ));
    }

    #[test]
    fn extra_data_strings() {
        let mut strings = Vec::new();
        let mut capacities = (0usize, 0usize, 4usize);
        append_extra_data_strings(
            Some("name1"),
            &mut strings,
            &mut capacities,
            |_| {},
            || "global".to_string(),
            |label, name| format!("{label}:{name:?}"),
        );
        assert_eq!(strings.len(), 2);
        assert_eq!(strings[1], "Extra Data Name:Some(\"name1\")");
        assert_eq!(capacities.0, 2);
    }
}
