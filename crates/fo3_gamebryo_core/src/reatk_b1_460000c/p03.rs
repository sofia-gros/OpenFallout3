//! p03: split from m03 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x004617a0: animation slot update ----

/// Animation stub with a call log.
pub struct AnimA {
    /// Start time (+0x2c).
    pub start: f32,
    /// End time (+0x30).
    pub end: f32,
    /// Flag at +0x44.
    pub flag: i32,
    /// Payload token at +0x58.
    pub payload: Option<usize>,
    /// Recorded seam calls.
    pub calls: Vec<String>,
}

impl AnimA {
    /// Length: end - start.
    pub fn length(&self) -> f32 {
        self.end - self.start
    }
}

/// Controller stub: records notify seam calls.
pub struct ControllerA {
    /// Recorded (payload, time) calls.
    pub log: Vec<(usize, f32)>,
}

/// Owner of two animation slots.
pub struct OwnerA {
    /// Time offset (+0xd0).
    pub offset_d0: f32,
    /// Computed time (+0xd4).
    pub offset_d4: f32,
    /// Controller.
    pub controller: Option<ControllerA>,
    /// Slots.
    pub anims: [Option<Box<AnimA>>; 2],
    /// First id array (shorts at +0x52).
    pub ids_52: [i16; 6],
    /// Second id array (shorts at +0xa2).
    pub ids_a2: [i16; 6],
    /// Triples at +0x68.
    pub triples: [[i32; 3]; 2],
}

impl OwnerA {
    /// Empty owner.
    pub fn new() -> Self {
        Self {
            offset_d0: 0.0,
            offset_d4: 0.0,
            controller: None,
            anims: [None, None],
            ids_52: [0; 6],
            ids_a2: [0; 6],
            triples: [[0; 3]; 2],
        }
    }

    /// Stop-anim helper: with a controller, a present anim and a nonzero
    /// anim flag, notify the controller (payload, 0.0) when a payload
    /// exists and deactivate the anim (0.0, false). Always: clear the
    /// slot, set both id slots to 0xff and the triple head to -1.
    pub fn stop_anim(&mut self, i: usize) {
        if self.controller.is_some() {
            if let Some(anim) = &mut self.anims[i] {
                if anim.flag != 0 {
                    if let Some(payload) = anim.payload {
                        self.controller.as_mut().unwrap().log.push((payload, 0.0));
                    }
                    anim.calls.push("deactivate:0:false".to_string());
                }
            }
        }
        self.anims[i] = None;
        self.ids_52[i * 3] = 0xff;
        self.ids_a2[i * 3] = 0xff;
        self.triples[i][0] = -1;
    }

    /// 0x004617a0: t == 0 restarts and stops slot 0 (when present) and
    /// returns. Otherwise, an empty slot 0 is started via the start seam
    /// and restarted at (start + offset_d0); a present slot-0 anim with
    /// flag == 1 computes v = length * t + start, stores it, and applies
    /// (v - offset_d0).
    pub fn update(&mut self, t: f32, start: &mut dyn FnMut(&mut OwnerA)) {
        if t == 0.0 {
            if self.anims[0].is_some() {
                self.anims[0].as_mut().unwrap().calls.push("restart:0:true".to_string());
                self.stop_anim(0);
            }
            return;
        }
        if self.anims[0].is_none() {
            start(self);
            if let Some(anim) = &mut self.anims[0] {
                let at = anim.start + self.offset_d0;
                anim.calls.push(format!("restart:{at}:true"));
            }
        }
        let ready = match &self.anims[0] {
            Some(anim) => anim.flag == 1,
            None => false,
        };
        if ready {
            let anim = self.anims[0].as_mut().unwrap();
            let v = anim.length() * t + anim.start;
            self.offset_d4 = v;
            let at = v - self.offset_d0;
            anim.calls.push(format!("apply:{at}:true"));
        }
    }
}

impl Default for OwnerA {
    fn default() -> Self {
        Self::new()
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::q03::*;
