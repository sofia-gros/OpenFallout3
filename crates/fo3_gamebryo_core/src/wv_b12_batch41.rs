//! バッチ41: VA 007700b0（表示の切り替え）。

pub type V3 = [f32; 3];
pub type M3 = [[f32; 3]; 3];

/// VA 007700b0: 表示の切り替え。関連とノードが無ければ何もしない。
/// 2 つの 3D のカリング状態を入力に合わせて入れ替え、ハンドルと
/// 子ノードの付け替えを行う。
#[allow(clippy::too_many_arguments)]
pub fn toggle_culling(
    input: bool,
    blocked: bool,
    special: bool,
    changed: &mut bool,
    mut has_related: impl FnMut() -> bool,
    mut get_node: impl FnMut() -> Option<usize>,
    mut query: impl FnMut(i32) -> bool,
    mut culled_a: impl FnMut() -> bool,
    mut culled_b: impl FnMut() -> bool,
    mut set_culled_a: impl FnMut(bool),
    mut set_culled_b: impl FnMut(bool),
    mut special_check: impl FnMut() -> bool,
    mut special_call: impl FnMut(bool),
    mut node_set_position: impl FnMut(usize, V3),
    mut get_position: impl FnMut() -> V3,
    mut get_angle: impl FnMut(i32) -> f32,
    mut node_set_rotation: impl FnMut(usize, M3),
    mut convert_rotation: impl FnMut(f32) -> M3,
    mut set_global: impl FnMut(f32),
    mut refresh_call: impl FnMut(),
    mut attached_obj: impl FnMut() -> Option<usize>,
    mut attached_call: impl FnMut(usize),
    mut node_update: impl FnMut(usize),
    mut handle_first: impl FnMut() -> Option<usize>,
    mut handle_second: impl FnMut() -> Option<usize>,
    mut handle_active: impl FnMut(usize) -> bool,
    mut handle_set: impl FnMut(usize, bool),
    mut enable: impl FnMut(i32),
    mut swap_check: impl FnMut() -> bool,
    mut anim_root: impl FnMut(bool) -> Option<usize>,
    mut find_child_root: impl FnMut(usize) -> Option<usize>,
    mut child_count: impl FnMut(usize) -> u32,
    mut get_child: impl FnMut(usize, u32) -> Option<usize>,
    mut attach_child: impl FnMut(usize, usize),
    mut first_value: impl FnMut(bool) -> usize,
    mut apply_first: impl FnMut(usize),
    mut process_update: impl FnMut(),
) {
    if !has_related() {
        return;
    }
    let node = match get_node() {
        None => return,
        Some(n) => n,
    };
    if input && (query(0) || blocked) {
        return;
    }
    if culled_a() != culled_b() {
        if !input {
            if !culled_a() {
                return;
            }
        } else if !culled_b() {
            *changed = false;
            return;
        }
    }
    set_culled_a(input);
    if input && special && special_check() {
        special_call(true);
    } else {
        set_culled_b(!input);
    }
    *changed = !input;
    if input {
        node_set_position(node, get_position());
        node_set_rotation(node, convert_rotation(get_angle(0)));
        set_global(1.0);
        refresh_call();
        match attached_obj() {
            Some(obj) => attached_call(obj),
            None => node_update(node),
        }
        if let Some(h) = handle_first() {
            if handle_active(h) {
                handle_set(h, true);
            }
        }
        if let Some(h) = handle_second() {
            if handle_active(h) {
                handle_set(h, true);
            }
        }
    } else {
        if let Some(h) = handle_first() {
            if handle_active(h) {
                handle_set(h, false);
            }
        }
        if let Some(h) = handle_second() {
            if handle_active(h) {
                handle_set(h, false);
            }
        }
    }
    enable(0);
    if swap_check() {
        let from_root = anim_root(!input);
        let to_root = anim_root(input);
        let node_from = from_root.and_then(&mut find_child_root);
        let node_to = to_root.and_then(&mut find_child_root);
        if let (Some(nf), Some(nt)) = (node_from, node_to) {
            let count = child_count(nf);
            for i in 0..count {
                if let Some(child) = get_child(nf, i) {
                    attach_child(nt, child);
                }
            }
        }
    }
    apply_first(first_value(input));
    process_update();
}

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder() {
        assert!(true);
    }
}
