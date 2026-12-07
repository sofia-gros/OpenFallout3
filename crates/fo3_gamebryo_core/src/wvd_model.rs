// Shared object model for the DX1 Process-family drafts.
//
// An object is a word-addressed byte block whose first word is the vtable
// pointer, matching the original 32-bit layout (element size 4 bytes for
// every word access; byte accesses are 1 byte). All offsets in the drafted
// functions are byte offsets taken from the canon body struct declarations.

pub struct VtableLayout {
    pub address: usize,
    pub col: usize,
    pub rtti_name: &'static str,
    pub slots: &'static [usize],
}

impl VtableLayout {
    /// Target of slot `slot` (byte offset = slot * 4, element size 4).
    pub fn slot_target(&self, slot: usize) -> Option<usize> {
        self.slots.get(slot).copied()
    }
    /// Target addressed by a raw byte offset into the vtable.
    /// A byte offset that is not a multiple of 4 has no target.
    pub fn byte_offset_target(&self, byte_offset: usize) -> Option<usize> {
        if byte_offset % 4 != 0 {
            return None;
        }
        self.slot_target(byte_offset / 4)
    }
}

pub const OBJ_WORDS: usize = 0x400; // 0x1000 bytes of word-addressed storage

#[derive(Clone)]
pub struct Obj {
    pub words: [u32; OBJ_WORDS],
    /// The layout of the vtable this object's first word points at, when the
    /// class is one of the proven layouts; None models an unproven vtable.
    pub layout: Option<&'static VtableLayout>,
}

impl Obj {
    pub fn new(layout: Option<&'static VtableLayout>) -> Self {
        let mut o = Obj { words: [0; OBJ_WORDS], layout };
        if let Some(l) = layout {
            o.words[0] = l.address as u32;
        }
        o
    }
    pub fn word(&self, byte_off: usize) -> u32 {
        self.words[byte_off / 4]
    }
    pub fn set_word(&mut self, byte_off: usize, v: u32) {
        self.words[byte_off / 4] = v;
    }
    pub fn f32_at(&self, byte_off: usize) -> f32 {
        f32::from_bits(self.words[byte_off / 4])
    }
    pub fn set_f32(&mut self, byte_off: usize, v: f32) {
        self.words[byte_off / 4] = v.to_bits();
    }
    pub fn byte(&self, byte_off: usize) -> u8 {
        let w = self.words[byte_off / 4];
        (w >> ((byte_off % 4) * 8)) as u8
    }
    pub fn set_byte(&mut self, byte_off: usize, v: u8) {
        let shift = (byte_off % 4) * 8;
        let idx = byte_off / 4;
        self.words[idx] = (self.words[idx] & !(0xffu32 << shift)) | ((v as u32) << shift);
    }
    pub fn u16_at(&self, byte_off: usize) -> u16 {
        let w = self.words[byte_off / 4];
        (w >> ((byte_off % 4) * 8)) as u16
    }
    pub fn set_u16(&mut self, byte_off: usize, v: u16) {
        let shift = (byte_off % 4) * 8;
        let idx = byte_off / 4;
        self.words[idx] = (self.words[idx] & !(0xffffu32 << shift)) | ((v as u32) << shift);
    }
    /// Resolve a virtual dispatch through this object's proven layout.
    /// Returns the target address recorded in the layout, or None when the
    /// layout is unproven or the slot is out of range (named-seam case:
    /// callers must not invent a target).
    pub fn dispatch_target(&self, byte_offset: usize) -> Option<usize> {
        self.layout?.byte_offset_target(byte_offset)
    }
}

/// A named seam call: (callee address or dispatch target address, args).
/// The seam is supplied by the caller; the drafted body never invents a
/// callee's behaviour, it only fixes the order and arguments of calls.
pub type Seam<'a> = &'a mut dyn FnMut(u32, &mut Obj, &[i64]) -> i64;

/// Call through a seam with the callee's canon address.
pub fn seam_call(seam: Seam, callee: u32, obj: &mut Obj, args: &[i64]) -> i64 {
    seam(callee, obj, args)
}

/// Virtual dispatch: resolve the target through the proven layout first,
/// then call the seam with the resolved target address. When the layout
/// cannot resolve the offset, the seam is called with target 0, which the
/// seam owner treats as the unproven-dispatch named seam.
pub fn vdispatch(seam: Seam, obj: &mut Obj, byte_offset: usize, args: &[i64]) -> i64 {
    let target = obj.dispatch_target(byte_offset).unwrap_or(0) as u32;
    seam(target, obj, args)
}

/// Named seams for callees whose address is not stated in the canon body
/// (imported OS entry points and methods named but not addressed there).
/// The seam owner binds these to the real callee at integration time.
pub const SEAM_ENTER_CRITICAL_SECTION: u32 = 0xFFFF_0001;
pub const SEAM_LEAVE_CRITICAL_SECTION: u32 = 0xFFFF_0002;
pub const SEAM_UNRESOLVED: u32 = 0;
/// Named seam for a class construction step (`new X` after allocation):
/// the canon body shows the constructor inline, so it has no separate
/// address; the seam owner binds it to the class constructor.
pub const SEAM_CONSTRUCT: u32 = 0xFFFF_0003;

/// Alignment arithmetic shared by the aligned-allocation bodies: the raw
/// block is advanced by `0x10 - (raw & 0xf)` and the pad byte is stored at
/// block[-1] (a store into the raw block header, outside the object model;
/// recorded as a premise in MAPPING.md).
pub fn aligned_block(raw: i64) -> i64 {
    raw + (0x10 - (raw & 0xf))
}
