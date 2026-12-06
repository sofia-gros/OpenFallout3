// Group H5: interaction bodies 0x0072bcb0, 0x00735f80.
// Derivations: MAPPING.md sections 2.9, 2.12.
// Named-seam tags (MAPPING section 3): 10=GlobalFlagWrite 11=SetStateAnim
// 12=GetBase 13=BypassRequirement 14=HandleBypass 15=Initialize
// 16=InitializeFlags 17=SetManager 18=FirstStat 19=SecondStat
// 20=ApplyRequirement 21=HandleFailure 22=GetEligibility 23=ApplyFallback
// 24=SetEnabled 25=Complete 31=GetStateObj 32=Special 33=TargetType
// 34=Terminal 35=FormValid 36=UpdateEntry 37=Invoke 38=Notify
// 39=OwnerPredicate 40=Activate 41=Use 42=Select 43=Interact.

use crate::process_model::{seam_call, vdispatch, Obj, Seam};
use crate::process_named_seams::tagged;

/// Inputs for 0x0072bcb0 supplied by the caller (manager presence, the
/// related form token and the base flags word are field/global reads).
pub struct RequirementInputs {
    pub has_manager: bool,
    pub related_token: i64, // 0 = no related form
    pub base_flags: u32,
    pub base_type: i64, // type word of the (possibly updated) base; -1 = none
    pub threshold_const: f32, // global float used when there is no related form
}

/// 0x0072bcb0: requirement check (MAPPING 2.9). Seam contract for the
/// stat call 0x004edbf0: the seam returns the stat value's f32 bits in
/// the low 32 bits of the result.
pub fn check_requirement(seam: Seam, proc: &mut Obj, actor: &mut Obj, inputs: &RequirementInputs) {
    let base = tagged(seam, proc, 12, &[]);
    if tagged(seam, actor, 13, &[]) != 0 {
        tagged(seam, proc, 14, &[1]); // HandleBypass(actor, true) modelled on proc with actor token in args below
        return;
    }
    let mut has_manager = inputs.has_manager;
    if !has_manager {
        tagged(seam, proc, 15, &[1]);
    }
    tagged(seam, proc, 16, &[1, 0]); // InitializeFlags(actor, false)
    if !has_manager && inputs.related_token != 0 {
        let mgr = seam_call(seam, 0x005ad6c0, actor, &[inputs.related_token]);
        tagged(seam, proc, 17, &[mgr]);
        has_manager = true;
    }
    let _ = has_manager;
    let first = tagged(seam, proc, 18, &[]);
    let second = tagged(seam, proc, 19, &[]);
    if first == 0 && second == 0 {
        tagged(seam, proc, 14, &[1]);
        return;
    }
    let required = seam_call(seam, 0x005a5690, actor, &[base]) as f32;
    let threshold = if inputs.related_token != 0 {
        seam_call(seam, 0x004a0890, actor, &[inputs.related_token]) as f32
    } else {
        inputs.threshold_const
    };
    let passed = if second != 0 {
        let current = f32::from_bits(seam_call(seam, 0x004edbf0, actor, &[second, 0, 0]) as u32);
        current > required
    } else {
        let current = f32::from_bits(seam_call(seam, 0x004edbf0, actor, &[first, 0, 0]) as u32);
        current < threshold
    };
    if passed {
        tagged(seam, proc, 20, &[first, 1, 1, 0, 0, second, threshold.to_bits() as i64, required.to_bits() as i64]);
        let updated = tagged(seam, proc, 12, &[]);
        if updated != 0 && inputs.base_type == 0x16 && first != 0 {
            seam_call(seam, 0x007ed610, actor, &[first]);
        }
    } else if seam_call(seam, 0x006f8d70, actor, &[]) == 0 {
        tagged(seam, proc, 21, &[1]); // HandleFailure(actor)
        let eligibility = tagged(seam, actor, 22, &[]);
        if eligibility != 0 && seam_call(seam, 0x0045e180, actor, &[eligibility]) != 0 {
            tagged(seam, proc, 23, &[1, 0, 2, 1, 0, 1]); // ApplyFallback
        }
    } else {
        let flags = inputs.base_flags;
        let force = (flags >> 2) & 1;
        let alt = (flags >> 1) & 1;
        if force == 0 && alt == 0 {
            return;
        }
        tagged(seam, proc, 21, &[1]);
        tagged(seam, proc, 24, &[1]); // SetEnabled(true)
        tagged(seam, proc, 14, &[1]); // HandleBypass(actor, true)
        tagged(seam, proc, 25, &[1, 0]); // Complete(actor, false)
    }
}

/// One list entry for 0x00735f80, pre-read by the caller in canon order.
pub struct InteractEntry {
    pub form_token: i64, // 0 = no form
    pub form_valid: bool,
    pub handled: bool,
    pub mode: i64,
    pub owner_is_player: bool,
    pub base_token: i64,   // 0 = no base
    pub base_kind: i64,    // -1 when no base
    pub count_value: f32,  // result of the count call when reached
}

/// Inputs for 0x00735f80 supplied by the caller.
pub struct InteractInputs {
    pub player_token: i64,
    pub player_flags_5dc: u32,
    pub target_type: i64,
    pub target_base: i64,
    pub target_is_player: bool,
    pub gate_closed: bool, // result of the 0x0054d490 predicate on the 0x006f5800 object
    pub owner_predicate: bool,
    pub extra_type_byte: i64, // byte at 0x20 of the target extra; -1 when no extra
    pub extra_present: bool,
    pub use_result: bool,
    pub state_extra_token: i64, // 0 = owner extra call returns null
    pub entries: Vec<InteractEntry>,
}

/// 0x00735f80: interaction resolution (MAPPING 2.12).
pub fn resolve_interaction(seam: Seam, proc: &mut Obj, target: &mut Obj, owner: &mut Obj, inputs: &InteractInputs) {
    let _state = tagged(seam, proc, 31, &[]);
    seam_call(seam, 0x005ad6c0, owner, &[]);
    seam_call(seam, 0x0040bdd0, target, &[]);
    let owner_is_player = owner.word(0) as i64 == inputs.player_token;
    if owner_is_player && (inputs.player_flags_5dc & 8) != 0 {
        tagged(seam, proc, 32, &[1]);
        return;
    }
    let ttype = tagged(seam, target, 33, &[]);
    if ttype != 0 && (ttype == 4 || ttype == 9) {
        tagged(seam, proc, 34, &[]);
        return;
    }
    seam_call(seam, 0x006f5800, target, &[]);
    if !inputs.gate_closed {
        let mut has_special = false;
        let mut success = false;
        let mut all_allowed = true;
        for entry in &inputs.entries {
            let valid = entry.form_token != 0 && entry.form_valid;
            if !entry.handled {
                tagged(seam, proc, 36, &[1, 1, entry.form_token]);
            }
            if entry.handled {
                all_allowed = false;
            } else {
                let mode = entry.mode;
                if (mode == 0 || mode == 1) && entry.owner_is_player {
                    let special_base = if entry.base_token != 0 && entry.base_kind == 8 { entry.base_token } else { 0 };
                    if mode == 1
                        || inputs.target_base == entry.base_token
                        || (special_base != 0 && entry.count_value > -1.0f32)
                    {
                        has_special = true;
                    }
                }
            }
            if !success {
                let mut temp: i64 = 0;
                if entry.mode > 2 {
                    if valid && seam_call(seam, 0x00710630, target, &[1, 0, temp, 0]) != 0 {
                        success = true;
                    }
                } else if seam_call(seam, 0x00710630, target, &[1, 0, temp, 0]) != 0 {
                    success = true;
                }
                temp = 0;
                let _ = temp;
            }
        }
        if success {
            seam_call(seam, 0x00704050, target, &[0]);
            tagged(seam, proc, 37, &[1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
            return;
        }
        if all_allowed {
            if has_special {
                tagged(seam, proc, 38, &[1, 3]);
                return;
            }
            if inputs.owner_predicate {
                seam_call(seam, 0x00704050, target, &[0]);
                let s = seam_call(seam, 0x0040bf60, owner, &[]);
                if s != 0 {
                    seam_call(seam, 0x007f3270, owner, &[0]);
                    // canon adds 0.0 to the float at the head of s's list:
                    // the value is unchanged and the write is kept as a
                    // no-op on the model (documented in MAPPING 2.12).
                }
                tagged(seam, proc, 40, &[s]);
                return;
            }
            tagged(seam, proc, 38, &[1, 2]);
            return;
        }
        if !owner_is_player {
            if !inputs.extra_present || inputs.extra_type_byte != 4 || !inputs.use_result {
                tagged(seam, proc, 38, &[1, 4]);
                return;
            }
        }
        if owner_is_player && inputs.owner_predicate {
            tagged(seam, proc, 42, &[inputs.player_token]);
            tagged(seam, proc, 43, &[1, 0, 0x101, 0]);
            return;
        }
        tagged(seam, proc, 38, &[1, 4]);
        return;
    }
    tagged(seam, proc, 38, &[1, 1]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn requirement_compare_equal_fails() {
        // second != 0: current == required -> not > -> fail path.
        // first == 0: current == threshold -> not < -> fail path.
        for second in [3i64, 0] {
            let tags = RefCell::new(Vec::new());
            let mut seam = |callee: u32, _: &mut Obj, args: &[i64]| -> i64 {
                match callee {
                    0 => {
                        tags.borrow_mut().push(args[0]);
                        match args[0] {
                            18 => {
                                if second != 0 {
                                    0
                                } else {
                                    5
                                }
                            }
                            19 => second,
                            _ => 0,
                        }
                    }
                    0x005a5690 => 10, // required = 10.0
                    0x004a0890 => 20, // threshold = 20.0 (unused here: no related)
                    0x004edbf0 => {
                        if second != 0 {
                            10.0f32.to_bits() as i64 // current == required
                        } else {
                            7.5f32.to_bits() as i64 // current=7.5 < threshold_const 7.5? equal below
                        }
                    }
                    0x006f8d70 => 0,
                    _ => 0,
                }
            };
            let mut proc = Obj::new(None);
            let mut actor = Obj::new(None);
            let inputs = RequirementInputs {
                has_manager: true,
                related_token: 0,
                base_flags: 0,
                base_type: -1,
                threshold_const: 7.5,
            };
            check_requirement(&mut seam, &mut proc, &mut actor, &inputs);
            // fail path with 0x006f8d70 == 0 -> HandleFailure tag 21
            assert!(tags.borrow().contains(&21), "second={second}");
            assert!(!tags.borrow().contains(&20), "second={second}");
        }
    }

    #[test]
    fn requirement_flag_bits_gate() {
        // !passed and the busy predicate true: flags 0b000 -> early return
        // (no tags 21/24/14/25); flags 0b100 -> full completion sequence.
        for (flags, expect_complete) in [(0u32, false), (0b100, true), (0b010, true)] {
            let tags = RefCell::new(Vec::new());
            let mut seam = |callee: u32, _: &mut Obj, args: &[i64]| -> i64 {
                match callee {
                    0 => {
                        tags.borrow_mut().push(args[0]);
                        match args[0] {
                            18 => 5,
                            19 => 0,
                            _ => 0,
                        }
                    }
                    0x005a5690 => 10,
                    0x004edbf0 => 99.0f32.to_bits() as i64, // current 99 !< 7.5 -> fail
                    0x006f8d70 => 1,
                    _ => 0,
                }
            };
            let mut proc = Obj::new(None);
            let mut actor = Obj::new(None);
            let inputs = RequirementInputs {
                has_manager: true,
                related_token: 0,
                base_flags: flags,
                base_type: -1,
                threshold_const: 7.5,
            };
            check_requirement(&mut seam, &mut proc, &mut actor, &inputs);
            assert_eq!(tags.borrow().contains(&25), expect_complete, "flags={flags}");
        }
    }

    #[test]
    fn interact_mode_branches() {
        // entry mode 3 (>2) with invalid form -> no success call effect;
        // mode 2 entry -> success via the <=2 path when the seam answers 1.
        let calls = RefCell::new(0usize);
        let mut seam = |callee: u32, _: &mut Obj, _: &[i64]| -> i64 {
            match callee {
                0x00710630 => {
                    *calls.borrow_mut() += 1;
                    1
                }
                _ => 0,
            }
        };
        let mut proc = Obj::new(None);
        let mut target = Obj::new(None);
        let mut owner = Obj::new(None);
        let inputs = InteractInputs {
            player_token: 999,
            player_flags_5dc: 0,
            target_type: 0,
            target_base: 0,
            target_is_player: false,
            gate_closed: false,
            owner_predicate: false,
            extra_type_byte: -1,
            extra_present: false,
            use_result: false,
            state_extra_token: 0,
            entries: vec![InteractEntry {
                form_token: 0,
                form_valid: false,
                handled: false,
                mode: 2,
                owner_is_player: false,
                base_token: 0,
                base_kind: -1,
                count_value: 0.0,
            }],
        };
        resolve_interaction(&mut seam, &mut proc, &mut target, &mut owner, &inputs);
        assert_eq!(*calls.borrow(), 1); // success call was made on the <=2 path
    }

}
