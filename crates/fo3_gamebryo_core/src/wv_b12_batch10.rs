//! バッチ10: 転送、追加、片付け、距離生成など。

/// VA 0076cc80: 内部処理へ (a, b) を渡し、その後に (0) で対象を呼ぶ。
pub fn forward_then_target(
    a: usize,
    b: f32,
    mut inner: impl FnMut(usize, f32),
    mut target: impl FnMut(i32),
) {
    inner(a, b);
    target(0);
}

/// VA 00777d40: アイテムの追加。種別 7 なら件数が 100 未満のときだけ
/// 所有者へのダミー追加と通常追加を行い、それ以外の種別は常に追加する。
/// その後コンテナへの登録・仕上げ・大域値での適用を行い、常に true を返す。
pub fn add_item_with_container(
    item_type: i32,
    item: usize,
    global_value: f32,
    mut count: impl FnMut() -> i32,
    mut push_dummy: impl FnMut(),
    mut add: impl FnMut(usize, i32),
    mut container_add: impl FnMut(usize),
    mut container_finish: impl FnMut(),
    mut container_apply: impl FnMut(f32),
) -> bool {
    if item_type == 7 {
        if count() < 100 {
            push_dummy();
            add(item, 1);
        }
    } else {
        add(item, 1);
    }
    container_add(item);
    container_finish();
    container_apply(global_value);
    true
}

/// VA 00778520: リストの片付け。各ノード（空ノードで終了）について要素があれば
/// 付与物を引き当てて効果を適用し、最後にリストを片付けて破棄する。
pub fn cleanup_enchanted_list(
    list: &mut Option<Vec<Option<usize>>>,
    mut cast_enchantable: impl FnMut(usize) -> Option<usize>,
    mut get_enchantment: impl FnMut(usize) -> Option<usize>,
    mut apply_effects: impl FnMut(usize, usize, i32),
    mut clear_list: impl FnMut(),
    mut delete_list: impl FnMut(),
) {
    if list.is_none() {
        return;
    }
    let nodes = list.as_ref().unwrap().clone();
    let mut i = 0;
    while i < nodes.len() {
        let is_last = i + 1 >= nodes.len();
        if is_last && nodes[i].is_none() {
            break;
        }
        if let Some(item) = nodes[i] {
            let casted = cast_enchantable(item);
            let ench = match casted {
                Some(e) => get_enchantment(e),
                None => None,
            };
            if let Some(en) = ench {
                apply_effects(en, item, 0);
            }
        }
        i += 1;
    }
    clear_list();
    delete_list();
    *list = None;
}

/// VA 0076d9e0: 相手のプロセスがあれば、位置差の距離を調整関数に通し、
/// 距離が正で大域モードが 0 なら生成して登録する。
/// プロセス取得は条件判定と生成引数で 2 回呼ばれる。
pub fn spawn_at_distance(
    other_present: bool,
    self_pos: (f32, f32, f32),
    other_pos: (f32, f32, f32),
    global_mode: i32,
    mut other_process: impl FnMut() -> Option<usize>,
    mut adjust_distance: impl FnMut(f32) -> f32,
    mut spawn: impl FnMut(f32, Option<usize>) -> usize,
    mut register: impl FnMut(usize),
) {
    if !other_present {
        return;
    }
    if other_process().is_none() {
        return;
    }
    let d = (
        other_pos.0 - self_pos.0,
        other_pos.1 - self_pos.1,
        other_pos.2 - self_pos.2,
    );
    let raw = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt();
    let distance = adjust_distance(raw);
    if distance > 0.0 && global_mode == 0 {
        let proc = other_process();
        let created = spawn(distance, proc);
        register(created);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn add_item_type7_cap() {
        let log = RefCell::new(Vec::new());
        let r = add_item_with_container(7, 5, 1.5, || 100,
            || log.borrow_mut().push(1),
            |_, _| log.borrow_mut().push(2),
            |_| log.borrow_mut().push(3),
            || log.borrow_mut().push(4),
            |_| log.borrow_mut().push(5));
        assert!(r);
        assert_eq!(*log.borrow(), vec![3, 4, 5]);
    }

    #[test]
    fn cleanup_list() {
        let mut list = Some(vec![Some(10usize), Some(11), None]);
        let log = RefCell::new(Vec::new());
        cleanup_enchanted_list(&mut list,
            |_| Some(20),
            |_| Some(30),
            |e, it, z| log.borrow_mut().push((e, it, z)),
            || {},
            || {});
        assert_eq!(*log.borrow(), vec![(30, 10, 0), (30, 11, 0)]);
        assert!(list.is_none());
    }

    #[test]
    fn spawn_distance() {
        let log = RefCell::new(Vec::new());
        spawn_at_distance(true, (0.0, 0.0, 0.0), (3.0, 4.0, 0.0), 0,
            || Some(7),
            |d| d,
            |d, _| {
                log.borrow_mut().push(d);
                42
            },
            |_| {});
        assert_eq!(*log.borrow(), vec![5.0]);
    }
}
