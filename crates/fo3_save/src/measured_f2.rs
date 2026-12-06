//! Module F2: 006cebf0, 006dfdf0, 006c45f0.
use crate::Rec;

// ---- 0x006cebf0: unload one form ----
pub struct UnloadIn { pub loading: bool, pub force: bool, pub clearing: bool, pub should: bool,
    pub has_changes: bool, pub has_buffer: bool, pub removed: u32, pub clear_ok: bool,
    pub initial_type: i32, pub parent_interior: bool, pub has_world: bool }
pub trait SeamCebf0 {
    fn warn(&mut self, rec: &mut Rec, kind: u8);
    fn buffer_setup(&mut self, rec: &mut Rec);
    fn save_changes(&mut self, rec: &mut Rec);
    fn clear_flags(&mut self, rec: &mut Rec, removed: u32) -> bool;
    fn save_initial(&mut self, rec: &mut Rec) -> i32;
    fn save_game(&mut self, rec: &mut Rec);
    fn buffer_init(&mut self, rec: &mut Rec);
    fn add_ref_cell(&mut self, rec: &mut Rec);
    fn add_ref_world(&mut self, rec: &mut Rec);
    fn add_moved(&mut self, rec: &mut Rec);
}
pub fn unload_form<S: SeamCebf0>(s: &mut S, rec: &mut Rec, i: &UnloadIn) {
    if i.loading && !i.force { return; }
    if i.clearing { return; }
    if !i.should { return; }
    if !i.has_changes { return; }
    if i.has_buffer { s.warn(rec, 0); return; }
    s.buffer_setup(rec);
    s.save_changes(rec);
    if i.removed != 0 && s.clear_flags(rec, i.removed) { return; }
    let ty = s.save_initial(rec);
    s.save_game(rec);
    s.buffer_init(rec);
    if ty == 5 || ty == 6 {
        if i.parent_interior {
            s.add_ref_cell(rec);
            if ty == 6 { s.add_moved(rec); }
        } else if i.has_world {
            s.add_ref_world(rec);
            if ty == 6 { s.add_moved(rec); }
        } else { s.warn(rec, 1); }
    }
    let _ = i.initial_type;
}

// ---- 0x006dfdf0: save game (top level) ----
pub struct ChangedEntry { pub id: u32, pub has_value: bool, pub has_buffer: bool, pub header_ty: u8, pub header_ver: u8, pub header_size: u16, pub form_found: bool, pub form_ty: u8, pub save_size: u16, pub extra_size: u16 }
pub struct SaveTopState { pub minor: u8, pub version: u8, pub save_version: u8, pub has_index: bool }
pub trait SeamDfdf0 {
    fn can_load(&mut self, rec: &mut Rec) -> bool;
    fn ui_message(&mut self, rec: &mut Rec);
    fn renderer(&mut self, rec: &mut Rec, unlock: bool);
    fn prepare(&mut self, rec: &mut Rec);
    fn open_stream(&mut self, rec: &mut Rec) -> u32;
    fn write_header(&mut self, rec: &mut Rec);
    fn call_b(&mut self, rec: &mut Rec);
    fn tell(&mut self, rec: &mut Rec) -> i32;
    fn write(&mut self, rec: &mut Rec, bytes: &[u8]);
    fn call_c(&mut self, rec: &mut Rec);
    fn load_header_word(&mut self, rec: &mut Rec) -> (u8, u8, u16);
    fn adjust(&mut self, rec: &mut Rec, form: u32, flags: u32) -> u32;
    fn form_save_size(&mut self, rec: &mut Rec, form: u32, flags: u32) -> u16;
    fn extra_size(&mut self, rec: &mut Rec, form: u32, flags: u32) -> u16;
    fn write_record_call(&mut self, rec: &mut Rec, form: u32, flags: u32);
    fn form_save(&mut self, rec: &mut Rec, form: u32, flags: u32);
    fn index_add(&mut self, rec: &mut Rec, id: u32, size: u16);
    fn index_report(&mut self, rec: &mut Rec);
    fn call_d(&mut self, rec: &mut Rec);
    fn call_e(&mut self, rec: &mut Rec);
    fn seek(&mut self, rec: &mut Rec, pos: i32);
    fn close_stream(&mut self, rec: &mut Rec);
    fn release_stream(&mut self, rec: &mut Rec);
}
pub fn save_game_top<S: SeamDfdf0>(s: &mut S, rec: &mut Rec, name: Option<&str>, want_index: bool, entries: &[ChangedEntry]) -> bool {
    if !s.can_load(rec) {
        if name.is_none() || name != Some("autosave") { s.ui_message(rec); return false; }
    }
    s.renderer(rec, true);
    s.prepare(rec);
    let _stream = s.open_stream(rec);
    let mut st = SaveTopState { minor: 0, version: 0x7d, save_version: 0x7d, has_index: want_index };
    st.save_version = st.version;
    s.write_header(rec);
    s.call_b(rec);
    let start = s.tell(rec);
    s.write(rec, &0u32.to_le_bytes());
    s.write(rec, &0u32.to_le_bytes());
    s.call_c(rec);
    let mut records: i32 = 0;
    for e in entries {
        if e.id == 0 || !e.has_value { continue; }
        if e.has_buffer {
            let (ty, ver, size) = s.load_header_word(rec);
            let _ = (ty, ver);
            let mut record = [0u8; 10];
            record[0..4].copy_from_slice(&e.id.to_le_bytes());
            s.write(rec, &record);
            records += 1;
            s.write(rec, &size.to_le_bytes());
            if size != 0 { rec.push(format!("write_buffer len={size}")); }
            if st.has_index { s.index_add(rec, e.id, size); }
        } else if e.form_found {
            let flags = s.adjust(rec, e.id, 0);
            let mut record = [0u8; 10];
            record[0..4].copy_from_slice(&e.id.to_le_bytes());
            s.write(rec, &record);
            records += 1;
            let size = s.form_save_size(rec, e.id, flags) + s.extra_size(rec, e.id, flags);
            s.write(rec, &size.to_le_bytes());
            if size != 0 {
                s.write_record_call(rec, e.id, flags);
                s.form_save(rec, e.id, flags);
                rec.push(format!("write_buffer len={size}"));
            }
            if st.has_index { s.index_add(rec, e.id, size); }
        }
    }
    s.call_d(rec);
    let end = s.tell(rec);
    s.call_e(rec);
    s.seek(rec, start);
    s.write(rec, &end.to_le_bytes());
    s.write(rec, &records.to_le_bytes());
    if st.has_index { s.index_report(rec); st.has_index = false; }
    s.close_stream(rec);
    s.release_stream(rec);
    s.renderer(rec, false);
    true
}

// ---- 0x006c45f0: impact sound name selection ----
pub struct SoundThresholds {
    pub stone_small: f32, pub stone_med: f32, pub earth_small: f32, pub earth_med: f32,
    pub impulse: f32, pub metal_small: f32, pub metal_med: f32,
    pub wood_small: f32, pub wood_med: f32, pub skin_small: f32, pub skin_med: f32,
}
pub fn impact_sound_name(material: i32, mass: f32, impulse: f32, t: &SoundThresholds, lookup: &mut dyn FnMut(&str) -> Option<String>) -> Option<String> {
    fn tier4(lookup: &mut dyn FnMut(&str) -> Option<String>, mass: f32, s1: f32, s2: f32, names: [&str; 4]) -> Option<String> {
        if mass < 0.0001 { lookup(names[0]) } else if mass < s1 { lookup(names[1]) } else if mass < s2 { lookup(names[2]) } else { lookup(names[3]) }
    }
    fn lh(lookup: &mut dyn FnMut(&str) -> Option<String>, impulse: f32, thr: f32, names: [&str; 2]) -> Option<String> {
        if impulse < thr { lookup(names[0]) } else { lookup(names[1]) }
    }
    match material {
        0 | 15 => tier4(lookup, mass, t.stone_small, t.stone_med, ["CStoneStatic", "CStoneSmall", "CStoneMedium", "CStoneLarge"]),
        2 => { if mass < t.earth_small { lookup("CEarthSmall") } else if mass < t.earth_med { lookup("CEarthMedium") } else { lookup("CEarthLarge") } }
        4 => { if mass < 6.0 { lookup("CGrassSmall") } else if mass < 70.0 { lookup("CGrassMedium") } else { lookup("CGrassLarge") } }
        5 => {
            if impulse < t.impulse { tier4(lookup, mass, t.metal_small, t.metal_med, ["PHYGenericMetalStaticL", "PHYGenericMetalSmallL", "PHYGenericMetalMediumL", "PHYGenericMetalLargeL"]) }
            else { tier4(lookup, mass, t.metal_small, t.metal_med, ["PHYGenericMetalStaticH", "PHYGenericMetalSmallH", "PHYGenericMetalMediumH", "PHYGenericMetalLargeH"]) }
        }
        9 => tier4(lookup, mass, t.wood_small, t.wood_med, ["CWoodStatic", "CWoodSmall", "CWoodMedium", "CWoodLarge"]),
        1 => lh(lookup, impulse, t.impulse, ["PHYGenericClothL", "PHYGenericClothH"]),
        6 => lookup("COrganicSmall"),
        7 => {
            let names = if impulse < t.impulse { ["PHYSkinSmallL", "PHYSkinMediumL", "PHYSkinLargeL"] } else { ["PHYSkinSmallH", "PHYSkinMediumH", "PHYSkinLargeH"] };
            if mass < t.skin_small { lookup(names[0]) } else if mass < t.skin_med { lookup(names[1]) } else { lookup(names[2]) }
        }
        3 => { if mass < 6.0 { lookup("CGlassSmall") } else if mass < 15.0 { lookup("CGlassMedium") } else { lookup("CGlassLarge") } }
        8 => { if mass < 6.0 { lookup("CWoodSmall") } else if mass < 15.0 { lookup("CWoodMedium") } else { lookup("CWoodLarge") } }
        13 => lookup("PHYChain"),
        10 => lookup("CSpecialHeavyStone"),
        11 => lookup("CSpecialHeavyMetal"),
        12 => lookup("CSpecialHeavyWood"),
        16 => tier4(lookup, mass, t.metal_small, t.metal_med, ["PHYGenericMetalHollowStatic", "PHYGenericMetalHollowSmall", "PHYGenericMetalHollowMedium", "PHYGenericMetalHollowLarge"]),
        17 => tier4(lookup, mass, t.metal_small, t.metal_med, ["PHYGenericMetalSheetStatic", "PHYGenericMetalSheetSmall", "PHYGenericMetalSheetMedium", "PHYGenericMetalSheetLarge"]),
        18 => None,
        19 => None,
        20 => lh(lookup, impulse, t.impulse, ["PHYVehicleMetalBodyL", "PHYVehicleMetalBodyH"]),
        21 => lh(lookup, impulse, t.impulse, ["PHYVehicleMetalSolidL", "PHYVehicleMetalSolidH"]),
        22 => lh(lookup, impulse, t.impulse, ["PHYVehicleMetalHollowL", "PHYVehicleMetalHollowH"]),
        23 => lh(lookup, impulse, t.impulse, ["PHYBarrelL", "PHYBarrelH"]),
        24 => lh(lookup, impulse, t.impulse, ["PHYBottleL", "PHYBottleH"]),
        25 => lh(lookup, impulse, t.impulse, ["PHYCanSodaL", "PHYCanSodaH"]),
        26 => lh(lookup, impulse, t.impulse, ["PHYWeaponPistolL", "PHYWeaponPistolH"]),
        27 => lh(lookup, impulse, t.impulse, ["PHYWeaponRifleL", "PHYWeaponRifleH"]),
        28 => lh(lookup, impulse, t.impulse, ["PHYShoppingCartL", "PHYShoppingCartH"]),
        29 => lh(lookup, impulse, t.impulse, ["PHYLunchboxL", "PHYLunchboxH"]),
        30 => lookup("PHYBabyRattle"),
        31 => lookup("PHYRubberBall"),
        14 => lookup("PHYBottlecaps"),
        _ => None,
    }
}

