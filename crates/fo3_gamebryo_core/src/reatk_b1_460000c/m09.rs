//! m09: 0x0047f1e0, 0x00472f70, 0x00460090, 0x00470fd0, 0x0046ab00.
//! Unidentified callees/constants are named seams; no invented values.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x0047f1e0: worn equipment weight ----

/// Extra stub: worn check seam result.
pub struct ExtraW {
    /// Check seam result for the call.
    pub check_result: bool,
}

/// Entry: form fields plus the extras chain.
pub struct EntryW {
    /// Form type byte.
    pub form_type: u8,
    /// Form identity token.
    pub form_id: usize,
    /// Extras chain (a null item ends the worn scan).
    pub extras: Vec<Option<ExtraW>>,
}

impl EntryW {
    /// Worn scan: walk extras while an item exists; the first extra
    /// whose check seam (flag) passes makes it worn.
    pub fn is_worn(&self, _flag: bool) -> bool {
        for slot in &self.extras {
            match slot {
                Some(extra) => {
                    if extra.check_result {
                        return true;
                    }
                }
                None => break,
            }
        }
        false
    }
}

/// Process stub: the two entry seam results (form ids).
pub struct ProcW {
    /// First entry's form id (seam +0x148).
    pub a_form: Option<usize>,
    /// Second entry's form id (seam +0x14c).
    pub b_form: Option<usize>,
}

/// List of entries (a null item ends the walk).
pub struct ListW {
    /// Nodes in order.
    pub nodes: Vec<Option<EntryW>>,
}

impl ListW {
    /// Empty list.
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// 0x0047f1e0: sum over entries that are worn (flag false) and not
    /// of type 0x29: weight (form weight seam) times count (count seam;
    /// both type arms read it identically in canon). Type 0x18 runs the
    /// cast seam (result discarded, recorded). Type 0x28 compares the
    /// actor process's two entry forms (seams); equal forms force the
    /// count to 1. A null actor in canon is dereferenced in the 0x28
    /// arm (undefined behavior, out of scope); the draft skips the arm
    /// without an actor process.
    pub fn worn_weight(
        &mut self,
        actor_proc: Option<&ProcW>,
        weight_of: &mut dyn FnMut(usize) -> f32,
        count_of: &mut dyn FnMut(usize) -> i32,
        cast_log: &mut Vec<usize>,
    ) -> f32 {
        let mut total = 0.0f32;
        for slot in &self.nodes {
            let item = match slot {
                Some(e) => e,
                None => break,
            };
            if item.is_worn(false) && item.form_type != 0x29 {
                let weight = weight_of(item.form_id);
                let mut count = count_of(item.form_id);
                if item.form_type == 0x18 {
                    cast_log.push(item.form_id);
                } else if item.form_type == 0x28 {
                    if let Some(proc) = actor_proc {
                        if let (Some(a), Some(b)) = (proc.a_form, proc.b_form) {
                            if a == b {
                                count = 1;
                            }
                        }
                    }
                }
                total += count as f32 * weight;
            }
        }
        total
    }
}

impl Default for ListW {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x00472f70: race reset of biped objects ----

/// Biped object record (16 bytes in canon).
#[derive(Clone, Copy, Default)]
pub struct BipObjR {
    /// Parent form token.
    pub parent: Option<usize>,
    /// Model token.
    pub model: Option<usize>,
    /// Scene token.
    pub scene: Option<usize>,
    /// Animation flag.
    pub has_anim: bool,
}

/// Biped animator for the race reset.
pub struct BipedAnimR {
    /// Current objects.
    pub objects: [BipObjR; 20],
    /// Previous objects.
    pub previous: [BipObjR; 20],
    /// Bone flags (5 bones).
    pub bones: [u8; 5],
    /// Whether an actor exists.
    pub actor_present: bool,
    /// Whether the actor node seam returns a node.
    pub actor_node: bool,
}

impl BipedAnimR {
    /// Empty animator.
    pub fn new() -> Self {
        Self {
            objects: [BipObjR::default(); 20],
            previous: [BipObjR::default(); 20],
            bones: [0; 5],
            actor_present: false,
            actor_node: false,
        }
    }

    /// 0x00472f70: a null race returns at once. Compute `empty` (no
    /// previous parent anywhere). With an actor node: copy current
    /// objects into previous (only when empty), zeroing each current
    /// object; without one: zero previous (only when empty) and zero
    /// all current objects. Then for the 3 race slots (table seam
    /// input): when the mapped slot (second table seam input) is -1 or
    /// its bone flag bit 0 is set, equip the race (seam 0x00472ce0)
    /// with the race model (seam) for that slot. Out-of-range table
    /// indices are undefined in canon; the draft indexes directly.
    pub fn reset_for_race(
        &mut self,
        race: Option<usize>,
        sex: i32,
        race_slots: &[i32; 3],
        slot_map: &[i32],
        equip: &mut dyn FnMut(usize, i32),
        race_model: &mut dyn FnMut(usize, i32, i32) -> Option<usize>,
    ) {
        let race = match race {
            Some(r) => r,
            None => return,
        };
        let mut empty = true;
        for i in 0..20 {
            if self.previous[i].parent.is_some() {
                empty = false;
            }
        }
        if self.actor_present && self.actor_node {
            for i in 0..20 {
                if empty {
                    self.previous[i] = self.objects[i];
                }
                self.objects[i] = BipObjR::default();
            }
        } else {
            if empty {
                self.previous = [BipObjR::default(); 20];
            }
            self.objects = [BipObjR::default(); 20];
        }
        for i in 0..3 {
            let slot = race_slots[i];
            let mapped = slot_map[slot as usize];
            if mapped == -1 || (self.bones[mapped as usize] & 1) != 0 {
                let _model = race_model(race, sex, slot);
                equip(race, slot);
            }
        }
    }
}

impl Default for BipedAnimR {
    fn default() -> Self {
        Self::new()
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::p09::*;
