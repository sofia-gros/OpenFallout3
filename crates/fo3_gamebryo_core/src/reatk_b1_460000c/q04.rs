//! q04: split from p04 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x00461190: process shutdown sequence ----

/// Reference-counted object stub.
pub struct RefObjP {
    /// Reference count.
    pub refs: i32,
    /// Whether the delete seam fired.
    pub deleted: bool,
}

/// Smart-pointer slot with canon Release semantics.
pub struct RefSlot {
    /// Held object.
    pub target: Option<Rc<RefCell<RefObjP>>>,
}

impl RefSlot {
    /// Release: decrement the count, delete at zero (recorded), clear.
    pub fn release(&mut self) {
        if let Some(obj) = self.target.take() {
            let mut o = obj.borrow_mut();
            o.refs -= 1;
            if o.refs == 0 {
                o.deleted = true;
            }
        }
    }
}

/// Animation stub for the shutdown stop-anim helper.
pub struct AnimP {
    /// Flag at +0x44.
    pub flag: i32,
    /// Payload token at +0x58.
    pub payload: Option<usize>,
    /// Recorded stop seam calls: (time, flags).
    pub stop_log: Vec<(f32, i32)>,
}

/// Controller stub for shutdown.
pub struct ControllerP {
    /// Recorded notify seam calls: (payload, time).
    pub notify_log: Vec<(usize, f32)>,
    /// Recorded update seam calls (times).
    pub update_log: Vec<f32>,
}

/// Seams for the shutdown sequence.
pub struct ProcSeams {
    /// Global state seam.
    pub state: Box<dyn FnMut() -> i32>,
    /// Slot stop seam: (slot, time).
    pub stop_slot: Box<dyn FnMut(i32, f32)>,
    /// Reset seam.
    pub reset: Box<dyn FnMut()>,
    /// Ref release helper seam (takes the slot).
    pub release_ref: Box<dyn FnMut(&mut RefSlot)>,
    /// Self clear seam (0x004610b0, drafted in m06).
    pub clear: Box<dyn FnMut()>,
    /// Self mode seam: (value).
    pub set_mode: Box<dyn FnMut(i32)>,
    /// Global notify seam: (value).
    pub global: Box<dyn FnMut(i32)>,
}

/// Process being shut down.
pub struct Process {
    /// Flag at +0x114.
    pub flag_114: bool,
    /// Field at +0x08, passed to the global seam.
    pub field_08: i32,
    /// Animation slots.
    pub anims: [Option<Box<AnimP>>; 2],
    /// First id array.
    pub ids_54: [i16; 6],
    /// Second id array.
    pub ids_a4: [i16; 6],
    /// Triples.
    pub triples: [[i32; 3]; 2],
    /// Controller.
    pub controller: Option<ControllerP>,
    /// First ref slot (+0x118).
    pub ref1: RefSlot,
    /// Second ref slot (+0x11c).
    pub ref2: RefSlot,
}

impl Process {
    /// Empty process.
    pub fn new() -> Self {
        Self {
            flag_114: false,
            field_08: 0,
            anims: [None, None],
            ids_54: [0; 6],
            ids_a4: [0; 6],
            triples: [[0; 3]; 2],
            controller: None,
            ref1: RefSlot { target: None },
            ref2: RefSlot { target: None },
        }
    }

    /// Stop-anim helper (same shape as m03 0x004617a0 but the anim stop
    /// seam takes (time, flags) = (0.0, 0)).
    pub fn stop_anim(&mut self, i: usize) {
        if self.controller.is_some() {
            if let Some(anim) = &mut self.anims[i] {
                if anim.flag != 0 {
                    if let Some(payload) = anim.payload {
                        self.controller.as_mut().unwrap().notify_log.push((payload, 0.0));
                    }
                    anim.stop_log.push((0.0, 0));
                }
            }
        }
        self.anims[i] = None;
        self.ids_54[i * 3] = 0xff;
        self.ids_a4[i * 3] = 0xff;
        self.triples[i][0] = -1;
    }

    /// 0x00461190: exact seam call order: when the state seam is not 1,
    /// stop slot 7, and slot 0 unless flag_114; stop slot 1; when the
    /// state seam is not 1, stop slot 2; stop slots 3, 5, 6; stop-anim
    /// slot 0; reset seam; for each ref slot: release-helper seam when
    /// present, then Release; clear slot 1's anim directly; stop-anim
    /// slot 1; controller update seam (0.0) when a controller exists;
    /// global seam with field_08; self clear seam; self mode seam (1).
    pub fn shutdown(&mut self, seams: &mut ProcSeams) {
        if (seams.state)() != 1 {
            (seams.stop_slot)(7, 0.0);
            if !self.flag_114 {
                (seams.stop_slot)(0, 0.0);
            }
        }
        (seams.stop_slot)(1, 0.0);
        if (seams.state)() != 1 {
            (seams.stop_slot)(2, 0.0);
        }
        (seams.stop_slot)(3, 0.0);
        (seams.stop_slot)(5, 0.0);
        (seams.stop_slot)(6, 0.0);
        self.stop_anim(0);
        (seams.reset)();
        if self.ref1.target.is_some() {
            (seams.release_ref)(&mut self.ref1);
        }
        self.ref1.release();
        if self.ref2.target.is_some() {
            (seams.release_ref)(&mut self.ref2);
        }
        self.ref2.release();
        // +0xfc is slot 1's anim pointer in the union layout: cleared directly.
        self.anims[1] = None;
        self.stop_anim(1);
        if let Some(c) = &mut self.controller {
            c.update_log.push(0.0);
        }
        (seams.global)(self.field_08);
        (seams.clear)();
        (seams.set_mode)(1);
    }
}

impl Default for Process {
    fn default() -> Self {
        Self::new()
    }
}
