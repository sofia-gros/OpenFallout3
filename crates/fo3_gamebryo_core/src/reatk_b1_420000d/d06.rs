//! d06: 参照配置の下書き。
//! 根拠: 原典本体 0x0043def0 の計算トレース。

/// フォームモデル。
#[derive(Clone, Copy)]
pub struct FormModel {
    pub id: u32,
    pub ty: u8,
}

/// セルモデル。
#[derive(Clone, Copy)]
pub struct CellModel {
    pub id: u32,
    /// フラグ。ビット 0 が内部セル。
    pub flags: u32,
}

/// 参照モデル。
#[derive(Clone, Default)]
pub struct RefModel {
    pub id: u32,
    pub form_id: u32,
    /// 配置済み読み取りの結果。
    pub was_set_initial: bool,
    pub has_parent: bool,
    pub base_form: Option<u32>,
    pub is_actor_type: bool,
    pub placed_flag: bool,
    pub has_node_flag: bool,
    pub base_check: bool,
    pub marker_check: bool,
    pub node: Option<u32>,
}

/// アクター情報モデル。
pub struct ActorInfo {
    pub v164: bool,
}

/// 0x0043def0 のシーム。
pub struct PlaceSeams {
    /// 参照生成シーム（タグは種別: "a" / "b" / "default"）。
    pub create_ref: Box<dyn FnMut(&str) -> RefModel>,
    /// 種別 0x51 の特殊配置シーム。
    pub special_a: Box<dyn FnMut(u32) -> u32>,
    /// 種別 0x33 の特殊配置シーム。
    pub special_b: Box<dyn FnMut(u32) -> u32>,
    /// 特殊フォーム id シーム。
    pub special_form_id: u32,
    /// ノード生成対象フォーム（7 件の大域フォーム）判定シーム。
    pub is_node_form: Box<dyn FnMut(u32) -> bool>,
    /// 光源キャストシーム。フラグ列を返す。
    pub light_flags: Box<dyn FnMut(u32) -> Option<u32>>,
    /// ワールドのセル引きシーム (ワールド, x, y)。
    pub world_cell: Box<dyn FnMut(u32, i32, i32) -> Option<u32>>,
    /// バッファ保持判定シーム。
    pub buffers_contains: Box<dyn FnMut(u32) -> bool>,
    /// 追加処理判定シーム。
    pub extra_check: Box<dyn FnMut(u32) -> bool>,
    /// 追加フラグ判定シーム。
    pub extra_has_flag: Box<dyn FnMut(u32) -> bool>,
    /// アクターキャストシーム。
    pub actor_cast: Box<dyn FnMut(u32) -> Option<ActorInfo>>,
}

/// 0x0043def0: フォームから参照を生成／再配置してセルへ配置する。
#[allow(clippy::too_many_arguments)]
pub fn place_reference(
    events: &mut Vec<String>,
    seams: &mut PlaceSeams,
    form: Option<FormModel>,
    pos: (f32, f32, f32),
    _angle: (f32, f32, f32),
    cell: Option<CellModel>,
    world: Option<u32>,
    provided: Option<&mut RefModel>,
    extra: i32,
    extra2: i32,
) -> u32 {
    let mut was_set = false;
    let mut result: u32 = 0;
    let mut work: Option<RefModel> = None;
    let mut cell = cell;
    let mut world = world;
    if let Some(c) = cell {
        if c.flags & 1 == 0 {
            cell = None;
        } else {
            world = None;
        }
    }
    let provided_flag = provided.is_some();
    'body: {
        let form = match form {
            Some(f) => f,
            None => break 'body,
        };
        if cell.is_none() && world.is_none() {
            break 'body;
        }
        if let Some(p) = provided {
            let mut m = p.clone();
            was_set = m.was_set_initial;
            events.push("set_enabled:false".to_string());
            if m.has_parent {
                events.push("parent_detach".to_string());
            }
            if m.base_form.is_none() {
                events.push("set_base".to_string());
                m.base_form = Some(form.id);
            }
            if m.placed_flag {
                was_set = true;
            }
            result = m.id;
            work = Some(m);
        } else {
            let mut m = match form.ty {
                0x2a => (seams.create_ref)("a"),
                0x2b => (seams.create_ref)("b"),
                0x51 => return (seams.special_a)(form.id),
                0x33 => return (seams.special_b)(form.id),
                _ => (seams.create_ref)("default"),
            };
            result = m.id;
            if form.id == seams.special_form_id && extra2 != 0 {
                events.push(format!("extra_list_a:{extra2}"));
            }
            events.push("set_base".to_string());
            m.base_form = Some(form.id);
            if extra != 0 {
                events.push(format!("extra_value:{extra}"));
            }
            if m.is_actor_type {
                events.push("set_flag_true".to_string());
            }
            was_set = m.placed_flag;
            if let Some(flags) = (seams.light_flags)(form.id) {
                events.push(format!("set_light_bit:{}", (flags >> 5) & 1));
            }
            work = Some(m);
        }
        let m = work.as_ref().unwrap().clone();
        if m.has_node_flag && m.base_check {
            events.push("base_attach".to_string());
        }
        if m.form_id >= 0xff00_0000 {
            events.push("v18:0".to_string());
        }
        if m.marker_check {
            events.push("set_marker:true".to_string());
        }
        events.push("set_pos".to_string());
        events.push("set_angle".to_string());
        let target: Option<u32> = if let Some(w) = world {
            let x = pos.0 as i32 >> 12;
            let y = pos.1 as i32 >> 12;
            (seams.world_cell)(w, x, y)
        } else {
            cell.map(|c| c.id)
        };
        match target {
            None => {
                events.push("v115:0:true".to_string());
                events.push("set_enabled:true".to_string());
                if let Some(w) = world {
                    events.push(format!("world_add:{w}"));
                }
                break 'body;
            }
            Some(t) => {
                if (seams.buffers_contains)(t) {
                    if (seams.is_node_form)(form.id) {
                        events.push("v115_new_node".to_string());
                    }
                    events.push(format!("set_target:{t}"));
                    if (seams.extra_check)(result) {
                        events.push("x_step1".to_string());
                        events.push("x_step2".to_string());
                        events.push("x_step3".to_string());
                        if (seams.extra_has_flag)(result) {
                            events.push("extra_clear".to_string());
                        }
                    }
                    events.push("set_target:0".to_string());
                }
                events.push("set_flag69:true".to_string());
                events.push(format!("cell_add:{t}"));
                events.push(format!("set_enabled:{was_set}"));
                if let Some(node) = m.node {
                    let _ = node;
                    events.push("node_sync".to_string());
                    events.push("node_flag".to_string());
                    events.push("scene_add".to_string());
                    events.push("node_update_a".to_string());
                    events.push("node_update_b".to_string());
                }
            }
        }
    }
    if let Some(actor) = (seams.actor_cast)(result) {
        if !actor.v164 {
            events.push("actor_v279".to_string());
        }
        if !provided_flag {
            events.push("actor_clear_flag".to_string());
        }
    }
    result
}

#[cfg(test)]
#[path = "d06_tests.rs"]
mod tests;
