//! バッチ18: VA 00760c90（ストリーム読み込み）。

/// VA 00760c90 の読み込み状態（分岐に使う分のみ保持し、他は読み順がトレース）。
#[derive(Default)]
pub struct StreamLoadState {
    pub f13d: u32,
    pub f13c: u32,
    pub linked_count: u32,
}

/// VA 00760c90: ストリームからの読み込み。基底読み込みの後、フィールド群を順に読み、
/// 参照リストを先頭追加で復元し、セレクタ条件では選択要素を適用し、
/// 版数 15 以上ではレコード列を復元する。
#[allow(clippy::too_many_arguments)]
pub fn load_from_stream(
    state: &mut StreamLoadState,
    has_context: bool,
    extended_records: bool,
    stream_flags: u32,
    version: u32,
    has_reference: bool,
    has_counter: bool,
    mut base_load: impl FnMut(),
    mut read: impl FnMut(u32) -> u32,
    mut context_set_state: impl FnMut(u32),
    mut context_reset: impl FnMut(),
    mut read_form: impl FnMut() -> usize,
    mut read_ref: impl FnMut() -> usize,
    mut stream_count: impl FnMut() -> u32,
    mut prepend_item: impl FnMut(usize),
    mut sub_load: impl FnMut(),
    mut global_load: impl FnMut(),
    mut get_selector: impl FnMut() -> Option<usize>,
    mut selector_item: impl FnMut(usize, i32, i32) -> usize,
    mut apply_selected: impl FnMut(usize, usize),
    mut context_component: impl FnMut() -> usize,
    mut reference_id: impl FnMut() -> u32,
    mut context_register: impl FnMut(u32),
    mut context_set_ref: impl FnMut(u32, i32),
    mut counter_set: impl FnMut(u32),
    mut register_stream: impl FnMut(),
    mut record_load: impl FnMut(),
    mut prepend_record: impl FnMut(),
) {
    base_load();
    // フィールド読み込み（識別子は原典の出現順）。
    let _ = read(1); // 134
    let _ = read(1); // 135
    let _ = read(1); // 168
    let _ = read(4); // 170
    let _ = read(4); // 174
    let _ = read(4); // 108
    let _ = read(1); // 1DA
    let _ = read(12); // FC ベクトル
    let _ = read(4); // 0DC
    state.f13d = read(1);
    if has_context {
        context_set_state(state.f13d);
    }
    let _ = read(1); // 144
    let _ = read(1); // 156
    let _ = read(2); // 154
    let _ = read(12); // 148 ベクトル
    let new_state = read(1);
    if has_context && new_state == 0 && state.f13c != 0 {
        context_reset();
    }
    state.f13c = new_state;
    for size in [1u32, 1, 1, 4, 1, 4, 4, 1, 1, 1, 2, 4, 1, 4, 4, 1, 1, 4, 4] {
        let _ = read(size);
    }
    if version >= 10 {
        let _ = read(4); // 23C
    }
    if version >= 3 {
        let _ = read(4); // 244
    }
    if version >= 7 {
        let _ = read(1); // 110
    }
    let _ = read_form(); // 10C
    let _ = read_form(); // 194
    let _ = read_ref(); // 158
    let _ = read_ref(); // 140
    state.linked_count = read(4);
    let count = stream_count();
    for _ in 0..count {
        let item = read_ref();
        prepend_item(item);
    }
    sub_load();
    if has_context && extended_records {
        global_load();
    }
    if (stream_flags & 0x0800_0020) != 0 {
        if let Some(selector) = get_selector() {
            let selected = selector_item(selector, 5, 0);
            let component = context_component();
            apply_selected(selected, component);
            if has_reference {
                let id = reference_id();
                context_register(id);
                context_set_ref(id, 0);
                if has_counter {
                    counter_set(state.linked_count);
                }
            }
        }
    }
    register_stream();
    let _ = read_ref(); // 164
    let _ = read_ref(); // 160
    let _ = read_ref(); // 1BC
    if version >= 15 {
        let record_count = stream_count();
        if record_count != 0 {
            for _ in 0..record_count {
                record_load();
                prepend_record();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn load_order() {
        let mut state = StreamLoadState::default();
        let reads = RefCell::new(Vec::new());
        load_from_stream(&mut state, false, false, 0, 0, false, false,
            || {},
            |s| { reads.borrow_mut().push(s); 0 },
            |_| {}, || {}, || 0, || 0, || 0, |_| {}, || {}, || {},
            || None, |_, _, _| 0, |_, _| {}, || 0, || 0, |_| {}, |_, _| {}, |_| {},
            || {}, || {}, || {});
        let r = reads.borrow();
        assert_eq!(r[0], 1);
        assert_eq!(r.len(), 10 + 5 + 19 + 1);
    }
}
