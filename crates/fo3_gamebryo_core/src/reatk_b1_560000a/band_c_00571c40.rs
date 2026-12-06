// 0x00571c40: modifier object construction.
pub struct ModifierInit {
    pub start_value: f32,
    pub array_length: i32,
}
pub fn init_modifier(actor_stat_value: Option<f32>) -> ModifierInit {
    ModifierInit { start_value: actor_stat_value.unwrap_or(0.0), array_length: 0 }
}
