//! スクリプト関数ハンドラ群（セルノード表示切替、対象への効果適用、
//! 勢力関係の設定、所有者付け替え、条件委譲、フォーム登録）の下書き。
//!
//! 引数抽出と外部オブジェクトへの呼び出しは名前つきシーム（クロージャ引数）
//! として表し、呼び出し順序と副作用の順序はトレースどおりに再現する。
//! 参照は不透明ハンドル（0 = 無し）で表す。

/// セルノード種別の表示切替。抽出シームが引数列
/// (a, b, h, c, d, e, f) の順で呼ばれ、値を受け取る。
/// 値が -1 のままなら何もせず真を返す。0〜6 は種別名に対応し、
/// それ以外は不正メッセージを出して真を返す。
/// 表示フラグは大域フラグ列の該当ビットで決まり、種別 6 のときだけ
/// 水面ノードへの追加通知が入る。最後に結果メッセージを出す。
#[allow(clippy::too_many_arguments)]
pub fn toggle_cell_node_display(
    args: [u32; 8],
    extract: impl FnOnce(u32, u32, u32, u32, u32, u32, u32, &mut i32) -> bool,
    display_flags: u32,
    apply_display: impl FnOnce(i32, bool, i32),
    water_node: Option<impl FnOnce(bool, i32, i32)>,
    message: impl FnMut(&str),
) -> bool {
    let mut message = message;
    let mut value: i32 = -1;
    if !extract(
        args[0], args[1], args[7], args[2], args[3], args[4], args[5], &mut value,
    ) {
        return false;
    }
    if value == -1 {
        return true;
    }
    let name = match value {
        0 => "Actor",
        1 => "Marker",
        2 => "Land",
        3 => "Static",
        4 => "Dynamic",
        5 => "MultiBound",
        6 => "Water",
        _ => {
            message("Invalid node index. (0-6).");
            return true;
        }
    };
    let on = (display_flags & (1u32 << value)) != 0;
    apply_display(value, on, 0);
    if value == 6 {
        if let Some(node) = water_node {
            node(on, 0, 0);
        }
    }
    message(&format!(
        "Cell {} nodes now {}.",
        name,
        if on { "DISPLAYED" } else { "CULLED" }
    ));
    true
}

/// 対象への効果適用。抽出で (受け手, 対象, 選択値) を得て、結果を 0.0 に
/// 初期化してから、両方が存在するときだけ受け手の効果適用シームを呼ぶ。
pub fn apply_effect_to_target(
    extract: impl FnOnce(&mut u64, &mut u64, &mut u32) -> bool,
    apply: impl FnOnce(u64, u64, u32),
    out: &mut f64,
) -> bool {
    let mut receiver: u64 = 0;
    let mut target: u64 = 0;
    let mut option: u32 = 0;
    if !extract(&mut receiver, &mut target, &mut option) {
        return false;
    }
    *out = 0.0;
    if target != 0 && receiver != 0 {
        apply(receiver, target, option);
        return true;
    }
    true
}

/// 勢力同士の関係設定に使う抽出結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FactionRelationship {
    /// 第1勢力（0 = 無し）。
    pub first_faction: u64,
    /// 第2勢力（0 = 無し）。
    pub second_faction: u64,
    /// 第1勢力が第2勢力を味方とみなすか。
    pub first_is_friend: bool,
    /// 第2勢力が第1勢力を味方とみなすか。
    pub second_is_friend: bool,
}

/// 勢力関係の設定。結果を 0.0 に初期化し、両勢力が存在するときだけ、
/// 味方なら関係値 3、そうでなければ 2 を、第1→第2、第2→第1 の順で設定する。
pub fn set_faction_relationship(
    extract: impl FnOnce(&mut FactionRelationship) -> bool,
    set_relation: impl FnMut(u64, u64, u32),
    result: &mut f64,
) -> bool {
    let mut set_relation = set_relation;
    let mut rel = FactionRelationship::default();
    if !extract(&mut rel) {
        return false;
    }
    *result = 0.0;
    if rel.second_faction != 0 && rel.first_faction != 0 {
        if !rel.first_is_friend {
            set_relation(rel.first_faction, rel.second_faction, 2);
        } else {
            set_relation(rel.first_faction, rel.second_faction, 3);
        }
        if !rel.second_is_friend {
            set_relation(rel.second_faction, rel.first_faction, 2);
        } else {
            set_relation(rel.second_faction, rel.first_faction, 3);
        }
        return true;
    }
    true
}

/// 所有対象の付け替え。抽出で (第1, 第2) を得て、第2が無ければ
/// プレイヤーの基底参照で補い、第1が存在するときだけ付け替えシームを呼ぶ。
pub fn set_owning_faction(
    extract: impl FnOnce(&mut u64, &mut u64) -> bool,
    player_base: u64,
    assign: impl FnOnce(u64, u64),
) -> bool {
    let mut first: u64 = 0;
    let mut second: u64 = 0;
    if !extract(&mut first, &mut second) {
        return false;
    }
    if second == 0 {
        second = player_base;
    }
    if first != 0 {
        assign(first, second);
        return true;
    }
    true
}

/// 条件評価への単純委譲。対象参照と 0, 0 と結果ポインタを条件シームへ渡し、
/// 常に真を返す。
pub fn delegate_condition(
    this_ref: u64,
    condition: impl FnOnce(u64, i32, i32, &mut f64),
    result: &mut f64,
) -> bool {
    condition(this_ref, 0, 0, result);
    true
}

/// フォーム識別子による条件委譲。抽出でフォーム識別子を得て、
/// 条件シームの戻り値をそのまま返す。
pub fn delegate_condition_by_form(
    extract: impl FnOnce(&mut u32) -> bool,
    condition: impl FnOnce(u32) -> bool,
) -> bool {
    let mut form_id: u32 = 0;
    if !extract(&mut form_id) {
        return false;
    }
    condition(form_id)
}

/// 追加フォームの登録。結果を 0.0 に初期化し、抽出で得た
/// (保持側, 追加フォーム) の両方が存在するときだけ登録シームを呼ぶ。
pub fn register_added_form(
    extract: impl FnOnce(&mut u64, &mut u64) -> bool,
    register: impl FnOnce(u64, u64),
    result: &mut f64,
) -> bool {
    let mut form_b: u64 = 0;
    let mut form_a: u64 = 0;
    *result = 0.0;
    if !extract(&mut form_b, &mut form_a) {
        return false;
    }
    if form_a != 0 && form_b != 0 {
        register(form_b, form_a);
        return true;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn node_display_water_path() {
        let msgs = RefCell::new(Vec::new());
        let ok = toggle_cell_node_display(
            [0; 8],
            |_, _, _, _, _, _, _, v| {
                *v = 6;
                true
            },
            1 << 6,
            |value, on, zero| assert_eq!((value, on, zero), (6, true, 0)),
            Some(|on: bool, a: i32, b: i32| assert_eq!((on, a, b), (true, 0, 0))),
            |m| msgs.borrow_mut().push(m.to_string()),
        );
        assert!(ok);
        assert_eq!(msgs.borrow()[0], "Cell Water nodes now DISPLAYED.");
    }

    #[test]
    fn node_display_invalid_and_unset() {
        let ok = toggle_cell_node_display(
            [0; 8],
            |_, _, _, _, _, _, _, v| {
                *v = 9;
                true
            },
            0,
            |_, _, _| panic!("must not apply"),
            None::<fn(bool, i32, i32)>,
            |m| assert_eq!(m, "Invalid node index. (0-6)."),
        );
        assert!(ok);
        let ok2 = toggle_cell_node_display(
            [0; 8],
            |_, _, _, _, _, _, _, _| true,
            0,
            |_, _, _| panic!("must not apply"),
            None::<fn(bool, i32, i32)>,
            |_| panic!("no message"),
        );
        assert!(ok2);
    }

    #[test]
    fn faction_relationship_order() {
        let calls = RefCell::new(Vec::new());
        let mut result = 9.0;
        let ok = set_faction_relationship(
            |rel| {
                *rel = FactionRelationship {
                    first_faction: 11,
                    second_faction: 22,
                    first_is_friend: true,
                    second_is_friend: false,
                };
                true
            },
            |a, b, v| calls.borrow_mut().push((a, b, v)),
            &mut result,
        );
        assert!(ok);
        assert_eq!(result, 0.0);
        assert_eq!(*calls.borrow(), vec![(11, 22, 3), (22, 11, 2)]);
    }

    #[test]
    fn owning_faction_player_fallback() {
        let mut result = 5.0;
        let ok = apply_effect_to_target(
            |r, t, o| {
                *r = 1;
                *t = 0;
                *o = 7;
                true
            },
            |_, _, _| panic!("no target"),
            &mut result,
        );
        assert!(ok);
        assert_eq!(result, 0.0);
        let ok2 = set_owning_faction(
            |f, s| {
                *f = 3;
                *s = 0;
                true
            },
            99,
            |f, s| assert_eq!((f, s), (3, 99)),
        );
        assert!(ok2);
    }

    #[test]
    fn added_form_requires_both() {
        let mut result = 1.0;
        let ok = register_added_form(
            |b, a| {
                *b = 0;
                *a = 5;
                true
            },
            |_, _| panic!("must not register"),
            &mut result,
        );
        assert!(ok);
        assert_eq!(result, 0.0);
        assert!(delegate_condition_by_form(
            |f| {
                *f = 42;
                true
            },
            |f| f == 42
        ));
    }
}
