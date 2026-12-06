//! VA 0x005a8c70: TESPackage record loader — chunk dispatch.
//! The file object is a seam: chunks arrive as (tag, payload) pairs.

#[derive(Clone, PartialEq, Debug)]
pub enum Payload {
    Bytes(Vec<u8>),
    Int(i32),
    General(u8),
    Location([u32; 3]),
    Target([u32; 4]),
    Schedule([u32; 2]),
}
#[derive(Clone, PartialEq, Debug)]
pub struct Chunk { pub tag: u32, pub payload: Payload, pub big_endian: bool }

#[derive(Clone, PartialEq, Debug)]
pub enum DataKind { None, Dialogue, Follow, Escort, Wander, Patrol, Travel, LocationData, Other }
impl Default for DataKind { fn default() -> Self { DataKind::None } }

#[derive(Default)]
pub struct PkgState {
    pub general_type: u8,
    pub data: DataKind,
    pub main_location_set: u32,
    pub travel_location_set: u32,
    pub location_data_set: u32,
    pub travel_target_set: bool,
    pub main_target_set: u32,
    pub schedule_set: u32,
    pub combat_style: i32,
    pub conditions_loaded: u32,
    pub idle_loaded: u32,
    pub events_loaded: Vec<&'static str>,
    pub editor_id_set: bool,
    pub bounds_loaded: u32,
    pub swaps: u32,
}

/// VA 0x005a8c70. `record_kind` is the file's record-type byte seam.
/// Returns None (false) unless it is 0x49.
pub fn load_package(record_kind: u32, chunks: &[Chunk], advance_after: &[bool]) -> Option<PkgState> {
    if record_kind != 0x49 { return None; }
    let mut st = PkgState::default();
    for (i, ch) in chunks.iter().enumerate() {
        match ch.tag {
            0x44494445 => { st.editor_id_set = true; }                       // EDID
            0x444e424f => { st.bounds_loaded += 1; }                         // OBND
            0x54444b50 => {                                                  // PKDT
                if ch.big_endian { st.swaps += 1; }
                if let Payload::General(t) = ch.payload { st.general_type = t; }
            }
            0x54444c50 => {                                                  // PLDT
                if ch.big_endian { st.swaps += 1; }
                st.main_location_set += 1;
            }
            0x44444b50 => { if ch.big_endian { st.swaps += 1; } st.data = DataKind::Dialogue; } // PKDD
            0x44464b50 => { if ch.big_endian { st.swaps += 1; } st.data = DataKind::Follow; }   // PKDF
            0x32454b50 => { if ch.big_endian { st.swaps += 1; } st.data = DataKind::Escort; }   // PKE2
            0x32574b50 | 0x33574b50 => { if ch.big_endian { st.swaps += 1; } st.data = DataKind::Wander; } // PKW2/PKW3
            0x54504b50 => { if ch.big_endian { st.swaps += 1; } st.data = DataKind::Patrol; }   // PKPT
            0x32444c50 => {                                                  // PLD2
                if ch.big_endian { st.swaps += 1; }
                match st.general_type {
                    15 | 28 => { st.location_data_set += 1; }
                    16 => { st.travel_location_set += 1; }
                    _ => { st.main_location_set += 1; }
                }
            }
            0x32445450 => {                                                  // PTD2
                if ch.big_endian { st.swaps += 1; }
                if st.general_type == 16 { st.travel_target_set = true; }
            }
            0x54445350 => { if ch.big_endian { st.swaps += 1; } st.schedule_set += 1; } // PSDT
            0x54445450 => { if ch.big_endian { st.swaps += 1; } st.main_target_set += 1; } // PTDT
            0x4d414e43 => { if let Payload::Int(v) = ch.payload { st.combat_style = v; } } // CNAM
            0x41445443 => { st.conditions_loaded += 1; }                     // CTDA
            0x414c4449 | 0x424c4449 | 0x434c4449 | 0x464c4449 | 0x4e4c4449 | 0x544c4449 => {
                st.idle_loaded += 1;
            }
            0x41424f50 => { st.events_loaded.push("begin"); }                // POBA
            0x41454f50 => { st.events_loaded.push("end"); }                  // POEA
            0x41434f50 => { st.events_loaded.push("change"); }               // POCA
            _ => {}
        }
        if !advance_after.get(i).copied().unwrap_or(false) { break; }
    }
    Some(st)
}
