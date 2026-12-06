// ---------- 0x005b4590 ----------
pub struct SoundSettings {
    pub first: Option<u32>,
    pub second: Option<u32>,
}

pub fn play_effect_sounds(
    scene_present: bool,
    world: Point3,
    settings: Option<&SoundSettings>,
    events: &mut Vec<String>,
) {
    events.push("base".into());
    if !scene_present {
        return;
    }
    let settings = match settings {
        None => return,
        Some(s) => s,
    };
    for slot in [settings.first, settings.second] {
        if let Some(id) = slot {
            events.push(format!("create:{id}:258")); // 0x102
            events.push(format!("pos:{}:{}:{}", world.x, world.y, world.z));
            events.push("attach_scene".into());
            events.push("set_flag:false".into());
        }
    }
}
