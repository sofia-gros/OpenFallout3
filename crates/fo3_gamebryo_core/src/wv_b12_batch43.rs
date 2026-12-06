//! バッチ43: VA 0077f550（3D モデルの構築と破棄）。

/// 子要素の見え方。
#[derive(Clone, Copy)]
pub struct NamedNode {
    pub token: usize,
    pub is_node: bool,
}

/// VA 0077f550: 3D モデルの構築と破棄。FIRST で構築し、そうでなければ
/// 破棄する。構築できなければ 0 を返す。
#[allow(clippy::too_many_arguments)]
pub fn setup_model(
    first: bool,
    model: &mut Option<usize>,
    anim: &mut Option<usize>,
    self_token: usize,
    names: [usize; 5],
    path_parts: (String, String),
    suffixes: [String; 11],
    mut flag_get: impl FnMut() -> bool,
    mut flag_set: impl FnMut(bool),
    mut scene_reset: impl FnMut(),
    mut scene_set_time: impl FnMut(f32),
    mut attach_debug: impl FnMut(usize),
    mut base_node: impl FnMut(bool) -> Option<usize>,
    mut node_object: impl FnMut(usize) -> usize,
    mut node_detach: impl FnMut(usize),
    mut clone_node: impl FnMut(usize) -> Option<usize>,
    mut as_node: impl FnMut(Option<usize>) -> Option<usize>,
    mut register_node: impl FnMut(usize),
    mut node_attach: impl FnMut(usize),
    mut set_model: impl FnMut(Option<usize>),
    mut model_update_a: impl FnMut(usize),
    mut global_call: impl FnMut(usize),
    mut model_call_a: impl FnMut(usize, usize),
    mut model_update_b: impl FnMut(usize),
    mut scale_call: impl FnMut(usize, f32),
    mut clear_ref_call: impl FnMut(usize),
    mut set_translate: impl FnMut(usize),
    mut ref_attach: impl FnMut(usize, usize),
    mut set_rotate: impl FnMut(usize),
    mut create_fade: impl FnMut() -> usize,
    mut find_named: impl FnMut(usize, usize) -> Option<NamedNode>,
    mut attach_child: impl FnMut(usize, usize),
    mut set_flag_node: impl FnMut(usize),
    mut child_count: impl FnMut(usize) -> u32,
    mut remove_child: impl FnMut(usize, u32),
    mut finish_setup: impl FnMut(usize),
    mut create_anim: impl FnMut() -> usize,
    mut object_reference: impl FnMut() -> usize,
    mut build_path: impl FnMut(&str, &str) -> String,
    mut find_last_sep: impl FnMut(&str) -> Option<usize>,
    mut replace_suffix: impl FnMut(&mut String, usize, &str),
    mut format_path: impl FnMut(&str, &str, &str) -> String,
    mut file_exists: impl FnMut(&str) -> bool,
    mut alloc_buffer: impl FnMut() -> String,
    mut anim_setup: impl FnMut(usize, usize, usize),
    mut load_list: impl FnMut(&str) -> Option<usize>,
    mut list_append: impl FnMut(usize, String),
    mut extra_data: impl FnMut() -> Option<usize>,
    mut model_update_c: impl FnMut(usize),
    mut anim_source: impl FnMut() -> Option<usize>,
    mut anim_source_call: impl FnMut(usize),
    mut set_culled_named: impl FnMut(usize),
    mut delete_anim: impl FnMut(usize),
    mut set_flag_named: impl FnMut(usize),
    mut get_extra: impl FnMut() -> Option<usize>,
    mut delete_extra: impl FnMut(usize),
    mut clear_extra: impl FnMut(),
) -> Option<usize> {
    if first && model.is_none() {
        let saved = flag_get();
        flag_set(true);
        scene_reset();
        scene_set_time(0.0);
        let self_node = base_node(false).unwrap_or(0);
        attach_debug(self_node);
        attach_debug(base_node(false).unwrap_or(0));
        let node = base_node(false).unwrap_or(0);
        let obj = node_object(node);
        node_detach(node);
        let cloned = clone_node(node);
        let cloned_node = as_node(cloned);
        if let Some(cn) = cloned_node {
            register_node(cn);
        }
        node_attach(node);
        let model_node = as_node(cloned);
        set_model(model_node);
        *model = model_node;
        if let Some(m) = *model {
            model_update_a(m);
        }
        if let Some(m) = *model {
            global_call(m);
            model_call_a(m, self_token);
            model_update_b(m);
        }
        if let Some(m) = *model {
            scale_call(m, 1.0);
            clear_ref_call(m);
            set_translate(m);
        }
        if let Some(m) = *model {
            ref_attach(self_token, m);
            set_rotate(m);
        }
        let fade = create_fade();
        if let Some(m) = *model {
            if let Some(found) = find_named(m, names[0]) {
                attach_child(found.token, fade);
            }
            if let Some(found) = find_named(m, names[1]) {
                attach_child(found.token, fade);
                set_flag_node(found.token);
            }
        }
        if let Some(m) = *model {
            if let Some(found) = find_named(m, names[2]) {
                if found.is_node {
                    let count = child_count(found.token);
                    for i in 0..count {
                        remove_child(found.token, i);
                    }
                }
            }
            if let Some(found) = find_named(m, names[3]) {
                if found.is_node {
                    let count = child_count(found.token);
                    for i in 0..count {
                        remove_child(found.token, i);
                    }
                }
            }
            finish_setup(m);
        }
        *anim = Some(create_anim());
        let _reference = object_reference();
        let mut main_path = build_path(&path_parts.0, &path_parts.1);
        let sep = match find_last_sep(&main_path) {
            None => return None,
            Some(s) => s,
        };
        replace_suffix(&mut main_path, sep, &path_parts.1);
        let list_path = format_path("", "", &main_path);
        let list = load_list(&list_path);
        main_path.truncate(sep);
        if let Some(list_token) = list {
            for i in 1..0xc {
                let candidate = format_path(&suffixes[(i - 1) as usize], "", &main_path);
                if file_exists(&candidate) {
                    let mut entry = alloc_buffer();
                    let base = entry.clone();
                    if let Some(s2) = find_last_sep(&base) {
                        let mut tail = base[s2 + 1..].to_string();
                        tail = format_path(&suffixes[(i - 1) as usize], "", &tail);
                        entry.truncate(s2 + 1);
                        entry.push_str(&tail);
                    }
                    list_append(list_token, entry);
                }
                let candidate2 = format_path(&suffixes[(i - 1) as usize], "", &main_path);
                if file_exists(&candidate2) {
                    let mut entry = alloc_buffer();
                    let base = entry.clone();
                    if let Some(s2) = find_last_sep(&base) {
                        let mut tail = base[s2 + 1..].to_string();
                        tail = format_path(&suffixes[(i - 1) as usize], "", &tail);
                        entry.truncate(s2 + 1);
                        entry.push_str(&tail);
                    }
                    list_append(list_token, entry);
                }
            }
            if let Some(a) = *anim {
                anim_setup(a, list_token, self_token);
            }
        }
        let _ = extra_data();
        if let Some(m) = *model {
            model_update_c(m);
        }
        if let Some(src) = anim_source() {
            anim_source_call(src);
        }
        flag_set(saved);
        if let Some(m) = *model {
            if let Some(found) = find_named(m, names[4]) {
                set_culled_named(found.token);
            }
        }
    } else if !first && model.is_some() {
        if let Some(a) = *anim {
            delete_anim(a);
        }
        *anim = None;
        if let Some(m) = *model {
            if let Some(found) = find_named(m, names[0]) {
                set_flag_named(found.token);
            }
            if let Some(found) = find_named(m, names[1]) {
                set_flag_named(found.token);
            }
        }
        *model = None;
        if let Some(extra) = get_extra() {
            delete_extra(extra);
            clear_extra();
        }
    }
    *model
}

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder() {
        assert!(true);
    }
}
