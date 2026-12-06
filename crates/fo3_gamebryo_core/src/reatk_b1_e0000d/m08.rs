//! Group 8: animation list selection (0x004f76d0).

#[derive(Default)]
pub struct AnimState {
    pub base_type: u8,
    pub base_form_id: u32,
    pub process_present: bool,
    pub special0: bool,
    pub level28: u32,
    pub process_item_present: bool,
    pub weapon_ctx: i32,
    pub pred_6f7110: bool,
    pub special1: bool,
    pub model_path: String,
    pub weapon_name: Option<String>,
    pub npc_model_path: String,
    pub is_child: bool,
    pub npc_female_pred: bool,
    pub load_list_result: Option<i32>,
    pub anim_list_result: Option<i32>,
}

fn replace_tail(path: &str, suffix: &str) -> String {
    match path.rfind('\\') {
        Some(i) => format!("{}{}", &path[..i], suffix),
        None => format!("{}{}", path, suffix),
    }
}

fn holster_loads(path: &str, name: &str, list: Option<i32>, log: &mut Vec<String>) -> String {
    let p1 = replace_tail(path, &format!("\\{}Holster.KF", name));
    log.push(format!("load_anim:{}:cb:{}", p1, list.unwrap_or(0)));
    let p2 = replace_tail(path, &format!("\\PA{}Holster.KF", name));
    log.push(format!("load_anim:{}:cb:{}", p2, list.unwrap_or(0)));
    p2
}

/// 0x004f76d0: select the animation list by base type. Type 43 uses the
/// process/weapon context seam for a direct list load, or (special
/// actors) builds Data\Meshes paths and loads MTIdle, weapon holster
/// variants and Death files. Type 42 has the player special case
/// (form id != 7) with fixed male paths, otherwise loads the NPC model
/// list and registers the gender/child locomotion directory.
pub fn select_animation(s: &mut AnimState, context: i32, log: &mut Vec<String>) -> Option<i32> {
    match s.base_type {
        43 => {
            let anim_ctx: i32 = if s.process_present && !s.special0 && s.level28 <= 1 {
                if s.process_item_present {
                    s.weapon_ctx
                } else if s.pred_6f7110 {
                    1
                } else {
                    context
                }
            } else {
                context
            };
            if !s.special1 {
                log.push(format!("load_list:{}:1:1:{}", s.model_path, anim_ctx));
                return s.load_list_result;
            }
            let path = format!("Data\\Meshes\\{}", s.model_path);
            let idle = replace_tail(&path, "\\MTIdle.KF");
            log.push(format!("load_anim:{}:{}:0", idle, s.model_path));
            let list = s.anim_list_result;
            let mut cur = idle;
            if let Some(name) = &s.weapon_name {
                if !name.is_empty() {
                    cur = holster_loads(&cur, name, list, log);
                }
            }
            let death = replace_tail(&cur, "\\Death.KF");
            log.push(format!("load_anim:{}:{}:{}", death, s.model_path, list.unwrap_or(0)));
            list
        }
        42 => {
            if s.base_form_id != 7 && s.special1 {
                let list = s.anim_list_result;
                log.push("load_anim:Data\\Meshes\\Characters\\_Male\\Locomotion\\MTIdle.kf:Characters\\_Male\\Locomotion\\MTIdle.kf:0".to_string());
                let mut cur = "Data\\Meshes\\Characters\\_Male\\MTIdle.kf".to_string();
                if let Some(name) = &s.weapon_name {
                    if !name.is_empty() {
                        cur = holster_loads(&cur, name, list, log);
                    }
                }
                let death = replace_tail(&cur, "\\Death.KF");
                log.push(format!("load_anim:{}:{}:{}", death, s.model_path, list.unwrap_or(0)));
                return list;
            }
            log.push(format!("load_list:{}:1:1:{}", s.npc_model_path, context));
            let suffix = if s.is_child {
                "\\Locomotion\\Child\\IdleAnims"
            } else if s.npc_female_pred {
                "\\Locomotion\\Female\\IdleAnims"
            } else {
                "\\Locomotion\\Male\\IdleAnims"
            };
            let reg = replace_tail(&s.npc_model_path, suffix);
            log.push(format!("register:{}", reg));
            s.load_list_result
        }
        _ => None,
    }
}
