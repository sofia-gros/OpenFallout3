// 0x0057e9d0: scoped texture load.
pub fn scoped_texture_load(events: &mut Vec<String>) {
    events.push("guard_enter".into());
    events.push("load_texture:1:1:0".into());
}
