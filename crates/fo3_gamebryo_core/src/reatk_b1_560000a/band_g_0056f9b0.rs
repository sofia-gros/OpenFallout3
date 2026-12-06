// 0x0056f9b0: process matching actors of a scene.
pub struct ActorFilter {
    pub active: bool,
    pub flag: bool,
    pub actor_type: u32,
    pub owner_matches: bool,
    pub state: u32,
}
pub fn process_scene_actors(
    input_present: bool,
    scene_flags: Option<u32>,
    actors: &[ActorFilter],
    process: &mut dyn FnMut(usize),
) {
    if !input_present {
        return;
    }
    let flags = match scene_flags {
        None => return,
        Some(f) => f,
    };
    if flags & 0x100 == 0 {
        return;
    }
    for (i, a) in actors.iter().enumerate() {
        if a.active && a.flag && a.actor_type == 61 && a.owner_matches && a.state == 4 {
            process(i);
        }
    }
}
