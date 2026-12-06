// 0x0056c5e0: attach a component to a manager.
pub fn attach_component(
    component_present: bool,
    manager_present: bool,
    color_of: &dyn Fn(u8, u8, u8, u8) -> u32,
    events: &mut Vec<String>,
) {
    if component_present {
        events.push("attach".into());
        if manager_present {
            let color = color_of(0x58, 0xad, 0x56, 0x28);
            events.push(format!("register:{}", color));
        }
    }
}
