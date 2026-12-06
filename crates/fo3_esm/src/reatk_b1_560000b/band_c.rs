// 00560dd0: race output builder. npc path: fill-from-npc seam, sex override,
// player/special detection; else facegen model seam (fallback seam) + apply
// seam. Hair: npc special or no hair-form or hair check fails -> default
// hair; else npc hair. length/color/eyes/sex from npc; else default hair +
// default colour only. 8 body-part iterations (model, texture, slot; plus
// path string when npc && global && !skip). enabled = global seam; texture
// default seam; head parts (each part then its extra parts, AddHead order
// -> reversed) only when npc && !special; mouth = part 6, teeth = part 7;
// eyes fallback: first of own list, else scan global list for the entry
// whose texture path != default-eyes path seam constant.
pub struct RaceOut { pub hair_default: bool, pub player: bool, pub parts_added: usize,
    pub head_order: Vec<u32>, pub eyes_from: &'static str }
pub fn build_race_00560dd0(has_npc: bool, is_player_base: bool, special: bool,
    hair_form: bool, hair_check: bool, global: bool, skip: bool,
    head_parts: &[(u32, Vec<u32>)], own_eyes_first: bool, global_eyes: &[bool],
    has_eyes: bool, log: &mut Vec<String>) -> RaceOut {
    let mut out = RaceOut { hair_default: false, player: false, parts_added: 0, head_order: Vec::new(), eyes_from: "npc" };
    if has_npc {
        log.push("fill_from_npc".into());
        if is_player_base { out.player = true; log.push("player_1".into()); }
    } else { log.push("facegen_model".into()); log.push("apply_model".into()); }
    if has_npc {
        out.hair_default = special || !hair_form || !hair_check;
        log.push("npc_hair_fields".into());
    } else { out.hair_default = true; log.push("default_hair_colour".into()); }
    for i in 0..8u32 {
        out.parts_added += 1;
        log.push(format!("part_{i}"));
        if has_npc && global && !skip { log.push(format!("part_path_{i}")); }
    }
    log.push(format!("enabled_{global}"));
    if has_npc && !special {
        for (part, children) in head_parts {
            out.head_order.insert(0, *part);
            for c in children { out.head_order.insert(0, *c); }
        }
    }
    log.push("mouth_part_6".into()); log.push("teeth_part_7".into());
    if !has_eyes {
        if own_eyes_first { out.eyes_from = "own_first"; }
        else if global_eyes.iter().any(|m| *m) { out.eyes_from = "global_match"; }
        else { out.eyes_from = "none"; }
    }
    out
}
// 00566640 chunk loader: header tag seam must equal 0x46 else false. Version
// adopt when flag seam false. Pre-loop seam, then do-while over chunks:
// dispatch by tag (see MAPPING), collecting effects; loop continues while
// chunk != 0 and the continue seam is true (canon checks continue BEFORE
// reading next chunk). End: type 3 -> 0; if not deleted and register seam
// fails, warn seam with (form id, owner, quest).
pub fn load_chunks_00566640(header_ok: bool, adopt_version: bool, chunks: &[u32],
    dnam_id: u32, type_in: u8, deleted: bool, register_ok: bool,
    log: &mut Vec<String>) -> Option<(u8, u32)> {
    if !header_ok { return None; }
    if adopt_version { log.push("adopt_version".into()); }
    log.push("pre_loop".into());
    let mut typ = type_in; let mut dnam: u32 = 0;
    for &c in chunks {
        match c {
            0x41544144 => { log.push("chunk_data".into()); if typ >= 8 { log.push("set_flag_1".into()); } },
            0x41445443 => log.push("chunk_conditions".into()),
            0x454d414e => log.push("chunk_name_list".into()),
            0x49545351 => log.push("chunk_quest_remap".into()),
            0x464c4354 => log.push("chunk_tclf".into()),
            0x4d414e41 => log.push("chunk_anam".into()),
            0x4d414e4b => log.push("chunk_knam".into()),
            0x4d414e44 => { if dnam_id < 6 { dnam = dnam_id; } if dnam == 0 { dnam = 1; } log.push("chunk_dnam".into()); },
            0x4d414e50 => log.push("chunk_pnam".into()),
            0x544c4354 => log.push("chunk_tclt".into()),
            0x4d414e52 => log.push("chunk_rnam".into()),
            _ => log.push("chunk_unknown".into()),
        }
    }
    if typ == 3 { typ = 0; }
    if !deleted && !register_ok { log.push("warn_register".into()); }
    Some((typ, dnam))
}
