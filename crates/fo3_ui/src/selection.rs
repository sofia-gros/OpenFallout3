//! 選択の受理判定。

/// リスト全体が有効で、候補が無いか、候補が登録済みかつ有効 trait を持つとき、
/// 選択を候補へ差し替えて更新シームを 1 回呼び、真を返す。それ以外は偽。
pub fn accept_selection<T: Copy + PartialEq>(
    list_enabled: bool,
    candidate: Option<T>,
    registry_contains: impl Fn(T) -> bool,
    trait_enabled: impl Fn(T) -> bool,
    selected: &mut Option<T>,
    mut refresh: impl FnMut(),
) -> bool {
    if list_enabled
        && (candidate.is_none()
            || (registry_contains(candidate.unwrap()) && trait_enabled(candidate.unwrap())))
    {
        *selected = candidate;
        refresh();
        true
    } else {
        false
    }
}

/// 選択受理（バリアント A〜F は本体同一、更新先だけが異なる）。
pub fn accept_selection_a<T: Copy + PartialEq>(e: bool, c: Option<T>, r: impl Fn(T) -> bool, t: impl Fn(T) -> bool, s: &mut Option<T>, f: impl FnMut()) -> bool {
    accept_selection(e, c, r, t, s, f)
}
/// 選択受理バリアント B。
pub fn accept_selection_b<T: Copy + PartialEq>(e: bool, c: Option<T>, r: impl Fn(T) -> bool, t: impl Fn(T) -> bool, s: &mut Option<T>, f: impl FnMut()) -> bool {
    accept_selection(e, c, r, t, s, f)
}
/// 選択受理バリアント C。
pub fn accept_selection_c<T: Copy + PartialEq>(e: bool, c: Option<T>, r: impl Fn(T) -> bool, t: impl Fn(T) -> bool, s: &mut Option<T>, f: impl FnMut()) -> bool {
    accept_selection(e, c, r, t, s, f)
}
/// 選択受理バリアント D。
pub fn accept_selection_d<T: Copy + PartialEq>(e: bool, c: Option<T>, r: impl Fn(T) -> bool, t: impl Fn(T) -> bool, s: &mut Option<T>, f: impl FnMut()) -> bool {
    accept_selection(e, c, r, t, s, f)
}
/// 選択受理バリアント E。
pub fn accept_selection_e<T: Copy + PartialEq>(e: bool, c: Option<T>, r: impl Fn(T) -> bool, t: impl Fn(T) -> bool, s: &mut Option<T>, f: impl FnMut()) -> bool {
    accept_selection(e, c, r, t, s, f)
}
/// 選択受理バリアント F。
pub fn accept_selection_f<T: Copy + PartialEq>(e: bool, c: Option<T>, r: impl Fn(T) -> bool, t: impl Fn(T) -> bool, s: &mut Option<T>, f: impl FnMut()) -> bool {
    accept_selection(e, c, r, t, s, f)
}
