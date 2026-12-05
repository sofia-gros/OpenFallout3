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
//! Actor AI process state: the field-access layer of the two
//! process levels that own per-actor AI state.
//!
//! Each struct carries only the fields proven by the accessor
//! bodies that read them, at the exact byte offsets those bodies
//! use. Every accessor below is a single field load (or, for the
//! address accessors, a single field-address computation) with
//! the width and extension its body performs: byte loads return
//! the byte, one byte load zero-extends to 32 bits, float loads
//! return the 32-bit float, and dword loads return the dword
//! (signed or unsigned, as each body is used; the one
//! pointer-valued dword is kept as its raw 32-bit value).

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
    _pad_0x0: [u8; 48],
    /// Field at byte offset 0x30.
    pub field_0x30: u8,
    _pad_0x31: [u8; 39],
    /// Field at byte offset 0x58.
    pub field_0x58: i32,
    _pad_0x5c: [u8; 72],
    /// Field at byte offset 0xa4.
    pub field_0xa4: f32,
    /// Field at byte offset 0xa8.
    pub field_0xa8: f32,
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
    _pad_0x0: [u8; 104],
    /// Field at byte offset 0x68.
    pub field_0x68: i32,
    _pad_0x6c: [u8; 116],
    /// Field at byte offset 0xe0.
    pub field_0xe0: u8,
    _pad_0xe1: [u8; 15],
    /// Field at byte offset 0xf0.
    pub field_0xf0: i32,
    _pad_0xf4: [u8; 24],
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
    _pad_0x129: [u8; 7],
    /// Field at byte offset 0x130.
    pub field_0x130: i32,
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
    _pad_0x17d: [u8; 3],
    /// Field at byte offset 0x180.
    pub field_0x180: u8,
    _pad_0x181: [u8; 7],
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
    /// Field at byte offset 0x1bc.
    pub field_0x1bc: i32,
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

impl MiddleHighProcessState {
    /// Dword field at byte offset 0x138.
    pub fn field_0x138(&self) -> i32 {
        self.field_0x138
    }
    /// Byte field at byte offset 0x144, zero-extended to 32 bits.
    pub fn field_0x144(&self) -> u32 {
        self.field_0x144 as u32
    }
    /// Dword field at byte offset 0x218.
    pub fn field_0x218(&self) -> i32 {
        self.field_0x218
    }
    /// Dword field at byte offset 0x21c.
    pub fn field_0x21c(&self) -> i32 {
        self.field_0x21c
    }
    /// Dword field at byte offset 0x220.
    pub fn field_0x220(&self) -> i32 {
        self.field_0x220
    }
    /// Float field at byte offset 0x23c.
    pub fn field_0x23c(&self) -> f32 {
        self.field_0x23c
    }
    /// Dword field at byte offset 0x240.
    pub fn field_0x240(&self) -> i32 {
        self.field_0x240
    }
    /// Dword field at byte offset 0x244.
    pub fn field_0x244(&self) -> i32 {
        self.field_0x244
    }
    /// Dword field at byte offset 0x248.
    pub fn field_0x248(&self) -> i32 {
        self.field_0x248
    }
    /// Dword field at byte offset 0x24c.
    pub fn field_0x24c(&self) -> u32 {
        self.field_0x24c
    }
    /// Dword field at byte offset 0x250.
    pub fn field_0x250(&self) -> i32 {
        self.field_0x250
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
    /// Field at byte offset 0x36d.
    pub field_0x36d: u8,
    _pad_0x36e: [u8; 2],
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
    _pad_0x436: [u8; 10],
    /// Field at byte offset 0x440.
    pub field_0x440: f32,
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

impl HighProcessState {
    /// Float field at byte offset 0x2c0.
    pub fn field_0x2c0(&self) -> f32 {
        self.field_0x2c0
    }
    /// Byte field at byte offset 0x2ec.
    pub fn field_0x2ec(&self) -> u8 {
        self.field_0x2ec
    }
    /// Float field at byte offset 0x2f0.
    pub fn field_0x2f0(&self) -> f32 {
        self.field_0x2f0
    }
    /// Address of the field at byte offset 0x2f8.
    pub fn field_0x2f8_ref(&self) -> &[u8; 4] {
        &self.field_0x2f8
    }
    /// Dword field at byte offset 0x304.
    pub fn field_0x304(&self) -> i32 {
        self.field_0x304
    }
    /// Float field at byte offset 0x308.
    pub fn field_0x308(&self) -> f32 {
        self.field_0x308
    }
    /// Byte field at byte offset 0x324.
    pub fn field_0x324(&self) -> u8 {
        self.field_0x324
    }
    /// Float field at byte offset 0x328.
    pub fn field_0x328(&self) -> f32 {
        self.field_0x328
    }
    /// Float field at byte offset 0x32c.
    pub fn field_0x32c(&self) -> f32 {
        self.field_0x32c
    }
    /// Float field at byte offset 0x334.
    pub fn field_0x334(&self) -> f32 {
        self.field_0x334
    }
    /// Byte field at byte offset 0x340.
    pub fn field_0x340(&self) -> u8 {
        self.field_0x340
    }
    /// Byte field at byte offset 0x341.
    pub fn field_0x341(&self) -> u8 {
        self.field_0x341
    }
    /// Float field at byte offset 0x344.
    pub fn field_0x344(&self) -> f32 {
        self.field_0x344
    }
    /// Dword field at byte offset 0x348.
    pub fn field_0x348(&self) -> i32 {
        self.field_0x348
    }
    /// Dword field at byte offset 0x34c.
    pub fn field_0x34c(&self) -> i32 {
        self.field_0x34c
    }
    /// Dword field at byte offset 0x354.
    pub fn field_0x354(&self) -> i32 {
        self.field_0x354
    }
    /// Byte field at byte offset 0x35c.
    pub fn field_0x35c(&self) -> u8 {
        self.field_0x35c
    }
    /// Dword field at byte offset 0x364.
    pub fn field_0x364(&self) -> i32 {
        self.field_0x364
    }
    /// Dword field at byte offset 0x368.
    pub fn field_0x368(&self) -> i32 {
        self.field_0x368
    }
    /// Byte field at byte offset 0x36c.
    pub fn field_0x36c(&self) -> u8 {
        self.field_0x36c
    }
    /// Float field at byte offset 0x370.
    pub fn field_0x370(&self) -> f32 {
        self.field_0x370
    }
    /// Address of the field at byte offset 0x384.
    pub fn field_0x384_ref(&self) -> &[u8; 4] {
        &self.field_0x384
    }
    /// Address of the field at byte offset 0x38c.
    pub fn field_0x38c_ref(&self) -> &[u8; 4] {
        &self.field_0x38c
    }
    /// Dword field at byte offset 0x394.
    pub fn field_0x394(&self) -> i32 {
        self.field_0x394
    }
    /// Byte field at byte offset 0x398.
    pub fn field_0x398(&self) -> u8 {
        self.field_0x398
    }
    /// Byte field at byte offset 0x3b1.
    pub fn field_0x3b1(&self) -> u8 {
        self.field_0x3b1
    }
    /// Float field at byte offset 0x3b4.
    pub fn field_0x3b4(&self) -> f32 {
        self.field_0x3b4
    }
    /// Float field at byte offset 0x3b8.
    pub fn field_0x3b8(&self) -> f32 {
        self.field_0x3b8
    }
    /// Float field at byte offset 0x3bc.
    pub fn field_0x3bc(&self) -> f32 {
        self.field_0x3bc
    }
    /// Float field at byte offset 0x3c0.
    pub fn field_0x3c0(&self) -> f32 {
        self.field_0x3c0
    }
    /// Dword field at byte offset 0x3c4.
    pub fn field_0x3c4(&self) -> i32 {
        self.field_0x3c4
    }
    /// Byte field at byte offset 0x3c8.
    pub fn field_0x3c8(&self) -> u8 {
        self.field_0x3c8
    }
    /// Byte field at byte offset 0x3c9.
    pub fn field_0x3c9(&self) -> u8 {
        self.field_0x3c9
    }
    /// Dword field at byte offset 0x3cc.
    pub fn field_0x3cc(&self) -> u32 {
        self.field_0x3cc
    }
    /// Dword field at byte offset 0x3d4; takes one stack
    /// argument, which the body ignores.
    pub fn field_0x3d4(&self, _arg: i32) -> i32 {
        self.field_0x3d4
    }
    /// Byte field at byte offset 0x3d8.
    pub fn field_0x3d8(&self) -> u8 {
        self.field_0x3d8
    }
    /// Dword field at byte offset 0x3dc.
    pub fn field_0x3dc(&self) -> u32 {
        self.field_0x3dc
    }
    /// Float field at byte offset 0x408.
    pub fn field_0x408(&self) -> f32 {
        self.field_0x408
    }
    /// Dword field at byte offset 0x40c.
    pub fn field_0x40c(&self) -> u32 {
        self.field_0x40c
    }
    /// Byte field at byte offset 0x410.
    pub fn field_0x410(&self) -> u8 {
        self.field_0x410
    }
    /// Dword field at byte offset 0x414.
    pub fn field_0x414(&self) -> i32 {
        self.field_0x414
    }
    /// Byte field at byte offset 0x434.
    pub fn field_0x434(&self) -> u8 {
        self.field_0x434
    }
    /// Byte field at byte offset 0x435.
    pub fn field_0x435(&self) -> u8 {
        self.field_0x435
    }
    /// Dword field at byte offset 0x444.
    pub fn field_0x444(&self) -> i32 {
        self.field_0x444
    }
    /// Byte field at byte offset 0x449.
    pub fn field_0x449(&self) -> u8 {
        self.field_0x449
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


    #[test]
    fn acc3_middlehighprocess_138() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x138 = -1234567;
        assert_eq!(s.field_0x138(), -1234567);
    }

    #[test]
    fn acc3_middlehighprocess_144() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x144 = 0xA5;
        assert_eq!(s.field_0x144(), 0xA5);
    }

    #[test]
    fn acc3_middlehighprocess_218() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x218 = -1234567;
        assert_eq!(s.field_0x218(), -1234567);
    }

    #[test]
    fn acc3_middlehighprocess_21c() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x21c = -1234567;
        assert_eq!(s.field_0x21c(), -1234567);
    }

    #[test]
    fn acc3_middlehighprocess_220() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x220 = -1234567;
        assert_eq!(s.field_0x220(), -1234567);
    }

    #[test]
    fn acc3_middlehighprocess_23c() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x23c = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x23c().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_middlehighprocess_240() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x240 = -1234567;
        assert_eq!(s.field_0x240(), -1234567);
    }

    #[test]
    fn acc3_middlehighprocess_244() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x244 = -1234567;
        assert_eq!(s.field_0x244(), -1234567);
    }

    #[test]
    fn acc3_middlehighprocess_248() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x248 = -1234567;
        assert_eq!(s.field_0x248(), -1234567);
    }

    #[test]
    fn acc3_middlehighprocess_24c() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x24c = 0x89AB_CDEF;
        assert_eq!(s.field_0x24c(), 0x89AB_CDEF);
    }

    #[test]
    fn acc3_middlehighprocess_250() {
        let mut s = MiddleHighProcessState::default();
        s.field_0x250 = -1234567;
        assert_eq!(s.field_0x250(), -1234567);
    }

    #[test]
    fn acc3_highprocess_2c0() {
        let mut s = HighProcessState::default();
        s.field_0x2c0 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x2c0().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_2ec() {
        let mut s = HighProcessState::default();
        s.field_0x2ec = 0xA5;
        assert_eq!(s.field_0x2ec(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_2f0() {
        let mut s = HighProcessState::default();
        s.field_0x2f0 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x2f0().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_2f8() {
        let mut s = HighProcessState::default();
        s.field_0x2f8 = [0xAB, 0xCD, 0xEF, 0x42];
        assert_eq!(s.field_0x2f8_ref(), &[0xAB, 0xCD, 0xEF, 0x42]);
        let base = &s as *const HighProcessState as usize;
        let addr = s.field_0x2f8_ref() as *const [u8; 4] as usize;
        assert_eq!(addr - base, 0x2f8);
    }

    #[test]
    fn acc3_highprocess_304() {
        let mut s = HighProcessState::default();
        s.field_0x304 = -1234567;
        assert_eq!(s.field_0x304(), -1234567);
    }

    #[test]
    fn acc3_highprocess_308() {
        let mut s = HighProcessState::default();
        s.field_0x308 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x308().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_324() {
        let mut s = HighProcessState::default();
        s.field_0x324 = 0xA5;
        assert_eq!(s.field_0x324(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_328() {
        let mut s = HighProcessState::default();
        s.field_0x328 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x328().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_32c() {
        let mut s = HighProcessState::default();
        s.field_0x32c = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x32c().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_334() {
        let mut s = HighProcessState::default();
        s.field_0x334 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x334().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_340() {
        let mut s = HighProcessState::default();
        s.field_0x340 = 0xA5;
        assert_eq!(s.field_0x340(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_341() {
        let mut s = HighProcessState::default();
        s.field_0x341 = 0xA5;
        assert_eq!(s.field_0x341(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_344() {
        let mut s = HighProcessState::default();
        s.field_0x344 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x344().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_348() {
        let mut s = HighProcessState::default();
        s.field_0x348 = -1234567;
        assert_eq!(s.field_0x348(), -1234567);
    }

    #[test]
    fn acc3_highprocess_34c() {
        let mut s = HighProcessState::default();
        s.field_0x34c = -1234567;
        assert_eq!(s.field_0x34c(), -1234567);
    }

    #[test]
    fn acc3_highprocess_354() {
        let mut s = HighProcessState::default();
        s.field_0x354 = -1234567;
        assert_eq!(s.field_0x354(), -1234567);
    }

    #[test]
    fn acc3_highprocess_35c() {
        let mut s = HighProcessState::default();
        s.field_0x35c = 0xA5;
        assert_eq!(s.field_0x35c(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_364() {
        let mut s = HighProcessState::default();
        s.field_0x364 = -1234567;
        assert_eq!(s.field_0x364(), -1234567);
    }

    #[test]
    fn acc3_highprocess_368() {
        let mut s = HighProcessState::default();
        s.field_0x368 = -1234567;
        assert_eq!(s.field_0x368(), -1234567);
    }

    #[test]
    fn acc3_highprocess_36c() {
        let mut s = HighProcessState::default();
        s.field_0x36c = 0xA5;
        assert_eq!(s.field_0x36c(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_370() {
        let mut s = HighProcessState::default();
        s.field_0x370 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x370().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_384() {
        let mut s = HighProcessState::default();
        s.field_0x384 = [0xAB, 0xCD, 0xEF, 0x42];
        assert_eq!(s.field_0x384_ref(), &[0xAB, 0xCD, 0xEF, 0x42]);
        let base = &s as *const HighProcessState as usize;
        let addr = s.field_0x384_ref() as *const [u8; 4] as usize;
        assert_eq!(addr - base, 0x384);
    }

    #[test]
    fn acc3_highprocess_38c() {
        let mut s = HighProcessState::default();
        s.field_0x38c = [0xAB, 0xCD, 0xEF, 0x42];
        assert_eq!(s.field_0x38c_ref(), &[0xAB, 0xCD, 0xEF, 0x42]);
        let base = &s as *const HighProcessState as usize;
        let addr = s.field_0x38c_ref() as *const [u8; 4] as usize;
        assert_eq!(addr - base, 0x38c);
    }

    #[test]
    fn acc3_highprocess_394() {
        let mut s = HighProcessState::default();
        s.field_0x394 = -1234567;
        assert_eq!(s.field_0x394(), -1234567);
    }

    #[test]
    fn acc3_highprocess_398() {
        let mut s = HighProcessState::default();
        s.field_0x398 = 0xA5;
        assert_eq!(s.field_0x398(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_3b1() {
        let mut s = HighProcessState::default();
        s.field_0x3b1 = 0xA5;
        assert_eq!(s.field_0x3b1(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_3b4() {
        let mut s = HighProcessState::default();
        s.field_0x3b4 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x3b4().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_3b8() {
        let mut s = HighProcessState::default();
        s.field_0x3b8 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x3b8().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_3bc() {
        let mut s = HighProcessState::default();
        s.field_0x3bc = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x3bc().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_3c0() {
        let mut s = HighProcessState::default();
        s.field_0x3c0 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x3c0().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_3c4() {
        let mut s = HighProcessState::default();
        s.field_0x3c4 = -1234567;
        assert_eq!(s.field_0x3c4(), -1234567);
    }

    #[test]
    fn acc3_highprocess_3c8() {
        let mut s = HighProcessState::default();
        s.field_0x3c8 = 0xA5;
        assert_eq!(s.field_0x3c8(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_3c9() {
        let mut s = HighProcessState::default();
        s.field_0x3c9 = 0xA5;
        assert_eq!(s.field_0x3c9(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_3cc() {
        let mut s = HighProcessState::default();
        s.field_0x3cc = 0x89AB_CDEF;
        assert_eq!(s.field_0x3cc(), 0x89AB_CDEF);
    }

    #[test]
    fn acc3_highprocess_3d4() {
        let mut s = HighProcessState::default();
        s.field_0x3d4 = -77;
        assert_eq!(s.field_0x3d4(12345), -77);
    }

    #[test]
    fn acc3_highprocess_3d8() {
        let mut s = HighProcessState::default();
        s.field_0x3d8 = 0xA5;
        assert_eq!(s.field_0x3d8(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_3dc() {
        let mut s = HighProcessState::default();
        s.field_0x3dc = 0x89AB_CDEF;
        assert_eq!(s.field_0x3dc(), 0x89AB_CDEF);
    }

    #[test]
    fn acc3_highprocess_408() {
        let mut s = HighProcessState::default();
        s.field_0x408 = f32::from_bits(0x3FC0_0001);
        assert_eq!(s.field_0x408().to_bits(), 0x3FC0_0001);
    }

    #[test]
    fn acc3_highprocess_40c() {
        let mut s = HighProcessState::default();
        s.field_0x40c = 0x1BAD_B001;
        assert_eq!(s.field_0x40c(), 0x1BAD_B001);
    }

    #[test]
    fn acc3_highprocess_410() {
        let mut s = HighProcessState::default();
        s.field_0x410 = 0xA5;
        assert_eq!(s.field_0x410(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_414() {
        let mut s = HighProcessState::default();
        s.field_0x414 = -1234567;
        assert_eq!(s.field_0x414(), -1234567);
    }

    #[test]
    fn acc3_highprocess_434() {
        let mut s = HighProcessState::default();
        s.field_0x434 = 0xA5;
        assert_eq!(s.field_0x434(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_435() {
        let mut s = HighProcessState::default();
        s.field_0x435 = 0xA5;
        assert_eq!(s.field_0x435(), 0xA5);
    }

    #[test]
    fn acc3_highprocess_444() {
        let mut s = HighProcessState::default();
        s.field_0x444 = -1234567;
        assert_eq!(s.field_0x444(), -1234567);
    }

    #[test]
    fn acc3_highprocess_449() {
        let mut s = HighProcessState::default();
        s.field_0x449 = 0xA5;
        assert_eq!(s.field_0x449(), 0xA5);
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

impl ActorState {
    /// Stores the byte argument into the field at byte offset 0x138.
    pub fn set_field_0x138(&mut self, value: u8) {
        self.field_0x138 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x13c.
    pub fn set_field_0x13c(&mut self, value: i32) {
        self.field_0x13c = value;
    }
    /// Stores the dword argument into the field at byte offset 0x198.
    pub fn set_field_0x198(&mut self, value: i32) {
        self.field_0x198 = value;
    }
}

impl CharacterState {
    /// Stores the byte argument into the field at byte offset 0x1a9.
    pub fn set_field_0x1a9(&mut self, value: u8) {
        self.field_0x1a9 = value;
    }
    /// Stores the float argument into the field at byte offset 0x1ac.
    pub fn set_field_0x1ac(&mut self, value: f32) {
        self.field_0x1ac = value;
    }
}

impl CreatureState {
    /// Stores the byte argument into the field at byte offset 0x1a0.
    pub fn set_field_0x1a0(&mut self, value: u8) {
        self.field_0x1a0 = value as i8;
    }
}

impl HighProcessState {
    /// Stores the float argument into the field at byte offset 0x2c0.
    pub fn set_field_0x2c0(&mut self, value: f32) {
        self.field_0x2c0 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x2ec.
    pub fn set_field_0x2ec(&mut self, value: u8) {
        self.field_0x2ec = value;
    }
    /// Stores the float argument into the field at byte offset 0x2f0.
    pub fn set_field_0x2f0(&mut self, value: f32) {
        self.field_0x2f0 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x304.
    pub fn set_field_0x304(&mut self, value: i32) {
        self.field_0x304 = value;
    }
    /// Stores the float argument into the field at byte offset 0x308.
    pub fn set_field_0x308(&mut self, value: f32) {
        self.field_0x308 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x324.
    pub fn set_field_0x324(&mut self, value: u8) {
        self.field_0x324 = value;
    }
    /// Stores the float argument into the field at byte offset 0x328.
    pub fn set_field_0x328(&mut self, value: f32) {
        self.field_0x328 = value;
    }
    /// Stores the float argument into the field at byte offset 0x32c.
    pub fn set_field_0x32c(&mut self, value: f32) {
        self.field_0x32c = value;
    }
    /// Stores the float argument into the field at byte offset 0x334.
    pub fn set_field_0x334(&mut self, value: f32) {
        self.field_0x334 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x340.
    pub fn set_field_0x340(&mut self, value: u8) {
        self.field_0x340 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x341.
    pub fn set_field_0x341(&mut self, value: u8) {
        self.field_0x341 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x348.
    pub fn set_field_0x348(&mut self, value: i32) {
        self.field_0x348 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x35c.
    pub fn set_field_0x35c(&mut self, value: u8) {
        self.field_0x35c = value;
    }
    /// Stores the dword argument into the field at byte offset 0x364.
    pub fn set_field_0x364(&mut self, value: i32) {
        self.field_0x364 = value;
    }
    /// Stores the constant 0 into the field at byte offset 0x368.
    pub fn set_field_0x368_to_zero(&mut self) {
        self.field_0x368 = 0;
    }
    /// Stores the byte argument into the field at byte offset 0x36c.
    pub fn set_field_0x36c(&mut self, value: u8) {
        self.field_0x36c = value;
    }
    /// Stores the byte argument into the field at byte offset 0x36d.
    pub fn set_field_0x36d(&mut self, value: u8) {
        self.field_0x36d = value;
    }
    /// Stores the float argument into the field at byte offset 0x370.
    pub fn set_field_0x370(&mut self, value: f32) {
        self.field_0x370 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x394.
    pub fn set_field_0x394(&mut self, value: i32) {
        self.field_0x394 = value;
    }
    /// Stores the constant 0 into the field at byte offset 0x398.
    pub fn set_field_0x398_to_zero(&mut self) {
        self.field_0x398 = 0;
    }
    /// Stores the dword argument into the field at byte offset 0x3a4.
    pub fn set_field_0x3a4(&mut self, value: i32) {
        self.field_0x3a4 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x3a8.
    pub fn set_field_0x3a8(&mut self, value: i32) {
        self.field_0x3a8 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x3b1.
    pub fn set_field_0x3b1(&mut self, value: u8) {
        self.field_0x3b1 = value;
    }
    /// Stores the float argument into the field at byte offset 0x3bc.
    pub fn set_field_0x3bc(&mut self, value: f32) {
        self.field_0x3bc = value;
    }
    /// Stores the float argument into the field at byte offset 0x3c0.
    pub fn set_field_0x3c0(&mut self, value: f32) {
        self.field_0x3c0 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x3c4.
    pub fn set_field_0x3c4(&mut self, value: i32) {
        self.field_0x3c4 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x3c8.
    pub fn set_field_0x3c8(&mut self, value: u8) {
        self.field_0x3c8 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x3c9.
    pub fn set_field_0x3c9(&mut self, value: u8) {
        self.field_0x3c9 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x3d8.
    pub fn set_field_0x3d8(&mut self, value: u8) {
        self.field_0x3d8 = value;
    }
    /// Stores the float argument into the field at byte offset 0x408.
    pub fn set_field_0x408(&mut self, value: f32) {
        self.field_0x408 = value;
    }
    /// Stores the constant 0 into the field at byte offset 0x40c.
    pub fn set_field_0x40c_to_zero(&mut self) {
        self.field_0x40c = 0;
    }
    /// Stores the byte argument into the field at byte offset 0x410.
    pub fn set_field_0x410(&mut self, value: u8) {
        self.field_0x410 = value;
    }
    /// Stores the constant 0 into the field at byte offset 0x414.
    pub fn set_field_0x414_to_zero(&mut self) {
        self.field_0x414 = 0;
    }
    /// Stores the byte argument into the field at byte offset 0x434.
    pub fn set_field_0x434(&mut self, value: u8) {
        self.field_0x434 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x435.
    pub fn set_field_0x435(&mut self, value: u8) {
        self.field_0x435 = value;
    }
    /// Stores the float argument into the field at byte offset 0x440.
    pub fn set_field_0x440(&mut self, value: f32) {
        self.field_0x440 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x444.
    pub fn set_field_0x444(&mut self, value: i32) {
        self.field_0x444 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x449.
    pub fn set_field_0x449(&mut self, value: u8) {
        self.field_0x449 = value;
    }
}

impl LowProcessState {
    /// Sets or clears bit 1 of the flag field at byte offset 0x30, as the argument selects.
    pub fn set_field_0x30_bit_1(&mut self, on: bool) {
        if on {
            self.field_0x30 |= 0x02;
        } else {
            self.field_0x30 &= !0x02;
        }
    }
    /// Sets or clears bit 4 of the flag field at byte offset 0x30, as the argument selects.
    pub fn set_field_0x30_bit_4(&mut self, on: bool) {
        if on {
            self.field_0x30 |= 0x10;
        } else {
            self.field_0x30 &= !0x10;
        }
    }
    /// Sets or clears bit 2 of the flag field at byte offset 0x30, as the argument selects.
    pub fn set_field_0x30_bit_2(&mut self, on: bool) {
        if on {
            self.field_0x30 |= 0x04;
        } else {
            self.field_0x30 &= !0x04;
        }
    }
    /// Sets or clears bit 0 of the flag field at byte offset 0x30, as the argument selects.
    pub fn set_field_0x30_bit_0(&mut self, on: bool) {
        if on {
            self.field_0x30 |= 0x01;
        } else {
            self.field_0x30 &= !0x01;
        }
    }
    /// Sets or clears bit 5 of the flag field at byte offset 0x30, as the argument selects.
    pub fn set_field_0x30_bit_5(&mut self, on: bool) {
        if on {
            self.field_0x30 |= 0x20;
        } else {
            self.field_0x30 &= !0x20;
        }
    }
    /// Sets or clears bit 7 of the flag field at byte offset 0x30, as the argument selects.
    pub fn set_field_0x30_bit_7(&mut self, on: bool) {
        if on {
            self.field_0x30 |= 0x80;
        } else {
            self.field_0x30 &= !0x80;
        }
    }
    /// Sets or clears bit 3 of the flag field at byte offset 0x30, as the argument selects.
    pub fn set_field_0x30_bit_3(&mut self, on: bool) {
        if on {
            self.field_0x30 |= 0x08;
        } else {
            self.field_0x30 &= !0x08;
        }
    }
    /// Stores the dword argument into the field at byte offset 0x58.
    pub fn set_field_0x58(&mut self, value: i32) {
        self.field_0x58 = value;
    }
    /// Stores the float argument into the field at byte offset 0xa4.
    pub fn set_field_0xa4(&mut self, value: f32) {
        self.field_0xa4 = value;
    }
    /// Stores the float argument into the field at byte offset 0xa8.
    pub fn set_field_0xa8(&mut self, value: f32) {
        self.field_0xa8 = value;
    }
}

impl MiddleHighProcessState {
    /// Stores the dword argument into the field at byte offset 0x68.
    pub fn set_field_0x68(&mut self, value: i32) {
        self.field_0x68 = value;
    }
    /// Stores the byte argument into the field at byte offset 0xe0.
    pub fn set_field_0xe0(&mut self, value: u8) {
        self.field_0xe0 = value;
    }
    /// Stores the dword argument into the field at byte offset 0xf0.
    pub fn set_field_0xf0(&mut self, value: i32) {
        self.field_0xf0 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x10c.
    pub fn set_field_0x10c(&mut self, value: i32) {
        self.field_0x10c = value;
    }
    /// Stores the dword argument into the field at byte offset 0x130.
    pub fn set_field_0x130(&mut self, value: i32) {
        self.field_0x130 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x134.
    pub fn set_field_0x134(&mut self, value: u8) {
        self.field_0x134 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x13c.
    pub fn set_field_0x13c(&mut self, value: u8) {
        self.field_0x13c = value as i8;
    }
    /// Stores the dword argument into the field at byte offset 0x158.
    pub fn set_field_0x158(&mut self, value: i32) {
        self.field_0x158 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x15c.
    pub fn set_field_0x15c(&mut self, value: i32) {
        self.field_0x15c = value;
    }
    /// Stores the dword argument into the field at byte offset 0x160.
    pub fn set_field_0x160(&mut self, value: i32) {
        self.field_0x160 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x164.
    pub fn set_field_0x164(&mut self, value: i32) {
        self.field_0x164 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x168.
    pub fn set_field_0x168(&mut self, value: u8) {
        self.field_0x168 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x16c.
    pub fn set_field_0x16c(&mut self, value: i32) {
        self.field_0x16c = value as u32;
    }
    /// Stores the float argument into the field at byte offset 0x170.
    pub fn set_field_0x170(&mut self, value: f32) {
        self.field_0x170 = value;
    }
    /// Stores the float argument into the field at byte offset 0x174.
    pub fn set_field_0x174(&mut self, value: f32) {
        self.field_0x174 = value;
    }
    /// Stores the constant 1 into the field at byte offset 0x180.
    pub fn set_field_0x180_to_one(&mut self) {
        self.field_0x180 = 1;
    }
    /// Stores the byte argument into the field at byte offset 0x188.
    pub fn set_field_0x188(&mut self, value: u8) {
        self.field_0x188 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x18b.
    pub fn set_field_0x18b(&mut self, value: u8) {
        self.field_0x18b = value as i8;
    }
    /// Stores the constant 0 into the field at byte offset 0x18c.
    pub fn set_field_0x18c_to_zero(&mut self) {
        self.field_0x18c = 0;
    }
    /// Stores the byte argument into the field at byte offset 0x18d.
    pub fn set_field_0x18d(&mut self, value: u8) {
        self.field_0x18d = value;
    }
    /// Stores the byte argument into the field at byte offset 0x19c.
    pub fn set_field_0x19c(&mut self, value: u8) {
        self.field_0x19c = value;
    }
    /// Stores the byte argument into the field at byte offset 0x19d.
    pub fn set_field_0x19d(&mut self, value: u8) {
        self.field_0x19d = value;
    }
    /// Stores the dword argument into the field at byte offset 0x1a4.
    pub fn set_field_0x1a4(&mut self, value: i32) {
        self.field_0x1a4 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x1bc.
    pub fn set_field_0x1bc(&mut self, value: i32) {
        self.field_0x1bc = value;
    }
    /// Stores the byte argument into the field at byte offset 0x1d8.
    pub fn set_field_0x1d8(&mut self, value: u8) {
        self.field_0x1d8 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x1d9.
    pub fn set_field_0x1d9(&mut self, value: u8) {
        self.field_0x1d9 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x1da.
    pub fn set_field_0x1da(&mut self, value: u8) {
        self.field_0x1da = value;
    }
    /// Stores the dword argument into the field at byte offset 0x224.
    pub fn set_field_0x224(&mut self, value: i32) {
        self.field_0x224 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x228.
    pub fn set_field_0x228(&mut self, value: u8) {
        self.field_0x228 = value;
    }
    /// Stores the float argument into the field at byte offset 0x234.
    pub fn set_field_0x234(&mut self, value: f32) {
        self.field_0x234 = value;
    }
    /// Stores the float argument into the field at byte offset 0x23c.
    pub fn set_field_0x23c(&mut self, value: f32) {
        self.field_0x23c = value;
    }
    /// Stores the dword argument into the field at byte offset 0x244.
    pub fn set_field_0x244(&mut self, value: i32) {
        self.field_0x244 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x248.
    pub fn set_field_0x248(&mut self, value: i32) {
        self.field_0x248 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x24c.
    pub fn set_field_0x24c(&mut self, value: i32) {
        self.field_0x24c = value as u32;
    }
    /// Stores the dword argument into the field at byte offset 0x250.
    pub fn set_field_0x250(&mut self, value: i32) {
        self.field_0x250 = value;
    }
}

impl MiddleLowProcessState {
    /// Stores the dword argument into the field at byte offset 0xb4.
    pub fn set_field_0xb4(&mut self, value: i32) {
        self.field_0xb4 = value;
    }
}

impl PlayerCharacterState {
    /// Stores the dword argument into the field at byte offset 0x150.
    pub fn set_field_0x150(&mut self, value: i32) {
        self.field_0x150 = value;
    }
    /// Stores the byte argument into the field at byte offset 0x644.
    pub fn set_field_0x644(&mut self, value: u8) {
        self.field_0x644 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x690.
    pub fn set_field_0x690(&mut self, value: i32) {
        self.field_0x690 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x694.
    pub fn set_field_0x694(&mut self, value: i32) {
        self.field_0x694 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x918.
    pub fn set_field_0x918(&mut self, value: i32) {
        self.field_0x918 = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn actorstate_setters() {
        let mut s = ActorState::default();
        s.set_field_0x138(0xa5);
        assert_eq!(s.field_0x138, 0xa5);
        assert_eq!(std::mem::offset_of!(ActorState, field_0x138), 0x138);
        s.set_field_0x13c(-987_654_321);
        assert_eq!(s.field_0x13c, -987_654_321);
        assert_eq!(std::mem::offset_of!(ActorState, field_0x13c), 0x13c);
        s.set_field_0x198(-987_654_321);
        assert_eq!(s.field_0x198, -987_654_321);
        assert_eq!(std::mem::offset_of!(ActorState, field_0x198), 0x198);
    }

    #[test]
    fn characterstate_setters() {
        let mut s = CharacterState::default();
        s.set_field_0x1a9(0xa5);
        assert_eq!(s.field_0x1a9, 0xa5);
        assert_eq!(std::mem::offset_of!(CharacterState, field_0x1a9), 0x1a9);
        s.set_field_0x1ac(-5.25);
        assert_eq!(s.field_0x1ac.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(CharacterState, field_0x1ac), 0x1ac);
    }

    #[test]
    fn creaturestate_setters() {
        let mut s = CreatureState::default();
        s.set_field_0x1a0(0xa5);
        assert_eq!(s.field_0x1a0, 0xa5u8 as i8);
        assert_eq!(std::mem::offset_of!(CreatureState, field_0x1a0), 0x1a0);
    }

    #[test]
    fn highprocessstate_setters() {
        let mut s = HighProcessState::default();
        s.set_field_0x2c0(-5.25);
        assert_eq!(s.field_0x2c0.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x2c0), 0x2c0);
        s.set_field_0x2ec(0xa5);
        assert_eq!(s.field_0x2ec, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x2ec), 0x2ec);
        s.set_field_0x2f0(-5.25);
        assert_eq!(s.field_0x2f0.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x2f0), 0x2f0);
        s.set_field_0x304(-987_654_321);
        assert_eq!(s.field_0x304, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x304), 0x304);
        s.set_field_0x308(-5.25);
        assert_eq!(s.field_0x308.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x308), 0x308);
        s.set_field_0x324(0xa5);
        assert_eq!(s.field_0x324, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x324), 0x324);
        s.set_field_0x328(-5.25);
        assert_eq!(s.field_0x328.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x328), 0x328);
        s.set_field_0x32c(-5.25);
        assert_eq!(s.field_0x32c.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x32c), 0x32c);
        s.set_field_0x334(-5.25);
        assert_eq!(s.field_0x334.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x334), 0x334);
        s.set_field_0x340(0xa5);
        assert_eq!(s.field_0x340, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x340), 0x340);
        s.set_field_0x341(0xa5);
        assert_eq!(s.field_0x341, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x341), 0x341);
        s.set_field_0x348(-987_654_321);
        assert_eq!(s.field_0x348, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x348), 0x348);
        s.set_field_0x35c(0xa5);
        assert_eq!(s.field_0x35c, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x35c), 0x35c);
        s.set_field_0x364(-987_654_321);
        assert_eq!(s.field_0x364, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x364), 0x364);
        s.set_field_0x368_to_zero();
        assert_eq!(s.field_0x368, 0);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x368), 0x368);
        s.set_field_0x36c(0xa5);
        assert_eq!(s.field_0x36c, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x36c), 0x36c);
        s.set_field_0x36d(0xa5);
        assert_eq!(s.field_0x36d, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x36d), 0x36d);
        s.set_field_0x370(-5.25);
        assert_eq!(s.field_0x370.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x370), 0x370);
        s.set_field_0x394(-987_654_321);
        assert_eq!(s.field_0x394, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x394), 0x394);
        s.set_field_0x398_to_zero();
        assert_eq!(s.field_0x398, 0);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x398), 0x398);
        s.set_field_0x3a4(-987_654_321);
        assert_eq!(s.field_0x3a4, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3a4), 0x3a4);
        s.set_field_0x3a8(-987_654_321);
        assert_eq!(s.field_0x3a8, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3a8), 0x3a8);
        s.set_field_0x3b1(0xa5);
        assert_eq!(s.field_0x3b1, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3b1), 0x3b1);
        s.set_field_0x3bc(-5.25);
        assert_eq!(s.field_0x3bc.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3bc), 0x3bc);
        s.set_field_0x3c0(-5.25);
        assert_eq!(s.field_0x3c0.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3c0), 0x3c0);
        s.set_field_0x3c4(-987_654_321);
        assert_eq!(s.field_0x3c4, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3c4), 0x3c4);
        s.set_field_0x3c8(0xa5);
        assert_eq!(s.field_0x3c8, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3c8), 0x3c8);
        s.set_field_0x3c9(0xa5);
        assert_eq!(s.field_0x3c9, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3c9), 0x3c9);
        s.set_field_0x3d8(0xa5);
        assert_eq!(s.field_0x3d8, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x3d8), 0x3d8);
        s.set_field_0x408(-5.25);
        assert_eq!(s.field_0x408.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x408), 0x408);
        s.set_field_0x40c_to_zero();
        assert_eq!(s.field_0x40c, 0);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x40c), 0x40c);
        s.set_field_0x410(0xa5);
        assert_eq!(s.field_0x410, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x410), 0x410);
        s.set_field_0x414_to_zero();
        assert_eq!(s.field_0x414, 0);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x414), 0x414);
        s.set_field_0x434(0xa5);
        assert_eq!(s.field_0x434, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x434), 0x434);
        s.set_field_0x435(0xa5);
        assert_eq!(s.field_0x435, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x435), 0x435);
        s.set_field_0x440(-5.25);
        assert_eq!(s.field_0x440.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x440), 0x440);
        s.set_field_0x444(-987_654_321);
        assert_eq!(s.field_0x444, -987_654_321);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x444), 0x444);
        s.set_field_0x449(0xa5);
        assert_eq!(s.field_0x449, 0xa5);
        assert_eq!(std::mem::offset_of!(HighProcessState, field_0x449), 0x449);
    }

    #[test]
    fn lowprocessstate_setters() {
        let mut s = LowProcessState::default();
        s.field_0x30 = 0;
        s.set_field_0x30_bit_1(true);
        assert_eq!(s.field_0x30, 0x02);
        s.set_field_0x30_bit_1(false);
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x30), 0x30);
        s.field_0x30 = 0;
        s.set_field_0x30_bit_4(true);
        assert_eq!(s.field_0x30, 0x10);
        s.set_field_0x30_bit_4(false);
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x30), 0x30);
        s.field_0x30 = 0;
        s.set_field_0x30_bit_2(true);
        assert_eq!(s.field_0x30, 0x04);
        s.set_field_0x30_bit_2(false);
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x30), 0x30);
        s.field_0x30 = 0;
        s.set_field_0x30_bit_0(true);
        assert_eq!(s.field_0x30, 0x01);
        s.set_field_0x30_bit_0(false);
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x30), 0x30);
        s.field_0x30 = 0;
        s.set_field_0x30_bit_5(true);
        assert_eq!(s.field_0x30, 0x20);
        s.set_field_0x30_bit_5(false);
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x30), 0x30);
        s.field_0x30 = 0;
        s.set_field_0x30_bit_7(true);
        assert_eq!(s.field_0x30, 0x80);
        s.set_field_0x30_bit_7(false);
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x30), 0x30);
        s.field_0x30 = 0;
        s.set_field_0x30_bit_3(true);
        assert_eq!(s.field_0x30, 0x08);
        s.set_field_0x30_bit_3(false);
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x30), 0x30);
        s.set_field_0x58(-987_654_321);
        assert_eq!(s.field_0x58, -987_654_321);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0x58), 0x58);
        s.set_field_0xa4(-5.25);
        assert_eq!(s.field_0xa4.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0xa4), 0xa4);
        s.set_field_0xa8(-5.25);
        assert_eq!(s.field_0xa8.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(LowProcessState, field_0xa8), 0xa8);
    }

    #[test]
    fn middlehighprocessstate_setters() {
        let mut s = MiddleHighProcessState::default();
        s.set_field_0x68(-987_654_321);
        assert_eq!(s.field_0x68, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x68), 0x68);
        s.set_field_0xe0(0xa5);
        assert_eq!(s.field_0xe0, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0xe0), 0xe0);
        s.set_field_0xf0(-987_654_321);
        assert_eq!(s.field_0xf0, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0xf0), 0xf0);
        s.set_field_0x10c(-987_654_321);
        assert_eq!(s.field_0x10c, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x10c), 0x10c);
        s.set_field_0x130(-987_654_321);
        assert_eq!(s.field_0x130, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x130), 0x130);
        s.set_field_0x134(0xa5);
        assert_eq!(s.field_0x134, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x134), 0x134);
        s.set_field_0x13c(0xa5);
        assert_eq!(s.field_0x13c, 0xa5u8 as i8);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x13c), 0x13c);
        s.set_field_0x158(-987_654_321);
        assert_eq!(s.field_0x158, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x158), 0x158);
        s.set_field_0x15c(-987_654_321);
        assert_eq!(s.field_0x15c, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x15c), 0x15c);
        s.set_field_0x160(-987_654_321);
        assert_eq!(s.field_0x160, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x160), 0x160);
        s.set_field_0x164(-987_654_321);
        assert_eq!(s.field_0x164, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x164), 0x164);
        s.set_field_0x168(0xa5);
        assert_eq!(s.field_0x168, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x168), 0x168);
        s.set_field_0x16c(-987_654_321);
        assert_eq!(s.field_0x16c, (-987_654_321i32) as u32);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x16c), 0x16c);
        s.set_field_0x170(-5.25);
        assert_eq!(s.field_0x170.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x170), 0x170);
        s.set_field_0x174(-5.25);
        assert_eq!(s.field_0x174.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x174), 0x174);
        s.set_field_0x180_to_one();
        assert_eq!(s.field_0x180, 1);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x180), 0x180);
        s.set_field_0x188(0xa5);
        assert_eq!(s.field_0x188, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x188), 0x188);
        s.set_field_0x18b(0xa5);
        assert_eq!(s.field_0x18b, 0xa5u8 as i8);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x18b), 0x18b);
        s.set_field_0x18c_to_zero();
        assert_eq!(s.field_0x18c, 0);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x18c), 0x18c);
        s.set_field_0x18d(0xa5);
        assert_eq!(s.field_0x18d, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x18d), 0x18d);
        s.set_field_0x19c(0xa5);
        assert_eq!(s.field_0x19c, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x19c), 0x19c);
        s.set_field_0x19d(0xa5);
        assert_eq!(s.field_0x19d, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x19d), 0x19d);
        s.set_field_0x1a4(-987_654_321);
        assert_eq!(s.field_0x1a4, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1a4), 0x1a4);
        s.set_field_0x1bc(-987_654_321);
        assert_eq!(s.field_0x1bc, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1bc), 0x1bc);
        s.set_field_0x1d8(0xa5);
        assert_eq!(s.field_0x1d8, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1d8), 0x1d8);
        s.set_field_0x1d9(0xa5);
        assert_eq!(s.field_0x1d9, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1d9), 0x1d9);
        s.set_field_0x1da(0xa5);
        assert_eq!(s.field_0x1da, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x1da), 0x1da);
        s.set_field_0x224(-987_654_321);
        assert_eq!(s.field_0x224, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x224), 0x224);
        s.set_field_0x228(0xa5);
        assert_eq!(s.field_0x228, 0xa5);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x228), 0x228);
        s.set_field_0x234(-5.25);
        assert_eq!(s.field_0x234.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x234), 0x234);
        s.set_field_0x23c(-5.25);
        assert_eq!(s.field_0x23c.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x23c), 0x23c);
        s.set_field_0x244(-987_654_321);
        assert_eq!(s.field_0x244, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x244), 0x244);
        s.set_field_0x248(-987_654_321);
        assert_eq!(s.field_0x248, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x248), 0x248);
        s.set_field_0x24c(-987_654_321);
        assert_eq!(s.field_0x24c, (-987_654_321i32) as u32);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x24c), 0x24c);
        s.set_field_0x250(-987_654_321);
        assert_eq!(s.field_0x250, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleHighProcessState, field_0x250), 0x250);
    }

    #[test]
    fn middlelowprocessstate_setters() {
        let mut s = MiddleLowProcessState::default();
        s.set_field_0xb4(-987_654_321);
        assert_eq!(s.field_0xb4, -987_654_321);
        assert_eq!(std::mem::offset_of!(MiddleLowProcessState, field_0xb4), 0xb4);
    }

    #[test]
    fn playercharacterstate_setters() {
        let mut s = PlayerCharacterState::default();
        s.set_field_0x150(-987_654_321);
        assert_eq!(s.field_0x150, -987_654_321);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x150), 0x150);
        s.set_field_0x644(0xa5);
        assert_eq!(s.field_0x644, 0xa5);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x644), 0x644);
        s.set_field_0x690(-987_654_321);
        assert_eq!(s.field_0x690, -987_654_321);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x690), 0x690);
        s.set_field_0x694(-987_654_321);
        assert_eq!(s.field_0x694, -987_654_321);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x694), 0x694);
        s.set_field_0x918(-987_654_321);
        assert_eq!(s.field_0x918, -987_654_321);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x918), 0x918);
    }
}

/// External effects of the middle-low process teardown, supplied by
/// the caller because they act on objects outside this state: the
/// member sub-object that sits immediately after this state, and the
/// base low-process teardown.
pub struct MiddleLowProcessTeardownHooks {
    /// Destroys the member sub-object at byte offset 0xb8 from the
    /// process object base (immediately after this state).
    pub destroy_trailing_member: fn(*mut u8),
    /// Runs the base low-process teardown on this object.
    pub destroy_base: fn(*mut MiddleLowProcessState),
}

impl MiddleLowProcessState {
    /// The middle-low process destructor body, in trace order:
    ///
    /// 1. Restore the table word at offset 0, unconditionally.
    /// 2. Destroy the member sub-object at offset 0xb8.
    /// 3. Run the base low-process teardown.
    ///
    /// The table word is a 32-bit value in the original layout and
    /// is written at that width. The caller guarantees the member
    /// sub-object at offset 0xb8 is live.
    pub fn destroy(&mut self, own_vtable: u32, hooks: &MiddleLowProcessTeardownHooks) {
        let state = self as *mut MiddleLowProcessState;
        unsafe {
            let base = state as *mut u8;
            (base as *mut u32).write(own_vtable);
            (hooks.destroy_trailing_member)(base.add(0xb8));
            (hooks.destroy_base)(state);
        }
    }
}

#[cfg(test)]
mod fam4_1b_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    static MEMBER_POINTERS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static TABLE_WORD_AT_MEMBER_DESTROY: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn hook_destroy_member(member: *mut u8) {
        EVENTS.lock().unwrap().push("member");
        MEMBER_POINTERS.lock().unwrap().push(member as usize);
        // The member pointer is the object base + 0xb8, so the table
        // word at the base is 0xb8 bytes before it; it must already
        // hold the restored table word when the member is destroyed.
        let word = unsafe { (member.sub(0xb8) as *const u32).read() };
        TABLE_WORD_AT_MEMBER_DESTROY.lock().unwrap().push(word);
    }

    fn hook_destroy_base(_state: *mut MiddleLowProcessState) {
        EVENTS.lock().unwrap().push("base");
    }

    fn hooks() -> MiddleLowProcessTeardownHooks {
        MiddleLowProcessTeardownHooks {
            destroy_trailing_member: hook_destroy_member,
            destroy_base: hook_destroy_base,
        }
    }

    #[test]
    fn destroy_order_member_then_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        EVENTS.lock().unwrap().clear();
        MEMBER_POINTERS.lock().unwrap().clear();
        TABLE_WORD_AT_MEMBER_DESTROY.lock().unwrap().clear();
        // The object block extends past the state to hold the
        // member sub-object at offset 0xb8.
        let mut block = vec![0_u8; 0xc0];
        let base_ptr = block.as_mut_ptr();
        let state = unsafe { &mut *(base_ptr as *mut MiddleLowProcessState) };
        state.field_0xb0 = 111;
        state.field_0xb4 = 222;
        state.destroy(0x1111_2222, &hooks());
        assert_eq!(*EVENTS.lock().unwrap(), vec!["member", "base"]);
        assert_eq!(
            *MEMBER_POINTERS.lock().unwrap(),
            vec![base_ptr as usize + 0xb8]
        );
        // The table word was already restored when the member
        // teardown ran.
        assert_eq!(*TABLE_WORD_AT_MEMBER_DESTROY.lock().unwrap(), vec![0x1111_2222]);
        // The modeled fields are untouched by the teardown.
        assert_eq!(state.field_0xb0, 111);
        assert_eq!(state.field_0xb4, 222);
    }

    #[test]
    fn destroy_restores_table_word_at_offset_zero() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let mut block = vec![0_u8; 0xc0];
        let base_ptr = block.as_mut_ptr();
        let state = unsafe { &mut *(base_ptr as *mut MiddleLowProcessState) };
        state.destroy(0x1234_5678, &hooks());
        let word = unsafe { (base_ptr as *const u32).read() };
        assert_eq!(word, 0x1234_5678);
        // Only the table word is written inside the state: the
        // proven fields keep their default values.
        assert_eq!(state.field_0xb0(), 0);
        assert_eq!(state.field_0xb4(), 0);
    }
}
