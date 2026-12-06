//! B009 バンドル（ファントムと広域リスナまわり）の下書き移植。
//!
//! 重なり対象の検索・削除、リスナへの削除通知、広域ペアの振り分け、
//! 衝突品質表によるペア処理、物理システムの出力バイト初期化、
//! マウスばねの対象削除処理を収める。

/// 重なり対象の並びに対象が含まれているかを線形検索する。
pub fn phantom_overlaps_contains<T: PartialEq>(items: &[T], item: &T) -> bool {
    for existing in items {
        if existing == item {
            return true;
        }
    }
    false
}

/// 重なり対象を 1 件取り除く。
///
/// まず線形検索で位置を求め、見つかったかどうかを通知してから、
/// 見つかっていれば末尾の要素をその位置へ移して件数を減らす。
/// 通知処理は未モデル化のため継ぎ目として受け取る。
pub fn aabb_phantom_remove_overlapping<T: PartialEq>(
    list: &mut Vec<T>,
    target: &T,
    notify: impl FnOnce(&T, bool),
) {
    let mut found_index: Option<usize> = None;
    for (index, existing) in list.iter().enumerate() {
        if existing == target {
            found_index = Some(index);
            break;
        }
    }
    notify(target, found_index.is_some());
    if let Some(index) = found_index {
        list.swap_remove(index);
    }
}

/// ファントム破棄時に、登録済みリスナへ後ろから順に削除を通知する。
///
/// 空でないスロットだけ通知し、最後にリスナ並びを片付ける。
/// 片付け処理は未モデル化のため継ぎ目として受け取る。
pub fn phantom_notify_listeners_removed<L>(
    listeners: &mut Vec<Option<L>>,
    mut on_removed: impl FnMut(&mut L),
    clear_listeners: impl FnOnce(&mut Vec<Option<L>>),
) {
    let mut index = listeners.len() as i32 - 1;
    while index >= 0 {
        if let Some(listener) = &mut listeners[index as usize] {
            on_removed(listener);
        }
        index -= 1;
    }
    clear_listeners(listeners);
}

/// 広域ハンドルの参照（種別と所有者の控え番号）。
#[derive(Clone, Copy, Debug, Default)]
pub struct BroadPhaseHandleRef {
    /// ハンドル種別（2 がファントム）。
    pub handle_type: u8,
    /// 所有する衝突対象の控え番号。
    pub owner: usize,
}

/// 広域ペアの追加をファントムへ振り分ける。
///
/// ペアの片方が種別 2（ファントム）なら、その所有者をファントム
/// として、もう片方を重なり対象に追加する。両側について対称に
/// 行う。所有者の解決と追加処理は継ぎ目として受け取る。
pub fn phantom_broad_phase_pair_added(
    pair: &(BroadPhaseHandleRef, BroadPhaseHandleRef),
    owner_of: impl Fn(usize) -> usize,
    mut add_overlapping: impl FnMut(usize, usize),
) {
    if pair.0.handle_type == 2 {
        let collidable_a = pair.0.owner;
        let collidable_b = pair.1.owner;
        let phantom = owner_of(collidable_a);
        add_overlapping(phantom, collidable_b);
    }
    if pair.1.handle_type == 2 {
        let collidable_a = pair.0.owner;
        let phantom = owner_of(pair.1.owner);
        add_overlapping(phantom, collidable_a);
    }
}

/// 衝突ペアを品質表で振り分けて処理する。
///
/// 両対象の形状種別で品質表を引、品質が 0 でなければ、その品質に
/// 対応する品質情報へ入力を切り替えてから処理を呼ぶ。処理本体は
/// 継ぎ目として受け取る。
pub fn entity_entity_dispatch_pair(
    shape_type_a: u16,
    shape_type_b: u16,
    quality_grid: &[Vec<i8>],
    quality_info_data: &[usize],
    input_quality_info: &mut usize,
    process: impl FnOnce(),
) {
    let quality = quality_grid[shape_type_a as usize][shape_type_b as usize];
    if quality != 0 {
        *input_quality_info = quality_info_data[quality as usize];
        process();
    }
}

/// ハンドルペアに対応するエージェントがあれば処理する。
///
/// エージェントの検索と処理本体は継ぎ目として受け取る。
pub fn entity_entity_process_pair<A>(agent: Option<A>, process: impl FnOnce(A)) {
    if let Some(agent) = agent {
        process(agent);
    }
}

/// 物理システムの状態出力先バイトを 0 にする。
pub fn physics_system_clear_output_byte(output: &mut u8) {
    *output = 0;
}

/// マウスばねのリスナ状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct MouseSpringListenerState {
    /// 対象削除時に 0 へ戻される欄。
    pub removed_entity_field: i32,
}

/// 対象が削除されたときの処理。通知を呼んでから欄を 0 にする。
/// 通知処理は継ぎ目として受け取る。
pub fn mouse_spring_entity_removed(
    state: &mut MouseSpringListenerState,
    value: i32,
    callback: impl FnOnce(i32),
) {
    callback(value);
    state.removed_entity_field = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_finds_item() {
        assert!(phantom_overlaps_contains(&[1, 2, 3], &2));
        assert!(!phantom_overlaps_contains(&[1, 2, 3], &9));
    }

    #[test]
    fn remove_overlapping_swaps_last_and_notifies() {
        let mut list = vec![10, 20, 30];
        let mut notified = None;
        aabb_phantom_remove_overlapping(&mut list, &10, |_target, present| {
            notified = Some(present);
        });
        assert_eq!(notified, Some(true));
        assert_eq!(list, vec![30, 20]);
    }

    #[test]
    fn listeners_notified_in_reverse() {
        let mut listeners: Vec<Option<i32>> = vec![Some(1), None, Some(3)];
        let mut order = Vec::new();
        phantom_notify_listeners_removed(
            &mut listeners,
            |value| order.push(*value),
            |list| list.clear(),
        );
        assert_eq!(order, vec![3, 1]);
        assert!(listeners.is_empty());
    }

    #[test]
    fn dispatch_pair_uses_quality_grid() {
        let grid = vec![vec![0i8, 2], vec![0, 0]];
        let data = vec![100usize, 200, 300];
        let mut input_quality = 0usize;
        let mut called = false;
        entity_entity_dispatch_pair(0, 1, &grid, &data, &mut input_quality, || {
            called = true;
        });
        assert!(called);
        assert_eq!(input_quality, 300);
        let mut called_again = false;
        entity_entity_dispatch_pair(1, 0, &grid, &data, &mut input_quality, || {
            called_again = true;
        });
        assert!(!called_again);
    }

    #[test]
    fn clear_output_byte_zeroes() {
        let mut byte = 0xFFu8;
        physics_system_clear_output_byte(&mut byte);
        assert_eq!(byte, 0);
    }

    #[test]
    fn entity_removed_clears_field() {
        let mut state = MouseSpringListenerState { removed_entity_field: 42 };
        let mut seen = 0;
        mouse_spring_entity_removed(&mut state, 7, |value| seen = value);
        assert_eq!(seen, 7);
        assert_eq!(state.removed_entity_field, 0);
    }
}
