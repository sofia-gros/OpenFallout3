//! g1a: 00554dc0 (NPC derived stats, numeric), 0054e030 (creature
//! InitItem), 0055f0f0 (race InitItem). See MAPPING.md.
use crate::common::*;

// ---------------- 00554dc0 ----------------

pub struct CalcIn {
    pub extra: bool,
    pub race_present: bool,
    pub class_present: bool,
    pub vtable_ok: bool,
    pub is_player_form: bool,
    pub special_class_match: bool,
    pub class_form_id: u32,
    pub special_avs: [i32; 7],
    pub class_bytes: [u8; 7],
    pub skill_avs: [i32; 14],
    pub excluded: [bool; 64],
    pub skill_attr: [(i32, f32); 14],
    pub scaled: [f32; 14],
    pub luck_byte: u8,
    pub stat_byte9: u8,
    pub multiplier: i32,
    pub level_source: u16,
    pub bonus_factor: f32,
    pub class_bonus: f32,
    pub class_slots: [i32; 4],
    pub ai_flag: bool,
    pub class_unk14: u32,
}

pub struct CalcOut {
    pub special: Vec<(i32, i32)>,
    pub skills: [u8; 14],
    pub trace: Trace,
}

pub fn npc_calc(inp: &CalcIn) -> CalcOut {
    let mut out = CalcOut { special: Vec::new(), skills: [0; 14], trace: Vec::new() };
    if !inp.race_present {
        return out;
    }
    if !inp.class_present {
        return out;
    }
    let special = inp.is_player_form;
    let mut use_class = true;
    if special && inp.special_class_match {
        use_class = false;
    }
    let _ = inp.class_form_id;
    if !inp.vtable_ok {
        return out;
    }
    let mut value: f32 = 0.0;
    for i in 0..7usize {
        let av = inp.special_avs[i];
        if use_class {
            value = inp.class_bytes[i] as f32;
        }
        if value > 10.0 {
            value = 10.0;
        }
        out.special.push((av, float_to_int(value)));
        ev(&mut out.trace, format!("special:{}:{}", av, float_to_int(value)));
    }
    let _luck = inp.luck_byte;
    let mut remaining: i32 = 3 + inp.extra as i32;
    let points = ((inp.level_source as i32 - 1) * inp.multiplier) as f32 / remaining as f32;
    let rounded = floor_via_trunc(points);
    remaining -= 1;
    let bonus = rounded * inp.bonus_factor;
    let mut carry: f32 = 0.0;
    for i in 0..14usize {
        let av = inp.skill_avs[i];
        if av >= 0 && (av as usize) < 64 && inp.excluded[av as usize] {
            continue;
        }
        if (av.wrapping_sub(32) as u32) > 13 {
            continue;
        }
        let (_attribute, _raw) = inp.skill_attr[i];
        let mut v = inp.scaled[i];
        if use_class
            && inp.class_present
            && inp.class_slots.contains(&av)
        {
            v = carry + bonus + inp.class_bonus + v;
            carry = 0.0;
            if v > 100.0 {
                carry = v - 100.0;
                if remaining != 0 {
                    carry /= remaining as f32;
                }
            }
            remaining -= 1;
        }
        if v > 100.0 {
            v = 100.0;
        }
        out.skills[i] = float_to_int(v) as u8;
    }
    if inp.class_present {
        // Canon: the AI call happens ONLY when the class v30() flag holds;
        // class present + flag false -> NO call at all. (The (0,0) call is
        // canon's class-absent arm, unreachable here after the early return.)
        if inp.ai_flag {
            ev(&mut out.trace, format!("ai:{}", inp.class_unk14));
        }
    } else {
        ev(&mut out.trace, "ai:0,0".into());
    }
    ev(&mut out.trace, "dirty:524".into());
    out
}

// ---------------- shared link resolution ----------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Link {
    Absent,
    Missing { id: u32 },
    Found { id: u32, self_ref: bool, sound_count: u32 },
}

impl Default for Link {
    fn default() -> Self {
        Link::Absent
    }
}

// ---------------- 0054e030 ----------------

#[derive(Default)]
pub struct CreatureInitIn {
    pub flags: u32,
    pub m34: u32,
    pub sound: Link,
    pub combat_style: Link,
    pub body_part: Link,
    pub impact: Link,
    pub list_form: Link,
    pub collection_count: i32,
}

pub struct CreatureInitState {
    pub m34: u32,
    pub sound_creature: u32,
    pub combat_style: u32,
}

pub fn creature_init(inp: &CreatureInitIn) -> (Trace, CreatureInitState) {
    let mut t = Vec::new();
    let mut st = CreatureInitState { m34: inp.m34, sound_creature: 0, combat_style: 0 };
    if (inp.flags >> 3) & 1 == 1 {
        return (t, st);
    }
    for name in ["f4", "64", "7c", "70", "90", "30", "104"] {
        ev(&mut t, format!("init:{}", name));
    }
    if st.m34 & 1 == 1 {
        st.m34 &= 0xff7b_ff8f;
    }
    if (st.m34 >> 8) & 1 == 0 {
        match inp.sound {
            Link::Missing { id } => {
                ev(&mut t, format!("warn:sound-missing:{}", id));
            }
            Link::Found { id, self_ref, sound_count } => {
                st.sound_creature = id;
                if self_ref || sound_count != 0 {
                    ev(&mut t, format!("warn:sound-invalid:{}", id));
                    st.sound_creature = 0;
                }
            }
            Link::Absent => {}
        }
    }
    match inp.combat_style {
        Link::Missing { id } => ev(&mut t, format!("warn:style-missing:{}", id)),
        Link::Found { id, .. } => st.combat_style = id,
        Link::Absent => {}
    }
    if st.combat_style == 0 {
        ev(&mut t, "style:default".into());
        st.combat_style = u32::MAX;
    }
    match inp.body_part {
        Link::Missing { id } => ev(&mut t, format!("warn:bodypart-missing:{}", id)),
        Link::Found { .. } => ev(&mut t, "resolve:bodypart".into()),
        Link::Absent => {}
    }
    match inp.impact {
        Link::Missing { id } => ev(&mut t, format!("warn:impact-missing:{}", id)),
        Link::Found { .. } => ev(&mut t, "resolve:impact".into()),
        Link::Absent => {}
    }
    match inp.list_form {
        Link::Missing { id } => ev(&mut t, format!("warn:list-missing:{}", id)),
        Link::Found { .. } => ev(&mut t, "resolve:list".into()),
        Link::Absent => {}
    }
    if inp.collection_count <= 0 {
        ev(&mut t, "sounds:default:1".into());
    }
    ev(&mut t, "mark:1".into());
    (t, st)
}

// ---------------- 0055f0f0 ----------------

#[derive(Default, Clone)]
pub struct RaceInitIn {
    pub initialised: bool,
    pub male_voice: Option<Option<u32>>,
    pub female_voice: Option<Option<u32>>,
    pub male_hair: Option<Option<u32>>,
    pub female_hair: Option<Option<u32>>,
    pub older: Option<Option<u32>>,
    pub younger: Option<Option<u32>>,
}

#[derive(Default)]
pub struct RaceInitState {
    pub younger: u32,
}

pub fn race_init(inp: &RaceInitIn) -> (Trace, RaceInitState) {
    let mut t = Vec::new();
    let mut st = RaceInitState::default();
    if inp.initialised {
        return (t, st);
    }
    let slots: [(&str, &Option<Option<u32>>); 6] = [
        ("male-voice", &inp.male_voice),
        ("female-voice", &inp.female_voice),
        ("male-hair", &inp.male_hair),
        ("female-hair", &inp.female_hair),
        ("older", &inp.older),
        ("younger", &inp.younger),
    ];
    for (name, slot) in slots {
        if let Some(found) = slot {
            match found {
                Some(id) => {
                    ev(&mut t, format!("resolve:{}:{}", name, id));
                    if name == "younger" {
                        st.younger = *id;
                    }
                }
                None => ev(&mut t, format!("warn:{}", name)),
            }
        }
    }
    ev(&mut t, "init:spells".into());
    ev(&mut t, "init:reactions".into());
    ev(&mut t, "mark:1".into());
    (t, st)
}
