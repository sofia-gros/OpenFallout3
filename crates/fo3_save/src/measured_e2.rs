//! Module E2: 006c9510, 006c9f40, 006c4ed0, 006c3dd0, 006c8990.
use crate::Rec;

// ---- 0x006c9510: change-flag name table (pure) ----
fn actor_name(flag: i32, hr: bool) -> Option<&'static str> {
    let pair = match flag {
        0x800 => ("Package Data Extra", "CHANGE_ACTOR_EXTRA_PACKAGE_DATA"),
        0x400 => ("Life State", "CHANGE_ACTOR_LIFESTATE"),
        0x1000 => ("Merchant Container", "CHANGE_ACTOR_EXTRA_MERCHANT_CONTAINER"),
        0x40000 => ("Leveled Actor", "CHANGE_ACTOR_LEVELED_ACTOR"),
        0x20000 => ("Dismembered Limbs", "CHANGE_ACTOR_EXTRA_DISMEMBERED_LIMBS"),
        0x80000 => ("Disp Modifiers", "CHANGE_ACTOR_DISPOSITION_MODIFIERS"),
        0x200000 => ("Damage Modifiers", "CHANGE_ACTOR_DAMAGE_MODIFIERS"),
        0x100000 => ("Temp Modifiers", "CHANGE_ACTOR_TEMP_MODIFIERS"),
        0x400000 => ("Override Modifiers", "CHANGE_ACTOR_OVERRIDE_MODIFIERS"),
        0x800000 => ("Permanent Modifiers", "CHANGE_ACTOR_PERMANENT_MODIFIERS"),
        _ => return None,
    };
    Some(pick(pair, hr))
}
fn pick(pair: (&'static str, &'static str), hr: bool) -> &'static str { if hr { pair.0 } else { pair.1 } }
pub fn change_flag_name(flag: i32, form_type: i32, hr: bool) -> &'static str {
    if flag == 1 { return pick(("Flags", "CHANGE_FORM_FLAGS"), hr); }
    let min_i32 = i32::MIN;
    match form_type {
        58..=64 => {
            match flag {
                0x4 => return pick(("Havok Moved", "CHANGE_REFR_HAVOK_MOVE"), hr),
                0x2 => return pick(("Moved", "CHANGE_REFR_MOVE"), hr),
                f if f == min_i32 => return pick(("Game Only Extra", "CHANGE_REFR_EXTRA_GAME_ONLY"), hr),
                0x8 => return pick(("Cell Changed", "CHANGE_REFR_CELL_CHANGED"), hr),
                0x20 => return pick(("Inventory", "CHANGE_REFR_INVENTORY"), hr),
                0x10 => return pick(("Scale", "CHANGE_REFR_SCALE"), hr),
                0x40 => return pick(("Ownership Extra", "CHANGE_REFR_EXTRA_OWNERSHIP"), hr),
                0x8000000 => return pick(("Leveled Inventory", "CHANGE_REFR_LEVELED_INVENTORY"), hr),
                0x4000000 => return pick(("Activating Children", "CHANGE_REFR_EXTRA_ACTIVATING_CHILDREN"), hr),
                0x10000000 => return pick(("Animation", "CHANGE_REFR_ANIMATION"), hr),
                0x40000000 => return pick(("Created Only Extra", "CHANGE_REFR_EXTRA_CREATED_ONLY"), hr),
                0x20000000 => return pick(("Enc Zone Extra", "CHANGE_REFR_EXTRA_ENCOUNTER_ZONE"), hr),
                _ => {
                    if (59..=60).contains(&form_type) {
                        if let Some(a) = actor_name(flag, hr) { return a; }
                    } else {
                        match flag {
                            0x800 => return pick(("Ammo Extra", "CHANGE_OBJECT_EXTRA_AMMO"), hr),
                            0x400 => return pick(("Item Data Extra", "CHANGE_OBJECT_EXTRA_ITEM_DATA"), hr),
                            0x1000 => return pick(("Lock Extra", "CHANGE_OBJECT_EXTRA_LOCK"), hr),
                            0x800000 => return pick(("Open State", "CHANGE_OBJECT_OPEN_STATE"), hr),
                            0x400000 => return pick(("Open Default State", "CHANGE_OBJECT_OPEN_DEFAULT_STATE"), hr),
                            _ => { if form_type == 28 && flag == 0x20000 { return pick(("Teleport Extra", "CHANGE_DOOR_EXTRA_TELEPORT"), hr); } }
                        }
                    }
                }
            }
        }
        71 => match flag {
            0x2 => return pick(("Quest Flags", "CHANGE_QUEST_FLAGS"), hr),
            f if f == min_i32 => return pick(("Quest Stages", "CHANGE_QUEST_STAGES"), hr),
            0x4 => return pick(("Quest Script Delay", "CHANGE_QUEST_SCRIPT_DELAY"), hr),
            0x40000000 => return pick(("Quest Script", "CHANGE_QUEST_SCRIPT"), hr),
            0x20000000 => return pick(("Quest Objectives", "CHANGE_QUEST_OBJECTIVES"), hr),
            _ => {}
        },
        70 => { if flag == min_i32 { return pick(("Said Once", "CHANGE_TOPIC_SAIDONCE"), hr); } }
        49 => { if flag == min_i32 { return pick(("Note Read", "CHANGE_NOTE_READ"), hr); } }
        57 => match flag {
            0x4 => return pick(("Full name", "CHANGE_CELL_FULLNAME"), hr),
            0x2 => return pick(("Flags", "CHANGE_CELL_FLAGS"), hr),
            f if f == min_i32 => return pick(("Seen Data", "CHANGE_CELL_SEENDATA"), hr),
            0x8 => return pick(("Ownership", "CHANGE_CELL_OWNERSHIP"), hr),
            0x40000000 => return pick(("Detach Time", "CHANGE_CELL_DETACHTIME"), hr),
            0x20000000 => return pick(("Exterior Char", "CHANGE_CELL_EXTERIOR_CHAR"), hr),
            0x10000000 => return pick(("Exterior Short", "CHANGE_CELL_EXTERIOR_SHORT"), hr),
            _ => {}
        },
        8 => match flag {
            0x4 => return pick(("Faction Reactions", "CHANGE_FACTION_REACTIONS"), hr),
            0x2 => return pick(("Faction Flags", "CHANGE_FACTION_FLAGS"), hr),
            f if f == min_i32 => return pick(("Faction Crime Counts", "CHANGE_FACTION_CRIME_COUNTS"), hr),
            _ => {}
        },
        73 => match flag {
            0x40000000 => return pick(("Waiting Flag", "CHANGE_PACKAGE_WAITING"), hr),
            f if f == min_i32 => return pick(("Never Run Flag", "CHANGE_PACKAGE_NEVER_RUN"), hr),
            _ => {}
        },
        42 | 43 => {
            match flag {
                0x2 => return pick(("Base Data", "CHANGE_ACTOR_BASE_DATA"), hr),
                0x4 => return pick(("Attributes", "CHANGE_ACTOR_BASE_ATTRIBUTES"), hr),
                0x8 => return pick(("AI Data", "CHANGE_ACTOR_BASE_AIDATA"), hr),
                0x10 => return pick(("Spell List", "CHANGE_ACTOR_BASE_SPELLLIST"), hr),
                0x20 => return pick(("Full Name", "CHANGE_ACTOR_BASE_FULLNAME"), hr),
                _ => {}
            }
            if form_type == 43 { if flag == 0x200 { return pick(("Creature Skills", "CHANGE_CREATURE_SKILLS"), hr); } }
            if form_type == 42 { match flag {
                0x400 => return pick(("Class", "CHANGE_NPC_CLASS"), hr),
                0x200 => return pick(("NPC Skills", "CHANGE_NPC_SKILLS"), hr),
                0x800 => return pick(("Face", "CHANGE_NPC_FACE"), hr),
                0x2000000 => return pick(("Race", "CHANGE_NPC_RACE"), hr),
                0x1000000 => return pick(("Gender", "CHANGE_NPC_GENDER"), hr),
                _ => {}
            } }
        }
        7 => { if flag == 0x2 { return pick(("Tag Skills", "CHANGE_CLASS_TAG_SKILLS"), hr); } }
        97 => match flag {
            0x2 => return pick(("Zone Flags", "CHANGE_ENCOUNTER_ZONE_FLAGS"), hr),
            f if f == min_i32 => return pick(("Game Data", "CHANGE_ENCOUNTER_ZONE_GAME_DATA"), hr),
            _ => {}
        },
        85 => { if flag == min_i32 { return pick(("Added Form", "CHANGE_FORM_LIST_ADDED_FORM"), hr); } }
        44 | 45 | 52 => { if flag == min_i32 { return pick(("Added Object", "CHANGE_LEVELED_LIST_ADDED_OBJECT"), hr); } }
        78 => { if flag == min_i32 { return pick(("Remapped", "CHANGE_WATER_REMAPPED"), hr); } }
        _ => {
            match flag {
                0x4 => return pick(("Object Full Name", "CHANGE_BASE_OBJECT_FULLNAME"), hr),
                0x2 => return pick(("Object Value", "CHANGE_BASE_OBJECT_VALUE"), hr),
                _ => {
                    if form_type == 25 && flag == 0x20 { return pick(("Teaches Skill", "CHANGE_BOOK_TEACHES_SKILL"), hr); }
                    if form_type == 22 {
                        if flag != 0x800000 { return "Bad Flag Name"; }
                        return pick(("Speaker", "CHANGE_TALKING_ACTIVATOR_SPEAKER"), hr);
                    }
                }
            }
        }
    }
    "Bad Flag Name"
}

// ---- 0x006c9f40: apply one change record ----
pub struct ChangeForm {
    pub is_ref: bool, pub node_float: Option<f32>, pub scale: f32,
    pub has8: bool, pub base_persistent: bool, pub flagged: bool, pub world: Option<u32>,
    pub is_mobile: bool, pub mobile_flags: u32, pub has_process: bool,
    pub is_actor: bool, pub has_scene: bool, pub is_creature: bool,
    pub is_secondary: bool, pub ty: u8, pub nav: bool,
}
pub trait SeamC9f40 {
    fn set_scale(&mut self, rec: &mut Rec, v: f32);
    fn world_update(&mut self, rec: &mut Rec, w: u32);
    fn process_run(&mut self, rec: &mut Rec);
    fn delete_process(&mut self, rec: &mut Rec);
    fn create_process(&mut self, rec: &mut Rec);
    fn init_mobile(&mut self, rec: &mut Rec);
    fn register_actor(&mut self, rec: &mut Rec);
    fn base_build(&mut self, rec: &mut Rec, creature: bool);
    fn reset_secondary(&mut self, rec: &mut Rec);
    fn nav_set(&mut self, rec: &mut Rec, v: bool);
}
pub fn apply_change<S: SeamC9f40>(s: &mut S, rec: &mut Rec, f: &mut ChangeForm) {
    if f.is_ref {
        if let Some(nf) = f.node_float { if nf != f.scale { s.set_scale(rec, f.scale); } }
        if f.has8 && f.base_persistent && f.flagged {
            if let Some(w) = f.world { s.world_update(rec, w); }
        }
        if f.is_mobile {
            if f.mobile_flags & 0x820 != 0 {
                if f.has8 && f.has_process { s.process_run(rec); s.delete_process(rec); f.has_process = false; }
            } else if !f.has_process { s.create_process(rec); f.has_process = true; s.init_mobile(rec); }
            if f.is_actor {
                s.register_actor(rec);
                if f.has8 && f.has_scene { s.base_build(rec, f.is_creature); }
            }
        }
    } else if f.is_secondary {
        s.reset_secondary(rec);
    } else if f.ty == 0x43 {
        if f.nav { s.nav_set(rec, f.flagged); }
    }
}

// ---- 0x006c4ed0: impact sound ----
pub struct Impact {
    pub a: Option<u32>, pub b: Option<u32>, pub type_a: u8, pub type_b: u8,
    pub mass_a: Option<f32>, pub mass_b: Option<f32>,
    pub mat_a: i32, pub mat_b: i32, pub impulse: f32, pub key: u32, pub pos: (f32, f32, f32),
}
pub trait SeamC4ed0 {
    fn impact_sound(&mut self, rec: &mut Rec, mat: i32, mass: f32, impulse: f32) -> Option<String>;
    fn lookup_sound(&mut self, rec: &mut Rec, name: &str) -> Option<String>;
    fn audible(&mut self, rec: &mut Rec, snd: &Option<String>) -> bool;
    fn approx(&mut self, rec: &mut Rec, v: f32, target: f32, tol: f32) -> bool;
    fn map_get(&mut self, rec: &mut Rec, key: u32) -> Option<u32>;
    fn map_set(&mut self, rec: &mut Rec, key: u32, v: u32);
    fn play(&mut self, rec: &mut Rec, name: &str, flags: u32);
    fn handle_calls(&mut self, rec: &mut Rec, which: u8, pos: (f32, f32, f32));
    fn sweep(&mut self, rec: &mut Rec, now: u32, max_age: i64) -> Vec<(u32, i32)>;
    fn map_remove(&mut self, rec: &mut Rec, key: u32);
    fn map_clear(&mut self, rec: &mut Rec);
    fn now(&mut self, rec: &mut Rec) -> u32;
    fn interval(&mut self, rec: &mut Rec) -> u32;
}
pub fn impact_sound<S: SeamC4ed0>(s: &mut S, rec: &mut Rec, im: &Impact) {
    rec.push("guard_ctx".to_string());
    if im.a.is_some() && im.a == im.b { return; }
    rec.push("lock".to_string());
    let mass_a = im.mass_a.unwrap_or(5.0);
    let mass_b = im.mass_b.unwrap_or(5.0);
    let mut flags: u32 = 0;
    let (sound_a, sound_b);
    if im.type_a == 0x19 || im.type_b == 0x19 {
        flags = 0x80;
        let mass = if mass_a > mass_b { mass_a } else { mass_b };
        sound_a = if mass < 1.0 { s.lookup_sound(rec, "PHYCasingShotgun") }
            else if s.approx(rec, mass, 2.0, 0.25) { s.lookup_sound(rec, "PHYCasingPistol") }
            else { s.lookup_sound(rec, "PHYCasingRifle") };
        sound_b = None;
    } else {
        sound_a = s.impact_sound(rec, im.mat_a, mass_a, im.impulse);
        sound_b = s.impact_sound(rec, im.mat_b, mass_b, im.impulse);
    }
    if !s.audible(rec, &sound_a) && !s.audible(rec, &sound_b) { rec.push("unlock".to_string()); return; }
    let now = s.now(rec);
    let interval = s.interval(rec);
    if let Some(prev) = s.map_get(rec, im.key) {
        if now.wrapping_sub(prev) < interval { rec.push("unlock".to_string()); return; }
    }
    s.map_set(rec, im.key, now);
    if sound_a.is_some() && !(im.mat_a == 7 && im.mat_b == 7) {
        s.play(rec, sound_a.as_deref().unwrap(), flags | 2 | 0x100 | 0x4000);
    }
    if sound_b.is_some() && !(im.mat_a == 7 && im.mat_b == 7) {
        s.play(rec, sound_b.as_deref().unwrap(), flags | 2 | 0x100 | 0x4000);
    }
    s.handle_calls(rec, 0, im.pos);
    s.handle_calls(rec, 1, im.pos);
    rec.push("store_pos".to_string());
    let max_age = interval as i64 * 4;
    let entries = s.sweep(rec, now, max_age);
    let mut visited: u32 = 0;
    for (k, t) in entries {
        visited += 1;
        if now as i64 - t as i64 > max_age { s.map_remove(rec, k); }
        if visited > 0x100 { s.map_clear(rec); break; }
    }
    rec.push("unlock".to_string());
}

// ---- 0x006c3dd0: radio signal update ----
pub struct StationStateE { pub id: u32, pub form: u32, pub lost: bool, pub power: u8 }
pub struct StationHit { pub form: u32, pub distance: f32, pub radius: f32, pub static_pct: f32, pub kind: i32, pub disabled: bool, pub name: String }
pub trait SeamC3dd0 {
    fn collect(&mut self, rec: &mut Rec) -> Vec<StationHit>;
    fn collect_distances(&mut self, rec: &mut Rec) -> Vec<f32>;
    fn is_known(&mut self, rec: &mut Rec, form: u32) -> bool;
    fn add_known(&mut self, rec: &mut Rec, form: u32);
    fn override_check(&mut self, rec: &mut Rec, form: u32) -> bool;
    fn alert(&mut self, rec: &mut Rec, name: &str);
    fn enable_radio(&mut self, rec: &mut Rec);
    fn activate(&mut self, rec: &mut Rec, form: u32);
    fn update_station(&mut self, rec: &mut Rec, id: u32);
    fn setting(&mut self, rec: &mut Rec) -> f32;
}
pub fn radio_signal_update<S: SeamC3dd0>(s: &mut S, rec: &mut Rec, disabled: bool, update: bool,
    stations: &mut [StationStateE], saved: &mut Option<u32>, suppress: &mut bool) {
    if disabled { return; }
    let mut hits: Vec<StationHit> = vec![];
    let mut dists: Vec<f32> = vec![];
    if update {
        hits = s.collect(rec);
        dists = s.collect_distances(rec);
        for h in &hits {
            if !h.disabled || s.override_check(rec, h.form) {
                if !s.is_known(rec, h.form) {
                    if !*suppress { s.alert(rec, &h.name); }
                    s.add_known(rec, h.form);
                }
            }
        }
        *suppress = false;
    }
    let mut static_distance: f32 = 1.0 - s.setting(rec);
    for st in stations.iter_mut() {
        let mut matched = false;
        let mut power: u8 = 0;
        if update {
            for (i, h) in hits.iter().enumerate() {
                if h.form == st.form {
                    matched = true;
                    power = 100;
                    st.lost = false;
                    let distance = dists.get(i).copied().unwrap_or(0.0);
                    if h.static_pct != 0.0 { static_distance = 1.0 - h.static_pct / 100.0; }
                    if h.kind == 0 && h.radius > 0.0 && distance > 0.0 {
                        let ratio = distance / h.radius;
                        if ratio > static_distance {
                            power = 100u8.wrapping_sub(((ratio - static_distance) / (1.0 - static_distance) * 100.0) as u8);
                        }
                    }
                    st.power = power;
                    break;
                }
            }
        }
        if update && !matched { st.lost = true; st.power = 0; }
        if matched && *saved == Some(st.id) {
            s.alert(rec, "");
            s.enable_radio(rec);
            s.activate(rec, st.form);
            *saved = None;
        }
        s.update_station(rec, st.id);
    }
    rec.push("cleanup_lists".to_string());
}

// ---- 0x006c8990: speech challenge ----
pub struct SpeechState { pub loss: bool, pub last_xp: i32 }
pub trait SeamC8990 {
    fn is_challenge(&mut self, rec: &mut Rec) -> bool;
    fn chance(&mut self, rec: &mut Rec, av: i32, disp: f32, diff: i32) -> i32;
    fn is_actor(&mut self, rec: &mut Rec) -> bool;
    fn disposition(&mut self, rec: &mut Rec) -> f32;
    fn rng(&mut self, rec: &mut Rec) -> u32;
    fn fail_topic(&mut self, rec: &mut Rec) -> Option<u32>;
    fn build_topic(&mut self, rec: &mut Rec) -> u32;
    fn first_response(&mut self, rec: &mut Rec, t: u32);
    fn mark_info(&mut self, rec: &mut Rec);
    fn say_once(&mut self, rec: &mut Rec) -> (bool, bool);
    fn is_mobile(&mut self, rec: &mut Rec) -> bool;
    fn record_say_once(&mut self, rec: &mut Rec);
    fn remove_topic(&mut self, rec: &mut Rec);
    fn greeting(&mut self, rec: &mut Rec) -> u32;
    fn append_list(&mut self, rec: &mut Rec, t: u32);
    fn push_list(&mut self, rec: &mut Rec);
    fn first_topic(&mut self, rec: &mut Rec, v: bool);
    fn mod_disposition(&mut self, rec: &mut Rec, chance: i32);
    fn xp(&mut self, rec: &mut Rec, a: i32, b: i32) -> i32;
    fn difficulty(&mut self, rec: &mut Rec) -> i32;
}
pub fn speech_challenge<S: SeamC8990>(s: &mut S, rec: &mut Rec, st: &mut SpeechState, has_topic: bool) -> bool {
    if has_topic && s.is_challenge(rec) {
        let disp = if s.is_actor(rec) { s.disposition(rec) } else { 0.0 };
        let diff = s.difficulty(rec);
        let chance = s.chance(rec, 0x2b, disp, diff);
        let roll = (s.rng(rec) % 100) as i32;
        if roll >= chance {
            st.loss = true;
            if let Some(_ft) = s.fail_topic(rec) {
                let nt = s.build_topic(rec);
                s.first_response(rec, nt);
                s.mark_info(rec);
                let (once, once_day) = s.say_once(rec);
                if once || once_day {
                    if once_day && s.is_mobile(rec) { s.record_say_once(rec); }
                    s.remove_topic(rec);
                }
                let g = s.greeting(rec);
                s.append_list(rec, g);
                s.append_list(rec, nt);
                s.push_list(rec);
                s.first_topic(rec, true);
            }
            if s.is_actor(rec) { s.mod_disposition(rec, chance); }
        } else {
            let diff = s.difficulty(rec);
            st.last_xp = s.xp(rec, 4, diff - 1);
        }
    }
    st.loss
}
