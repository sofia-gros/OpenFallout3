//! 006c6030 (preview weapon model), 006c5b70 (surface sound), 006c53a0 (footstep sound).
use crate::Rec;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }

// ---------- 006c6030 ----------
pub trait Seam6030 {
    fn actor_process(&mut self, rec: &mut Rec) -> Option<Option<Option<bool>>>; // actor? -> process? -> equipped item is weapon?
    fn weapon_models(&mut self, rec: &mut Rec) -> (Option<u32>, Option<u32>); // (primary, secondary) model ids
    fn can_render(&mut self, rec: &mut Rec, model: u32, pos: V3) -> bool;
    fn reduced(&mut self, rec: &mut Rec) -> bool;
    fn model_path(&mut self, rec: &mut Rec, model: u32) -> Option<String>;
    fn load_preview(&mut self, rec: &mut Rec, path: &str, model: u32);
}

// 0x006c6030
pub fn preview_weapon<S: Seam6030>(s: &mut S, rec: &mut Rec, pos: V3, selector: u32) {
    rec.push("ctx_begin(11)".into());
    let weapon = match s.actor_process(rec) { Some(Some(Some(w))) => w, _ => return };
    if !weapon { return; }
    let (primary, secondary) = s.weapon_models(rec);
    let model = match selector { 9 => primary, 10 => secondary, _ => None };
    let model = match model { Some(m) => m, None => return };
    if !s.can_render(rec, model, pos) { return; }
    let reduced = s.reduced(rec);
    let path = s.model_path(rec, model).unwrap_or_default(); // canon: empty-string global when path null
    s.load_preview(rec, &path, model);
    rec.push(format!("preview_set_pos({},{},{})", pos.x, pos.y, pos.z));
    rec.push("preview_attach".into());
    rec.push(format!("preview_scale({})", if reduced { 0.4 } else { 1.0 }));
    rec.push("preview_set_zero(0)".into());
}

// ---------- 006c5b70 ----------
#[derive(Clone, Copy)]
pub struct CellInfo5 {
    pub interior: bool,
    pub flags: u32,
    pub has_terrain: bool,
    pub terrain_type: Option<i32>,
    pub ground_height: Option<f32>,
}
pub trait Seam5b70 {
    fn world_cell(&mut self, rec: &mut Rec) -> Option<CellInfo5>;
    fn lookup_cell(&mut self, rec: &mut Rec, a: f32, b: f32) -> Option<CellInfo5>; // canon args (pos.y, pos.z)
    fn sound_table_index(&mut self, rec: &mut Rec, ty: i32) -> usize;
    fn sound_at(&mut self, rec: &mut Rec, idx: usize) -> Option<u32>;
    fn player_sound(&mut self, rec: &mut Rec) -> Option<u32>;
    fn can_hear(&mut self, rec: &mut Rec, sound: Option<u32>, pos: V3) -> bool;
    fn sound_name(&mut self, rec: &mut Rec, sound: u32) -> String;
    fn rand_range(&mut self, rec: &mut Rec, lo: f32, hi: f32) -> f32;
}

// 0x006c5b70
pub fn surface_sound<S: Seam5b70>(s: &mut S, rec: &mut Rec, alive: bool, is_player: bool, player_flag: bool,
                                  byte141: bool, height_check: f32, pos_in: V3, vol_base: f32, rand_span: f32, ty_in: i32) {
    let mut pos = pos_in;
    if !alive { return; }
    let mut cell = s.world_cell(rec);
    if cell.is_none() { cell = s.lookup_cell(rec, pos.y, pos.z); }
    let mut ty = ty_in;
    if alive && cell.is_some() && !cell.unwrap().interior && !byte141 && height_check > pos.z {
        ty = 8;
    } else if ty == 0x20 {
        // canon derefs cell here without a null check (UB if none); modelled: absent cell acts as flags&1 set
        let c = cell.unwrap_or(CellInfo5 { interior: false, flags: 1, has_terrain: false, terrain_type: None, ground_height: None });
        if c.flags & 1 != 0 || !c.has_terrain {
            ty = 0;
        } else {
            match c.terrain_type {
                None => { ty = 0; }
                Some(t) => {
                    ty = t;
                    if let Some(h) = c.ground_height { pos.z = h; }
                }
            }
        }
    }
    let idx = if ty > 0 && ty < 0x20 { s.sound_table_index(rec, ty) } else { 0 };
    let mut sound = s.sound_at(rec, idx);
    if is_player && player_flag { sound = s.player_sound(rec); }
    if !s.can_hear(rec, sound, pos) && !s.can_hear(rec, None, pos) { return; }
    let sound = match sound { Some(v) => v, None => return };
    let name = s.sound_name(rec, sound);
    rec.push(format!("create_by_name({},0x410a)", name));
    rec.push(format!("snd_set_pos({},{},{})", pos.x, pos.y, pos.z));
    rec.push("snd_attach_actor".into());
    let vol = vol_base - s.rand_range(rec, 0.0, rand_span);
    rec.push(format!("snd_volume({})", vol));
    rec.push("snd_play(0)".into());
}

// ---------- 006c53a0 ----------
#[derive(Clone, Copy, Default)]
pub struct SoundDesc { pub id: u32, pub range_factor: f32, pub name: Option<u32> } // name = string id; None -> empty-string global
pub trait Seam53a0 {
    fn global_blocked(&mut self, rec: &mut Rec) -> bool;
    fn camera_pos(&mut self, rec: &mut Rec) -> Option<V3>;
    fn actor_blocked(&mut self, rec: &mut Rec) -> Option<bool>; // None = cast failed (canon UB)
    fn creature_sound(&mut self, rec: &mut Rec, foot: i32) -> Option<SoundDesc>;
    fn is_creature(&mut self, rec: &mut Rec) -> bool;
    fn world_cell(&mut self, rec: &mut Rec) -> Option<CellInfo5>;
    fn lookup_cell(&mut self, rec: &mut Rec, a: f32, b: f32) -> Option<CellInfo5>; // canon args (pos.x, pos.y)
    fn mounted(&mut self, rec: &mut Rec) -> Option<(u8, i32)>; // (field07, type)
    fn pack_index(&mut self, rec: &mut Rec, material: i32) -> usize;
    fn table_sound(&mut self, rec: &mut Rec, index: usize) -> Option<SoundDesc>;
    fn sneak_pair(&mut self, rec: &mut Rec, group: u8) -> (Option<SoundDesc>, Option<SoundDesc>, bool); // (left_cached, right_cached, was_cached)
    fn load_named_sound(&mut self, rec: &mut Rec, name_id: u32) -> SoundDesc;
    fn can_hear(&mut self, rec: &mut Rec, sound: Option<SoundDesc>, pos: V3) -> bool;
    fn rand_range(&mut self, rec: &mut Rec, lo: f32, hi: f32) -> f32;
    fn player_setting(&mut self, rec: &mut Rec) -> f32;
}

// 0x006c53a0
#[allow(clippy::too_many_arguments)]
pub fn footstep_sound<S: Seam53a0>(s: &mut S, rec: &mut Rec, ref_pos: V3, ref_is_player: bool, player_flag5a9: bool,
                                   ref_has_form: bool, eligible: bool, reduced: bool, sneak_c: bool, sneak_a: bool, sneak_b: bool,
                                   byte141: bool, height_check: f32, cell_has_water: bool,
                                   limit_in: f32, half_limit: bool, vol_const: f32, drop_const: f64, rand_lo_primary: f32,
                                   foot_in: i32) {
    rec.push("ctx_guard".into());
    if s.global_blocked(rec) { return; }
    let mut alternate = ref_pos;
    let mut limit = limit_in;
    if half_limit { limit *= 0.5; }
    let mut distance: f32 = 0.0;
    if let Some(cam) = s.camera_pos(rec) {
        let d = V3 { x: cam.x - alternate.x, y: cam.y - alternate.y, z: cam.z - alternate.z };
        distance = (d.x * d.x + d.y * d.y + d.z * d.z).sqrt();
        if distance > limit { return; }
    }
    if !eligible { return; }
    match s.actor_blocked(rec) { None => return, Some(true) => return, Some(false) => {} } // None: canon UB, modelled as return
    if s.is_creature(rec) {
        if let Some(snd) = s.creature_sound(rec, foot_in) {
            if snd.range_factor * 100.0 >= distance {
                rec.push(format!("create_by_id({},0x10a)", snd.id));
            }
        }
        rec.push(format!("primary_set_pos({},{},{})", alternate.x, alternate.y, alternate.z));
        rec.push(format!("primary_volume({})", vol_const));
        rec.push("primary_play(0)".into());
        return;
    }
    let world_cell = s.world_cell(rec);
    let mut cell = world_cell;
    if cell.is_none() { cell = s.lookup_cell(rec, alternate.x, alternate.y); }
    let mut wet = false;
    if !byte141 && cell.is_some() && height_check > alternate.z {
        let c = cell.unwrap();
        if (c.interior && cell_has_water) || !c.interior { wet = true; }
    }
    let mounted = s.mounted(rec);
    let special = mounted.map(|m| m.0 & 1 != 0).unwrap_or(false); // canon derefs mounted here (UB if none)
    let material: i32;
    if world_cell.is_none() && cell.is_some() && cell.unwrap().has_terrain {
        let c = cell.unwrap();
        if wet { material = 8; }
        else if mounted.is_none() || mounted.unwrap().1 == 0x20 {
            match c.terrain_type {
                Some(t) => { material = t; if let Some(h) = c.ground_height { alternate.z = h; } }
                None => { material = 0; }
            }
        } else { material = mounted.unwrap().1; }
    } else if wet { material = 8; }
    else if let Some(m) = mounted { material = m.1; }
    else { material = 0; }
    let mut foot = foot_in;
    if foot > 1 { foot -= 2; }
    let mut category: i32 = if foot == 0 { 1 } else { 0 };
    if reduced { category = if foot != 0 { 4 } else { 5 }; }
    else if special { category = if foot != 0 { 6 } else { 7 }; }
    else if sneak_c { category = if foot != 0 { 2 } else { 3 }; }
    let first_idx = s.pack_index(rec, material) * 9 + (category as usize);
    let first = s.table_sound(rec, first_idx);
    let mut second: Option<SoundDesc> = None;
    // sneak sound groups (two distinct actor predicates in canon; inputs sneak_a / sneak_b)
    if sneak_a {
        let (left, right, cached) = s.sneak_pair(rec, 0);
        let (l, r): (Option<SoundDesc>, Option<SoundDesc>) = if !cached || right.is_none() || left.is_none() {
            (Some(s.load_named_sound(rec, 0xA0)), Some(s.load_named_sound(rec, 0xA1)))
        } else { (left, right) };
        second = if foot != 0 { r } else { l };
    } else if sneak_b {
        let (left, right, cached) = s.sneak_pair(rec, 1);
        let (l, r): (Option<SoundDesc>, Option<SoundDesc>) = if !cached || right.is_none() || left.is_none() {
            (Some(s.load_named_sound(rec, 0xB0)), Some(s.load_named_sound(rec, 0xB1)))
        } else { (left, right) };
        second = if foot != 0 { r } else { l };
    }
    let player = ref_is_player && !player_flag5a9;
    let identifier = if player { 0x4109 } else { 0x410a };
    if !s.can_hear(rec, first, alternate) && !s.can_hear(rec, second, alternate) { return; }
    if let Some(f) = first {
        if f.range_factor * 100.0 >= distance {
            rec.push(format!("primary_create(name={},0x{:x},snd={})", f.name.unwrap_or(0), identifier, f.id));
        }
    }
    if let Some(f) = second {
        if f.range_factor * 100.0 >= distance {
            rec.push(format!("secondary_create(name={},0x{:x},snd={})", f.name.unwrap_or(0), identifier, f.id));
        }
    }
    let z = (alternate.z as f64 - drop_const) as f32;
    rec.push(format!("primary_set_pos({},{},{})", alternate.x, alternate.y, z));
    if ref_has_form { rec.push("primary_attach".into()); }
    if player { let v = s.player_setting(rec); rec.push(format!("primary_volume({})", v)); }
    else { let v = s.rand_range(rec, rand_lo_primary, 1.0); rec.push(format!("primary_volume({})", v)); } // canon lo = a named float global, passed in as a seam input
    rec.push(format!("secondary_set_pos({},{},{})", alternate.x, alternate.y, z));
    if ref_has_form { rec.push("secondary_attach".into()); }
    if player { let v = s.player_setting(rec); rec.push(format!("secondary_volume({})", v)); }
    else { let v = 1.0 - s.rand_range(rec, 0.0, 0.1); rec.push(format!("secondary_volume({})", v)); }
    rec.push("secondary_play(0)".into());
    rec.push("primary_play(0)".into());
}
