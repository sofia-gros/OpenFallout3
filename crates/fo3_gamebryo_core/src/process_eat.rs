// Group J6: 0x0073c620 eat process. Derivation: MAPPING.md 2.7.
// Tags: 51=Valid 63=EatPackage 64=IsDeleted 65=FormTypeOf 66=Equip
// 67=Release 68=ListHead 69=EatReset 70=SetFurniture 71=UseFurniture
// 72=SetReady 73=Update 74=EatClear 75=HandleTarget 76=FinishLocation
// 77=Acquire. Virtual calls use the canon byte offsets via vdispatch.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct EatInputs {
    pub actor_state: i64,      // actor byte 0x214 result
    pub gate_11c: bool,        // self byte 0x11c result
    pub actor_ready: bool,     // actor byte 0x218 result
    pub current_token: i64,    // package current-item seam result, 0 none
    pub current_form_type: i64,
    pub allowed_kind: i64,     // allowed-object kind seam result
    pub allowed_global: i64,   // allowed-object global seam result
    pub global_form: i64,      // resolved global form token
    pub global_type: i64,      // its form type
    pub list_pick: i64,        // token after the random list walk
    pub impact_token: i64,     // actor animation object token, 0 none
    pub impact_pred: bool,     // animation predicate seam result
    pub anim_timer: f32,       // self byte 0x334 result
    pub record_token: i64,     // actor record seam result, 0 none
    pub record_weapon: i64,
    pub package_kind: i64,     // package kind seam result (009611e0)
    pub preferred_token: i64,  // 0 none
    pub secondary_count: i64,
    pub secondary_head: i64,
    pub furniture_usable_seq: Vec<bool>, // per-head usability seam results
    pub furniture_base_ok: bool,         // furniture base predicate result
    pub rand_value: i64,                 // global random seam result
    pub record_extra: i64,               // record extra head token, 0 none
    pub has_target: bool,
    pub ref_list_head: i64,              // 0: reference list empty
    pub ref_data_type: i64,
    pub ref_token: i64,
    pub ref_is_ref: bool,                // reference byte 0x100 result
    pub ref_base_type: i64,
    pub ref_base_token: i64,
    pub found_furniture: i64,
    pub has_location: bool,
    pub own_list_count: i64,
    pub region_flags: u32,
    pub region_token: i64,
    pub global_threshold: f32,
    pub frame_delta: f32,
}

pub struct EatState {
    pub weapon: i64,
    pub furniture: i64,
    pub anim_timer: f32,
    pub search_procedure: i64,
    pub search_result: i64,
    pub search_count: i64,
    pub global_search_flag: bool,
}

/// The global-form resolution shared by two canon sites (MAPPING 2.7
/// steps 3 and 7): returns Some(true) when the canon returns from the
/// whole function after setting the weapon.
fn resolve_global(seam: Seam, obj: &mut Obj, inp: &EatInputs, st: &mut EatState) -> bool {
    let mut global = if inp.allowed_kind == 1 { inp.allowed_global } else { 0 };
    if global == 0 {
        global = seam_call(seam, 0x00508e40, obj, &[0x12]);
    }
    if global != 0 {
        let mut g = global;
        if inp.global_type == 0x55 {
            // random list walk: index seam and node steps are seam-side;
            // the resulting token is supplied as list_pick
            let _ = seam_call(seam, 0x004d32a0, obj, &[0]);
            g = inp.list_pick;
        }
        match inp.global_type {
            0x1d | 0x2f => {
                st.weapon = g;
                return true;
            }
            _ => {}
        }
    }
    false
}

/// 0x0073c620: eat process (MAPPING 2.7).
pub fn eat_process(seam: Seam, obj: &mut Obj, actor: &mut Obj, inp: &EatInputs, st: &mut EatState) {
    tagged(seam, obj, 63, &[]);
    if inp.actor_state == 9 {
        vdispatch(seam, actor, 0x418, &[]);
        return;
    }
    if inp.gate_11c || !inp.actor_ready {
        if !inp.actor_ready && inp.current_token != 0 && tagged(seam, actor, 64, &[]) == 0 && inp.current_form_type == 0x1d {
            tagged(seam, actor, 66, &[inp.current_token, 1, 0]);
            st.weapon = inp.current_token;
            let extra = seam_call(seam, 0x005d43c0, actor, &[]);
            seam_call(seam, 0x007212f0, actor, &[extra, 1]);
            tagged(seam, obj, 67, &[]);
        } else if st.weapon == 0 {
            if resolve_global(seam, obj, inp, st) {
                return;
            }
        }
        if inp.impact_token != 0 && seam_call(seam, 0x0045e180, actor, &[]) != 0 {
            let timer = inp.anim_timer;
            if timer <= 0.0 {
                seam_call(seam, 0x005539b0, obj, &[st.weapon]);
                vdispatch(seam, obj, 0x44, &[0, 2, 1, 0, 1]);
                let new_timer = seam_call(seam, 0x0044a330, obj, &[1.0f32.to_bits() as i64, 6.0f32.to_bits() as i64]);
                vdispatch(seam, obj, 0x338, &[new_timer]);
                seam_call(seam, 0x005539b0, obj, &[0]);
            } else {
                vdispatch(seam, obj, 0x338, &[(timer - inp.frame_delta).to_bits() as i64]);
            }
        }
        return;
    }
    if inp.record_token != 0 {
        st.weapon = inp.record_weapon;
    }
    if inp.record_token != 0 || st.weapon != 0 {
        if tagged(seam, obj, 51, &[0, (-1.0f32).to_bits() as i64, 0]) == 0 && st.furniture == 0 {
            tagged(seam, obj, 69, &[0]);
            return;
        }
        let selected = if inp.preferred_token != 0 { inp.preferred_token } else { inp.current_token };
        if inp.actor_state == 0 && st.furniture == 0 && inp.secondary_count == 0 {
            seam_call(seam, 0x00762170, actor, &[1, selected]);
        }
        if inp.actor_state != 4 {
            if st.furniture == 0 && inp.secondary_count != 0 {
                st.furniture = inp.secondary_head;
                seam_call(seam, 0x00756470, obj, &[]);
                let mut idx = 0usize;
                while st.furniture != 0 {
                    let usable = inp.furniture_usable_seq.get(idx).copied().unwrap_or(true);
                    idx += 1;
                    if usable {
                        break;
                    }
                    seam_call(seam, 0x00421610, obj, &[st.furniture]);
                    st.furniture = inp.secondary_head;
                    seam_call(seam, 0x00756470, obj, &[]);
                }
                if st.furniture != 0 && !inp.furniture_base_ok {
                    let total = inp.secondary_count;
                    let mut maximum = inp.rand_value % total;
                    if maximum >= total {
                        maximum = total;
                    }
                    let _ = maximum; // node walk is seam-side; head re-read
                    st.furniture = inp.secondary_head;
                    seam_call(seam, 0x00756470, obj, &[]);
                }
            }
            tagged(seam, obj, 70, &[st.furniture]);
            if st.furniture != 0 && (inp.impact_token == 0 || inp.impact_pred || inp.package_kind == 0x25) {
                tagged(seam, obj, 71, &[0]);
            } else if inp.impact_token != 0 && !inp.impact_pred {
                tagged(seam, obj, 67, &[]);
            }
            if st.furniture == 0 && inp.secondary_count == 0 {
                if inp.record_token != 0 {
                    st.weapon = inp.record_weapon;
                    seam_call(seam, 0x007198e0, actor, &[inp.record_weapon, 1, 0, 1, 0, 1]);
                }
                tagged(seam, obj, 72, &[1]);
                seam_call(seam, 0x006c8220, obj, &[]);
                vdispatch(seam, obj, 0x338, &[0]);
            }
            if seam_call(seam, 0x007527c0, actor, &[]) != 0 {
                tagged(seam, obj, 73, &[]);
                tagged(seam, obj, 74, &[]);
                vdispatch(seam, obj, 0x338, &[0]);
            }
        } else {
            let data = inp.record_extra;
            if inp.impact_token == 0 || inp.impact_pred {
                seam_call(seam, 0x007212f0, actor, &[st.weapon, data, 1]);
            }
            tagged(seam, obj, 72, &[1]);
            seam_call(seam, 0x006c8220, obj, &[]);
            vdispatch(seam, obj, 0x338, &[0]);
        }
        if seam_call(seam, 0x006f58b0, actor, &[]) & 0x400 != 0 {
            seam_call(seam, 0x006f5b30, actor, &[]);
            seam_call(seam, 0x006f8cd0, actor, &[0x400]);
        }
        return;
    }
    if inp.has_target {
        tagged(seam, obj, 75, &[]);
        return;
    }
    if inp.ref_list_head != 0 {
        // data active flag store is a plain field write in canon
        seam_call(seam, 0x00421610, obj, &[inp.ref_list_head]);
        if inp.ref_data_type == 2 {
            if inp.ref_is_ref {
                tagged(seam, obj, 70, &[inp.ref_token]);
            } else {
                let owner = if inp.ref_base_token != 0 && inp.ref_base_type == 0x2a { inp.ref_base_token } else { 0 };
                if owner != 0 {
                    let furn = seam_call(seam, 0x0078cd10, obj, &[owner, 0]);
                    tagged(seam, obj, 70, &[furn]);
                }
            }
            return;
        }
        tagged(seam, obj, 70, &[inp.ref_token]);
        return;
    }
    if inp.has_location {
        let total: f32 = if inp.own_list_count > 0 {
            inp.own_list_count as f32
        } else if inp.region_flags & 1 != 0 {
            f32::MAX // 3.402823466e38f, MAPPING section 5
        } else {
            inp.global_threshold
        };
        st.global_search_flag = true;
        st.search_procedure = 0x12;
        st.search_result = 0;
        seam_call(seam, 0x0043c140, obj, &[inp.region_token, total.to_bits() as i64, total.to_bits() as i64, 0x0074ed80, 0]);
        st.global_search_flag = false;
        st.search_procedure = 0;
        st.search_count = 0;
        tagged(seam, obj, 76, &[]);
    }
    if inp.secondary_count == 0 && inp.ref_list_head == 0 {
        // canon re-tests the reference list emptiness here; with the
        // supplied inputs this is the same empty condition
        if resolve_global(seam, obj, inp, st) {
            return;
        }
        tagged(seam, obj, 74, &[]);
        st.anim_timer = 20.0;
        tagged(seam, obj, 77, &[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_model::Obj;

    fn base() -> EatInputs {
        EatInputs { actor_state: 9, gate_11c: false, actor_ready: true, current_token: 0, current_form_type: 0, allowed_kind: 0, allowed_global: 0, global_form: 0, global_type: 0, list_pick: 0, impact_token: 0, impact_pred: false, anim_timer: 0.0, record_token: 0, record_weapon: 0, package_kind: 0, preferred_token: 0, secondary_count: 0, secondary_head: 0, furniture_usable_seq: vec![], furniture_base_ok: true, rand_value: 0, record_extra: 0, has_target: false, ref_list_head: 0, ref_data_type: 0, ref_token: 0, ref_is_ref: false, ref_base_type: 0, ref_base_token: 0, found_furniture: 0, has_location: false, own_list_count: 0, region_flags: 0, region_token: 0, global_threshold: 42.0, frame_delta: 0.5 }
    }

    fn run(inp: &EatInputs, st: &mut EatState) {
        let mut o = Obj::new(None); let mut a = Obj::new(None);
        let mut seam = |_c: u32, _o: &mut Obj, _args: &[i64]| -> i64 { 0 };
        eat_process(&mut seam, &mut o, &mut a, inp, st);
    }

    #[test]
    fn global_type_weapon() {
        // gate branch, no weapon: global type 0x1d sets weapon and returns
        let mut inp = base();
        inp.actor_state = 0; inp.gate_11c = true; inp.global_type = 0x1d; inp.allowed_global = 77;
        inp.allowed_kind = 1;
        let mut st = EatState { weapon: 0, furniture: 0, anim_timer: 0.0, search_procedure: 0, search_result: 0, search_count: 0, global_search_flag: false };
        run(&inp, &mut st);
        assert_eq!(st.weapon, 77);
        // type 0x2f likewise; other types do not
        inp.global_type = 0x2f;
        let mut st = EatState { weapon: 0, furniture: 0, anim_timer: 0.0, search_procedure: 0, search_result: 0, search_count: 0, global_search_flag: false };
        run(&inp, &mut st);
        assert_eq!(st.weapon, 77);
        inp.global_type = 0x30;
        let mut st = EatState { weapon: 0, furniture: 0, anim_timer: 0.0, search_procedure: 0, search_result: 0, search_count: 0, global_search_flag: false };
        run(&inp, &mut st);
        assert_eq!(st.weapon, 0);
    }

    #[test]
    fn search_total_max() {
        // location search with own count 0 and region flag set uses
        // f32::MAX as the total (checked through the seam argument)
        let mut inp = base();
        inp.actor_state = 0; inp.has_location = true; inp.region_flags = 1;
        let mut seen: Vec<i64> = Vec::new();
        let mut o = Obj::new(None); let mut a = Obj::new(None);
        let mut st = EatState { weapon: 0, furniture: 0, anim_timer: 0.0, search_procedure: 0, search_result: 0, search_count: 0, global_search_flag: false };
        {
            let mut seam = |c: u32, _o: &mut Obj, args: &[i64]| -> i64 {
                if c == 0x0043c140 { seen = args.to_vec(); }
                0
            };
            eat_process(&mut seam, &mut o, &mut a, &inp, &mut st);
        }
        assert_eq!(seen[1], f32::MAX.to_bits() as i64);
        assert_eq!(st.search_procedure, 0);
        assert!(!st.global_search_flag);
    }
}
