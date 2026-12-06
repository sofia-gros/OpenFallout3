//! アイテムカード記入・ツリー形状構築 (原典アドレスは証拠コメント)。

// 0x0061bd10: アイテムカードの各欄を種別ごとに記入する。
#[derive(Default, Clone, Debug)]
pub struct CardSeams {
    pub health: i32, pub armor_rating: u16, pub max_hp_calls: u32,
}
pub struct CardEntry {
    pub kind: u8, pub armor_rating: u16,
    pub health1: f32, pub health0: f32, pub max_hp: u32,
    pub damage: f32, pub has_ammo: bool, pub ammo_short: String, pub ammo_full: String,
    pub clip_rounds: u32, pub total_ammo: u32,
    pub equipped_same_extra: bool, pub clip_count: Option<i32>,
    pub effect_kind: i32, // 0 none, 1 enchant(0x1d handled by kind), 2 alchemy, 3 base24 with flags
    pub effect_flags: u32, pub effect_text: String, pub has_effect_list: bool,
    pub weight: f32, pub value: f32,
}
pub struct CardTile { pub text_sets: Vec<(i32, String)>, pub float_sets: Vec<(i32, f32)> }
pub struct Card {
    pub tiles: Vec<CardTile>, pub trait_fb0: f32,
    pub ratio_threshold: f64, pub language: String,
    pub max_hp_calls: u32,
}
pub struct FillSeams {
    pub armor_scale: Box<dyn FnMut(u16, f32) -> f32>,
    pub armor_round: Box<dyn FnMut(f32) -> f32>,
    pub damage_round: Box<dyn FnMut(f32, f32) -> f32>,
    pub clamp_unit: Box<dyn FnMut(f32, f32) -> f32>,
}
pub fn fill_card_0061bd10(entry: Option<&mut CardEntry>, card: Option<&mut Card>, seams: &mut FillSeams, events: &mut Vec<String>) {
    events.push("intern_title".into());
    events.push("intern_value".into());
    let (entry, card) = match (entry, card) { (Some(e), Some(c)) => (e, c), _ => return };
    let mut flags: u32;
    match entry.kind {
        0x18 | 0x1a => {
            let cond = entry.health1 / 100.0;
            let ar = entry.armor_rating as f32 / 100.0;
            let dr = (seams.armor_round)((seams.armor_scale)(ar as u16, cond)) as i32;
            card.tiles[0].text_sets.push((1, format!("{}", dr)));
            card.max_hp_calls += 1;
            let mut max_hp = entry.max_hp;
            if max_hp != 0 { card.max_hp_calls += 1; } else { max_hp = 1; }
            let ratio = entry.health0 / max_hp as f32;
            let v = if (ratio as f64) > card.ratio_threshold { 1.0 } else { ratio };
            card.tiles[4].float_sets.push((0x1009, v));
            flags = 0x1d;
        }
        0x28 => {
            let cond = entry.health1 / 100.0;
            let dam = if cond <= 0.0 { 0.0 } else { entry.damage };
            let rounded = (seams.damage_round)(dam, 1.0) as i32;
            card.tiles[1].text_sets.push((1, format!("{}", rounded)));
            card.tiles[4].float_sets.push((0x1009, (seams.clamp_unit)(cond, 1.0)));
            if entry.has_ammo {
                let mut total = entry.total_ammo as i32;
                let name = if entry.ammo_short.is_empty() { entry.ammo_full.clone() } else { entry.ammo_short.clone() };
                let in_clip = if entry.equipped_same_extra {
                    entry.clip_count.unwrap_or(0)
                } else { std::cmp::min(entry.clip_rounds, entry.total_ammo) as i32 };
                total -= in_clip;
                card.tiles[5].text_sets.push((0, format!("{} {} {}", name, in_clip, total)));
            } else {
                card.tiles[5].text_sets.push((0, "none".into()));
            }
            flags = 0x3e;
        }
        _ => { flags = 0xc; }
    }
    let eff_text: Option<String> = if entry.kind == 0x1d || entry.kind == 0x2f {
        if entry.has_effect_list { Some(entry.effect_text.clone()) } else { None }
    } else if entry.effect_kind == 3 && entry.effect_flags & 4 == 0 && entry.has_effect_list {
        Some(entry.effect_text.clone())
    } else { None };
    if let Some(t) = eff_text {
        if !t.is_empty() {
            card.tiles[6].text_sets.push((1, t));
            flags |= 0x40;
        } else { flags &= !0x40; }
    } else { flags &= !0x40; }
    let wg = entry.weight;
    let buf = if wg > 0.0 { format!("{}", wg) } else { "none".to_string() };
    card.tiles[3].text_sets.push((1, buf));
    let val = entry.value;
    let buf = if val > 0.0 { format!("{}", val) } else { "none".to_string() };
    card.tiles[2].text_sets.push((1, buf));
    if card.language != "ENGLISH" {
        for (i, s) in [(0usize, "L0"), (1, "L1"), (2, "L2"), (3, "L3"), (4, "L4"), (6, "L6")] {
            card.tiles[i].text_sets.push((0, s.into()));
        }
    }
    for i in 0..7 {
        let on = (flags >> i) & 1 != 0;
        card.tiles[i].float_sets.push((0xfa3, if on { 1.0 } else { 0.0 }));
    }
    let mut y = card.trait_fb0 * 0.5;
    if flags & 0x30 != 0 { y += y; }
    card.tiles[6].float_sets.push((0xfa2, y));
}
