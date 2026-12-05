//! Actor AI process state: the field-access layer of the actor
//! process hierarchy and the actor objects interleaved with it.
//!
//! Each struct carries only the fields proven by the accessor
//! bodies that read them, at the exact byte offsets those bodies
//! use. Every accessor below is a single field load with the width
//! and extension its body performs: byte loads return the byte,
//! signed byte and word loads sign-extend where the body does,
//! float loads return the 32-bit float, and dword loads return the
//! dword (signed or unsigned, as each body's declared result is).
//! The constant members ignore their arguments exactly as the
//! originals do; their argument lists reproduce the originals'
//! stack-argument counts. One base-process member returns the float
//! constant the original loads from its data section: the bit
//! pattern of the most negative finite `f32`.


/// Base level of the actor AI process hierarchy. Its proven members are all constant returns, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct BaseProcessState;

impl BaseProcessState {
    /// Constant float member: ignores its arguments and returns the most negative finite float (bit pattern 0xff7f_ffff), the value the original loads from its data section.
    pub fn constant_negative_float_max(&self, _arg0: i32, _arg1: i32) -> f32 {
        f32::from_bits(0xff7f_ffff)
    }
    /// Constant integer member: ignores its arguments and returns 257 (0x101).
    pub fn constant_int_257(&self, _arg0: i32, _arg1: i32, _arg2: i32, _arg3: i32, _arg4: i32, _arg5: i32) -> i32 {
        0x101
    }
    /// Constant float member: ignores its arguments and returns 0.0.
    pub fn constant_float_zero(&self, _arg0: i32, _arg1: i32, _arg2: i32) -> f32 {
        0.0
    }
    /// Constant float member: ignores its two arguments and returns 0.0.
    pub fn constant_float_zero_two_args(&self, _arg0: i32, _arg1: i32) -> f32 {
        0.0
    }
}

/// Per-actor AI state owned by the LowProcess level.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LowProcessState {
    _pad_0x0: [u8; 88],
    /// Field at byte offset 0x58.
    pub field_0x58: i32,
    _pad_0x5c: [u8; 72],
    /// Field at byte offset 0xa4.
    pub field_0xa4: f32,
    _pad_0xa8: [u8; 4],
    /// Field at byte offset 0xac.
    pub field_0xac: f32,
}

impl Default for LowProcessState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl LowProcessState {
    /// Dword field at byte offset 0x58.
    pub fn field_0x58(&self) -> i32 {
        self.field_0x58
    }
    /// Float field at byte offset 0xa4.
    pub fn field_0xa4(&self) -> f32 {
        self.field_0xa4
    }
    /// Float field at byte offset 0xac.
    pub fn field_0xac(&self) -> f32 {
        self.field_0xac
    }
}

/// Per-actor AI state owned by the MiddleHighProcess level.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MiddleHighProcessState {
    _pad_0x0: [u8; 224],
    /// Field at byte offset 0xe0.
    pub field_0xe0: u8,
    _pad_0xe1: [u8; 43],
    /// Field at byte offset 0x10c.
    pub field_0x10c: i32,
    _pad_0x110: [u8; 4],
    /// Field at byte offset 0x114.
    pub field_0x114: i32,
    _pad_0x118: [u8; 12],
    /// Field at byte offset 0x124.
    pub field_0x124: u8,
    /// Field at byte offset 0x125.
    pub field_0x125: u8,
    /// Field at byte offset 0x126.
    pub field_0x126: u8,
    /// Field at byte offset 0x127.
    pub field_0x127: u8,
    /// Field at byte offset 0x128.
    pub field_0x128: u8,
    _pad_0x129: [u8; 11],
    /// Field at byte offset 0x134.
    pub field_0x134: u8,
    /// Field at byte offset 0x135.
    pub field_0x135: u8,
    _pad_0x136: [u8; 2],
    /// Field at byte offset 0x138.
    pub field_0x138: i32,
    /// Field at byte offset 0x13c.
    pub field_0x13c: i8,
    _pad_0x13d: [u8; 7],
    /// Field at byte offset 0x144.
    pub field_0x144: u8,
    _pad_0x145: [u8; 3],
    /// Field at byte offset 0x148.
    pub field_0x148: i32,
    _pad_0x14c: [u8; 12],
    /// Field at byte offset 0x158.
    pub field_0x158: i32,
    /// Field at byte offset 0x15c.
    pub field_0x15c: i32,
    /// Field at byte offset 0x160.
    pub field_0x160: i32,
    /// Field at byte offset 0x164.
    pub field_0x164: i32,
    /// Field at byte offset 0x168.
    pub field_0x168: u8,
    _pad_0x169: [u8; 3],
    /// Field at byte offset 0x16c.
    pub field_0x16c: u32,
    /// Field at byte offset 0x170.
    pub field_0x170: f32,
    /// Field at byte offset 0x174.
    pub field_0x174: f32,
    _pad_0x178: [u8; 4],
    /// Field at byte offset 0x17c.
    pub field_0x17c: u8,
    _pad_0x17d: [u8; 11],
    /// Field at byte offset 0x188.
    pub field_0x188: u8,
    _pad_0x189: [u8; 2],
    /// Field at byte offset 0x18b.
    pub field_0x18b: i8,
    /// Field at byte offset 0x18c.
    pub field_0x18c: u8,
    /// Field at byte offset 0x18d.
    pub field_0x18d: u8,
    _pad_0x18e: [u8; 14],
    /// Field at byte offset 0x19c.
    pub field_0x19c: u8,
    /// Field at byte offset 0x19d.
    pub field_0x19d: u8,
    _pad_0x19e: [u8; 2],
    /// Field at byte offset 0x1a0.
    pub field_0x1a0: i32,
    /// Field at byte offset 0x1a4.
    pub field_0x1a4: i32,
    _pad_0x1a8: [u8; 4],
    /// Field at byte offset 0x1ac.
    pub field_0x1ac: i32,
    _pad_0x1b0: [u8; 8],
    /// Field at byte offset 0x1b8.
    pub field_0x1b8: i32,
    _pad_0x1bc: [u8; 4],
    /// Field at byte offset 0x1c0.
    pub field_0x1c0: i32,
    _pad_0x1c4: [u8; 12],
    /// Field at byte offset 0x1d0.
    pub field_0x1d0: f32,
    /// Field at byte offset 0x1d4.
    pub field_0x1d4: f32,
    /// Field at byte offset 0x1d8.
    pub field_0x1d8: u8,
    /// Field at byte offset 0x1d9.
    pub field_0x1d9: u8,
    /// Field at byte offset 0x1da.
    pub field_0x1da: u8,
    _pad_0x1db: [u8; 61],
    /// Field at byte offset 0x218.
    pub field_0x218: i32,
    /// Field at byte offset 0x21c.
    pub field_0x21c: i32,
    /// Field at byte offset 0x220.
    pub field_0x220: i32,
    /// Field at byte offset 0x224.
    pub field_0x224: i32,
    /// Field at byte offset 0x228.
    pub field_0x228: u8,
    _pad_0x229: [u8; 11],
    /// Field at byte offset 0x234.
    pub field_0x234: f32,
    /// Field at byte offset 0x238.
    pub field_0x238: f32,
    /// Field at byte offset 0x23c.
    pub field_0x23c: f32,
    /// Field at byte offset 0x240.
    pub field_0x240: i32,
    /// Field at byte offset 0x244.
    pub field_0x244: i32,
    /// Field at byte offset 0x248.
    pub field_0x248: i32,
    /// Field at byte offset 0x24c.
    pub field_0x24c: u32,
    /// Field at byte offset 0x250.
    pub field_0x250: i32,
}

impl Default for MiddleHighProcessState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl MiddleHighProcessState {
    /// Byte field at byte offset 0xe0.
    pub fn field_0xe0(&self) -> u8 {
        self.field_0xe0
    }
    /// Dword field at byte offset 0x10c.
    pub fn field_0x10c(&self) -> i32 {
        self.field_0x10c
    }
    /// Dword field at byte offset 0x114.
    pub fn field_0x114(&self) -> i32 {
        self.field_0x114
    }
    /// Byte field at byte offset 0x124.
    pub fn field_0x124(&self) -> u8 {
        self.field_0x124
    }
    /// Byte field at byte offset 0x125.
    pub fn field_0x125(&self) -> u8 {
        self.field_0x125
    }
    /// Byte field at byte offset 0x126.
    pub fn field_0x126(&self) -> u8 {
        self.field_0x126
    }
    /// Byte field at byte offset 0x127.
    pub fn field_0x127(&self) -> u8 {
        self.field_0x127
    }
    /// Byte field at byte offset 0x128.
    pub fn field_0x128(&self) -> u8 {
        self.field_0x128
    }
    /// Signed byte field at byte offset 0x13c, sign-extended to 32 bits.
    pub fn field_0x13c(&self) -> i32 {
        self.field_0x13c as i32
    }
    /// Dword field at byte offset 0x158.
    pub fn field_0x158(&self) -> i32 {
        self.field_0x158
    }
    /// Dword field at byte offset 0x15c.
    pub fn field_0x15c(&self) -> i32 {
        self.field_0x15c
    }
    /// Dword field at byte offset 0x160.
    pub fn field_0x160(&self) -> i32 {
        self.field_0x160
    }
    /// Dword field at byte offset 0x164.
    pub fn field_0x164(&self) -> i32 {
        self.field_0x164
    }
    /// Byte field at byte offset 0x168.
    pub fn field_0x168(&self) -> u8 {
        self.field_0x168
    }
    /// Dword field at byte offset 0x16c.
    pub fn field_0x16c(&self) -> u32 {
        self.field_0x16c
    }
    /// Float field at byte offset 0x170.
    pub fn field_0x170(&self) -> f32 {
        self.field_0x170
    }
    /// Float field at byte offset 0x174.
    pub fn field_0x174(&self) -> f32 {
        self.field_0x174
    }
    /// Byte field at byte offset 0x17c.
    pub fn field_0x17c(&self) -> u8 {
        self.field_0x17c
    }
    /// Byte field at byte offset 0x188.
    pub fn field_0x188(&self) -> u8 {
        self.field_0x188
    }
    /// Signed byte field at byte offset 0x18b.
    pub fn field_0x18b(&self) -> i8 {
        self.field_0x18b
    }
    /// Byte field at byte offset 0x18c.
    pub fn field_0x18c(&self) -> u8 {
        self.field_0x18c
    }
    /// Byte field at byte offset 0x18d.
    pub fn field_0x18d(&self) -> u8 {
        self.field_0x18d
    }
    /// Byte field at byte offset 0x19c.
    pub fn field_0x19c(&self) -> u8 {
        self.field_0x19c
    }
    /// Byte field at byte offset 0x19d.
    pub fn field_0x19d(&self) -> u8 {
        self.field_0x19d
    }
    /// Dword field at byte offset 0x1ac.
    pub fn field_0x1ac(&self) -> i32 {
        self.field_0x1ac
    }
    /// Dword field at byte offset 0x1b8.
    pub fn field_0x1b8(&self) -> i32 {
        self.field_0x1b8
    }
    /// Dword field at byte offset 0x1c0.
    pub fn field_0x1c0(&self) -> i32 {
        self.field_0x1c0
    }
    /// Float field at byte offset 0x1d0.
    pub fn field_0x1d0(&self) -> f32 {
        self.field_0x1d0
    }
    /// Float field at byte offset 0x1d4.
    pub fn field_0x1d4(&self) -> f32 {
        self.field_0x1d4
    }
    /// Byte field at byte offset 0x1d8.
    pub fn field_0x1d8(&self) -> u8 {
        self.field_0x1d8
    }
    /// Byte field at byte offset 0x1d9.
    pub fn field_0x1d9(&self) -> u8 {
        self.field_0x1d9
    }
    /// Dword field at byte offset 0x224.
    pub fn field_0x224(&self) -> i32 {
        self.field_0x224
    }
    /// Byte field at byte offset 0x228.
    pub fn field_0x228(&self) -> u8 {
        self.field_0x228
    }
    /// Float field at byte offset 0x238.
    pub fn field_0x238(&self) -> f32 {
        self.field_0x238
    }
}

/// Per-actor AI state owned by the HighProcess level.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HighProcessState {
    _pad_0x0: [u8; 704],
    /// Field at byte offset 0x2c0.
    pub field_0x2c0: f32,
    _pad_0x2c4: [u8; 32],
    /// Field at byte offset 0x2e4.
    pub field_0x2e4: i16,
    _pad_0x2e6: [u8; 2],
    /// Field at byte offset 0x2e8.
    pub field_0x2e8: i32,
    /// Field at byte offset 0x2ec.
    pub field_0x2ec: u8,
    _pad_0x2ed: [u8; 3],
    /// Field at byte offset 0x2f0.
    pub field_0x2f0: f32,
    _pad_0x2f4: [u8; 4],
    /// Field at byte offset 0x2f8.
    pub field_0x2f8: [u8; 4],
    _pad_0x2fc: [u8; 8],
    /// Field at byte offset 0x304.
    pub field_0x304: i32,
    /// Field at byte offset 0x308.
    pub field_0x308: f32,
    _pad_0x30c: [u8; 24],
    /// Field at byte offset 0x324.
    pub field_0x324: u8,
    _pad_0x325: [u8; 3],
    /// Field at byte offset 0x328.
    pub field_0x328: f32,
    /// Field at byte offset 0x32c.
    pub field_0x32c: f32,
    _pad_0x330: [u8; 4],
    /// Field at byte offset 0x334.
    pub field_0x334: f32,
    _pad_0x338: [u8; 8],
    /// Field at byte offset 0x340.
    pub field_0x340: u8,
    /// Field at byte offset 0x341.
    pub field_0x341: u8,
    _pad_0x342: [u8; 2],
    /// Field at byte offset 0x344.
    pub field_0x344: f32,
    /// Field at byte offset 0x348.
    pub field_0x348: i32,
    /// Field at byte offset 0x34c.
    pub field_0x34c: i32,
    _pad_0x350: [u8; 4],
    /// Field at byte offset 0x354.
    pub field_0x354: i32,
    _pad_0x358: [u8; 4],
    /// Field at byte offset 0x35c.
    pub field_0x35c: u8,
    _pad_0x35d: [u8; 7],
    /// Field at byte offset 0x364.
    pub field_0x364: i32,
    /// Field at byte offset 0x368.
    pub field_0x368: i32,
    /// Field at byte offset 0x36c.
    pub field_0x36c: u8,
    _pad_0x36d: [u8; 3],
    /// Field at byte offset 0x370.
    pub field_0x370: f32,
    _pad_0x374: [u8; 16],
    /// Field at byte offset 0x384.
    pub field_0x384: [u8; 4],
    _pad_0x388: [u8; 4],
    /// Field at byte offset 0x38c.
    pub field_0x38c: [u8; 4],
    _pad_0x390: [u8; 4],
    /// Field at byte offset 0x394.
    pub field_0x394: i32,
    /// Field at byte offset 0x398.
    pub field_0x398: u8,
    _pad_0x399: [u8; 11],
    /// Field at byte offset 0x3a4.
    pub field_0x3a4: i32,
    /// Field at byte offset 0x3a8.
    pub field_0x3a8: i32,
    _pad_0x3ac: [u8; 5],
    /// Field at byte offset 0x3b1.
    pub field_0x3b1: u8,
    _pad_0x3b2: [u8; 2],
    /// Field at byte offset 0x3b4.
    pub field_0x3b4: f32,
    /// Field at byte offset 0x3b8.
    pub field_0x3b8: f32,
    /// Field at byte offset 0x3bc.
    pub field_0x3bc: f32,
    /// Field at byte offset 0x3c0.
    pub field_0x3c0: f32,
    /// Field at byte offset 0x3c4.
    pub field_0x3c4: i32,
    /// Field at byte offset 0x3c8.
    pub field_0x3c8: u8,
    /// Field at byte offset 0x3c9.
    pub field_0x3c9: u8,
    _pad_0x3ca: [u8; 2],
    /// Field at byte offset 0x3cc.
    pub field_0x3cc: u32,
    _pad_0x3d0: [u8; 4],
    /// Field at byte offset 0x3d4.
    pub field_0x3d4: i32,
    /// Field at byte offset 0x3d8.
    pub field_0x3d8: u8,
    _pad_0x3d9: [u8; 3],
    /// Field at byte offset 0x3dc.
    pub field_0x3dc: u32,
    _pad_0x3e0: [u8; 40],
    /// Field at byte offset 0x408.
    pub field_0x408: f32,
    /// Field at byte offset 0x40c.
    pub field_0x40c: u32,
    /// Field at byte offset 0x410.
    pub field_0x410: u8,
    _pad_0x411: [u8; 3],
    /// Field at byte offset 0x414.
    pub field_0x414: i32,
    _pad_0x418: [u8; 28],
    /// Field at byte offset 0x434.
    pub field_0x434: u8,
    /// Field at byte offset 0x435.
    pub field_0x435: u8,
    _pad_0x436: [u8; 14],
    /// Field at byte offset 0x444.
    pub field_0x444: i32,
    _pad_0x448: [u8; 1],
    /// Field at byte offset 0x449.
    pub field_0x449: u8,
}

impl Default for HighProcessState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl HighProcessState {
    /// Signed word field at byte offset 0x2e4, sign-extended to 32 bits.
    pub fn field_0x2e4(&self) -> i32 {
        self.field_0x2e4 as i32
    }
    /// Dword field at byte offset 0x2e8.
    pub fn field_0x2e8(&self) -> i32 {
        self.field_0x2e8
    }
    /// Dword field at byte offset 0x3a4.
    pub fn field_0x3a4(&self) -> i32 {
        self.field_0x3a4
    }
    /// Dword field at byte offset 0x3a8.
    pub fn field_0x3a8(&self) -> i32 {
        self.field_0x3a8
    }
}

/// State of the character actor object, at the offsets its accessors use.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CharacterState {
    _pad_0x0: [u8; 424],
    /// Field at byte offset 0x1a8.
    pub field_0x1a8: u8,
    /// Field at byte offset 0x1a9.
    pub field_0x1a9: u8,
    _pad_0x1aa: [u8; 2],
    /// Field at byte offset 0x1ac.
    pub field_0x1ac: f32,
}

impl Default for CharacterState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl CharacterState {
    /// Byte field at byte offset 0x1a8.
    pub fn field_0x1a8(&self) -> u8 {
        self.field_0x1a8
    }
    /// Byte field at byte offset 0x1a9.
    pub fn field_0x1a9(&self) -> u8 {
        self.field_0x1a9
    }
    /// Float field at byte offset 0x1ac.
    pub fn field_0x1ac(&self) -> f32 {
        self.field_0x1ac
    }
}

/// State of the creature actor object, at the offsets its accessors use.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CreatureState {
    _pad_0x0: [u8; 416],
    /// Field at byte offset 0x1a0.
    pub field_0x1a0: i8,
}

impl Default for CreatureState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl CreatureState {
    /// Signed byte field at byte offset 0x1a0.
    pub fn field_0x1a0(&self) -> i8 {
        self.field_0x1a0
    }
}

/// Magic caster component of an actor. Its proven member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct MagicCasterState;

impl MagicCasterState {
    /// Constant float member: ignores its arguments and returns 1.0.
    pub fn constant_float_one(&self, _arg0: i32, _arg1: i32) -> f32 {
        1.0
    }
}

/// Tail data block held as a member of the player character object. Its proven member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlayerTailData;

impl PlayerTailData {
    /// Constant word member: ignores its argument and returns 5, this block's fixed contribution counted by its owner's size computation.
    pub fn constant_word_five(&self, _arg0: i32) -> u16 {
        5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_offsets_match_proven_offsets() {
        // Expected offsets are the displacements read from the
        // original accessor bodies, not values derived from this
        // code.
        assert_eq!(std::mem::offset_of!(CharacterState, field_0x1a8), 0x1a8);
        assert_eq!(std::mem::offset_of!(CharacterState, field_0x1ac), 0x1ac);
        assert_eq!(std::mem::size_of::<CharacterState>(), 0x1b0);
        assert_eq!(std::mem::offset_of!(CreatureState, field_0x1a0), 0x1a0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x58), 0x58);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0xa4), 0xa4);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0xac), 0xac);
        assert_eq!(std::mem::size_of::<LowProcessState>(), 0xb0);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0xe0), 0xe0);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x13c), 0x13c);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x16c), 0x16c);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1c0), 0x1c0);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x238), 0x238);
        // Union layout size: every proven field keeps its proven offset.
        assert_eq!(std::mem::size_of::<MiddleHighProcessState>(), 0x254);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x2e4), 0x2e4);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x2e8), 0x2e8);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3a4), 0x3a4);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3a8), 0x3a8);
        // Union layout size: every proven field keeps its proven offset.
        assert_eq!(std::mem::size_of::<HighProcessState>(), 0x44c);
    }

    #[test]
    fn character_fields() {
        let mut c = CharacterState::default();
        c.field_0x1a8 = 0xa5;
        c.field_0x1a9 = 0x5a;
        c.field_0x1ac = 1.5;
        assert_eq!(c.field_0x1a8(), 0xa5);
        assert_eq!(c.field_0x1a9(), 0x5a);
        assert_eq!(c.field_0x1ac().to_bits(), 0x3fc0_0000);
    }

    #[test]
    fn creature_signed_byte_field() {
        let mut c = CreatureState::default();
        c.field_0x1a0 = -128;
        assert_eq!(c.field_0x1a0(), -128);
        c.field_0x1a0 = 127;
        assert_eq!(c.field_0x1a0(), 127);
    }

    #[test]
    fn middle_high_process_byte_clusters() {
        let mut p = MiddleHighProcessState::default();
        // Adjacent byte fields must not be mixed up.
        p.field_0x124 = 1;
        p.field_0x125 = 2;
        p.field_0x126 = 3;
        p.field_0x127 = 4;
        p.field_0x128 = 5;
        assert_eq!(p.field_0x124(), 1);
        assert_eq!(p.field_0x125(), 2);
        assert_eq!(p.field_0x126(), 3);
        assert_eq!(p.field_0x127(), 4);
        assert_eq!(p.field_0x128(), 5);
        // The 0x18b/0x18c/0x18d flag cluster: signed, unsigned, unsigned.
        p.field_0x18b = -128;
        p.field_0x18c = 0xc3;
        p.field_0x18d = 0x3c;
        assert_eq!(p.field_0x18b(), -128);
        assert_eq!(p.field_0x18c(), 0xc3);
        assert_eq!(p.field_0x18d(), 0x3c);
    }

    #[test]
    fn middle_high_process_scalar_fields() {
        let mut p = MiddleHighProcessState::default();
        p.field_0x1c0 = -559_038_737;
        assert_eq!(p.field_0x1c0(), -559_038_737);
        p.field_0x16c = 3_735_928_559;
        assert_eq!(p.field_0x16c(), 3_735_928_559);
        p.field_0x1d0 = -2.5;
        assert_eq!(p.field_0x1d0().to_bits(), 0xc020_0000);
        p.field_0x238 = 1.5;
        assert_eq!(p.field_0x238(), 1.5);
        p.field_0x114 = 0x0102_0304;
        assert_eq!(p.field_0x114(), 0x0102_0304);
        p.field_0x224 = -2_147_483_647;
        assert_eq!(p.field_0x224(), -2_147_483_647);
        p.field_0xe0 = 0x99;
        assert_eq!(p.field_0xe0(), 0x99);
        p.field_0x228 = 0x42;
        assert_eq!(p.field_0x228(), 0x42);
    }

    #[test]
    fn middle_high_process_sign_extended_byte() {
        let mut p = MiddleHighProcessState::default();
        p.field_0x13c = -128;
        assert_eq!(p.field_0x13c(), -128);
        p.field_0x13c = 127;
        assert_eq!(p.field_0x13c(), 127);
        p.field_0x13c = -1;
        assert_eq!(p.field_0x13c(), -1);
    }

    #[test]
    fn high_process_fields() {
        let mut p = HighProcessState::default();
        p.field_0x2e4 = -32_768;
        assert_eq!(p.field_0x2e4(), -32_768);
        p.field_0x2e4 = 32_767;
        assert_eq!(p.field_0x2e4(), 32_767);
        p.field_0x2e8 = 0x0bad_f00d;
        assert_eq!(p.field_0x2e8(), 0x0bad_f00d);
        p.field_0x3a4 = 0x1111_2222;
        p.field_0x3a8 = 0x3333_4444;
        assert_eq!(p.field_0x3a4(), 0x1111_2222);
        assert_eq!(p.field_0x3a8(), 0x3333_4444);
    }

    #[test]
    fn low_process_fields() {
        let mut p = LowProcessState::default();
        p.field_0xa4 = 1.5;
        assert_eq!(p.field_0xa4(), 1.5);
        p.field_0x58 = -17_958_194;
        assert_eq!(p.field_0x58(), -17_958_194);
        p.field_0xac = -2.5;
        assert_eq!(p.field_0xac().to_bits(), 0xc020_0000);
    }

    #[test]
    fn constant_members() {
        let caster = MagicCasterState;
        assert_eq!(caster.constant_float_one(7, -3).to_bits(), 0x3f80_0000);
        let base = BaseProcessState;
        assert_eq!(base.constant_negative_float_max(1, 2).to_bits(), 0xff7f_ffff);
        assert_eq!(base.constant_int_257(0, 0, 0, 0, 0, 0), 257);
        assert_eq!(base.constant_float_zero(5, 6, 7).to_bits(), 0);
        let tail = PlayerTailData;
        assert_eq!(tail.constant_word_five(123), 5u16);
    }
}

// ---------------------------------------------------------------------------
// ACC-1 remainder additions: the actor class and the middle-low
// process level, proven by the same single-load accessor family.
// ---------------------------------------------------------------------------


/// Actor state (RTTI class Actor). Its proven fields are the two
/// bytes at 0x138/0x139 and the dwords at 0x13c and 0x194..0x19c.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ActorState {
    _pad_0x0: [u8; 312],
    /// Field at byte offset 0x138.
    pub field_0x138: u8,
    /// Field at byte offset 0x139.
    pub field_0x139: u8,
    _pad_0x13a: [u8; 2],
    /// Field at byte offset 0x13c.
    pub field_0x13c: i32,
    _pad_0x140: [u8; 84],
    /// Field at byte offset 0x194.
    pub field_0x194: i32,
    /// Field at byte offset 0x198.
    pub field_0x198: i32,
    /// Field at byte offset 0x19c.
    pub field_0x19c: i32,
}

impl Default for ActorState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl ActorState {
    /// Dword field at byte offset 0x13c.
    pub fn field_0x13c(&self) -> i32 {
        self.field_0x13c
    }
}


/// Per-actor AI state owned by the MiddleLowProcess level: two adjacent dwords.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MiddleLowProcessState {
    _pad_0x0: [u8; 176],
    /// Field at byte offset 0xb0.
    pub field_0xb0: i32,
    /// Field at byte offset 0xb4.
    pub field_0xb4: i32,
}

impl Default for MiddleLowProcessState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl MiddleLowProcessState {
    /// Dword field at byte offset 0xb0.
    pub fn field_0xb0(&self) -> i32 {
        self.field_0xb0
    }
    /// Dword field at byte offset 0xb4.
    pub fn field_0xb4(&self) -> i32 {
        self.field_0xb4
    }
}

#[cfg(test)]
mod acc1r_tests {
    use super::*;

    #[test]
    fn actor_field() {
        let mut s = ActorState::default();
        s.field_0x13c = -987_654;
        assert_eq!(s.field_0x13c(), -987_654);
        assert_eq!(std::mem::size_of::<ActorState>(), 0x1a0);
    }

    #[test]
    fn middle_low_process_fields() {
        let mut s = MiddleLowProcessState::default();
        s.field_0xb0 = 0x0bad_f00d_u32 as i32;
        s.field_0xb4 = 42;
        assert_eq!(s.field_0xb0(), 0x0bad_f00d_u32 as i32);
        assert_eq!(s.field_0xb4(), 42);
        assert_eq!(std::mem::size_of::<MiddleLowProcessState>(), 0xb8);
    }
}

/// Player character state (RTTI class PlayerCharacter): the player object interleaved with the actor process family in the same original unit. Each field is proven by the single-load accessor body that reads it.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PlayerCharacterState {
    _pad_0x0: [u8; 32],
    /// Field at byte offset 0x20.
    pub field_0x20: f32,
    _pad_0x24: [u8; 300],
    /// Field at byte offset 0x150.
    pub field_0x150: i32,
    _pad_0x154: [u8; 1264],
    /// Field at byte offset 0x644.
    pub field_0x644: u8,
    _pad_0x645: [u8; 75],
    /// Field at byte offset 0x690.
    pub field_0x690: i32,
    /// Field at byte offset 0x694.
    pub field_0x694: i32,
    _pad_0x698: [u8; 284],
    /// Field at byte offset 0x7b4.
    pub field_0x7b4: i32,
    _pad_0x7b8: [u8; 324],
    /// Field at byte offset 0x8fc.
    pub field_0x8fc: i32,
    _pad_0x900: [u8; 24],
    /// Field at byte offset 0x918.
    pub field_0x918: i32,
}

impl Default for PlayerCharacterState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl PlayerCharacterState {
    /// Float field at byte offset 0x20.
    pub fn field_0x20(&self) -> f32 {
        self.field_0x20
    }
    /// Dword field at byte offset 0x150.
    pub fn field_0x150(&self) -> i32 {
        self.field_0x150
    }
    /// Byte field at byte offset 0x644.
    pub fn field_0x644(&self) -> u8 {
        self.field_0x644
    }
    /// Dword field at byte offset 0x690.
    pub fn field_0x690(&self) -> i32 {
        self.field_0x690
    }
    /// Dword field at byte offset 0x694.
    pub fn field_0x694(&self) -> i32 {
        self.field_0x694
    }
    /// Address of the integer field at byte offset 0x7b4.
    pub fn field_0x7b4_ref(&self) -> &i32 {
        &self.field_0x7b4
    }
    /// Dword field at byte offset 0x8fc.
    pub fn field_0x8fc(&self) -> i32 {
        self.field_0x8fc
    }
    /// Dword field at byte offset 0x918.
    pub fn field_0x918(&self) -> i32 {
        self.field_0x918
    }
}

#[cfg(test)]
mod acc4_tests {
    use super::*;

    #[test]
    fn player_character_layout() {
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x20), 0x20);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x150), 0x150);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x644), 0x644);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x690), 0x690);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x694), 0x694);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x7b4), 0x7b4);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x8fc), 0x8fc);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x918), 0x918);
        assert_eq!(std::mem::size_of::<PlayerCharacterState>(), 0x91c);
    }

    #[test]
    fn player_character_fields() {
        let mut s = PlayerCharacterState::default();
        s.field_0x20 = -0.5;
        assert_eq!(s.field_0x20().to_bits(), 0xbf00_0000);
        s.field_0x150 = -123_456;
        assert_eq!(s.field_0x150(), -123_456);
        s.field_0x644 = 0xa5;
        assert_eq!(s.field_0x644(), 0xa5);
        s.field_0x690 = 111;
        s.field_0x694 = 222;
        assert_eq!(s.field_0x690(), 111);
        assert_eq!(s.field_0x694(), 222);
        s.field_0x7b4 = 77;
        assert_eq!(s.field_0x7b4_ref(), &77);
        let base = &s as *const PlayerCharacterState as usize;
        let addr = s.field_0x7b4_ref() as *const i32 as usize;
        assert_eq!(addr - base, 0x7b4);
        s.field_0x8fc = 0x0102_0304;
        assert_eq!(s.field_0x8fc(), 0x0102_0304);
        s.field_0x918 = -2_147_483_647;
        assert_eq!(s.field_0x918(), -2_147_483_647);
    }
}


// ---------------------------------------------------------------------------
// ACC-5 additions: further proven members of the actor class, the
// middle-high process level and the base process level, from the
// same single-load accessor family.
// ---------------------------------------------------------------------------

impl ActorState {
    /// Byte field at byte offset 0x138.
    pub fn field_0x138(&self) -> u8 {
        self.field_0x138
    }
    /// Byte field at byte offset 0x139.
    pub fn field_0x139(&self) -> u8 {
        self.field_0x139
    }
    /// Constant integer member: returns 73.
    pub fn constant_int_73(&self) -> i32 {
        73
    }
    /// Dword field at byte offset 0x194.
    pub fn field_0x194(&self) -> i32 {
        self.field_0x194
    }
    /// Dword field at byte offset 0x198.
    pub fn field_0x198(&self) -> i32 {
        self.field_0x198
    }
    /// Dword field at byte offset 0x19c.
    pub fn field_0x19c(&self) -> i32 {
        self.field_0x19c
    }
}

impl MiddleHighProcessState {
    /// Byte field at byte offset 0x134.
    pub fn field_0x134(&self) -> u8 {
        self.field_0x134
    }
    /// Byte field at byte offset 0x135.
    pub fn field_0x135(&self) -> u8 {
        self.field_0x135
    }
    /// Address of the integer field at byte offset 0x148.
    pub fn field_0x148_ref(&self) -> &i32 {
        &self.field_0x148
    }
    /// Dword field at byte offset 0x1a0.
    pub fn field_0x1a0(&self) -> i32 {
        self.field_0x1a0
    }
    /// Dword field at byte offset 0x1a4.
    pub fn field_0x1a4(&self) -> i32 {
        self.field_0x1a4
    }
    /// Byte field at byte offset 0x1da.
    pub fn field_0x1da(&self) -> u8 {
        self.field_0x1da
    }
    /// Float field at byte offset 0x234.
    pub fn field_0x234(&self) -> f32 {
        self.field_0x234
    }
}

#[cfg(test)]
mod acc5_tests {
    use super::*;

    #[test]
    fn acc5_actor_fields() {
        let mut s = ActorState::default();
        s.field_0x138 = 0xa5;
        s.field_0x139 = 0x5a;
        assert_eq!(s.field_0x138(), 0xa5);
        assert_eq!(s.field_0x139(), 0x5a);
        assert_eq!(s.constant_int_73(), 73);
        s.field_0x194 = 0x0102_0304;
        s.field_0x198 = -987_654;
        s.field_0x19c = 2_147_483_647;
        assert_eq!(s.field_0x194(), 0x0102_0304);
        assert_eq!(s.field_0x198(), -987_654);
        assert_eq!(s.field_0x19c(), 2_147_483_647);
        assert_eq!(std::mem::offset_of!(ActorState, field_0x138), 0x138);
        assert_eq!(std::mem::offset_of!(ActorState, field_0x194), 0x194);
        assert_eq!(std::mem::offset_of!(ActorState, field_0x19c), 0x19c);
        assert_eq!(std::mem::size_of::<ActorState>(), 0x1a0);
    }

    #[test]
    fn acc5_middle_high_process_fields() {
        let mut p = MiddleHighProcessState::default();
        p.field_0x134 = 0x11;
        p.field_0x135 = 0x22;
        assert_eq!(p.field_0x134(), 0x11);
        assert_eq!(p.field_0x135(), 0x22);
        p.field_0x148 = -424_242;
        assert_eq!(p.field_0x148_ref(), &-424_242);
        let base = &p as *const MiddleHighProcessState as usize;
        let addr = p.field_0x148_ref() as *const i32 as usize;
        assert_eq!(addr - base, 0x148);
        p.field_0x1a0 = 111_222_333;
        p.field_0x1a4 = -444_555_666;
        assert_eq!(p.field_0x1a0(), 111_222_333);
        assert_eq!(p.field_0x1a4(), -444_555_666);
        p.field_0x1da = 0xc3;
        assert_eq!(p.field_0x1da(), 0xc3);
        p.field_0x234 = -0.5;
        assert_eq!(p.field_0x234().to_bits(), 0xbf00_0000);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x134), 0x134);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x148), 0x148);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1a0), 0x1a0);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1a4), 0x1a4);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1da), 0x1da);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x234), 0x234);
        // Union layout size: every proven field keeps its proven offset.
        assert_eq!(std::mem::size_of::<MiddleHighProcessState>(), 0x254);
    }

    #[test]
    fn acc5_base_process_float_zero_two_args() {
        let base = BaseProcessState;
        assert_eq!(base.constant_float_zero_two_args(9, -9).to_bits(), 0);
        assert_eq!(base.constant_float_zero_two_args(0, 0).to_bits(), 0);
    }
}
