//! バッチ45: VA 0076f560（キャラクターモデルの構築）。

/// VA 0076f560 の状態。
#[derive(Default)]
pub struct ModelSetupState {
    pub first_person: Option<usize>,
    pub found_a: Option<usize>,
    pub found_b: Option<usize>,
    pub found_c: Option<usize>,
    pub camera_height: f32,
    pub biped: Option<usize>,
    pub animation: Option<usize>,
    pub loading_model: bool,
    pub refresh: bool,
}

/// VA 0076f560: キャラクターモデルの構築。装備変更を片付け、一人称モデルを
/// 読み込み、性別と年齢に応じたアニメーション経路を組み立て、三人称モデルを
/// 取り付けて返す。
#[allow(clippy::too_many_arguments)]
pub fn setup_character_model(
    state: &mut ModelSetupState,
    arg: bool,
    self_token: usize,
    model_path: String,
    mut is_loading: impl FnMut() -> bool,
    mut global_busy: impl FnMut() -> bool,
    mut get_changes: impl FnMut() -> Option<usize>,
    mut change_item: impl FnMut(usize, i32) -> Option<usize>,
    mut delete_item: impl FnMut(usize),
    mut base_apply: impl FnMut(usize),
    mut add_item: impl FnMut(usize) -> Option<usize>,
    mut item_form: impl FnMut(usize) -> usize,
    mut item_extra: impl FnMut(usize) -> i32,
    mut equip_item: impl FnMut(usize, i32, i32),
    mut load_node: impl FnMut(&str) -> usize,
    mut dec_ref: impl FnMut(usize),
    mut inc_ref: impl FnMut(usize),
    mut find_named: impl FnMut(usize, i32) -> Option<usize>,
    mut report_missing: impl FnMut(&str, &str),
    mut node_update: impl FnMut(usize),
    mut node_world_z: impl FnMut(usize) -> f32,
    mut node_set_rotate: impl FnMut(usize),
    mut create_biped: impl FnMut(usize, usize) -> usize,
    mut create_anim_state: impl FnMut() -> usize,
    mut load_third_person: impl FnMut(bool) -> usize,
    mut anim_reset: impl FnMut(),
    mut make_queue: impl FnMut(&str) -> usize,
    mut is_toddler: impl FnMut() -> bool,
    mut sex_value: impl FnMut() -> i32,
    mut register_path: impl FnMut(String, usize),
    mut anim_setup: impl FnMut(usize, usize, usize),
    mut process_reset_state: impl FnMut(),
    mut set_third_person: impl FnMut(usize),
    mut global_found_c: impl FnMut() -> Option<usize>,
    mut self_name: impl FnMut() -> String,
    mut finish_setup: impl FnMut(),
    mut process_update: impl FnMut(),
    mut apply_node: impl FnMut(usize),
    mut finish: impl FnMut(),
    mut get_controller: impl FnMut() -> Option<usize>,
    mut controller_body: impl FnMut(usize) -> Option<usize>,
    mut body_attach: impl FnMut(usize, usize, usize),
    mut controller_group: impl FnMut(usize) -> i32,
    mut post_call: impl FnMut(),
    mut set_toddler: impl FnMut(bool),
) -> usize {
    if !is_loading() && !global_busy() {
        let mut not_found = true;
        let changes = get_changes();
        if let Some(ch) = changes {
            for i in 0..20 {
                if let Some(item) = change_item(ch, i) {
                    not_found = false;
                    delete_item(item);
                    break;
                }
            }
        }
        if not_found {
            base_apply(self_token);
        } else if let Some(ch) = changes {
            match change_item(ch, 6) {
                None => {
                    if let Some(added) = add_item(ch) {
                        let form = item_form(added);
                        let extra = item_extra(added);
                        equip_item(form, 1, extra);
                        delete_item(added);
                    }
                }
                Some(item) => delete_item(item),
            }
        }
    }
    let node = load_node(&model_path);
    if state.first_person != Some(node) {
        if let Some(old) = state.first_person {
            dec_ref(old);
        }
        state.first_person = Some(node);
        inc_ref(node);
    }
    let fp = state.first_person.unwrap();
    state.found_a = find_named(fp, 0);
    state.found_b = find_named(fp, 1);
    state.found_c = find_named(fp, 2);
    if state.found_b.is_none() {
        report_missing("Camera1st", &model_path);
    }
    if state.found_c.is_none() {
        report_missing("Bip", &model_path);
    }
    node_update(node);
    if let Some(b) = state.found_b {
        state.camera_height = node_world_z(b);
    }
    node_set_rotate(node);
    state.biped = Some(create_biped(self_token, node));
    state.animation = Some(create_anim_state());
    let was_loading = state.loading_model;
    state.loading_model = true;
    let third = load_third_person(arg);
    state.loading_model = was_loading;
    anim_reset();
    let queue = make_queue(&model_path);
    let mut path = model_path.clone();
    if let Some(sep) = path.rfind('\\') {
        if is_toddler() {
            let mut p = path.clone();
            p.truncate(sep);
            p.push_str("\\Locomotion\\Toddler\\IdleAnims");
            register_path(p, queue);
        }
        let suffix = if sex_value() == 1 {
            "\\Locomotion\\Female\\IdleAnims"
        } else {
            "\\Locomotion\\Male\\IdleAnims"
        };
        path.truncate(sep);
        path.push_str(suffix);
        register_path(path, queue);
    }
    if let Some(anim) = state.animation {
        anim_setup(anim, queue, node);
    }
    process_reset_state();
    set_third_person(third);
    if global_found_c().is_none() {
        let name = self_name();
        report_missing("Camera3rd", &name);
    }
    finish_setup();
    process_update();
    apply_node(node);
    finish();
    let body = get_controller().and_then(|c| controller_body(c));
    if let Some(b) = body {
        let ctrl = get_controller().unwrap();
        let group = controller_group(ctrl);
        let _ = group;
        body_attach(b, third, ctrl);
    }
    post_call();
    if state.refresh {
        state.refresh = false;
        set_toddler(true);
    }
    third
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_setup_defaults() {
        let s = ModelSetupState::default();
        assert!(s.first_person.is_none());
    }
}
