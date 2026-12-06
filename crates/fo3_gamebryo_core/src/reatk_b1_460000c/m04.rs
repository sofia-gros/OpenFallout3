//! m04: 0x00460ed0, 0x004715f0, 0x004781c0, 0x0047f050, 0x00461190.
//! Unidentified callees/constants are named seams; no invented values.

use std::cell::RefCell;
use std::rc::Rc;

// ---- shared TLS context model ----

/// TLS memory-context stub: current tag plus a record of set/restore.
pub struct TlsCtx {
    /// Current tag value.
    pub current: i32,
    /// Recorded values: tag set at entry, restored value at exit.
    pub log: Vec<i32>,
}

impl TlsCtx {
    /// New context with tag 0.
    pub fn new() -> Self {
        Self { current: 0, log: Vec::new() }
    }
    /// Set the tag, returning the saved previous value (guard entry).
    pub fn set(&mut self, tag: i32) -> i32 {
        let saved = self.current;
        self.current = tag;
        self.log.push(tag);
        saved
    }
    /// Restore a saved tag (guard exit).
    pub fn restore(&mut self, saved: i32) {
        self.current = saved;
        self.log.push(saved);
    }
}

impl Default for TlsCtx {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x00460ed0: idle queue enqueue ----

/// Sequence stub.
pub struct SeqS {
    /// Identity token.
    pub id: usize,
    /// Name (used by the log seam).
    pub name: String,
    /// State value.
    pub state: i32,
}

/// Queue entry: section plus optional sequence.
pub struct EntryE {
    /// Section.
    pub section: u32,
    /// Sequence.
    pub sequence: Option<Rc<SeqS>>,
}

/// Owner of the idle queue.
pub struct OwnerE {
    /// Field at +0x04, passed to the entry constructor seam.
    pub field_04: u32,
    /// Per-section sequence ids (14 slots).
    pub section_seqs: [Option<usize>; 14],
    /// Input slot.
    pub input: Option<EntryE>,
    /// Output slots.
    pub output: [Option<EntryE>; 2],
    /// Recorded deactivate seam calls: (section, flag).
    pub deactivate_log: Vec<(u32, bool)>,
    /// Recorded log seam lines (sequence names).
    pub log_lines: Vec<String>,
    /// TLS context (guard tag 0x33).
    pub tls: TlsCtx,
}

impl OwnerE {
    /// Empty owner.
    pub fn new() -> Self {
        Self {
            field_04: 0,
            section_seqs: [None; 14],
            input: None,
            output: [None, None],
            deactivate_log: Vec::new(),
            log_lines: Vec::new(),
            tls: TlsCtx::new(),
        }
    }

    /// 0x00460ed0: under the TLS guard (tag 0x33, restored on every exit
    /// including the early return): if an input entry exists, remap its
    /// section (21 -> 4, 20 -> 1) for the table index; if its sequence is
    /// the registered sequence for that index, states 2 and 5 log (seam)
    /// and return early, otherwise the deactivate seam runs with the
    /// entry's original section. The input then moves to the first free
    /// output slot, or is released via the release seam when both are
    /// full. Finally a new entry is built (seam) with
    /// (idle, section, 1, field_04, 0, 0) into the input slot.
    /// An out-of-range section indexes the table in canon (undefined
    /// behavior, out of scope); the draft treats it as no match.
    pub fn enqueue(
        &mut self,
        idle: u32,
        section: u32,
        make_entry: &mut dyn FnMut(u32, u32) -> EntryE,
        release: &mut dyn FnMut(&mut Option<EntryE>),
    ) {
        let saved = self.tls.set(0x33);
        if self.input.is_some() {
            let (entry_section, seq) = {
                let e = self.input.as_ref().unwrap();
                (e.section, e.sequence.clone())
            };
            let mut index = entry_section;
            match index {
                21 => index = 4,
                20 => index = 1,
                _ => {}
            }
            if let Some(seq) = &seq {
                let registered = self
                    .section_seqs
                    .get(index as usize)
                    .copied()
                    .flatten();
                if registered == Some(seq.id) {
                    match seq.state {
                        2 | 5 => {
                            self.log_lines.push(seq.name.clone());
                            self.tls.restore(saved);
                            return;
                        }
                        _ => {}
                    }
                    self.deactivate_log.push((entry_section, false));
                }
            }
            if self.output[0].is_none() {
                self.output[0] = self.input.take();
            } else if self.output[1].is_none() {
                self.output[1] = self.input.take();
            } else {
                release(&mut self.input);
            }
        }
        let entry = make_entry(idle, section);
        self.input = Some(entry);
        self.tls.restore(saved);
    }
}

impl Default for OwnerE {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x004715f0: biped part loading ----

/// Part stub.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PartP {
    /// Flags byte.
    pub flags: u8,
    /// Identity token.
    pub id: usize,
}

/// Part reference: null, the -1 tombstone, or a real part.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PartRef {
    /// Null pointer.
    Null,
    /// The (Part*)-1 sentinel.
    Tombstone,
    /// A real part.
    Real(PartP),
}

/// Slot: form id plus part.
pub struct SlotP {
    /// Form id.
    pub form_id: i32,
    /// Part reference.
    pub part: PartRef,
}

/// Form stub with a name.
pub struct FormP {
    /// Editor name.
    pub name: String,
}

/// Recorded loader seam call.
#[derive(PartialEq, Debug)]
pub enum LoadCall {
    /// Load by part: (part id, a, b, mode, flag, e, f).
    Part(usize, i32, i32, i32, bool, i32, i32),
    /// Load by name: (name, a, b, mode, flag, e, f).
    Named(String, i32, i32, i32, bool, i32, i32),
}

/// Holder stub: bound object plus identity.
pub struct RefHolder {
    /// Whether the bound object casts to the NPC type.
    pub object_is_npc: bool,
    /// Holder identity token (compared with the player holder global).
    pub holder_id: usize,
}

/// Seams for part loading.
pub struct LoadSeams<'a> {
    /// Queued load seam: (a, b, slot index) -> model token.
    pub load_queued: &'a mut dyn FnMut(i32, i32, i32) -> Option<usize>,
    /// Part resolve seam: (slot index, part id) -> resolved part id.
    pub resolve_part: &'a mut dyn FnMut(i32, usize) -> usize,
    /// Form lookup seam: form id -> form.
    pub lookup_form: &'a mut dyn FnMut(i32) -> Option<FormP>,
    /// Global queue check seam.
    pub queue_check: &'a mut dyn FnMut() -> bool,
    /// The two global booleans of the queued test.
    pub globals: (bool, bool),
    /// Player holder identity token (global).
    pub player_holder_id: usize,
}

/// Owner of 20 part slots.
pub struct OwnerP {
    /// Bound-object holder (+0x2b0).
    pub holder: RefHolder,
    /// Slots.
    pub slots: [SlotP; 20],
    /// Recorded loader seam calls.
    pub loader_log: Vec<LoadCall>,
    /// Recorded finish seam calls: (flags, a, b).
    pub finish_log: Vec<(i32, i32, i32)>,
}

impl OwnerP {
    /// Owner with the given holder id.
    pub fn new(holder_id: usize) -> Self {
        Self {
            holder: RefHolder { object_is_npc: false, holder_id },
            slots: std::array::from_fn(|_| SlotP { form_id: 0, part: PartRef::Null }),
            loader_log: Vec::new(),
            finish_log: Vec::new(),
        }
    }

    /// 0x004715f0: when the bound object is an NPC, walk all 20 slots:
    /// for each real part, accumulate flags |= part.flags & 0xe. Queued
    /// parts (flag bit 0 set, both globals true, queue check seam true)
    /// go through the queued load seam into the local model slot; others
    /// are resolved first when the holder is the player holder (a changed
    /// resolution is loaded too), then loaded directly, and a named load
    /// follows when the slot's form has a non-empty name. At the end the
    /// local model is written out and the finish seam runs with the
    /// accumulated flags.
    pub fn load_parts(&mut self, a: i32, b: i32, seams: &mut LoadSeams) -> Option<usize> {
        let mut sp_model: Option<usize> = None;
        let mut flags: i32 = 0;
        if self.holder.object_is_npc {
            for i in 0..20 {
                let part = match self.slots[i].part {
                    PartRef::Real(p) => p,
                    _ => continue,
                };
                flags |= (part.flags & 0xe) as i32;
                let queued = part.flags & 1 != 0
                    && seams.globals.0
                    && seams.globals.1
                    && (seams.queue_check)();
                if queued {
                    sp_model = (seams.load_queued)(a, b, i as i32);
                } else {
                    if self.holder.holder_id == seams.player_holder_id {
                        let other = (seams.resolve_part)(i as i32, part.id);
                        if other != part.id {
                            self.loader_log.push(LoadCall::Part(other, a, b, 3, true, 0, 0));
                        }
                    }
                    self.loader_log.push(LoadCall::Part(part.id, a, b, 3, true, 0, 0));
                    let form_id = self.slots[i].form_id;
                    if let Some(form) = (seams.lookup_form)(form_id) {
                        if !form.name.is_empty() {
                            self.loader_log.push(LoadCall::Named(form.name, a, b, 3, true, 0, 0));
                        }
                    }
                }
            }
        }
        self.finish_log.push((flags, a, b));
        sp_model
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::p04::*;
