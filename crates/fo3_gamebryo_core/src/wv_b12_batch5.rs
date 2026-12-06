//! バッチ5: 付与・除去、値計算、セル検索など。

/// VA 0076d730: フォーム種別が 0x18 か 0x1a なら、付与可能フォームとして引き直し、
/// 付与物があれば効果を (付与物, フォーム, 0) で適用し、既知として登録する。
pub fn apply_enchantment_if_typed(
    form_type: u8,
    form_token: usize,
    mut cast_enchantable: impl FnMut(usize) -> Option<usize>,
    mut get_enchantment: impl FnMut(usize) -> Option<usize>,
    mut apply_effects: impl FnMut(usize, usize, i32),
    mut register_known: impl FnMut(usize),
) {
    if form_type == 0x18 || form_type == 0x1a {
        let casted = cast_enchantable(form_token);
        let item = match casted {
            Some(e) => get_enchantment(e),
            None => None,
        };
        if let Some(it) = item {
            apply_effects(it, form_token, 0);
            register_known(it);
        }
    }
}

/// VA 00761760 の要素。
#[derive(Clone, Copy)]
pub struct KeyedRefItem {
    pub key1: i32,
    pub key2: i32,
    pub reference: Option<usize>,
}

/// VA 00761760: キー対が一致する要素を除去する。
/// 参照があれば大域へ (参照, 0) を通知し、参照カウンタを減らして 0 なら破棄し、
/// 要素を解放してリスト内の該当ノードを空にする。
pub fn remove_item_by_keys(
    chain: &mut [Option<KeyedRefItem>],
    key1: i32,
    key2: i32,
    mut notify_ref: impl FnMut(usize, i32),
    mut release_ref: impl FnMut(usize) -> bool,
    mut delete_ref: impl FnMut(usize),
    mut free_item: impl FnMut(usize),
) {
    let mut i = 0;
    while i < chain.len() && chain[i].is_some() {
        let item = chain[i].unwrap();
        if item.key1 == key1 && key2 == item.key2 {
            if let Some(r) = item.reference {
                notify_ref(r, 0);
            }
            if let Some(r) = item.reference {
                if release_ref(r) {
                    delete_ref(r);
                }
            }
            free_item(i);
            chain[i] = None;
            return;
        }
        i += 1;
    }
}

/// VA 0077fdb0: 与えられた要素列を自身のリストへ取り込む。
/// 既にある要素は飛ばし、無い要素は先頭へ入れる。値が無い要素で入力走査は止まる。
/// 変化があれば (1) を通知する。
pub fn merge_items_into_list(
    own: &mut Vec<usize>,
    items: &[Option<usize>],
    items_present: bool,
    mut notify: impl FnMut(i32),
) {
    if !items_present {
        return;
    }
    let mut changed = false;
    for item in items {
        let value = match item {
            None => break,
            Some(v) => *v,
        };
        if own.contains(&value) {
            continue;
        }
        own.insert(0, value);
        changed = true;
    }
    if changed {
        notify(1);
    }
}

/// VA 00778460: 種別が 0x18・0x1a 以外なら戻り、リストが無ければ戻る。
/// 付与物が無ければ戻る。効果に含まれれば (対象, 0) で外し、リスト先頭要素を取り除き、
/// リストが空になればリスト自体を破棄する。
pub fn remove_enchanted_from_list(
    object_type: u8,
    object_token: usize,
    list: &mut Option<Vec<usize>>,
    mut cast_enchantable: impl FnMut(usize) -> Option<usize>,
    mut get_enchantment: impl FnMut(usize) -> Option<usize>,
    mut effects_contains: impl FnMut(usize, bool) -> bool,
    mut effects_remove: impl FnMut(usize, i32),
    mut delete_list: impl FnMut(),
) {
    if object_type != 0x18 && object_type != 0x1a {
        return;
    }
    if list.is_none() {
        return;
    }
    let casted = cast_enchantable(object_token);
    let item = match casted {
        Some(e) => get_enchantment(e),
        None => None,
    };
    let it = match item {
        None => return,
        Some(x) => x,
    };
    if effects_contains(it, true) {
        effects_remove(object_token, 0);
    }
    let l = list.as_mut().unwrap();
    if !l.is_empty() {
        l.remove(0);
    }
    if l.is_empty() {
        delete_list();
        *list = None;
    }
}

/// VA 0076bb00: アクター値の計算。スキル範囲 (0x20..=0x2d) なら
/// ボーナス込み基礎値 + スキルボーナス + ダメージ値、そうでなければ基礎値 + ダメージ値。
/// 最後に調整関数へ (種別, 合計) を渡す。
pub fn compute_actor_value(
    av: i32,
    mut base_with_bonus: impl FnMut(i32, bool) -> f32,
    mut skill_bonus: impl FnMut(i32) -> f32,
    mut damage_value: impl FnMut(i32) -> f32,
    mut base_float: impl FnMut(i32) -> f32,
    mut adjust: impl FnMut(i32, f32) -> f32,
) -> f32 {
    let mut result: f32 = 0.0;
    if av >= 0x20 && av <= 0x2d {
        result = base_with_bonus(av, true) + skill_bonus(av) + damage_value(av);
    } else {
        result = base_float(av) + damage_value(av);
    }
    adjust(av, result)
}

/// VA 0076bc00: 半径内の隣接セル検索。半径は 2048 で丸められる（丸めた場合は最終手段が有効）。
/// 現在セルが使える場合はそれを返す。使えない場合は管理者判定のもとで位置からセル座標を求め、
/// x 方向・y 方向・斜めの順に隣接セルを試し、第 1 ビットが立たないセルが得られれば返す。
#[allow(clippy::too_many_arguments)]
pub fn find_usable_cell(
    current_cell: Option<(usize, u8)>,
    pos: (f32, f32),
    radius_in: f32,
    mut manager_ready: impl FnMut() -> bool,
    mut float_to_int: impl FnMut(f32) -> i32,
    mut get_cell: impl FnMut(i32, i32) -> Option<(usize, u8)>,
    mut first_cell: impl FnMut() -> Option<(usize, u8)>,
) -> Option<usize> {
    let mut radius = radius_in;
    let mut clamped = false;
    if radius > 2048.0 {
        radius = 2048.0;
        clamped = true;
    }
    let mut result: Option<(usize, u8)> = current_cell;
    let usable = |c: &Option<(usize, u8)>| -> bool {
        match c {
            None => false,
            Some((_, f)) => f & 2 != 0,
        }
    };
    if result.is_none() || (!(result.unwrap().1 & 3 != 0) && manager_ready()) {
        let cx = float_to_int(pos.0) >> 12;
        let cy = float_to_int(pos.1) >> 12;
        let mn = ((cx << 12) as f32, (cy << 12) as f32);
        let mx = (mn.0 + 4096.0, mn.1 + 4096.0);
        let mut dx = 0;
        if pos.0 - radius <= mn.0 {
            dx = -1;
        } else if pos.0 + radius >= mx.0 {
            dx = 1;
        }
        if dx != 0 {
            result = get_cell(dx + cx, cy);
        }
        if result.is_none() || !usable(&result) {
            let mut dy = 0;
            if pos.1 - radius <= mn.1 {
                dy = -1;
            } else if pos.1 + radius >= mx.1 {
                dy = 1;
            }
            if dy != 0 {
                result = get_cell(cx, dy + cy);
            }
            if (result.is_none() || !usable(&result)) && dx != 0 && dy != 0 {
                result = get_cell(dx + cx, dy + cy);
                if (result.is_none() || !usable(&result)) && clamped {
                    if let Some(p) = first_cell() {
                        result = Some(p);
                    }
                }
            }
        }
    }
    if usable(&result) {
        return result.map(|(t, _)| t);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn enchant_apply() {
        let log = RefCell::new(Vec::new());
        apply_enchantment_if_typed(0x18, 5,
            |_| Some(6),
            |_| Some(7),
            |it, f, z| log.borrow_mut().push((it, f, z)),
            |it| log.borrow_mut().push((it, 0, 1)));
        assert_eq!(*log.borrow(), vec![(7, 5, 0), (7, 0, 1)]);
        apply_enchantment_if_typed(0x10, 5, |_| Some(6), |_| Some(7), |_, _, _| {}, |_| {});
    }

    #[test]
    fn remove_by_keys_releases() {
        let mut chain = [Some(KeyedRefItem { key1: 1, key2: 2, reference: Some(9) }), None];
        let log = RefCell::new(Vec::new());
        remove_item_by_keys(&mut chain, 1, 2,
            |r, z| log.borrow_mut().push(('n', r, z)),
            |_| true,
            |r| log.borrow_mut().push(('d', r, 0)),
            |i| log.borrow_mut().push(('f', i, 0)));
        assert_eq!(*log.borrow(), vec![('n', 9, 0), ('d', 9, 0), ('f', 0, 0)]);
        assert!(chain[0].is_none());
    }

    #[test]
    fn merge_skips_existing() {
        let mut own = vec![3usize];
        let notified = RefCell::new(Vec::new());
        merge_items_into_list(&mut own, &[Some(3), Some(4), None, Some(5)], true, |v| notified.borrow_mut().push(v));
        assert_eq!(own, vec![4, 3]);
        assert_eq!(*notified.borrow(), vec![1]);
    }

    #[test]
    fn actor_value_paths() {
        let v = compute_actor_value(0x20, |_, _| 10.0, |_| 1.0, |_| 2.0, |_| 99.0, |_, r| r);
        assert_eq!(v, 13.0);
        let v2 = compute_actor_value(0x10, |_, _| 10.0, |_| 1.0, |_| 2.0, |_| 5.0, |_, r| r);
        assert_eq!(v2, 7.0);
    }

    #[test]
    fn cell_search_uses_current_when_usable() {
        let r = find_usable_cell(Some((42, 2)), (0.0, 0.0), 10.0, || false, |f| f as i32, |_, _| None, || None);
        assert_eq!(r, Some(42));
        // 現在セルが使えず隣接も無い場合は無し
        let r2 = find_usable_cell(Some((42, 0)), (100.0, 100.0), 10.0, || true, |f| f as i32, |_, _| Some((7, 2)), || None);
        assert_eq!(r2, None);
        // x 方向へ出る位置では隣接セルが返る
        let r3 = find_usable_cell(None, (-5.0, 100.0), 10.0, || false, |f| f as i32, |x, y| if (x, y) == (0, 0) { Some((7, 2)) } else { None }, || None);
        assert_eq!(r3, Some(7));
    }
}
