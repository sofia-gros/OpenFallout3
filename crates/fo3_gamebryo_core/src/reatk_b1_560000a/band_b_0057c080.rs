// 0x0057c080: register weather sounds into the sky sound list.
pub struct WeatherSoundItem {
    pub sound_id: u32,
    pub kind: u32,
}
pub struct SkySoundEntry {
    pub sound_id: u32,
    pub weather_key: usize,
    pub kind: u32,
}
pub fn register_weather_sounds(
    weather_key: usize,
    items: &[WeatherSoundItem],
    override_flag: bool,
    list: &mut Vec<SkySoundEntry>,
    thunder_counter: &mut i32,
    acquire: &mut dyn FnMut(u32, u32),
    release: &mut dyn FnMut(u32),
) {
    for item in items {
        let mut handle: Option<u32> = None;
        if override_flag || item.kind != 1 {
            let mut flags = 0x21u32;
            if item.kind != 3 {
                flags |= 0x10;
            }
            acquire(item.sound_id, flags);
            handle = Some(item.sound_id);
        }
        let found = list.iter().any(|e| {
            e.sound_id == item.sound_id && e.weather_key == weather_key && e.kind == item.kind
        });
        if !found {
            list.insert(0, SkySoundEntry { sound_id: item.sound_id, weather_key, kind: item.kind });
            if item.kind == 3 {
                *thunder_counter += 1;
            }
        } else if let Some(h) = handle {
            release(h);
        }
    }
}
