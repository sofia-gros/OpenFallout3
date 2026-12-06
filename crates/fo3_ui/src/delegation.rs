//! 2 呼び出しの委譲（メンバー更新 → 再索引などの後処理）。

/// 値をメンバー更新シームへ渡し、続けて後処理シームを呼ぶ。
pub fn update_then_refresh<T>(set_value: impl FnOnce(T), value: T, refresh: impl FnOnce()) {
    set_value(value);
    refresh();
}

/// 委譲バリアント A〜F（本体は同一で、対象メンバーと後処理だけが異なる）。
pub fn update_then_refresh_a<T>(s: impl FnOnce(T), v: T, r: impl FnOnce()) { update_then_refresh(s, v, r); }
/// 委譲バリアント B。
pub fn update_then_refresh_b<T>(s: impl FnOnce(T), v: T, r: impl FnOnce()) { update_then_refresh(s, v, r); }
/// 委譲バリアント C。
pub fn update_then_refresh_c<T>(s: impl FnOnce(T), v: T, r: impl FnOnce()) { update_then_refresh(s, v, r); }
/// 委譲バリアント D。
pub fn update_then_refresh_d<T>(s: impl FnOnce(T), v: T, r: impl FnOnce()) { update_then_refresh(s, v, r); }
/// 委譲バリアント E。
pub fn update_then_refresh_e<T>(s: impl FnOnce(T), v: T, r: impl FnOnce()) { update_then_refresh(s, v, r); }
/// 委譲バリアント F。
pub fn update_then_refresh_f<T>(s: impl FnOnce(T), v: T, r: impl FnOnce()) { update_then_refresh(s, v, r); }
