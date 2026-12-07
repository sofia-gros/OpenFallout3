//! Constructor for the targeting combat procedure object (canon file
//! f3blk_007e0000_o2.cpp, ledger-G022 line 263).
//!
//! The object layout is fixed by the canon structure definitions in the
//! same body: a base procedure part occupying offsets 0x00..0x80 and the
//! derived part at 0x80..0x9c. Word offsets used below:
//! procedure code at 0x18, flags word at 0x1c, target-object handle at
//! 0x30, derived float value at 0x80, derived words at 0x84, 0x88, 0x8c,
//! 0x90, 0x94 and 0x98.
//!
//! Every callee that is not yet ported (base construction, the mode
//! setter, heap allocation, the location-object and target-object
//! life cycles, and the registration calls on this object) is received
//! through the seam closures in `ProcedureSeams`, in the exact order the
//! canon body performs them. The body's own stores, flag updates and
//! call order are reproduced literally.

/// Field-bag model of the procedure object: 0x9c bytes as 39 words.
/// Handles to other objects are stored as opaque word values, matching
/// the pointer-width widening convention of the port.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcedureObject {
    pub words: [u32; 39],
}

impl Default for ProcedureObject {
    fn default() -> Self {
        Self { words: [0; 39] }
    }
}

impl ProcedureObject {
    pub fn word_at(&self, offset: usize) -> u32 {
        self.words[offset / 4]
    }

    pub fn set_word(&mut self, offset: usize, value: u32) {
        self.words[offset / 4] = value;
    }

    pub fn set_i32(&mut self, offset: usize, value: i32) {
        self.set_word(offset, value as u32);
    }

    pub fn set_f32(&mut self, offset: usize, value: f32) {
        self.set_word(offset, value.to_bits());
    }
}

/// Byte size of the location sub-object built during construction
/// (three words).
pub const LOCATION_OBJECT_SIZE: usize = 0x0c;

/// Byte size of the target sub-object built during construction
/// (four words).
pub const TARGET_OBJECT_SIZE: usize = 0x10;

/// Seam closures for every not-yet-ported callee of the constructor.
/// Each closure stands for exactly one canon call, and the constructor
/// invokes them in canon order.
pub struct ProcedureSeams<'a> {
    /// Base procedure construction; runs before any derived store.
    pub construct_base: &'a mut dyn FnMut(&mut ProcedureObject),
    /// Mode setter on this object, called with the constant 0x17.
    pub set_mode: &'a mut dyn FnMut(&mut ProcedureObject, i32),
    /// Heap allocation; returns an opaque handle for the new object.
    pub allocate: &'a mut dyn FnMut(usize) -> u32,
    /// Heap release of a previously allocated handle.
    pub release: &'a mut dyn FnMut(u32),
    /// Location sub-object construction on a fresh handle.
    pub construct_location: &'a mut dyn FnMut(u32),
    /// Location sub-object initialisation with the reference handle.
    pub init_location: &'a mut dyn FnMut(u32, u32),
    /// Registration of the location sub-object on this object.
    pub register_location: &'a mut dyn FnMut(&mut ProcedureObject, u32),
    /// Location sub-object destruction (the deleting half of the
    /// canon delete expression; the heap release is separate).
    pub destroy_location: &'a mut dyn FnMut(u32),
    /// Target sub-object construction on a fresh handle.
    pub construct_target: &'a mut dyn FnMut(u32),
    /// Registration of the target sub-object on this object. The
    /// canon callee stores the handle into this object's target slot
    /// (offset 0x30); seam implementations mirror that store so the
    /// later target calls read the same handle the canon body reads.
    pub register_target: &'a mut dyn FnMut(&mut ProcedureObject, u32),
    /// Target sub-object destruction (deleting half of the canon
    /// delete expression).
    pub destroy_target: &'a mut dyn FnMut(u32),
    /// Target call with an integer argument (canon passes 0).
    pub target_set_value: &'a mut dyn FnMut(u32, i32),
    /// Target call with the reference handle.
    pub target_set_ref: &'a mut dyn FnMut(u32, u32),
    /// Target call with an unsigned argument (canon passes 0x80).
    pub target_setup: &'a mut dyn FnMut(u32, u32),
}

/// Runs the canon constructor trace on `obj`.
///
/// Store and call order, exactly as the canon body performs it:
/// base construction; value = 0.0, word 0x84 = 0, word 0x88 = a,
/// word 0x8c = b; mode setter with 0x17; flags |= 2; flags |= 4;
/// build the location sub-object (allocate, construct, initialise
/// with `ref_handle`), register it, then delete it (destroy, release);
/// build the target sub-object (allocate, construct), register it,
/// then delete it (destroy, release); procedure code = 0x14; target
/// calls with 0, with `ref_handle`, and with 0x80, each addressed to
/// the handle read back from this object's target slot; finally
/// word 0x90 = -1, word 0x94 = c, word 0x98 = 0.
pub fn construct_targeting_procedure(
    obj: &mut ProcedureObject,
    ref_handle: u32,
    a: i32,
    b: i32,
    c: i32,
    seams: &mut ProcedureSeams<'_>,
) {
    (seams.construct_base)(obj);
    obj.set_f32(0x80, 0.0);
    obj.set_i32(0x84, 0);
    obj.set_i32(0x88, a);
    obj.set_i32(0x8c, b);
    (seams.set_mode)(obj, 0x17);
    let flags = obj.word_at(0x1c);
    obj.set_word(0x1c, flags | 2);
    let flags = obj.word_at(0x1c);
    obj.set_word(0x1c, flags | 4);

    let location = (seams.allocate)(LOCATION_OBJECT_SIZE);
    (seams.construct_location)(location);
    (seams.init_location)(location, ref_handle);
    (seams.register_location)(obj, location);
    (seams.destroy_location)(location);
    (seams.release)(location);

    let target = (seams.allocate)(TARGET_OBJECT_SIZE);
    (seams.construct_target)(target);
    (seams.register_target)(obj, target);
    (seams.destroy_target)(target);
    (seams.release)(target);

    obj.set_i32(0x18, 0x14);
    let target = obj.word_at(0x30);
    (seams.target_set_value)(target, 0);
    (seams.target_set_ref)(target, ref_handle);
    (seams.target_setup)(target, 0x80);
    obj.set_i32(0x90, -1);
    obj.set_i32(0x94, c);
    obj.set_i32(0x98, 0);
}
