// 0x005607c0: copy race data from a source race.
pub struct RaceData {
    pub scalars: [u32; 6],
    pub fa0: f32,
    pub fa4: f32,
    pub floats: [f32; 4],
    pub i70: u32,
    pub bonuses: [(u32, u32); 7],
}
pub fn copy_race(
    src: Option<&RaceData>,
    global_fa4_default: f32,
    dst: &mut RaceData,
    events: &mut Vec<String>,
) {
    let src = match src {
        None => return,
        Some(s) => s,
    };
    events.push("base_copy".into());
    dst.scalars = src.scalars;
    dst.fa0 = if src.fa0 > 0.0 { src.fa0 } else { 5.0 };
    dst.fa4 = if src.fa4 > 0.0 { src.fa4 } else { global_fa4_default };
    dst.floats = src.floats;
    dst.i70 = src.i70;
    dst.bonuses = src.bonuses;
    for sex in 0..2 {
        for i in 0..8 {
            events.push(format!("model:{}:{}", sex, i));
            events.push(format!("texture:{}:{}", sex, i));
        }
    }
    for k in 0..2 {
        for i in 0..3 {
            events.push(format!("texture2:{}:{}", k, i));
        }
        for i in 0..3 {
            events.push(format!("model2:{}:{}", k, i));
        }
        events.push(format!("model3:{}", k));
    }
    events.push("copy_list".into());
}
