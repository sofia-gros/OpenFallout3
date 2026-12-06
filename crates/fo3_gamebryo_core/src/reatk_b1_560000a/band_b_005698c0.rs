// 0x005698c0: build scene objects for items.
pub struct BuiltRecord {
    pub scale: f32,
    pub factor: f32,
    pub input: u32,
    pub orientation: [f32; 4],
    pub context_flags: (u32, u32),
    pub context_tag: u32,
}
pub fn build_items(
    guard: u32,
    items: Option<&[Option<u32>]>,
    factor: f32,
    appended: &mut Vec<BuiltRecord>,
) -> bool {
    if guard != 0 {
        return false;
    }
    if let Some(items) = items {
        for item in items {
            let input = match item {
                None => continue,
                Some(v) => *v,
            };
            appended.push(BuiltRecord {
                scale: -1.0,
                factor,
                input,
                orientation: [18.288221, 0.14287673, 18.288221, 0.0],
                context_flags: (0x10011, 0x10011),
                context_tag: 7,
            });
        }
    }
    true
}
