// Band B models: next seven functions of the <=250-line band.
// Hex addresses in comments are evidence anchors, not identifiers.

// 0x00564490: extract out-of-order items into a pending list, then reinsert.
pub fn extract_and_reinsert<T: Clone>(
    list: &mut Vec<T>,
    flag: bool,
    compare: &dyn Fn(&T, &T, bool) -> bool,
    insert: &mut dyn FnMut(T, &mut Vec<T>, bool),
) {
    let mut pending: Vec<T> = Vec::new(); // head-push stack
    let mut _previous: Option<usize> = None;
    let mut current: Option<usize> = if list.is_empty() { None } else { Some(0) };
    while let Some(cur) = current {
        if cur + 1 < list.len() {
            let item = list[cur].clone();
            if compare(&item, &list[cur + 1], flag) {
                list.remove(cur);
                pending.push(item);
                // current becomes whatever followed the removed item at the
                // previous link (same index), previous unchanged.
                current = if cur < list.len() { Some(cur) } else { None };
                continue;
            }
        }
        _previous = Some(cur);
        current = if cur + 1 < list.len() { Some(cur + 1) } else { None };
    }
    while let Some(item) = pending.pop() {
        insert(item, list, flag);
    }
}
