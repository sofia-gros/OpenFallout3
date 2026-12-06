// 0x00561530: race object construction (form type assignment + init seam).
pub fn construct_race(events: &mut Vec<String>) -> u32 {
    let form_type = 12u32;
    events.push("init_race".into());
    form_type
}
