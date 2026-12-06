// ---------- 0x005b4590 ----------
// FIN adjustment (disclosed in STATUS): Point3 is defined in the
// 005bd410 segment (fo3_navigation); fo3_gamebryo_core cannot depend
// on fo3_navigation (dependency runs the other way), so this segment
// carries a local definition with identical fields/derives.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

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
