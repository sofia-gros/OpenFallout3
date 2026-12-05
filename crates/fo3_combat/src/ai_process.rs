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
    _pad_0x44a: [u8; 18],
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
        assert_eq!(std::mem::size_of::<HighProcessState>(), 0x45c);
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
    _pad_0x91c: [u8; 156],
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
        assert_eq!(std::mem::size_of::<PlayerCharacterState>(), 0x9b8);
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

// ---------------------------------------------------------------------------
// F4-M6a additions: the middle-high and high process destructor
// bodies. Both bodies work on the raw object words at their proven
// offsets (the proven scalar fields keep their storage types; the
// teardown reads and writes the same words as 32-bit values), and
// every effect outside these states is a caller-supplied hook, one
// per distinct external call in the original trace, at its exact
// position. Several zero stores sit inside their non-null branch in
// the original bodies; those placements are reproduced exactly.
// ---------------------------------------------------------------------------

/// Reads one 32-bit word of an object at a byte offset.
unsafe fn teardown_read_word(base: *const u8, offset: usize) -> u32 {
    (base.add(offset) as *const u32).read_unaligned()
}

/// Writes one 32-bit word of an object at a byte offset.
unsafe fn teardown_write_word(base: *mut u8, offset: usize, value: u32) {
    (base.add(offset) as *mut u32).write_unaligned(value);
}

/// External effects of the middle-high process teardown.
pub struct MiddleHighProcessTeardownHooks {
    /// Frees one block through the memory manager.
    pub free_memory: fn(u32),
    /// Runs the deleting destructor of one list item (the item is
    /// destroyed through its own table's first entry with the
    /// deleting flag set).
    pub destroy_list_item: fn(u32),
    /// Destroys the intrusive list whose head is the argument: the
    /// head is either an embedded head address or a stored head
    /// pointer value, exactly as the original passes it.
    pub destroy_list_head: fn(*mut u8),
    /// Reads the {data, next} words of one external list node.
    pub read_list_node: fn(u32) -> (u32, u32),
    /// Stores the next word of one external list node.
    pub write_list_node_next: fn(u32, u32),
    /// Releases one list-owner object (the owner first drains the
    /// list it points at and the list inside that target, then the
    /// caller frees the owner itself).
    pub release_list_owner: fn(u32),
    /// Checked reference release: decrements the count at offset 4
    /// of the object and, when it reaches zero, calls the table
    /// entry at offset 4.
    pub checked_decref: fn(u32),
    /// Checked reference release of the second shape: decrements
    /// the count at offset 8 and, when it reaches zero, runs the
    /// deleting destructor through the table's first entry.
    pub checked_decref_deleting: fn(u32),
    /// Asks the global save manager whether it holds the reference
    /// member's target.
    pub save_manager_holds_reference: fn() -> bool,
    /// Hands the reference member's target to the save manager for
    /// removal.
    pub save_manager_remove_reference: fn(u32),
    /// Calls this process's virtual member at table offset 0x208
    /// and returns its result.
    pub process_virtual_at_0x208: fn(*mut MiddleHighProcessState) -> u32,
    /// Clears the reference member at offset 0xe4 (forward-body
    /// form).
    pub clear_reference_member: fn(*mut u8),
    /// Destroys the reference member at offset 0xe4 (member
    /// destructor form, used by the tail phase).
    pub destroy_reference_member: fn(*mut u8),
    /// Calls this process's virtual member at table offset 0x240.
    pub process_virtual_at_0x240: fn(*mut MiddleHighProcessState),
    /// Releases the object stored at offset 0x1c0 after its three
    /// trailing words have been zeroed.
    pub release_object_at_0x1c0: fn(u32),
    /// Runs the per-item call for one node item of the list stored
    /// at offset 0x1ac.
    pub process_list_item: fn(u32),
    /// Destroys the member object stored at offset 0x120.
    pub destroy_member_object: fn(u32),
    /// The mid-body helper call on this process.
    pub run_process_helper: fn(*mut MiddleHighProcessState),
    /// Runs the per-item call for one item of the embedded list at
    /// offset 0x1b0 before the item is freed.
    pub drain_list_item: fn(u32),
    /// Destroys the object stored at offset 0x1a0 (the caller frees
    /// it afterwards).
    pub destroy_owned_object: fn(u32),
    /// The late helper call on this process. Its contract: it
    /// drains the head pointer stored at offset 0x230 (per node it
    /// reports the node's item at offset 0x14 to the global
    /// registry, releases that item with the offset-8 checked
    /// release shape, and frees the node), then destroys and frees
    /// the head itself and zeroes offset 0x230.
    pub drain_trailing_lists: fn(*mut MiddleHighProcessState),
    /// Runs the base middle-low process teardown on this object.
    pub destroy_base: fn(*mut MiddleHighProcessState),
}

impl MiddleHighProcessState {
    /// The middle-high process destructor body, in trace order.
    /// The forward body is followed by the compiler member
    /// destructor tail (descending teardown states), whose steps
    /// mostly re-run forward steps that are no-ops because the
    /// forward step zeroed the member, and finally the base
    /// middle-low teardown.
    pub fn destroy(&mut self, own_vtable: u32, hooks: &MiddleHighProcessTeardownHooks) {
        let state = self as *mut MiddleHighProcessState;
        let base = state as *mut u8;
        unsafe {
            teardown_write_word(base, 0x00, own_vtable);
            // Owned pointer at 0x2c: freed; its zero store is on
            // the non-null path only.
            let owned = teardown_read_word(base, 0x2c);
            if owned != 0 {
                (hooks.free_memory)(owned);
                teardown_write_word(base, 0x2c, 0);
            }
            // Head pointer at 0x1b8: walk the nodes, running the
            // deleting destructor of each item, stopping at the
            // first node whose item is zero; then destroy the
            // head, reload it, and destroy and free it if it is
            // still stored. No zero store to 0x1b8.
            let head = teardown_read_word(base, 0x1b8);
            if head != 0 {
                let mut node = head;
                loop {
                    let (data, next) = (hooks.read_list_node)(node);
                    if data == 0 {
                        break;
                    }
                    (hooks.destroy_list_item)(data);
                    node = next;
                    if node == 0 {
                        break;
                    }
                }
                (hooks.destroy_list_head)(teardown_read_word(base, 0x1b8) as *mut u8);
                let reloaded = teardown_read_word(base, 0x1b8);
                if reloaded != 0 {
                    (hooks.destroy_list_head)(reloaded as *mut u8);
                    (hooks.free_memory)(reloaded);
                }
            }
            // List-owner pointers at 0x114 and 0x118: released and
            // freed; then three unconditional zero stores in order.
            for offset in [0x114_usize, 0x118] {
                let owner = teardown_read_word(base, offset);
                if owner != 0 {
                    (hooks.release_list_owner)(owner);
                    (hooks.free_memory)(owner);
                }
            }
            teardown_write_word(base, 0x130, 0);
            teardown_write_word(base, 0x114, 0);
            teardown_write_word(base, 0x118, 0);
            // Smart pointer at 0x138: checked release; the zero
            // store is on the non-null path only.
            let smart = teardown_read_word(base, 0x138);
            if smart != 0 {
                (hooks.checked_decref)(smart);
                teardown_write_word(base, 0x138, 0);
            }
            // Reference member at 0xe4.
            let target = teardown_read_word(base, 0xe4);
            if target != 0 {
                if (hooks.save_manager_holds_reference)() {
                    (hooks.save_manager_remove_reference)(target);
                } else {
                    let result = (hooks.process_virtual_at_0x208)(state);
                    (hooks.clear_reference_member)(base.add(0xe4));
                    if result != 0 {
                        (hooks.process_virtual_at_0x240)(state);
                    }
                }
            }
            // Embedded head at 0xc8: destroyed only when either of
            // its two words is non-zero.
            if teardown_read_word(base, 0xcc) != 0 || teardown_read_word(base, 0xc8) != 0 {
                (hooks.destroy_list_head)(base.add(0xc8));
            }
            // Pointer at 0x1c0: its three trailing words are
            // zeroed before its release call; the zero store to
            // 0x1c0 itself is unconditional.
            let object = teardown_read_word(base, 0x1c0);
            if object != 0 {
                teardown_write_word(base, 0x1c4, 0);
                teardown_write_word(base, 0x1c8, 0);
                teardown_write_word(base, 0x1cc, 0);
                (hooks.release_object_at_0x1c0)(object);
            }
            teardown_write_word(base, 0x1c0, 0);
            // Smart pointer at 0x220: checked release; zero store
            // on the non-null path only.
            let smart = teardown_read_word(base, 0x220);
            if smart != 0 {
                (hooks.checked_decref)(smart);
                teardown_write_word(base, 0x220, 0);
            }
            // Embedded head at 0xd0: destroyed unconditionally.
            (hooks.destroy_list_head)(base.add(0xd0));
            // Head pointer at 0x1ac: walk while a node has an item
            // or a next node, running the per-item call for each
            // non-zero item; then the same destroy/reload/free
            // pattern as 0x1b8. The zero store is unconditional.
            let head = teardown_read_word(base, 0x1ac);
            if head != 0 {
                let mut node = head;
                loop {
                    let (data, next) = (hooks.read_list_node)(node);
                    if data == 0 && next == 0 {
                        break;
                    }
                    if data != 0 {
                        (hooks.process_list_item)(data);
                    }
                    node = next;
                    if node == 0 {
                        break;
                    }
                }
                (hooks.destroy_list_head)(teardown_read_word(base, 0x1ac) as *mut u8);
                let reloaded = teardown_read_word(base, 0x1ac);
                if reloaded != 0 {
                    (hooks.destroy_list_head)(reloaded as *mut u8);
                    (hooks.free_memory)(reloaded);
                }
            }
            teardown_write_word(base, 0x1ac, 0);
            // Smart pointer at 0x11c: offset-8 checked release;
            // zero store on the non-null path only.
            let smart = teardown_read_word(base, 0x11c);
            if smart != 0 {
                (hooks.checked_decref_deleting)(smart);
                teardown_write_word(base, 0x11c, 0);
            }
            // Member object at 0x120: destroyed; zero store on
            // the non-null path only.
            let member = teardown_read_word(base, 0x120);
            if member != 0 {
                (hooks.destroy_member_object)(member);
                teardown_write_word(base, 0x120, 0);
            }
            // Mid-body helper.
            (hooks.run_process_helper)(state);
            // Embedded head at 0x1b0: inline splice drain. While
            // the head has an item or a next node: run the per-item
            // call on the item and free it; then splice the next
            // node into the head (the node's own next word is
            // zeroed, the node is list-destroyed and freed), or,
            // with no next node, zero the head's item word.
            loop {
                let data = teardown_read_word(base, 0x1b0);
                let next = teardown_read_word(base, 0x1b4);
                if data == 0 && next == 0 {
                    break;
                }
                if data != 0 {
                    (hooks.drain_list_item)(data);
                    (hooks.free_memory)(data);
                }
                if next != 0 {
                    let (next_data, next_next) = (hooks.read_list_node)(next);
                    teardown_write_word(base, 0x1b0, next_data);
                    teardown_write_word(base, 0x1b4, next_next);
                    (hooks.write_list_node_next)(next, 0);
                    (hooks.destroy_list_head)(next as *mut u8);
                    (hooks.free_memory)(next);
                } else {
                    teardown_write_word(base, 0x1b0, 0);
                }
            }
            // Pointer at 0x1a0: destroyed and freed. No zero store.
            let owned = teardown_read_word(base, 0x1a0);
            if owned != 0 {
                (hooks.destroy_owned_object)(owned);
                (hooks.free_memory)(owned);
            }
            // Pointer at 0x240: freed. No zero store.
            let owned = teardown_read_word(base, 0x240);
            if owned != 0 {
                (hooks.free_memory)(owned);
            }
            // Three unconditional zero stores.
            teardown_write_word(base, 0x248, 0);
            teardown_write_word(base, 0x24c, 0);
            teardown_write_word(base, 0x250, 0);
            // Late helper (drains the head pointer at 0x230).
            (hooks.drain_trailing_lists)(state);
            // Tail phase, descending teardown states.
            let smart = teardown_read_word(base, 0x220);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            (hooks.destroy_list_head)(base.add(0x1b0));
            let smart = teardown_read_word(base, 0x138);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            let member = teardown_read_word(base, 0x120);
            if member != 0 {
                (hooks.destroy_member_object)(member);
            }
            let smart = teardown_read_word(base, 0x11c);
            if smart != 0 {
                (hooks.checked_decref_deleting)(smart);
            }
            (hooks.destroy_reference_member)(base.add(0xe4));
            (hooks.destroy_list_head)(base.add(0xd0));
            (hooks.destroy_list_head)(base.add(0xc8));
            // Base middle-low teardown.
            (hooks.destroy_base)(state);
        }
    }
}

/// External effects of the high process teardown.
pub struct HighProcessTeardownHooks {
    /// Frees one block through the memory manager.
    pub free_memory: fn(u32),
    /// Destroys the intrusive list whose head is the argument.
    pub destroy_list_head: fn(*mut u8),
    /// Reads the {data, next} words of one external list node.
    pub read_list_node: fn(u32) -> (u32, u32),
    /// Checked reference release: decrements the count at offset 4
    /// of the object and, when it reaches zero, calls the table
    /// entry at offset 4.
    pub checked_decref: fn(u32),
    /// Checked reference release of a sub-object: the stored
    /// pointer addresses a wrapper whose member at offset 0x14 is
    /// released with the count at offset 0x18 and the table entry
    /// at offset 4 of that member.
    pub checked_decref_subobject: fn(u32),
    /// Unchecked reference release: decrements the count at
    /// offset 0x0c and discards the result (no destructor call).
    pub unchecked_decref: fn(u32),
    /// Reports whether the global current-process pointer's stored
    /// process is this object.
    pub player_process_is_current: fn(*mut HighProcessState) -> bool,
    /// Reports whether the game is exiting.
    pub game_is_exiting: fn() -> bool,
    /// Logs the warning that the player character's high process
    /// must not be destroyed before the game exits.
    pub log_player_process_warning: fn(),
    /// Detaches the health bar from its parent when it has one.
    pub detach_health_bar: fn(u32),
    /// The mid-body helper call on this process.
    pub run_process_helper: fn(*mut HighProcessState),
    /// Reports whether one sound handle (addressed by its first
    /// word) is valid.
    pub sound_handle_is_valid: fn(*mut u8) -> bool,
    /// Reports whether one sound handle is currently playing.
    pub sound_handle_is_playing: fn(*mut u8) -> bool,
    /// Stops one sound handle.
    pub sound_handle_stop: fn(*mut u8),
    /// Releases one sound handle.
    pub sound_handle_release: fn(*mut u8),
    /// Destroys the object stored at offset 0x360 (the caller
    /// frees it afterwards).
    pub destroy_object_at_0x360: fn(u32),
    /// Destroys the object stored at offset 0x3cc (the caller
    /// frees it afterwards).
    pub destroy_object_at_0x3cc: fn(u32),
    /// Destroys the object stored at offset 0x3c4 (the caller
    /// frees it afterwards).
    pub destroy_owned_object: fn(u32),
    /// Runs the element-destructor iterator over the two words at
    /// offset 0x354 (stride 4, the word-pair element destructor).
    pub destroy_word_pair_at_0x354: fn(*mut u8),
    /// Runs the element-destructor iterator over the two smart
    /// pointers at offset 0x34c (stride 4).
    pub destroy_pointer_pair_at_0x34c: fn(*mut u8),
    /// Runs the element-destructor iterator over the two sound
    /// handles at offset 0x30c (stride 0x0c).
    pub destroy_sound_handle_pair_at_0x30c: fn(*mut u8),
    /// Runs the base middle-high process teardown on this object.
    pub destroy_base: fn(*mut HighProcessState),
}

impl HighProcessState {
    /// The high process destructor body, in trace order. The
    /// forward body is followed by the compiler member destructor
    /// tail (descending teardown states) and finally the base
    /// middle-high teardown.
    pub fn destroy(&mut self, own_vtable: u32, hooks: &HighProcessTeardownHooks) {
        let state = self as *mut HighProcessState;
        let base = state as *mut u8;
        unsafe {
            teardown_write_word(base, 0x00, own_vtable);
            // Player guard: only when this object is the current
            // player process and the game is not exiting.
            if (hooks.player_process_is_current)(state) && !(hooks.game_is_exiting)() {
                (hooks.log_player_process_warning)();
            }
            // Health bar at 0x378: detach from its parent, then
            // the checked release of the reloaded pointer; the
            // zero store is on the non-null path only.
            let health_bar = teardown_read_word(base, 0x378);
            if health_bar != 0 {
                (hooks.detach_health_bar)(health_bar);
                let reloaded = teardown_read_word(base, 0x378);
                if reloaded != 0 {
                    (hooks.checked_decref)(reloaded);
                    teardown_write_word(base, 0x378, 0);
                }
            }
            // Pointer at 0x3c4: destroyed and freed.
            let owned = teardown_read_word(base, 0x3c4);
            if owned != 0 {
                (hooks.destroy_owned_object)(owned);
                (hooks.free_memory)(owned);
            }
            // Last-spoke head pointer at 0x25c: the value is loaded
            // first, then the two unconditional zero stores run,
            // then the head is list-destroyed unconditionally
            // (with the loaded value, even when zero), reloaded,
            // and destroyed and freed when still stored. No zero
            // store to 0x25c.
            let last_spoke = teardown_read_word(base, 0x25c);
            teardown_write_word(base, 0x3c4, 0);
            teardown_write_word(base, 0x2c4, 0);
            (hooks.destroy_list_head)(last_spoke as *mut u8);
            let reloaded = teardown_read_word(base, 0x25c);
            if reloaded != 0 {
                (hooks.destroy_list_head)(reloaded as *mut u8);
                (hooks.free_memory)(reloaded);
            }
            // Four detection-list head pointers, in the order
            // 0x254, 0x260, 0x264, 0x258. Per head: walk the
            // nodes freeing each non-zero item through the memory
            // manager (plain free, no destructor call), stopping
            // at the first zero item; then the unconditional
            // destroy / reload / destroy-and-free pattern. No
            // zero stores.
            for offset in [0x254_usize, 0x260, 0x264, 0x258] {
                let head = teardown_read_word(base, offset);
                if head != 0 {
                    let mut node = head;
                    loop {
                        let (data, next) = (hooks.read_list_node)(node);
                        if data == 0 {
                            break;
                        }
                        (hooks.free_memory)(data);
                        node = next;
                        if node == 0 {
                            break;
                        }
                    }
                }
                (hooks.destroy_list_head)(teardown_read_word(base, offset) as *mut u8);
                let reloaded = teardown_read_word(base, offset);
                if reloaded != 0 {
                    (hooks.destroy_list_head)(reloaded as *mut u8);
                    (hooks.free_memory)(reloaded);
                }
            }
            // Mid-body helper.
            (hooks.run_process_helper)(state);
            // Two sound handles at 0x30c, stride 0x0c. For each
            // valid handle: stop it when it is playing, release
            // it, then reset its three words (id to all-ones, the
            // byte at offset 4 to zero, the word at offset 8 to
            // zero). The stores are inside the valid branch.
            for index in 0..2_usize {
                let handle = base.add(0x30c + index * 0x0c);
                if (hooks.sound_handle_is_valid)(handle) {
                    if (hooks.sound_handle_is_playing)(handle) {
                        (hooks.sound_handle_stop)(handle);
                    }
                    (hooks.sound_handle_release)(handle);
                    teardown_write_word(handle, 0x00, 0xffff_ffff);
                    handle.add(4).write(0);
                    teardown_write_word(handle, 0x08, 0);
                }
            }
            // Pointer at 0x360: destroyed and freed. No zero store.
            let owned = teardown_read_word(base, 0x360);
            if owned != 0 {
                (hooks.destroy_object_at_0x360)(owned);
                (hooks.free_memory)(owned);
            }
            // Head pointer at 0x3ac: destroy / reload /
            // destroy-and-free, all inside the non-null branch,
            // which also holds the zero store.
            let head = teardown_read_word(base, 0x3ac);
            if head != 0 {
                (hooks.destroy_list_head)(head as *mut u8);
                let reloaded = teardown_read_word(base, 0x3ac);
                if reloaded != 0 {
                    (hooks.destroy_list_head)(reloaded as *mut u8);
                    (hooks.free_memory)(reloaded);
                }
                teardown_write_word(base, 0x3ac, 0);
            }
            // Pointer at 0x3cc: destroyed and freed. Its zero
            // store is unconditional and sits after this step.
            let owned = teardown_read_word(base, 0x3cc);
            if owned != 0 {
                (hooks.destroy_object_at_0x3cc)(owned);
                (hooks.free_memory)(owned);
            }
            // Pointer at 0x418: freed; its zero store is on the
            // non-null path only.
            teardown_write_word(base, 0x3cc, 0);
            let owned = teardown_read_word(base, 0x418);
            if owned != 0 {
                (hooks.free_memory)(owned);
                teardown_write_word(base, 0x418, 0);
            }
            // Smart pointers at 0x34c and 0x350: checked releases;
            // zero stores on the non-null paths only.
            for offset in [0x34c_usize, 0x350] {
                let smart = teardown_read_word(base, offset);
                if smart != 0 {
                    (hooks.checked_decref)(smart);
                    teardown_write_word(base, offset, 0);
                }
            }
            // Pointers at 0x354 and 0x358: unchecked releases
            // (decrement only, result discarded); zero stores on
            // the non-null paths only.
            for offset in [0x354_usize, 0x358] {
                let owned = teardown_read_word(base, offset);
                if owned != 0 {
                    (hooks.unchecked_decref)(owned);
                    teardown_write_word(base, offset, 0);
                }
            }
            // Smart pointer at 0x424: checked release; zero store
            // on the non-null path only.
            let smart = teardown_read_word(base, 0x424);
            if smart != 0 {
                (hooks.checked_decref)(smart);
                teardown_write_word(base, 0x424, 0);
            }
            // Pointer at 0x3d4: freed. No zero store.
            let owned = teardown_read_word(base, 0x3d4);
            if owned != 0 {
                (hooks.free_memory)(owned);
            }
            // Tail phase, descending teardown states.
            let sub = teardown_read_word(base, 0x458);
            if sub != 0 {
                (hooks.checked_decref_subobject)(sub);
            }
            let sub = teardown_read_word(base, 0x454);
            if sub != 0 {
                (hooks.checked_decref_subobject)(sub);
            }
            let smart = teardown_read_word(base, 0x450);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            let smart = teardown_read_word(base, 0x44c);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            let smart = teardown_read_word(base, 0x424);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            (hooks.destroy_list_head)(base.add(0x38c));
            (hooks.destroy_list_head)(base.add(0x384));
            let health_bar = teardown_read_word(base, 0x378);
            if health_bar != 0 {
                (hooks.checked_decref)(health_bar);
            }
            (hooks.destroy_word_pair_at_0x354)(base.add(0x354));
            (hooks.destroy_pointer_pair_at_0x34c)(base.add(0x34c));
            (hooks.destroy_sound_handle_pair_at_0x30c)(base.add(0x30c));
            (hooks.destroy_list_head)(base.add(0x284));
            (hooks.destroy_list_head)(base.add(0x27c));
            (hooks.destroy_list_head)(base.add(0x274));
            (hooks.destroy_list_head)(base.add(0x26c));
            // Base middle-high teardown.
            (hooks.destroy_base)(state);
        }
    }
}

#[cfg(test)]
mod fam4_m6a_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static NODES: Mutex<Vec<(u32, (u32, u32))>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    static SAVE_HOLDS: Mutex<bool> = Mutex::new(false);
    static VIRTUAL_208_RESULT: Mutex<u32> = Mutex::new(0);
    static PLAYER_CURRENT: Mutex<bool> = Mutex::new(false);
    static GAME_EXITING: Mutex<bool> = Mutex::new(false);
    static SOUND_VALID: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static SOUND_PLAYING: Mutex<Vec<usize>> = Mutex::new(Vec::new());

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn reset() {
        EVENTS.lock().unwrap().clear();
        NODES.lock().unwrap().clear();
        *SAVE_HOLDS.lock().unwrap() = false;
        *VIRTUAL_208_RESULT.lock().unwrap() = 0;
        *PLAYER_CURRENT.lock().unwrap() = false;
        *GAME_EXITING.lock().unwrap() = false;
        SOUND_VALID.lock().unwrap().clear();
        SOUND_PLAYING.lock().unwrap().clear();
    }

    fn set_node(node: u32, data: u32, next: u32) {
        NODES.lock().unwrap().push((node, (data, next)));
    }

    fn read_node(node: u32) -> (u32, u32) {
        NODES
            .lock()
            .unwrap()
            .iter()
            .find(|(n, _)| *n == node)
            .map(|(_, words)| *words)
            .unwrap_or((0, 0))
    }

    fn set_word(state: *mut u8, offset: usize, value: u32) {
        unsafe { teardown_write_word(state, offset, value) }
    }

    fn get_word(state: *const u8, offset: usize) -> u32 {
        unsafe { teardown_read_word(state, offset) }
    }

    // -- shared recording hooks -------------------------------------------

    fn hook_free(value: u32) {
        log(format!("free:{value:#x}"));
    }
    fn hook_list_head(head: *mut u8) {
        log(format!("list_head:{}", head as usize));
    }
    fn hook_read_node(node: u32) -> (u32, u32) {
        read_node(node)
    }

    // -- middle-high hooks -------------------------------------------------

    fn mh_destroy_item(value: u32) {
        log(format!("destroy_item:{value:#x}"));
    }
    fn mh_release_owner(value: u32) {
        log(format!("release_owner:{value:#x}"));
    }
    fn mh_checked(value: u32) {
        log(format!("checked:{value:#x}"));
    }
    fn mh_checked_deleting(value: u32) {
        log(format!("checked_deleting:{value:#x}"));
    }
    fn mh_save_holds() -> bool {
        *SAVE_HOLDS.lock().unwrap()
    }
    fn mh_save_remove(value: u32) {
        log(format!("save_remove:{value:#x}"));
    }
    fn mh_virtual_208(_state: *mut MiddleHighProcessState) -> u32 {
        log("virtual_208".to_string());
        *VIRTUAL_208_RESULT.lock().unwrap()
    }
    fn mh_clear_reference(member: *mut u8) {
        log(format!("clear_ref:{}", member as usize));
    }
    fn mh_destroy_reference(member: *mut u8) {
        log(format!("destroy_ref:{}", member as usize));
    }
    fn mh_virtual_240(_state: *mut MiddleHighProcessState) {
        log("virtual_240".to_string());
    }
    fn mh_release_1c0(value: u32) {
        log(format!("release_1c0:{value:#x}"));
    }
    fn mh_process_item(value: u32) {
        log(format!("process_item:{value:#x}"));
    }
    fn mh_destroy_member(value: u32) {
        log(format!("destroy_member:{value:#x}"));
    }
    fn mh_helper(_state: *mut MiddleHighProcessState) {
        log("helper".to_string());
    }
    fn mh_drain_item(value: u32) {
        log(format!("drain_item:{value:#x}"));
    }
    fn mh_write_next(node: u32, next: u32) {
        log(format!("node_next:{node:#x}={next:#x}"));
        let mut nodes = NODES.lock().unwrap();
        if let Some(entry) = nodes.iter_mut().find(|(n, _)| *n == node) {
            entry.1 .1 = next;
        }
    }
    fn mh_destroy_owned(value: u32) {
        log(format!("destroy_owned:{value:#x}"));
    }
    fn mh_trailing(_state: *mut MiddleHighProcessState) {
        log("trailing".to_string());
    }
    fn mh_base(_state: *mut MiddleHighProcessState) {
        log("base".to_string());
    }

    fn mh_hooks() -> MiddleHighProcessTeardownHooks {
        MiddleHighProcessTeardownHooks {
            free_memory: hook_free,
            destroy_list_item: mh_destroy_item,
            destroy_list_head: hook_list_head,
            read_list_node: hook_read_node,
            write_list_node_next: mh_write_next,
            release_list_owner: mh_release_owner,
            checked_decref: mh_checked,
            checked_decref_deleting: mh_checked_deleting,
            save_manager_holds_reference: mh_save_holds,
            save_manager_remove_reference: mh_save_remove,
            process_virtual_at_0x208: mh_virtual_208,
            clear_reference_member: mh_clear_reference,
            destroy_reference_member: mh_destroy_reference,
            process_virtual_at_0x240: mh_virtual_240,
            release_object_at_0x1c0: mh_release_1c0,
            process_list_item: mh_process_item,
            destroy_member_object: mh_destroy_member,
            run_process_helper: mh_helper,
            drain_list_item: mh_drain_item,
            destroy_owned_object: mh_destroy_owned,
            drain_trailing_lists: mh_trailing,
            destroy_base: mh_base,
        }
    }

    // -- high hooks ---------------------------------------------------------

    fn hi_checked(value: u32) {
        log(format!("checked:{value:#x}"));
    }
    fn hi_checked_subobject(value: u32) {
        log(format!("checked_sub:{value:#x}"));
    }
    fn hi_unchecked(value: u32) {
        log(format!("unchecked:{value:#x}"));
    }
    fn hi_player_current(_state: *mut HighProcessState) -> bool {
        *PLAYER_CURRENT.lock().unwrap()
    }
    fn hi_exiting() -> bool {
        *GAME_EXITING.lock().unwrap()
    }
    fn hi_log_warning() {
        log("log_warning".to_string());
    }
    fn hi_detach(value: u32) {
        log(format!("detach:{value:#x}"));
    }
    fn hi_helper(_state: *mut HighProcessState) {
        log("helper".to_string());
    }
    fn hi_sound_valid(handle: *mut u8) -> bool {
        SOUND_VALID.lock().unwrap().contains(&(handle as usize))
    }
    fn hi_sound_playing(handle: *mut u8) -> bool {
        SOUND_PLAYING.lock().unwrap().contains(&(handle as usize))
    }
    fn hi_sound_stop(handle: *mut u8) {
        log(format!("sound_stop:{}", handle as usize));
    }
    fn hi_sound_release(handle: *mut u8) {
        log(format!("sound_release:{}", handle as usize));
    }
    fn hi_destroy_360(value: u32) {
        log(format!("destroy_360:{value:#x}"));
    }
    fn hi_destroy_3cc(value: u32) {
        log(format!("destroy_3cc:{value:#x}"));
    }
    fn hi_destroy_owned(value: u32) {
        log(format!("destroy_owned:{value:#x}"));
    }
    fn hi_iter_word_pair(at: *mut u8) {
        log(format!("iter_word_pair:{}", at as usize));
    }
    fn hi_iter_pointer_pair(at: *mut u8) {
        log(format!("iter_ptr_pair:{}", at as usize));
    }
    fn hi_iter_sound_pair(at: *mut u8) {
        log(format!("iter_sound_pair:{}", at as usize));
    }
    fn hi_base(_state: *mut HighProcessState) {
        log("base".to_string());
    }

    fn hi_hooks() -> HighProcessTeardownHooks {
        HighProcessTeardownHooks {
            free_memory: hook_free,
            destroy_list_head: hook_list_head,
            read_list_node: hook_read_node,
            checked_decref: hi_checked,
            checked_decref_subobject: hi_checked_subobject,
            unchecked_decref: hi_unchecked,
            player_process_is_current: hi_player_current,
            game_is_exiting: hi_exiting,
            log_player_process_warning: hi_log_warning,
            detach_health_bar: hi_detach,
            run_process_helper: hi_helper,
            sound_handle_is_valid: hi_sound_valid,
            sound_handle_is_playing: hi_sound_playing,
            sound_handle_stop: hi_sound_stop,
            sound_handle_release: hi_sound_release,
            destroy_object_at_0x360: hi_destroy_360,
            destroy_object_at_0x3cc: hi_destroy_3cc,
            destroy_owned_object: hi_destroy_owned,
            destroy_word_pair_at_0x354: hi_iter_word_pair,
            destroy_pointer_pair_at_0x34c: hi_iter_pointer_pair,
            destroy_sound_handle_pair_at_0x30c: hi_iter_sound_pair,
            destroy_base: hi_base,
        }
    }

    // -- middle-high tests --------------------------------------------------

    #[test]
    fn middle_high_destroy_full_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = MiddleHighProcessState::default();
        let base = &mut s as *mut MiddleHighProcessState as *mut u8;
        let base_addr = base as usize;
        set_word(base, 0x2c, 0x2c0);
        set_word(base, 0x1b8, 0x5000);
        set_node(0x5000, 0x6000, 0x5100);
        set_node(0x5100, 0, 0);
        set_word(base, 0x114, 0x1100);
        set_word(base, 0x118, 0x1200);
        set_word(base, 0x130, 0x1300);
        set_word(base, 0x138, 0x1400);
        set_word(base, 0xe4, 0x1500);
        *VIRTUAL_208_RESULT.lock().unwrap() = 0x1600;
        set_word(base, 0xcc, 0x1700);
        set_word(base, 0x1c0, 0x1800);
        set_word(base, 0x1c4, 9);
        set_word(base, 0x1c8, 9);
        set_word(base, 0x1cc, 9);
        set_word(base, 0x220, 0x1900);
        set_word(base, 0x1ac, 0x5200);
        set_node(0x5200, 0x6100, 0x5300);
        set_node(0x5300, 0, 0);
        set_word(base, 0x11c, 0x1a00);
        set_word(base, 0x120, 0x1b00);
        set_word(base, 0x1b0, 0x6200);
        set_word(base, 0x1b4, 0x5400);
        set_node(0x5400, 0x6300, 0);
        set_word(base, 0x1a0, 0x1c00);
        set_word(base, 0x240, 0x1d00);
        set_word(base, 0x248, 7);
        set_word(base, 0x24c, 7);
        set_word(base, 0x250, 7);
        s.destroy(0xe168_5c, &mh_hooks());
        let expected: Vec<String> = vec![
            "free:0x2c0".into(),
            "destroy_item:0x6000".into(),
            "list_head:20480".into(),
            "list_head:20480".into(),
            "free:0x5000".into(),
            "release_owner:0x1100".into(),
            "free:0x1100".into(),
            "release_owner:0x1200".into(),
            "free:0x1200".into(),
            "checked:0x1400".into(),
            "virtual_208".into(),
            format!("clear_ref:{}", base_addr + 0xe4),
            "virtual_240".into(),
            format!("list_head:{}", base_addr + 0xc8),
            "release_1c0:0x1800".into(),
            "checked:0x1900".into(),
            format!("list_head:{}", base_addr + 0xd0),
            "process_item:0x6100".into(),
            "list_head:20992".into(),
            "list_head:20992".into(),
            "free:0x5200".into(),
            "checked_deleting:0x1a00".into(),
            "destroy_member:0x1b00".into(),
            "helper".into(),
            "drain_item:0x6200".into(),
            "free:0x6200".into(),
            "node_next:0x5400=0x0".into(),
            "list_head:21504".into(),
            "free:0x5400".into(),
            "drain_item:0x6300".into(),
            "free:0x6300".into(),
            "destroy_owned:0x1c00".into(),
            "free:0x1c00".into(),
            "free:0x1d00".into(),
            "trailing".into(),
            format!("list_head:{}", base_addr + 0x1b0),
            format!("destroy_ref:{}", base_addr + 0xe4),
            format!("list_head:{}", base_addr + 0xd0),
            format!("list_head:{}", base_addr + 0xc8),
            "base".into(),
        ];
        assert_eq!(events(), expected);
        // Table word restored.
        assert_eq!(get_word(base, 0x00), 0xe168_5c);
        // Zero stores that ran.
        for offset in [0x2c_usize, 0x114, 0x118, 0x130, 0x138, 0x1ac, 0x1c0, 0x1c4, 0x1c8, 0x1cc, 0x220, 0x11c, 0x120, 0x248, 0x24c, 0x250] {
            assert_eq!(get_word(base, offset), 0, "offset {offset:#x}");
        }
        assert_eq!(std::mem::size_of::<MiddleHighProcessState>(), 0x254);
    }

    #[test]
    fn middle_high_destroy_empty_state() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = MiddleHighProcessState::default();
        let base_addr = &s as *const MiddleHighProcessState as usize;
        s.destroy(0xe168_5c, &mh_hooks());
        // Only the unconditional effects remain: the zero stores
        // (not hooks), the embedded head at 0xd0, the helper, the
        // trailing helper, the tail head destructions and the
        // reference member destructor, and the base call.
        assert_eq!(
            events(),
            vec![
                format!("list_head:{}", base_addr + 0xd0),
                "helper".to_string(),
                "trailing".to_string(),
                format!("list_head:{}", base_addr + 0x1b0),
                format!("destroy_ref:{}", base_addr + 0xe4),
                format!("list_head:{}", base_addr + 0xd0),
                format!("list_head:{}", base_addr + 0xc8),
                "base".to_string(),
            ]
        );
    }

    #[test]
    fn middle_high_destroy_list_walk_stops_at_null_item() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = MiddleHighProcessState::default();
        let base = &mut s as *mut MiddleHighProcessState as *mut u8;
        set_word(base, 0x1b8, 0x5000);
        set_node(0x5000, 0x6000, 0x5100);
        // The second node's item is zero: the walk stops there and
        // never reaches the third node.
        set_node(0x5100, 0, 0x5200);
        set_node(0x5200, 0x6100, 0);
        s.destroy(0xe168_5c, &mh_hooks());
        let ev = events();
        let items: Vec<&String> = ev.iter().filter(|e| e.starts_with("destroy_item")).collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0], "destroy_item:0x6000");
    }

    #[test]
    fn middle_high_destroy_reference_saved_branch() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *SAVE_HOLDS.lock().unwrap() = true;
        let mut s = MiddleHighProcessState::default();
        let base = &mut s as *mut MiddleHighProcessState as *mut u8;
        set_word(base, 0xe4, 0x1500);
        s.destroy(0xe168_5c, &mh_hooks());
        let ev = events();
        assert!(ev.contains(&"save_remove:0x1500".to_string()));
        assert!(!ev.iter().any(|e| e == "virtual_208"));
        assert!(!ev.iter().any(|e| e.starts_with("clear_ref")));
    }

    #[test]
    fn middle_high_destroy_reference_clear_branch_zero_result() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *VIRTUAL_208_RESULT.lock().unwrap() = 0;
        let mut s = MiddleHighProcessState::default();
        let base = &mut s as *mut MiddleHighProcessState as *mut u8;
        let base_addr = base as usize;
        set_word(base, 0xe4, 0x1500);
        s.destroy(0xe168_5c, &mh_hooks());
        let ev = events();
        // The clear call runs, but with a zero virtual result the
        // second virtual call does not.
        assert!(ev.contains(&format!("clear_ref:{}", base_addr + 0xe4)));
        assert!(!ev.iter().any(|e| e == "virtual_240"));
    }

    #[test]
    fn middle_high_destroy_no_zero_stores_at_unstored_offsets() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = MiddleHighProcessState::default();
        let base = &mut s as *mut MiddleHighProcessState as *mut u8;
        // Sentinels at the offsets the body never zeroes.
        set_word(base, 0x1b8, 0x5000);
        set_node(0x5000, 0, 0);
        set_word(base, 0x1a0, 0x1c00);
        set_word(base, 0x240, 0x1d00);
        s.destroy(0xe168_5c, &mh_hooks());
        assert_eq!(get_word(base, 0x1b8), 0x5000);
        assert_eq!(get_word(base, 0x1a0), 0x1c00);
        assert_eq!(get_word(base, 0x240), 0x1d00);
    }

    #[test]
    fn middle_high_destroy_embedded_head_gate() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = MiddleHighProcessState::default();
        let base = &mut s as *mut MiddleHighProcessState as *mut u8;
        let base_addr = base as usize;
        // Only the data word set: forward gate passes via +0xc8.
        set_word(base, 0xc8, 0x1111);
        s.destroy(0xe168_5c, &mh_hooks());
        let forward_and_tail = events()
            .iter()
            .filter(|e| *e == &format!("list_head:{}", base_addr + 0xc8))
            .count();
        // Forward gated call plus the unconditional tail call.
        assert_eq!(forward_and_tail, 2);
    }

    // -- high tests -----------------------------------------------------------

    #[test]
    fn high_destroy_full_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *PLAYER_CURRENT.lock().unwrap() = true;
        let mut s = HighProcessState::default();
        let base = &mut s as *mut HighProcessState as *mut u8;
        let base_addr = base as usize;
        SOUND_VALID.lock().unwrap().push(base_addr + 0x30c);
        SOUND_VALID.lock().unwrap().push(base_addr + 0x318);
        SOUND_PLAYING.lock().unwrap().push(base_addr + 0x30c);
        set_word(base, 0x30c, 0x1111);
        set_word(base, 0x310, 0x22);
        set_word(base, 0x314, 0x3333);
        set_word(base, 0x378, 0x2000);
        set_word(base, 0x3c4, 0x2100);
        set_word(base, 0x25c, 0x2200);
        set_word(base, 0x254, 0x5000);
        set_node(0x5000, 0x6000, 0x5100);
        set_node(0x5100, 0x6100, 0);
        set_word(base, 0x260, 0x5200);
        set_node(0x5200, 0x6200, 0);
        set_word(base, 0x258, 0x5300);
        set_node(0x5300, 0, 0);
        set_word(base, 0x360, 0x2300);
        set_word(base, 0x3ac, 0x2400);
        set_word(base, 0x3cc, 0x2500);
        set_word(base, 0x418, 0x2600);
        set_word(base, 0x34c, 0x2700);
        set_word(base, 0x350, 0x2800);
        set_word(base, 0x354, 0x2900);
        set_word(base, 0x358, 0x2a00);
        set_word(base, 0x424, 0x2b00);
        set_word(base, 0x3d4, 0x2c00);
        set_word(base, 0x458, 0x2d00);
        set_word(base, 0x454, 0x2e00);
        set_word(base, 0x450, 0x2f00);
        set_word(base, 0x44c, 0x3000);
        s.destroy(0xe152_24, &hi_hooks());
        let expected: Vec<String> = vec![
            "log_warning".into(),
            "detach:0x2000".into(),
            "checked:0x2000".into(),
            "destroy_owned:0x2100".into(),
            "free:0x2100".into(),
            "list_head:8704".into(),
            "list_head:8704".into(),
            "free:0x2200".into(),
            "free:0x6000".into(),
            "free:0x6100".into(),
            "list_head:20480".into(),
            "list_head:20480".into(),
            "free:0x5000".into(),
            "free:0x6200".into(),
            "list_head:20992".into(),
            "list_head:20992".into(),
            "free:0x5200".into(),
            "list_head:0".into(),
            "list_head:21248".into(),
            "list_head:21248".into(),
            "free:0x5300".into(),
            "helper".into(),
            format!("sound_stop:{}", base_addr + 0x30c),
            format!("sound_release:{}", base_addr + 0x30c),
            format!("sound_release:{}", base_addr + 0x318),
            "destroy_360:0x2300".into(),
            "free:0x2300".into(),
            "list_head:9216".into(),
            "list_head:9216".into(),
            "free:0x2400".into(),
            "destroy_3cc:0x2500".into(),
            "free:0x2500".into(),
            "free:0x2600".into(),
            "checked:0x2700".into(),
            "checked:0x2800".into(),
            "unchecked:0x2900".into(),
            "unchecked:0x2a00".into(),
            "checked:0x2b00".into(),
            "free:0x2c00".into(),
            "checked_sub:0x2d00".into(),
            "checked_sub:0x2e00".into(),
            "checked:0x2f00".into(),
            "checked:0x3000".into(),
            format!("list_head:{}", base_addr + 0x38c),
            format!("list_head:{}", base_addr + 0x384),
            format!("iter_word_pair:{}", base_addr + 0x354),
            format!("iter_ptr_pair:{}", base_addr + 0x34c),
            format!("iter_sound_pair:{}", base_addr + 0x30c),
            format!("list_head:{}", base_addr + 0x284),
            format!("list_head:{}", base_addr + 0x27c),
            format!("list_head:{}", base_addr + 0x274),
            format!("list_head:{}", base_addr + 0x26c),
            "base".into(),
        ];
        assert_eq!(events(), expected);
        assert_eq!(get_word(base, 0x00), 0xe152_24);
        // Sound handle 0 was reset; handle 1's words were also
        // reset by its valid branch.
        assert_eq!(get_word(base, 0x30c), 0xffff_ffff);
        assert_eq!(get_word(base, 0x310), 0);
        assert_eq!(get_word(base, 0x314), 0);
        assert_eq!(std::mem::size_of::<HighProcessState>(), 0x45c);
    }

    #[test]
    fn high_destroy_guard_variants() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        // Not the current player process: no warning.
        reset();
        let mut s = HighProcessState::default();
        s.destroy(0xe152_24, &hi_hooks());
        assert!(!events().iter().any(|e| e == "log_warning"));
        // Current, but the game is exiting: no warning.
        reset();
        *PLAYER_CURRENT.lock().unwrap() = true;
        *GAME_EXITING.lock().unwrap() = true;
        let mut s = HighProcessState::default();
        s.destroy(0xe152_24, &hi_hooks());
        assert!(!events().iter().any(|e| e == "log_warning"));
    }

    #[test]
    fn high_destroy_detect_list_order_and_plain_free() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = HighProcessState::default();
        let base = &mut s as *mut HighProcessState as *mut u8;
        // Populate only the four detection heads with distinct
        // items; the item frees must appear in head order
        // 0x254, 0x260, 0x264, 0x258 and be plain frees.
        set_word(base, 0x254, 0x5000);
        set_node(0x5000, 0x6000, 0);
        set_word(base, 0x260, 0x5100);
        set_node(0x5100, 0x6100, 0);
        set_word(base, 0x264, 0x5200);
        set_node(0x5200, 0x6200, 0);
        set_word(base, 0x258, 0x5300);
        set_node(0x5300, 0x6300, 0);
        s.destroy(0xe152_24, &hi_hooks());
        let ev = events();
        let item_frees: Vec<&String> = ev
            .iter()
            .filter(|e| ["free:0x6000", "free:0x6100", "free:0x6200", "free:0x6300"].contains(&e.as_str()))
            .collect();
        assert_eq!(
            item_frees,
            vec!["free:0x6000", "free:0x6100", "free:0x6200", "free:0x6300"]
        );
    }

    #[test]
    fn high_destroy_unchecked_decref_pair() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = HighProcessState::default();
        let base = &mut s as *mut HighProcessState as *mut u8;
        set_word(base, 0x354, 0x2900);
        set_word(base, 0x358, 0x2a00);
        s.destroy(0xe152_24, &hi_hooks());
        let ev = events();
        // Both words reach only the unchecked release (no checked
        // release, which is the shape that would run a destructor
        // at zero), and both are zeroed.
        assert!(ev.contains(&"unchecked:0x2900".to_string()));
        assert!(ev.contains(&"unchecked:0x2a00".to_string()));
        assert!(!ev.contains(&"checked:0x2900".to_string()));
        assert!(!ev.contains(&"checked:0x2a00".to_string()));
        assert_eq!(get_word(base, 0x354), 0);
        assert_eq!(get_word(base, 0x358), 0);
    }

    #[test]
    fn high_destroy_zero_store_map() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = HighProcessState::default();
        let base = &mut s as *mut HighProcessState as *mut u8;
        set_word(base, 0x25c, 0x2200);
        set_word(base, 0x360, 0x2300);
        set_word(base, 0x3d4, 0x2c00);
        set_word(base, 0x3c4, 0x2100);
        set_word(base, 0x2c4, 0x9999);
        set_word(base, 0x3cc, 0x2500);
        set_word(base, 0x418, 0x2600);
        set_word(base, 0x3ac, 0x2400);
        s.destroy(0xe152_24, &hi_hooks());
        // Never zeroed by the body.
        assert_eq!(get_word(base, 0x25c), 0x2200);
        assert_eq!(get_word(base, 0x360), 0x2300);
        assert_eq!(get_word(base, 0x3d4), 0x2c00);
        // Zeroed.
        for offset in [0x3c4_usize, 0x2c4, 0x3cc, 0x418, 0x3ac] {
            assert_eq!(get_word(base, offset), 0, "offset {offset:#x}");
        }
    }

    #[test]
    fn high_destroy_tail_only_steps() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = HighProcessState::default();
        let base = &mut s as *mut HighProcessState as *mut u8;
        let base_addr = base as usize;
        // Only tail-phase members are populated.
        set_word(base, 0x458, 0x2d00);
        set_word(base, 0x454, 0x2e00);
        set_word(base, 0x450, 0x2f00);
        set_word(base, 0x44c, 0x3000);
        s.destroy(0xe152_24, &hi_hooks());
        let ev = events();
        let tail_start = ev.iter().position(|e| e == "checked_sub:0x2d00").unwrap();
        let tail = &ev[tail_start..];
        assert_eq!(
            tail,
            vec![
                "checked_sub:0x2d00".to_string(),
                "checked_sub:0x2e00".to_string(),
                "checked:0x2f00".to_string(),
                "checked:0x3000".to_string(),
                format!("list_head:{}", base_addr + 0x38c),
                format!("list_head:{}", base_addr + 0x384),
                format!("iter_word_pair:{}", base_addr + 0x354),
                format!("iter_ptr_pair:{}", base_addr + 0x34c),
                format!("iter_sound_pair:{}", base_addr + 0x30c),
                format!("list_head:{}", base_addr + 0x284),
                format!("list_head:{}", base_addr + 0x27c),
                format!("list_head:{}", base_addr + 0x274),
                format!("list_head:{}", base_addr + 0x26c),
                "base".to_string(),
            ]
        );
    }

    #[test]
    fn high_destroy_empty_state() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = HighProcessState::default();
        let base_addr = &s as *const HighProcessState as usize;
        s.destroy(0xe152_24, &hi_hooks());
        // Unconditional effects only: the last-spoke head destroy
        // with a zero value, the four detection head destroys with
        // zero values, the helper, the tail head destructions and
        // iterators, and the base call.
        assert_eq!(
            events(),
            vec![
                "list_head:0".to_string(),
                "list_head:0".to_string(),
                "list_head:0".to_string(),
                "list_head:0".to_string(),
                "list_head:0".to_string(),
                "helper".to_string(),
                format!("list_head:{}", base_addr + 0x38c),
                format!("list_head:{}", base_addr + 0x384),
                format!("iter_word_pair:{}", base_addr + 0x354),
                format!("iter_ptr_pair:{}", base_addr + 0x34c),
                format!("iter_sound_pair:{}", base_addr + 0x30c),
                format!("list_head:{}", base_addr + 0x284),
                format!("list_head:{}", base_addr + 0x27c),
                format!("list_head:{}", base_addr + 0x274),
                format!("list_head:{}", base_addr + 0x26c),
                "base".to_string(),
            ]
        );
    }
}

// ---------------------------------------------------------------------------
// F4-M6b additions: the actor and creature destructor bodies. Both
// bodies work on the raw object words at their proven offsets (the
// proven scalar fields keep their storage types; the teardown reads
// and writes the same words as 32-bit values), and every effect
// outside these states is a caller-supplied hook, one per distinct
// external call in the original trace, at its exact position.
// Several zero stores sit inside their non-null branch in the
// original bodies; those placements are reproduced exactly.
// ---------------------------------------------------------------------------

/// External effects of the actor teardown.
pub struct ActorTeardownHooks {
    /// Runs the deleting destructor of the object stored in one
    /// pointer member (the object is destroyed through its own
    /// table's first entry with the deleting flag set).
    pub deleting_destroy: fn(u32),
    /// Builds a sound handle for the member at offset 0x40 into the
    /// caller-provided local handle (which the teardown has just
    /// initialised to the empty handle value).
    pub build_member_sound_handle: fn(*mut u8, *mut u8),
    /// Reports whether one sound handle (addressed by its first
    /// word) is valid.
    pub sound_handle_is_valid: fn(*mut u8) -> bool,
    /// Releases one sound handle.
    pub sound_handle_release: fn(*mut u8),
    /// The early global cleanup call on this actor.
    pub run_global_cleanup: fn(*mut ActorState),
    /// Unregisters this actor from the process manager (first of
    /// the two manager calls in the gated block).
    pub process_manager_unregister_first: fn(*mut ActorState),
    /// Unregisters this actor from the process manager (second of
    /// the two manager calls in the gated block).
    pub process_manager_unregister_second: fn(*mut ActorState),
    /// Unregisters this actor from the AI manager (first call).
    pub ai_manager_unregister_first: fn(*mut ActorState),
    /// The self detach call in the gated block.
    pub run_self_detach: fn(*mut ActorState),
    /// Unregisters this actor from the event manager.
    pub event_manager_unregister: fn(*mut ActorState),
    /// Unregisters this actor from the AI manager (second call).
    pub ai_manager_unregister_second: fn(*mut ActorState),
    /// Reports whether the game is exiting (the shutdown byte is
    /// set); the inner sub-block of the gated block runs only when
    /// this is false.
    pub game_is_exiting: fn() -> bool,
    /// Destroys the sub-object at offset 0x8c (forward-body form).
    pub destroy_subobject_forward: fn(*mut u8),
    /// Releases this actor's reference form.
    pub release_form_reference: fn(*mut ActorState),
    /// Runs the gated block's state update with the argument 1.
    pub update_actor_state: fn(*mut ActorState, u32),
    /// Runs the gated block's state reset with the argument 0.
    pub reset_actor_state: fn(*mut ActorState, u32),
    /// Unregisters this actor from the AI manager (third call).
    pub ai_manager_unregister_third: fn(*mut ActorState),
    /// Sets this actor enabled in the AI manager (argument 1).
    pub ai_manager_set_enabled: fn(*mut ActorState, u32),
    /// Unregisters this actor from the AI manager (fourth call).
    pub ai_manager_unregister_fourth: fn(*mut ActorState),
    /// Reads the state word at offset 0x28 of an external object.
    pub read_object_state_word: fn(u32) -> u32,
    /// Queries the global renderer object; returns zero when there
    /// is none.
    pub query_global_renderer: fn() -> u32,
    /// Registers the form word with the renderer object.
    pub renderer_register_form: fn(u32, u32),
    /// The first of the two post-registration calls on this actor;
    /// it runs whenever the extra object's state word is 0 or 1,
    /// whether or not a renderer was found.
    pub run_post_register_first: fn(*mut ActorState),
    /// The second post-registration call on this actor; it runs
    /// whenever the extra pointer at offset 0x60 is non-null,
    /// inside that gate but outside the state-word gate.
    pub run_post_register_second: fn(*mut ActorState),
    /// Unregisters this actor from the AI manager (final call,
    /// after the shutdown sub-block).
    pub ai_manager_unregister_final: fn(*mut ActorState),
    /// Clears this actor's flagged state (argument 0); runs only
    /// when the byte at offset 0xf8 is non-zero.
    pub clear_flagged_state: fn(*mut ActorState, u32),
    /// The final forward cleanup call on this actor; it is not
    /// gated on the byte at offset 0xf8.
    pub run_final_cleanup: fn(*mut ActorState),
    /// Destroys one of the two member objects at offsets 0xc4 and
    /// 0xd4 (forward-body form).
    pub destroy_member_object: fn(*mut u8),
    /// Releases the iterator built from the member at offset 0x40
    /// (the chained release of the member's iterator object).
    pub release_member_iterator: fn(*mut u8),
    /// The global notification call (arguments 0, 0).
    pub notify_global_state: fn(*mut ActorState, u32, u32),
    /// Destroys the intrusive list whose head is the argument.
    pub destroy_list_head: fn(*mut u8),
    /// Destroys one of the two member objects at offsets 0xc4 and
    /// 0xd4 (member-destructor tail form, a different function
    /// from the forward form).
    pub destroy_member_object_tail: fn(*mut u8),
    /// Destroys the sub-object at offset 0x8c (member-destructor
    /// tail form, a different function from the forward form).
    pub destroy_subobject_tail: fn(*mut u8),
    /// Destroys the base member object at offset 0x80 (tail form).
    pub destroy_base_member: fn(*mut u8),
    /// Runs the base mobile-object teardown on this object.
    pub destroy_base: fn(*mut ActorState),
}

impl ActorState {
    /// The actor destructor body, in trace order. `vtable_words`
    /// carries the six table words in offset order (0x00, 0x18,
    /// 0x80, 0x8c, 0x9c, 0xa0). The forward body is followed by
    /// the compiler member-destructor tail (descending teardown
    /// states) and finally the base mobile-object teardown.
    ///
    /// Everything after the two pointer pairs and the early
    /// cleanup calls sits inside the gate on bit 14 of the flags
    /// dword at offset 0x08: when the bit is set, the body runs
    /// only the table resets, the four deleting destroys, the
    /// sound-handle build and release, the early cleanup, the
    /// tail phase and the base teardown.
    pub fn destroy(&mut self, vtable_words: [u32; 6], hooks: &ActorTeardownHooks) {
        let state = self as *mut ActorState;
        let base = state as *mut u8;
        unsafe {
            // Six table resets, in offset order.
            teardown_write_word(base, 0x00, vtable_words[0]);
            teardown_write_word(base, 0x18, vtable_words[1]);
            teardown_write_word(base, 0x80, vtable_words[2]);
            teardown_write_word(base, 0x8c, vtable_words[3]);
            teardown_write_word(base, 0x9c, vtable_words[4]);
            teardown_write_word(base, 0xa0, vtable_words[5]);
            // Deleting destroys of the pointers at 0xa4 and 0xa8.
            // No zero stores.
            for offset in [0xa4_usize, 0xa8] {
                let owned = teardown_read_word(base, offset);
                if owned != 0 {
                    (hooks.deleting_destroy)(owned);
                }
            }
            // Sound handle built from the member at 0x40 into a
            // local handle initialised to the empty value (id
            // all-ones, byte at 4 zero, word at 8 zero); released
            // when valid.
            let mut local_handle = [0_u8; 0x0c];
            let local = local_handle.as_mut_ptr();
            teardown_write_word(local, 0x00, 0xffff_ffff);
            local.add(4).write(0);
            teardown_write_word(local, 0x08, 0);
            (hooks.build_member_sound_handle)(base.add(0x40), local);
            if (hooks.sound_handle_is_valid)(local) {
                (hooks.sound_handle_release)(local);
            }
            // Early global cleanup.
            (hooks.run_global_cleanup)(state);
            // Deleting destroys of the pointers at 0x120 and
            // 0x124. No zero stores.
            for offset in [0x120_usize, 0x124] {
                let owned = teardown_read_word(base, offset);
                if owned != 0 {
                    (hooks.deleting_destroy)(owned);
                }
            }
            // Gated block: only when bit 14 of the flags dword at
            // offset 0x08 is clear. The member destroys, the
            // iterator release, the pointer at 0x184 and the
            // global notification at the end of the forward body
            // are inside this gate as well.
            let flags = teardown_read_word(base, 0x08);
            if (flags >> 14) & 1 == 0 {
                (hooks.process_manager_unregister_first)(state);
                (hooks.process_manager_unregister_second)(state);
                (hooks.ai_manager_unregister_first)(state);
                (hooks.run_self_detach)(state);
                (hooks.event_manager_unregister)(state);
                (hooks.ai_manager_unregister_second)(state);
                // Shutdown sub-block: only when the game is not
                // exiting.
                if !(hooks.game_is_exiting)() {
                    (hooks.destroy_subobject_forward)(base.add(0x8c));
                    (hooks.release_form_reference)(state);
                    (hooks.update_actor_state)(state, 1);
                    (hooks.reset_actor_state)(state, 0);
                    (hooks.ai_manager_unregister_third)(state);
                    (hooks.ai_manager_set_enabled)(state, 1);
                    (hooks.ai_manager_unregister_fourth)(state);
                    // Extra pointer at 0x60: the registration
                    // sequence runs only when its state word at
                    // offset 0x28 is 0 or 1; the second
                    // post-registration call runs whenever the
                    // pointer is non-null.
                    let extra = teardown_read_word(base, 0x60);
                    if extra != 0 {
                        let mode = (hooks.read_object_state_word)(extra);
                        if mode == 0 || mode == 1 {
                            let renderer = (hooks.query_global_renderer)();
                            if renderer != 0 {
                                let form = teardown_read_word(base, 0x0c);
                                (hooks.renderer_register_form)(renderer, form);
                            }
                            (hooks.run_post_register_first)(state);
                        }
                        (hooks.run_post_register_second)(state);
                    }
                }
                (hooks.ai_manager_unregister_final)(state);
                // The flagged-state clear is gated on the byte at
                // 0xf8; the final cleanup call is not.
                if (base.add(0xf8) as *const u8).read() != 0 {
                    (hooks.clear_flagged_state)(state, 0);
                }
                (hooks.run_final_cleanup)(state);
                // Member objects at 0xc4 and 0xd4 (forward form).
                (hooks.destroy_member_object)(base.add(0xc4));
                (hooks.destroy_member_object)(base.add(0xd4));
                // Iterator teardown for the member at 0x40.
                (hooks.release_member_iterator)(base.add(0x40));
                // Pointer at 0x184: deleting destroy; the zero
                // store is on the non-null path only.
                let owned = teardown_read_word(base, 0x184);
                if owned != 0 {
                    (hooks.deleting_destroy)(owned);
                    teardown_write_word(base, 0x184, 0);
                }
                // Global notification.
                (hooks.notify_global_state)(state, 0, 0);
            }
            // Tail phase, descending teardown states.
            (hooks.destroy_list_head)(base.add(0xf0));
            (hooks.destroy_list_head)(base.add(0xe8));
            (hooks.destroy_member_object_tail)(base.add(0xd4));
            (hooks.destroy_member_object_tail)(base.add(0xc4));
            (hooks.destroy_subobject_tail)(base.add(0x8c));
            (hooks.destroy_base_member)(base.add(0x80));
            // Base mobile-object teardown.
            (hooks.destroy_base)(state);
        }
    }
}

/// External effects of the creature teardown.
pub struct CreatureTeardownHooks {
    /// The global notification call (arguments 0, 0); runs only
    /// when bit 14 of the flags dword at offset 0x08 is clear.
    pub notify_global_state: fn(*mut CreatureState, u32, u32),
    /// Runs the base actor teardown on this object.
    pub destroy_base: fn(*mut CreatureState),
}

impl CreatureState {
    /// The creature destructor body, in trace order: the six
    /// table resets (offsets 0x00, 0x18, 0x80, 0x8c, 0x9c, 0xa0,
    /// values in `vtable_words` in that order), the gated global
    /// notification, and the base actor teardown. Nothing else.
    pub fn destroy(&mut self, vtable_words: [u32; 6], hooks: &CreatureTeardownHooks) {
        let state = self as *mut CreatureState;
        let base = state as *mut u8;
        unsafe {
            teardown_write_word(base, 0x00, vtable_words[0]);
            teardown_write_word(base, 0x18, vtable_words[1]);
            teardown_write_word(base, 0x80, vtable_words[2]);
            teardown_write_word(base, 0x8c, vtable_words[3]);
            teardown_write_word(base, 0x9c, vtable_words[4]);
            teardown_write_word(base, 0xa0, vtable_words[5]);
            let flags = teardown_read_word(base, 0x08);
            if (flags >> 14) & 1 == 0 {
                (hooks.notify_global_state)(state, 0, 0);
            }
            (hooks.destroy_base)(state);
        }
    }
}

#[cfg(test)]
mod fam4_m6b_actor_creature_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());
    static GAME_EXITING: Mutex<bool> = Mutex::new(false);
    static SOUND_VALID: Mutex<bool> = Mutex::new(false);
    static LOCAL_INIT: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static EXTRA_MODE: Mutex<u32> = Mutex::new(0);
    static RENDERER: Mutex<u32> = Mutex::new(0);

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn reset() {
        EVENTS.lock().unwrap().clear();
        LOCAL_INIT.lock().unwrap().clear();
        *GAME_EXITING.lock().unwrap() = false;
        *SOUND_VALID.lock().unwrap() = false;
        *EXTRA_MODE.lock().unwrap() = 0;
        *RENDERER.lock().unwrap() = 0;
    }

    fn set_word(state: *mut u8, offset: usize, value: u32) {
        unsafe { teardown_write_word(state, offset, value) }
    }

    fn get_word(state: *const u8, offset: usize) -> u32 {
        unsafe { teardown_read_word(state, offset) }
    }

    // -- actor hooks --------------------------------------------------------

    fn a_del(value: u32) {
        log(format!("del:{value:#x}"));
    }
    fn a_build(member: *mut u8, local: *mut u8) {
        log(format!("build:{}", member as usize));
        unsafe {
            LOCAL_INIT.lock().unwrap().push(teardown_read_word(local, 0));
            LOCAL_INIT.lock().unwrap().push((local.add(4) as *const u32).read_unaligned());
            LOCAL_INIT.lock().unwrap().push(teardown_read_word(local, 8));
        }
    }
    fn a_sound_valid(_handle: *mut u8) -> bool {
        *SOUND_VALID.lock().unwrap()
    }
    fn a_sound_release(handle: *mut u8) {
        log(format!("sound_release:{}", handle as usize));
    }
    fn a_cleanup(_state: *mut ActorState) {
        log("global_cleanup".to_string());
    }
    fn a_pm1(_state: *mut ActorState) {
        log("pm_first".to_string());
    }
    fn a_pm2(_state: *mut ActorState) {
        log("pm_second".to_string());
    }
    fn a_ai1(_state: *mut ActorState) {
        log("ai_first".to_string());
    }
    fn a_detach(_state: *mut ActorState) {
        log("self_detach".to_string());
    }
    fn a_event(_state: *mut ActorState) {
        log("event_unreg".to_string());
    }
    fn a_ai2(_state: *mut ActorState) {
        log("ai_second".to_string());
    }
    fn a_exiting() -> bool {
        *GAME_EXITING.lock().unwrap()
    }
    fn a_subobj_fwd(member: *mut u8) {
        log(format!("subobj_fwd:{}", member as usize));
    }
    fn a_release_form(_state: *mut ActorState) {
        log("release_form".to_string());
    }
    fn a_update(_state: *mut ActorState, arg: u32) {
        log(format!("update:{arg}"));
    }
    fn a_reset(_state: *mut ActorState, arg: u32) {
        log(format!("reset_state:{arg}"));
    }
    fn a_ai3(_state: *mut ActorState) {
        log("ai_third".to_string());
    }
    fn a_enable(_state: *mut ActorState, arg: u32) {
        log(format!("ai_enable:{arg}"));
    }
    fn a_ai4(_state: *mut ActorState) {
        log("ai_fourth".to_string());
    }
    fn a_read_state(value: u32) -> u32 {
        log(format!("read_state:{value:#x}"));
        *EXTRA_MODE.lock().unwrap()
    }
    fn a_query_renderer() -> u32 {
        log("query_renderer".to_string());
        *RENDERER.lock().unwrap()
    }
    fn a_register(renderer: u32, form: u32) {
        log(format!("register:{renderer:#x}:{form:#x}"));
    }
    fn a_post1(_state: *mut ActorState) {
        log("post_first".to_string());
    }
    fn a_post2(_state: *mut ActorState) {
        log("post_second".to_string());
    }
    fn a_ai_final(_state: *mut ActorState) {
        log("ai_final".to_string());
    }
    fn a_clear_flagged(_state: *mut ActorState, arg: u32) {
        log(format!("clear_flagged:{arg}"));
    }
    fn a_final_cleanup(_state: *mut ActorState) {
        log("final_cleanup".to_string());
    }
    fn a_member_fwd(member: *mut u8) {
        log(format!("member_fwd:{}", member as usize));
    }
    fn a_iter_release(member: *mut u8) {
        log(format!("iter_release:{}", member as usize));
    }
    fn a_notify(_state: *mut ActorState, first: u32, second: u32) {
        log(format!("notify:{first}:{second}"));
    }
    fn a_list_head(head: *mut u8) {
        log(format!("list_head:{}", head as usize));
    }
    fn a_member_tail(member: *mut u8) {
        log(format!("member_tail:{}", member as usize));
    }
    fn a_subobj_tail(member: *mut u8) {
        log(format!("subobj_tail:{}", member as usize));
    }
    fn a_base_member(member: *mut u8) {
        log(format!("base_member:{}", member as usize));
    }
    fn a_base(_state: *mut ActorState) {
        log("base".to_string());
    }

    fn actor_hooks() -> ActorTeardownHooks {
        ActorTeardownHooks {
            deleting_destroy: a_del,
            build_member_sound_handle: a_build,
            sound_handle_is_valid: a_sound_valid,
            sound_handle_release: a_sound_release,
            run_global_cleanup: a_cleanup,
            process_manager_unregister_first: a_pm1,
            process_manager_unregister_second: a_pm2,
            ai_manager_unregister_first: a_ai1,
            run_self_detach: a_detach,
            event_manager_unregister: a_event,
            ai_manager_unregister_second: a_ai2,
            game_is_exiting: a_exiting,
            destroy_subobject_forward: a_subobj_fwd,
            release_form_reference: a_release_form,
            update_actor_state: a_update,
            reset_actor_state: a_reset,
            ai_manager_unregister_third: a_ai3,
            ai_manager_set_enabled: a_enable,
            ai_manager_unregister_fourth: a_ai4,
            read_object_state_word: a_read_state,
            query_global_renderer: a_query_renderer,
            renderer_register_form: a_register,
            run_post_register_first: a_post1,
            run_post_register_second: a_post2,
            ai_manager_unregister_final: a_ai_final,
            clear_flagged_state: a_clear_flagged,
            run_final_cleanup: a_final_cleanup,
            destroy_member_object: a_member_fwd,
            release_member_iterator: a_iter_release,
            notify_global_state: a_notify,
            destroy_list_head: a_list_head,
            destroy_member_object_tail: a_member_tail,
            destroy_subobject_tail: a_subobj_tail,
            destroy_base_member: a_base_member,
            destroy_base: a_base,
        }
    }

    const TABLES: [u32; 6] = [0x7ab1_0001, 0x7ab1_0002, 0x7ab1_0003, 0x7ab1_0004, 0x7ab1_0005, 0x7ab1_0006];

    fn tail_events(base: usize) -> Vec<String> {
        vec![
            format!("list_head:{}", base + 0xf0),
            format!("list_head:{}", base + 0xe8),
            format!("member_tail:{}", base + 0xd4),
            format!("member_tail:{}", base + 0xc4),
            format!("subobj_tail:{}", base + 0x8c),
            format!("base_member:{}", base + 0x80),
            "base".to_string(),
        ]
    }

    #[test]
    fn actor_full_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *SOUND_VALID.lock().unwrap() = true;
        *EXTRA_MODE.lock().unwrap() = 0;
        *RENDERER.lock().unwrap() = 0x9e17;
        let mut s = ActorState::default();
        let base = &mut s as *mut ActorState as *mut u8;
        unsafe {
            set_word(base, 0xa4, 0xa401);
            set_word(base, 0xa8, 0xa801);
            set_word(base, 0x120, 0x1201);
            set_word(base, 0x124, 0x1241);
            set_word(base, 0x184, 0x1841);
            set_word(base, 0x60, 0xe570);
            set_word(base, 0x0c, 0xf001);
            (base.add(0xf8) as *mut u8).write(1);
        }
        s.field_0x13c = 0x13c0_0001_u32 as i32;
        s.destroy(TABLES, &actor_hooks());
        let b = base as usize;
        let mut expected = vec![
            "del:0xa401".to_string(),
            "del:0xa801".to_string(),
            format!("build:{}", b + 0x40),
        ];
        // The local handle address is stack-local; its release is
        // recognised by prefix instead of an exact address.
        let got = events();
        assert_eq!(got.len(), 40);
        assert_eq!(got[0..3], expected[0..3]);
        assert!(got[3].starts_with("sound_release:"), "got {}", got[3]);
        expected = vec![
            "global_cleanup".to_string(),
            "del:0x1201".to_string(),
            "del:0x1241".to_string(),
            "pm_first".to_string(),
            "pm_second".to_string(),
            "ai_first".to_string(),
            "self_detach".to_string(),
            "event_unreg".to_string(),
            "ai_second".to_string(),
            format!("subobj_fwd:{}", b + 0x8c),
            "release_form".to_string(),
            "update:1".to_string(),
            "reset_state:0".to_string(),
            "ai_third".to_string(),
            "ai_enable:1".to_string(),
            "ai_fourth".to_string(),
            "read_state:0xe570".to_string(),
            "query_renderer".to_string(),
            "register:0x9e17:0xf001".to_string(),
            "post_first".to_string(),
            "post_second".to_string(),
            "ai_final".to_string(),
            "clear_flagged:0".to_string(),
            "final_cleanup".to_string(),
            format!("member_fwd:{}", b + 0xc4),
            format!("member_fwd:{}", b + 0xd4),
            format!("iter_release:{}", b + 0x40),
            "del:0x1841".to_string(),
            "notify:0:0".to_string(),
        ];
        expected.extend(tail_events(b));
        assert_eq!(got[4..], expected[..]);
        // The local handle was initialised to the empty value
        // before the build call.
        assert_eq!(*LOCAL_INIT.lock().unwrap(), vec![0xffff_ffff, 0, 0]);
                // Six table resets landed at their offsets.
        for (i, offset) in [0x00_usize, 0x18, 0x80, 0x8c, 0x9c, 0xa0].iter().enumerate() {
            assert_eq!(get_word(base, *offset), TABLES[i]);
        }
        // Only 0x184 was zeroed; the deleting-destroy members
        // keep their values, and the proven field is untouched.
        assert_eq!(get_word(base, 0x184), 0);
        assert_eq!(get_word(base, 0xa4), 0xa401);
        assert_eq!(get_word(base, 0xa8), 0xa801);
        assert_eq!(get_word(base, 0x120), 0x1201);
        assert_eq!(get_word(base, 0x124), 0x1241);
    
        assert_eq!(s.field_0x13c(), 0x13c0_0001_u32 as i32);
        assert_eq!(std::mem::size_of::<ActorState>(), 0x1a0);
    }

    #[test]
    fn actor_bit14_gate_skips_the_whole_forward_block() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *SOUND_VALID.lock().unwrap() = true;
        let mut s = ActorState::default();
        let base = &mut s as *mut ActorState as *mut u8;
        unsafe {
            set_word(base, 0x08, 1 << 14);
            set_word(base, 0xa4, 0xa401);
            set_word(base, 0x120, 0x1201);
            set_word(base, 0x184, 0x1841);
            (base.add(0xf8) as *mut u8).write(1);
        }
        s.destroy(TABLES, &actor_hooks());
        let b = base as usize;
        let got = events();
        // Only the unconditional steps remain: the deleting
        // destroys before the gate, the handle build/release, the
        // early cleanup, then the tail and the base. In
        // particular the member destroys, the 0x184 destroy and
        // the global notification are inside the gate.
        assert_eq!(got.len(), 5 + 7);
        assert_eq!(got[0], "del:0xa401");
        assert_eq!(got[1], format!("build:{}", b + 0x40));
        assert!(got[2].starts_with("sound_release:"));
        assert_eq!(got[3], "global_cleanup");
        assert_eq!(got[4], "del:0x1201");
        assert_eq!(got[5..], tail_events(b)[..]);
                assert_eq!(get_word(base, 0x184), 0x1841);
    
    }

    #[test]
    fn actor_shutdown_skips_only_the_subblock() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *GAME_EXITING.lock().unwrap() = true;
        let mut s = ActorState::default();
        let base = &mut s as *mut ActorState as *mut u8;
                set_word(base, 0x60, 0xe570);
        set_word(base, 0x184, 0x1841);
    
        s.destroy(TABLES, &actor_hooks());
        let got = events();
        for absent in [
            "release_form",
            "post_first",
            "post_second",
            "query_renderer",
        ] {
            assert!(!got.iter().any(|e| e == absent), "unexpected {absent}");
        }
        assert!(!got.iter().any(|e| e.starts_with("subobj_fwd:")));
        assert!(!got.iter().any(|e| e.starts_with("read_state:")));
        // The steps after the sub-block still run.
        for present in ["ai_final", "final_cleanup", "del:0x1841", "notify:0:0"] {
            assert!(got.iter().any(|e| e == present), "missing {present}");
        }
        assert!(got.iter().any(|e| e.starts_with("member_fwd:")));
        assert!(got.iter().any(|e| e.starts_with("iter_release:")));
    }

    #[test]
    fn actor_flag_byte_gates_only_the_flagged_clear() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = ActorState::default();
        // Byte at 0xf8 stays zero.
        s.destroy(TABLES, &actor_hooks());
        let got = events();
        assert!(!got.iter().any(|e| e.starts_with("clear_flagged:")));
        assert!(got.iter().any(|e| e == "final_cleanup"));
    }

    #[test]
    fn actor_extra_object_gate_matrix() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        // Case 1: extra pointer zero — no state read, no
        // post-registration calls.
        reset();
        let mut s = ActorState::default();
        s.destroy(TABLES, &actor_hooks());
        let got = events();
        assert!(!got.iter().any(|e| e.starts_with("read_state:")));
        assert!(!got.iter().any(|e| e == "post_first"));
        assert!(!got.iter().any(|e| e == "post_second"));
        // Case 2: state word 2 — outside the gate; only the second
        // post-registration call runs.
        reset();
        *EXTRA_MODE.lock().unwrap() = 2;
        *RENDERER.lock().unwrap() = 0x9e17;
        let mut s = ActorState::default();
        let base = &mut s as *mut ActorState as *mut u8;
                set_word(base, 0x60, 0xe570);
    
        s.destroy(TABLES, &actor_hooks());
        let got = events();
        assert!(got.iter().any(|e| e == "read_state:0xe570"));
        assert!(!got.iter().any(|e| e == "query_renderer"));
        assert!(!got.iter().any(|e| e == "post_first"));
        assert!(got.iter().any(|e| e == "post_second"));
        // Case 3: state word 1, renderer query returns zero — the
        // register call is skipped but the first post-registration
        // call still runs.
        reset();
        *EXTRA_MODE.lock().unwrap() = 1;
        *RENDERER.lock().unwrap() = 0;
        let mut s = ActorState::default();
        let base = &mut s as *mut ActorState as *mut u8;
                set_word(base, 0x60, 0xe570);
        set_word(base, 0x0c, 0xf001);
    
        s.destroy(TABLES, &actor_hooks());
        let got = events();
        assert!(got.iter().any(|e| e == "query_renderer"));
        assert!(!got.iter().any(|e| e.starts_with("register:")));
        assert!(got.iter().any(|e| e == "post_first"));
        assert!(got.iter().any(|e| e == "post_second"));
    }

    #[test]
    fn actor_sound_handle_invalid_skips_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = ActorState::default();
        s.destroy(TABLES, &actor_hooks());
        let got = events();
        assert!(got.iter().any(|e| e.starts_with("build:")));
        assert!(!got.iter().any(|e| e.starts_with("sound_release:")));
    }

    // -- creature hooks -----------------------------------------------------

    fn c_notify(_state: *mut CreatureState, first: u32, second: u32) {
        log(format!("notify:{first}:{second}"));
    }
    fn c_base(_state: *mut CreatureState) {
        log("base".to_string());
    }

    fn creature_hooks() -> CreatureTeardownHooks {
        CreatureTeardownHooks {
            notify_global_state: c_notify,
            destroy_base: c_base,
        }
    }

    #[test]
    fn creature_full_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = CreatureState::default();
        s.field_0x1a0 = 0x5a;
        s.destroy(TABLES, &creature_hooks());
        assert_eq!(events(), vec!["notify:0:0", "base"]);
        let base = &s as *const CreatureState as *const u8;
                for (i, offset) in [0x00_usize, 0x18, 0x80, 0x8c, 0x9c, 0xa0].iter().enumerate() {
            assert_eq!(get_word(base, *offset), TABLES[i]);
        }
    
        // The proven byte past the actor size is untouched.
        assert_eq!(s.field_0x1a0(), 0x5a);
        assert_eq!(std::mem::size_of::<CreatureState>(), 0x1a1);
    }

    #[test]
    fn creature_bit14_gate_skips_notification() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = CreatureState::default();
        let base = &mut s as *mut CreatureState as *mut u8;
                set_word(base, 0x08, 1 << 14);
    
        s.destroy(TABLES, &creature_hooks());
        assert_eq!(events(), vec!["base"]);
    }

    #[test]
    fn creature_default_state_runs_only_notification_and_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = CreatureState::default();
        s.destroy([0; 6], &creature_hooks());
        assert_eq!(events(), vec!["notify:0:0", "base"]);
        // With zero table words supplied the resets write zeros,
        // so the whole state stays zero.
        let base = &s as *const CreatureState as *const u8;
                assert_eq!(get_word(base, 0x40), 0);
        assert_eq!(get_word(base, 0x100), 0);
        assert_eq!(get_word(base, 0x184), 0);
    
    }
}

// ---------------------------------------------------------------------------
// F4-M6c additions: the character and player character destructor
// bodies. Both bodies work on the raw object words at their proven
// offsets (the proven scalar fields keep their storage types; the
// teardown reads and writes the same words as 32-bit values), and
// every effect outside these states is a caller-supplied hook, one
// per distinct external call in the original trace, at its exact
// position. Several zero stores sit inside their non-null branch in
// the original bodies; those placements are reproduced exactly.
// The player character state grows from 0x91c to 0x9b8 because its
// teardown touches the array header at offset 0x9a8.
// ---------------------------------------------------------------------------

/// External effects of the character teardown.
pub struct CharacterTeardownHooks {
    /// The global notification call (arguments 0, 0); runs only
    /// when bit 14 of the flags dword at offset 0x08 is clear.
    pub notify_global_state: fn(*mut CharacterState, u32, u32),
    /// Runs the base actor teardown on this object.
    pub destroy_base: fn(*mut CharacterState),
}

impl CharacterState {
    /// The character destructor body, in trace order: the six
    /// table resets (offsets 0x00, 0x18, 0x80, 0x8c, 0x9c, 0xa0,
    /// values in `vtable_words` in that order), the gated global
    /// notification, and the base actor teardown. Nothing else.
    pub fn destroy(&mut self, vtable_words: [u32; 6], hooks: &CharacterTeardownHooks) {
        let state = self as *mut CharacterState;
        let base = state as *mut u8;
        unsafe {
            teardown_write_word(base, 0x00, vtable_words[0]);
            teardown_write_word(base, 0x18, vtable_words[1]);
            teardown_write_word(base, 0x80, vtable_words[2]);
            teardown_write_word(base, 0x8c, vtable_words[3]);
            teardown_write_word(base, 0x9c, vtable_words[4]);
            teardown_write_word(base, 0xa0, vtable_words[5]);
            let flags = teardown_read_word(base, 0x08);
            if (flags >> 14) & 1 == 0 {
                (hooks.notify_global_state)(state, 0, 0);
            }
            (hooks.destroy_base)(state);
        }
    }
}

/// External effects of the player character teardown.
pub struct PlayerCharacterTeardownHooks {
    /// The first of the four preparation calls on this object at
    /// the head of the body.
    pub prepare_teardown_first: fn(*mut PlayerCharacterState),
    /// The second preparation call on this object.
    pub prepare_teardown_second: fn(*mut PlayerCharacterState),
    /// The third preparation call on this object.
    pub prepare_teardown_third: fn(*mut PlayerCharacterState),
    /// The fourth preparation call on this object (argument 0).
    pub prepare_teardown_fourth: fn(*mut PlayerCharacterState, u32),
    /// Runs the deleting destructor of the object stored in one
    /// pointer member (the object is destroyed through its own
    /// table's first entry with the deleting flag set).
    pub deleting_destroy: fn(u32),
    /// Runs the deleting destructor of the object stored at offset
    /// 0x650 through the table entry at offset 0x10 (a different
    /// entry from the usual first one).
    pub deleting_destroy_at_offset_0x10: fn(u32),
    /// Frees one block through the memory manager.
    pub free_memory: fn(u32),
    /// Destroys the intrusive list whose head is the argument: the
    /// head is either an embedded head address or a stored head
    /// pointer value, exactly as the original passes it.
    pub destroy_list_head: fn(*mut u8),
    /// Reads the {data, next} words of one external list node.
    pub read_list_node: fn(u32) -> (u32, u32),
    /// Stores the {data, next} words of one external list node.
    pub write_list_node: fn(u32, u32, u32),
    /// Stores the data word of one external list node.
    pub write_list_node_data: fn(u32, u32),
    /// Stores the next word of one external list node.
    pub write_list_node_next: fn(u32, u32),
    /// Destroys the object stored at offset 0x1d8 (the caller
    /// frees it afterwards).
    pub destroy_object_at_0x1d8: fn(u32),
    /// Checked reference release: decrements the count at offset 4
    /// of the object and, when it reaches zero, calls the table
    /// entry at offset 4.
    pub checked_decref: fn(u32),
    /// Releases the object stored at offset 0x648 with the
    /// argument 1; this body neither zeroes the member nor frees
    /// the object afterwards.
    pub release_object_at_0x648: fn(u32),
    /// The mid-body call on this object, after the two splice
    /// drains and before the embedded head destroys.
    pub run_mid_teardown: fn(*mut PlayerCharacterState),
    /// The first of the two cleanup calls on this object after the
    /// embedded head destroys.
    pub run_cleanup_first: fn(*mut PlayerCharacterState),
    /// The second cleanup call on this object.
    pub run_cleanup_second: fn(*mut PlayerCharacterState),
    /// Reports whether the model teardown block is blocked: the
    /// global model object exists and both of its leading flag
    /// bytes are clear.
    pub model_teardown_blocked: fn() -> bool,
    /// Logs the warning that the player model teardown was called
    /// before the game was over; the model block is skipped when
    /// this runs.
    pub log_model_teardown_warning: fn(),
    /// The global notification call (arguments 0, 1) at the head
    /// of the model block.
    pub notify_global_state: fn(*mut PlayerCharacterState, u32, u32),
    /// Destroys the object stored at offset 0x5e8 (the caller
    /// frees it afterwards).
    pub destroy_object_at_0x5e8: fn(u32),
    /// Destroys the object stored at offset 0x5ec (the caller
    /// frees it afterwards).
    pub destroy_object_at_0x5ec: fn(u32),
    /// Zeroes the three global model reference words.
    pub clear_global_model_references: fn(),
    /// Runs the model manager refresh call that closes the model
    /// block (after this object's 96-byte block at offset 0x928
    /// has been zeroed).
    pub refresh_model_manager: fn(),
    /// Reports the object stored at offset 0x6d4 to the global
    /// save manager; the member is neither zeroed nor freed.
    pub report_object_at_0x6d4: fn(u32),
    /// Reads the {buffer, count} header of the external array
    /// object stored at offset 0x6fc: the buffer word at offset 4
    /// and the element count word at offset 0x0a of that object.
    pub read_array_object: fn(u32) -> (u32, u16),
    /// Stores zero into one element of an array object's buffer
    /// (element stride 4).
    pub write_array_element: fn(u32, u16),
    /// Zeroes the count and capacity words (offsets 0x0a and
    /// 0x0c) of the external array object.
    pub clear_array_object_counts: fn(u32),
    /// Reports whether one sound handle (addressed by its first
    /// word) is valid.
    pub sound_handle_is_valid: fn(*mut u8) -> bool,
    /// Stops one sound handle.
    pub sound_handle_stop: fn(*mut u8),
    /// Releases the global smart pointer: releases its stored
    /// object with the checked release shape and zeroes the
    /// global word.
    pub release_global_smart_pointer: fn(),
    /// Runs the global animation state reset call (both point
    /// arguments are the shared zero point, third argument 0).
    pub reset_global_animation_state: fn(),
    /// Releases one text object stored at offset 0x578 or 0x57c
    /// (a plain call with the stored value, no free in this body).
    pub release_text_object: fn(u32),
    /// Runs the forward-body call on the member at offset 0x654.
    pub run_member_at_0x654_forward: fn(*mut u8),
    /// Frees the first of the two global blocks freed at the end
    /// of the forward body (the free call is unconditional; the
    /// global word supplies the value).
    pub free_first_global_block: fn(),
    /// Frees the second global block.
    pub free_second_global_block: fn(),
    /// Destroys the buffer of the array header at offset 0x9a8
    /// through the header table's entry at offset 8 (arguments:
    /// the header address and the stored buffer word).
    pub destroy_array_buffer: fn(*mut u8, u32),
    /// Runs the element-destructor iterator over the 37 list
    /// heads at offset 0x7bc (stride 8).
    pub destroy_head_array_at_0x7bc: fn(*mut u8),
    /// Destroys the member object at offset 0x7b0 (tail phase
    /// only).
    pub destroy_member_at_0x7b0: fn(*mut u8),
    /// Destroys the map member at offset 0x78c (called twice in
    /// the tail, once per table reset of that member).
    pub destroy_map_member: fn(*mut u8),
    /// Frees the bucket array word stored at offset 8 of the map
    /// member at offset 0x78c.
    pub free_map_bucket_array: fn(u32),
    /// Runs the element-destructor iterator over the six sound
    /// handles at offset 0x73c (stride 0x0c).
    pub destroy_handle_array_at_0x73c: fn(*mut u8),
    /// Destroys the member at offset 0x654 (its own destructor,
    /// a different function from the forward-body call).
    pub destroy_member_at_0x654: fn(*mut u8),
    /// Runs the base character teardown on this object.
    pub destroy_base: fn(*mut PlayerCharacterState),
}

impl PlayerCharacterState {
    /// The player character destructor body, in trace order.
    /// `vtable_words` carries the six table words in offset order
    /// (0x00, 0x18, 0x80, 0x8c, 0x9c, 0xa0); `tail_table_words`
    /// carries the three member table words of the tail phase in
    /// the order: the array header table at offset 0x9a8, then the
    /// two map tables at offset 0x78c (map table first, its base
    /// table second). The forward body is followed by the compiler
    /// member-destructor tail (descending teardown states, with
    /// the map member's block sitting between the states for
    /// offsets 0x7a0 and 0x784 exactly as the original emits it)
    /// and finally the base character teardown.
    pub fn destroy(
        &mut self,
        vtable_words: [u32; 6],
        tail_table_words: [u32; 3],
        hooks: &PlayerCharacterTeardownHooks,
    ) {
        let state = self as *mut PlayerCharacterState;
        let base = state as *mut u8;
        unsafe {
            // Six table resets, in offset order.
            teardown_write_word(base, 0x00, vtable_words[0]);
            teardown_write_word(base, 0x18, vtable_words[1]);
            teardown_write_word(base, 0x80, vtable_words[2]);
            teardown_write_word(base, 0x8c, vtable_words[3]);
            teardown_write_word(base, 0x9c, vtable_words[4]);
            teardown_write_word(base, 0xa0, vtable_words[5]);
            // Four preparation calls.
            (hooks.prepare_teardown_first)(state);
            (hooks.prepare_teardown_second)(state);
            (hooks.prepare_teardown_third)(state);
            (hooks.prepare_teardown_fourth)(state, 0);
            // Pointer at 0x60: deleting destroy; the zero store
            // is unconditional.
            let owned = teardown_read_word(base, 0x60);
            if owned != 0 {
                (hooks.deleting_destroy)(owned);
            }
            teardown_write_word(base, 0x60, 0);
            // Head pointers at 0x1f4 and 0x1f8: destroy the head,
            // reload it, and destroy and free it if it is still
            // stored; everything sits inside the non-null branch.
            // No zero stores.
            for offset in [0x1f4_usize, 0x1f8] {
                let head = teardown_read_word(base, offset);
                if head != 0 {
                    (hooks.destroy_list_head)(head as *mut u8);
                    let reloaded = teardown_read_word(base, offset);
                    if reloaded != 0 {
                        (hooks.destroy_list_head)(reloaded as *mut u8);
                        (hooks.free_memory)(reloaded);
                    }
                }
            }
            // Pointer at 0x1d8: destroyed and freed. No zero store.
            let owned = teardown_read_word(base, 0x1d8);
            if owned != 0 {
                (hooks.destroy_object_at_0x1d8)(owned);
                (hooks.free_memory)(owned);
            }
            // Smart pointer at 0x594: checked release; the zero
            // store is on the non-null path only.
            let smart = teardown_read_word(base, 0x594);
            if smart != 0 {
                (hooks.checked_decref)(smart);
                teardown_write_word(base, 0x594, 0);
            }
            // Pointer at 0x648: released with argument 1. No zero
            // store and no free.
            let owned = teardown_read_word(base, 0x648);
            if owned != 0 {
                (hooks.release_object_at_0x648)(owned);
            }
            // Head pointer at 0x1cc: inline splice drain. While
            // the stored head exists and its node has an item or a
            // next node: run the deleting destructor of the item
            // when it is non-zero, then splice the next node into
            // the head node (the node's own next word is zeroed,
            // the node is list-destroyed and freed), or, with no
            // next node, zero the head node's item word. After the
            // loop the head is list-destroyed and freed when still
            // stored. No zero store to 0x1cc itself.
            if teardown_read_word(base, 0x1cc) != 0 {
                loop {
                    let head = teardown_read_word(base, 0x1cc);
                    if head == 0 {
                        break;
                    }
                    let (data, next) = (hooks.read_list_node)(head);
                    if data == 0 && next == 0 {
                        break;
                    }
                    if data != 0 {
                        (hooks.deleting_destroy)(data);
                    }
                    let head = teardown_read_word(base, 0x1cc);
                    let (_, next) = (hooks.read_list_node)(head);
                    if next != 0 {
                        let (next_data, next_next) = (hooks.read_list_node)(next);
                        (hooks.write_list_node)(head, next_data, next_next);
                        (hooks.write_list_node_next)(next, 0);
                        (hooks.destroy_list_head)(next as *mut u8);
                        (hooks.free_memory)(next);
                    } else {
                        (hooks.write_list_node_data)(head, 0);
                    }
                }
                let head = teardown_read_word(base, 0x1cc);
                if head != 0 {
                    (hooks.destroy_list_head)(head as *mut u8);
                    (hooks.free_memory)(head);
                }
            }
            // Head pointer at 0x590: inline splice drain of the
            // same shape, except the loop ends as soon as the head
            // node's item is zero and each item is freed through
            // the memory manager (plain free, no destructor call).
            // No zero store to 0x590 itself.
            if teardown_read_word(base, 0x590) != 0 {
                loop {
                    let head = teardown_read_word(base, 0x590);
                    if head == 0 {
                        break;
                    }
                    let (data, _) = (hooks.read_list_node)(head);
                    if data == 0 {
                        break;
                    }
                    (hooks.free_memory)(data);
                    let head = teardown_read_word(base, 0x590);
                    let (_, next) = (hooks.read_list_node)(head);
                    if next != 0 {
                        let (next_data, next_next) = (hooks.read_list_node)(next);
                        (hooks.write_list_node)(head, next_data, next_next);
                        (hooks.write_list_node_next)(next, 0);
                        (hooks.destroy_list_head)(next as *mut u8);
                        (hooks.free_memory)(next);
                    } else {
                        (hooks.write_list_node_data)(head, 0);
                    }
                }
                let head = teardown_read_word(base, 0x590);
                if head != 0 {
                    (hooks.destroy_list_head)(head as *mut u8);
                    (hooks.free_memory)(head);
                }
            }
            // Mid-body call.
            (hooks.run_mid_teardown)(state);
            // Embedded heads, in this order.
            (hooks.destroy_list_head)(base.add(0x604));
            (hooks.destroy_list_head)(base.add(0x60c));
            (hooks.destroy_list_head)(base.add(0x620));
            (hooks.destroy_list_head)(base.add(0x618));
            // Two cleanup calls.
            (hooks.run_cleanup_first)(state);
            (hooks.run_cleanup_second)(state);
            // Pointer at 0x600: deleting destroy. No zero store.
            let owned = teardown_read_word(base, 0x600);
            if owned != 0 {
                (hooks.deleting_destroy)(owned);
            }
            // Model block: when the global model object exists
            // with both leading flag bytes clear, only the warning
            // runs and the rest of the block is skipped.
            if (hooks.model_teardown_blocked)() {
                (hooks.log_model_teardown_warning)();
            } else {
                (hooks.notify_global_state)(state, 0, 1);
                // Pointer at 0x5e8: destroyed and freed. Its zero
                // store is unconditional and sits after the load
                // of the next pointer.
                let owned = teardown_read_word(base, 0x5e8);
                if owned != 0 {
                    (hooks.destroy_object_at_0x5e8)(owned);
                    (hooks.free_memory)(owned);
                }
                let owned_next = teardown_read_word(base, 0x5ec);
                teardown_write_word(base, 0x5e8, 0);
                // Pointer at 0x5ec: destroyed and freed; its zero
                // store is unconditional.
                if owned_next != 0 {
                    (hooks.destroy_object_at_0x5ec)(owned_next);
                    (hooks.free_memory)(owned_next);
                }
                teardown_write_word(base, 0x5ec, 0);
                // Smart pointer at 0x5f0: checked release; the
                // zero store is on the non-null path only.
                let smart = teardown_read_word(base, 0x5f0);
                if smart != 0 {
                    (hooks.checked_decref)(smart);
                    teardown_write_word(base, 0x5f0, 0);
                }
                // The three global model reference words are
                // zeroed, then this object's 96-byte block at
                // offset 0x928 is zeroed, then the model manager
                // refresh call runs.
                (hooks.clear_global_model_references)();
                for index in 0..24_usize {
                    teardown_write_word(base, 0x928 + index * 4, 0);
                }
                (hooks.refresh_model_manager)();
            }
            // Pointer at 0x6d4: reported to the global save
            // manager. No zero store and no free.
            let owned = teardown_read_word(base, 0x6d4);
            if owned != 0 {
                (hooks.report_object_at_0x6d4)(owned);
            }
            // Array object at 0x6fc: every buffer element is
            // zeroed (the buffer and count words are re-read from
            // the object on every iteration), the count and
            // capacity words are zeroed, and the reloaded member
            // is deleting-destroyed; the zero store to 0x6fc is
            // on the non-null path only.
            let array = teardown_read_word(base, 0x6fc);
            if array != 0 {
                let mut index: u16 = 0;
                loop {
                    let (buffer, count) = (hooks.read_array_object)(array);
                    if index >= count {
                        break;
                    }
                    (hooks.write_array_element)(buffer, index);
                    index += 1;
                }
                (hooks.clear_array_object_counts)(array);
                let reloaded = teardown_read_word(base, 0x6fc);
                if reloaded != 0 {
                    (hooks.deleting_destroy)(reloaded);
                }
                teardown_write_word(base, 0x6fc, 0);
            }
            // Sound handle at 0x730: when valid, its three words
            // are reset inline (id to all-ones, the byte at offset
            // 4 to zero, the word at offset 8 to zero) with no
            // stop or release call, and the word at 0x72c is
            // zeroed, all inside the valid branch.
            let handle = base.add(0x730);
            if (hooks.sound_handle_is_valid)(handle) {
                teardown_write_word(handle, 0x00, 0xffff_ffff);
                handle.add(4).write(0);
                teardown_write_word(handle, 0x08, 0);
                teardown_write_word(base, 0x72c, 0);
            }
            // Six sound handles at 0x73c, stride 0x0c: for each
            // valid handle, stop it and reset its three words the
            // same way (no release call).
            for index in 0..6_usize {
                let handle = base.add(0x73c + index * 0x0c);
                if (hooks.sound_handle_is_valid)(handle) {
                    (hooks.sound_handle_stop)(handle);
                    teardown_write_word(handle, 0x00, 0xffff_ffff);
                    handle.add(4).write(0);
                    teardown_write_word(handle, 0x08, 0);
                }
            }
            // Embedded head at 0x784.
            (hooks.destroy_list_head)(base.add(0x784));
            // Smart pointers at 0x79c and 0x7a0: checked releases;
            // zero stores on the non-null paths only.
            for offset in [0x79c_usize, 0x7a0] {
                let smart = teardown_read_word(base, offset);
                if smart != 0 {
                    (hooks.checked_decref)(smart);
                    teardown_write_word(base, offset, 0);
                }
            }
            // The global smart pointer is released and its global
            // word zeroed.
            (hooks.release_global_smart_pointer)();
            // Global animation state reset.
            (hooks.reset_global_animation_state)();
            // Embedded head at 0x7b4: walk the node chain starting
            // at the head itself, freeing each node's item word
            // through the memory manager (the call runs for the
            // head even when its item is zero), then destroy the
            // head. The proven field at 0x7b4 is this head's item
            // word; the walk reads the chain through raw offsets.
            let mut data = teardown_read_word(base, 0x7b4);
            let mut next = teardown_read_word(base, 0x7b8);
            loop {
                (hooks.free_memory)(data);
                if next == 0 {
                    break;
                }
                let (node_data, node_next) = (hooks.read_list_node)(next);
                data = node_data;
                next = node_next;
            }
            (hooks.destroy_list_head)(base.add(0x7b4));
            // Thirty-seven embedded heads at 0x7bc, stride 8,
            // forward.
            for index in 0..37_usize {
                (hooks.destroy_list_head)(base.add(0x7bc + index * 8));
            }
            // Embedded head at 0x570.
            (hooks.destroy_list_head)(base.add(0x570));
            // Pointers at 0x578 and 0x57c: released with a plain
            // call; zero stores on the non-null paths only.
            for offset in [0x578_usize, 0x57c] {
                let owned = teardown_read_word(base, offset);
                if owned != 0 {
                    (hooks.release_text_object)(owned);
                    teardown_write_word(base, offset, 0);
                }
            }
            // Pointer at 0x650: deleting destroy through the table
            // entry at offset 0x10; the zero store is
            // unconditional.
            let owned = teardown_read_word(base, 0x650);
            if owned != 0 {
                (hooks.deleting_destroy_at_offset_0x10)(owned);
            }
            teardown_write_word(base, 0x650, 0);
            // Forward-body call on the member at 0x654.
            (hooks.run_member_at_0x654_forward)(base.add(0x654));
            // The two global blocks are freed unconditionally.
            (hooks.free_first_global_block)();
            (hooks.free_second_global_block)();
            // Tail phase, descending teardown states.
            // Array header at 0x9a8: its table word is reset
            // first; when a buffer is stored, the buffer is
            // destroyed through the header table and the header's
            // buffer, capacity and size words are zeroed in that
            // order, all inside the non-null branch.
            let buffer = teardown_read_word(base, 0x9ac);
            teardown_write_word(base, 0x9a8, tail_table_words[0]);
            if buffer != 0 {
                (hooks.destroy_array_buffer)(base.add(0x9a8), buffer);
                teardown_write_word(base, 0x9ac, 0);
                teardown_write_word(base, 0x9b4, 0);
                teardown_write_word(base, 0x9b0, 0);
            }
            // Smart pointer at 0x9a0: checked release (tail only).
            let smart = teardown_read_word(base, 0x9a0);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            // Smart pointer at 0x8f4: checked release (tail only).
            let smart = teardown_read_word(base, 0x8f4);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            // Element-destructor iterator over the 37 heads at
            // 0x7bc.
            (hooks.destroy_head_array_at_0x7bc)(base.add(0x7bc));
            // Embedded head at 0x7b4 again.
            (hooks.destroy_list_head)(base.add(0x7b4));
            // Member at 0x7b0: destroyed (tail only).
            (hooks.destroy_member_at_0x7b0)(base.add(0x7b0));
            // Smart pointers at 0x7a0 and 0x79c: checked releases
            // again (no zero stores in the tail).
            let smart = teardown_read_word(base, 0x7a0);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            let smart = teardown_read_word(base, 0x79c);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            // Map member at 0x78c: reset to the map table, destroy,
            // reset to the map base table, destroy again, then free
            // its stored bucket array word. This block sits here,
            // between the states for offsets 0x7a0 and 0x784, in
            // the original's address order.
            teardown_write_word(base, 0x78c, tail_table_words[1]);
            (hooks.destroy_map_member)(base.add(0x78c));
            teardown_write_word(base, 0x78c, tail_table_words[2]);
            (hooks.destroy_map_member)(base.add(0x78c));
            (hooks.free_map_bucket_array)(teardown_read_word(base, 0x794));
            // Embedded head at 0x784 again.
            (hooks.destroy_list_head)(base.add(0x784));
            // Element-destructor iterator over the six handles at
            // 0x73c (tail only).
            (hooks.destroy_handle_array_at_0x73c)(base.add(0x73c));
            // Embedded heads at 0x70c and 0x6c0 (tail only).
            (hooks.destroy_list_head)(base.add(0x70c));
            (hooks.destroy_list_head)(base.add(0x6c0));
            // Member at 0x654: its own destructor (distinct from
            // the forward-body call).
            (hooks.destroy_member_at_0x654)(base.add(0x654));
            // Embedded heads again, in reverse of the forward
            // order.
            (hooks.destroy_list_head)(base.add(0x620));
            (hooks.destroy_list_head)(base.add(0x618));
            (hooks.destroy_list_head)(base.add(0x60c));
            (hooks.destroy_list_head)(base.add(0x604));
            // Smart pointer at 0x5f8: checked release (tail only;
            // the forward body never touches this member).
            let smart = teardown_read_word(base, 0x5f8);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            // Smart pointers at 0x5f0 and 0x594: checked releases
            // again.
            let smart = teardown_read_word(base, 0x5f0);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            let smart = teardown_read_word(base, 0x594);
            if smart != 0 {
                (hooks.checked_decref)(smart);
            }
            // Embedded head at 0x570 again.
            (hooks.destroy_list_head)(base.add(0x570));
            // Base character teardown.
            (hooks.destroy_base)(state);
        }
    }
}

#[cfg(test)]
mod fam4_m6c_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    static NODES: Mutex<Vec<(u32, (u32, u32))>> = Mutex::new(Vec::new());
    static ARRAYS: Mutex<Vec<(u32, (u32, u16))>> = Mutex::new(Vec::new());
    static VALID_HANDLES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static MODEL_BLOCKED: Mutex<bool> = Mutex::new(false);
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    const CHAR_TABLES: [u32; 6] = [0xe1447c, 0xe14470, 0xe1441c, 0xe143e8, 0xe143b8, 0xe14374];
    const PLAYER_TABLES: [u32; 6] = [0xe18114, 0xe18108, 0xe180b4, 0xe18080, 0xe18050, 0xe1800c];
    const TAIL_TABLES: [u32; 3] = [0xe17f64, 0xe17f44, 0xe17dd4];

    fn log(event: String) {
        EVENTS.lock().unwrap().push(event);
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn reset() {
        EVENTS.lock().unwrap().clear();
        NODES.lock().unwrap().clear();
        ARRAYS.lock().unwrap().clear();
        VALID_HANDLES.lock().unwrap().clear();
        *MODEL_BLOCKED.lock().unwrap() = false;
    }

    fn set_node(node: u32, data: u32, next: u32) {
        NODES.lock().unwrap().push((node, (data, next)));
    }

    fn set_array(object: u32, buffer: u32, count: u16) {
        ARRAYS.lock().unwrap().push((object, (buffer, count)));
    }

    fn set_word(state: *mut u8, offset: usize, value: u32) {
        unsafe { teardown_write_word(state, offset, value) }
    }

    fn get_word(state: *const u8, offset: usize) -> u32 {
        unsafe { teardown_read_word(state, offset) }
    }

    fn list_head_event(address: usize) -> String {
        format!("list_head:{address}")
    }

    // -- character hooks ----------------------------------------------------

    fn ch_notify(_state: *mut CharacterState, first: u32, second: u32) {
        log(format!("notify:{first}:{second}"));
    }
    fn ch_base(_state: *mut CharacterState) {
        log("base".to_string());
    }

    fn character_hooks() -> CharacterTeardownHooks {
        CharacterTeardownHooks {
            notify_global_state: ch_notify,
            destroy_base: ch_base,
        }
    }

    // -- player character hooks ----------------------------------------------

    fn pc_prep_first(_state: *mut PlayerCharacterState) {
        log("prep_first".to_string());
    }
    fn pc_prep_second(_state: *mut PlayerCharacterState) {
        log("prep_second".to_string());
    }
    fn pc_prep_third(_state: *mut PlayerCharacterState) {
        log("prep_third".to_string());
    }
    fn pc_prep_fourth(_state: *mut PlayerCharacterState, arg: u32) {
        log(format!("prep_fourth:{arg}"));
    }
    fn pc_deleting(value: u32) {
        log(format!("deleting:{value:#x}"));
    }
    fn pc_deleting_0x10(value: u32) {
        log(format!("deleting10:{value:#x}"));
    }
    fn pc_free(value: u32) {
        log(format!("free:{value:#x}"));
    }
    fn pc_list_head(head: *mut u8) {
        log(list_head_event(head as usize));
    }
    fn pc_read_node(node: u32) -> (u32, u32) {
        NODES
            .lock()
            .unwrap()
            .iter()
            .find(|(n, _)| *n == node)
            .map(|(_, words)| *words)
            .unwrap_or((0, 0))
    }
    fn pc_write_node(node: u32, data: u32, next: u32) {
        log(format!("write_node:{node:#x}={data:#x},{next:#x}"));
        let mut nodes = NODES.lock().unwrap();
        if let Some(entry) = nodes.iter_mut().find(|(n, _)| *n == node) {
            entry.1 = (data, next);
        }
    }
    fn pc_write_node_data(node: u32, data: u32) {
        log(format!("write_node_data:{node:#x}={data:#x}"));
        let mut nodes = NODES.lock().unwrap();
        if let Some(entry) = nodes.iter_mut().find(|(n, _)| *n == node) {
            entry.1 .0 = data;
        }
    }
    fn pc_write_node_next(node: u32, next: u32) {
        log(format!("write_node_next:{node:#x}={next:#x}"));
        let mut nodes = NODES.lock().unwrap();
        if let Some(entry) = nodes.iter_mut().find(|(n, _)| *n == node) {
            entry.1 .1 = next;
        }
    }
    fn pc_destroy_0x1d8(value: u32) {
        log(format!("destroy_1d8:{value:#x}"));
    }
    fn pc_checked(value: u32) {
        log(format!("checked:{value:#x}"));
    }
    fn pc_release_0x648(value: u32) {
        log(format!("release_648:{value:#x}"));
    }
    fn pc_mid(_state: *mut PlayerCharacterState) {
        log("mid".to_string());
    }
    fn pc_cleanup_first(_state: *mut PlayerCharacterState) {
        log("cleanup_first".to_string());
    }
    fn pc_cleanup_second(_state: *mut PlayerCharacterState) {
        log("cleanup_second".to_string());
    }
    fn pc_blocked() -> bool {
        *MODEL_BLOCKED.lock().unwrap()
    }
    fn pc_warning() {
        log("model_warning".to_string());
    }
    fn pc_notify(_state: *mut PlayerCharacterState, first: u32, second: u32) {
        log(format!("notify:{first}:{second}"));
    }
    fn pc_destroy_0x5e8(value: u32) {
        log(format!("destroy_5e8:{value:#x}"));
    }
    fn pc_destroy_0x5ec(value: u32) {
        log(format!("destroy_5ec:{value:#x}"));
    }
    fn pc_clear_globals() {
        log("clear_globals".to_string());
    }
    fn pc_refresh() {
        log("refresh_manager".to_string());
    }
    fn pc_report_0x6d4(value: u32) {
        log(format!("report_6d4:{value:#x}"));
    }
    fn pc_read_array(object: u32) -> (u32, u16) {
        ARRAYS
            .lock()
            .unwrap()
            .iter()
            .find(|(o, _)| *o == object)
            .map(|(_, header)| *header)
            .unwrap_or((0, 0))
    }
    fn pc_write_array_element(buffer: u32, index: u16) {
        log(format!("array_elem:{buffer:#x}:{index}"));
    }
    fn pc_clear_array_counts(object: u32) {
        log(format!("array_clear:{object:#x}"));
    }
    fn pc_handle_valid(handle: *mut u8) -> bool {
        VALID_HANDLES.lock().unwrap().contains(&(handle as usize))
    }
    fn pc_handle_stop(handle: *mut u8) {
        log(format!("stop:{}", handle as usize));
    }
    fn pc_release_global() {
        log("release_global".to_string());
    }
    fn pc_reset_animation() {
        log("reset_anim".to_string());
    }
    fn pc_text(value: u32) {
        log(format!("text:{value:#x}"));
    }
    fn pc_member_0x654_forward(member: *mut u8) {
        log(format!("member654_fwd:{}", member as usize));
    }
    fn pc_free_global_first() {
        log("free_global_first".to_string());
    }
    fn pc_free_global_second() {
        log("free_global_second".to_string());
    }
    fn pc_destroy_array_buffer(header: *mut u8, buffer: u32) {
        log(format!("array_buffer:{}:{buffer:#x}", header as usize));
    }
    fn pc_head_array_0x7bc(heads: *mut u8) {
        log(format!("head_array_7bc:{}", heads as usize));
    }
    fn pc_member_0x7b0(member: *mut u8) {
        log(format!("member_7b0:{}", member as usize));
    }
    fn pc_map_member(member: *mut u8) {
        log(format!("map_member:{}", member as usize));
    }
    fn pc_free_bucket(value: u32) {
        log(format!("free_bucket:{value:#x}"));
    }
    fn pc_handle_array_0x73c(handles: *mut u8) {
        log(format!("handle_array_73c:{}", handles as usize));
    }
    fn pc_member_0x654(member: *mut u8) {
        log(format!("member654:{}", member as usize));
    }
    fn pc_base(_state: *mut PlayerCharacterState) {
        log("base".to_string());
    }

    fn player_hooks() -> PlayerCharacterTeardownHooks {
        PlayerCharacterTeardownHooks {
            prepare_teardown_first: pc_prep_first,
            prepare_teardown_second: pc_prep_second,
            prepare_teardown_third: pc_prep_third,
            prepare_teardown_fourth: pc_prep_fourth,
            deleting_destroy: pc_deleting,
            deleting_destroy_at_offset_0x10: pc_deleting_0x10,
            free_memory: pc_free,
            destroy_list_head: pc_list_head,
            read_list_node: pc_read_node,
            write_list_node: pc_write_node,
            write_list_node_data: pc_write_node_data,
            write_list_node_next: pc_write_node_next,
            destroy_object_at_0x1d8: pc_destroy_0x1d8,
            checked_decref: pc_checked,
            release_object_at_0x648: pc_release_0x648,
            run_mid_teardown: pc_mid,
            run_cleanup_first: pc_cleanup_first,
            run_cleanup_second: pc_cleanup_second,
            model_teardown_blocked: pc_blocked,
            log_model_teardown_warning: pc_warning,
            notify_global_state: pc_notify,
            destroy_object_at_0x5e8: pc_destroy_0x5e8,
            destroy_object_at_0x5ec: pc_destroy_0x5ec,
            clear_global_model_references: pc_clear_globals,
            refresh_model_manager: pc_refresh,
            report_object_at_0x6d4: pc_report_0x6d4,
            read_array_object: pc_read_array,
            write_array_element: pc_write_array_element,
            clear_array_object_counts: pc_clear_array_counts,
            sound_handle_is_valid: pc_handle_valid,
            sound_handle_stop: pc_handle_stop,
            release_global_smart_pointer: pc_release_global,
            reset_global_animation_state: pc_reset_animation,
            release_text_object: pc_text,
            run_member_at_0x654_forward: pc_member_0x654_forward,
            free_first_global_block: pc_free_global_first,
            free_second_global_block: pc_free_global_second,
            destroy_array_buffer: pc_destroy_array_buffer,
            destroy_head_array_at_0x7bc: pc_head_array_0x7bc,
            destroy_member_at_0x7b0: pc_member_0x7b0,
            destroy_map_member: pc_map_member,
            free_map_bucket_array: pc_free_bucket,
            destroy_handle_array_at_0x73c: pc_handle_array_0x73c,
            destroy_member_at_0x654: pc_member_0x654,
            destroy_base: pc_base,
        }
    }

    // -- character tests -------------------------------------------------------

    #[test]
    fn character_full_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = CharacterState::default();
        s.field_0x1a8 = 0x11;
        s.field_0x1a9 = 0x22;
        s.field_0x1ac = 1.5;
        s.destroy(CHAR_TABLES, &character_hooks());
        assert_eq!(events(), vec!["notify:0:0", "base"]);
        let base = &s as *const CharacterState as *const u8;
        for (i, offset) in [0x00_usize, 0x18, 0x80, 0x8c, 0x9c, 0xa0].iter().enumerate() {
            assert_eq!(get_word(base, *offset), CHAR_TABLES[i]);
        }
        // The proven fields past the resets are untouched.
        assert_eq!(s.field_0x1a8(), 0x11);
        assert_eq!(s.field_0x1a9(), 0x22);
        assert_eq!(s.field_0x1ac().to_bits(), 1.5_f32.to_bits());
        assert_eq!(std::mem::size_of::<CharacterState>(), 0x1b0);
    }

    #[test]
    fn character_bit14_gate_skips_notification() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = CharacterState::default();
        let base = &mut s as *mut CharacterState as *mut u8;
        set_word(base, 0x08, 1 << 14);
        s.destroy(CHAR_TABLES, &character_hooks());
        assert_eq!(events(), vec!["base"]);
    }

    #[test]
    fn character_default_state_runs_only_notification_and_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = CharacterState::default();
        s.destroy([0; 6], &character_hooks());
        assert_eq!(events(), vec!["notify:0:0", "base"]);
        let base = &s as *const CharacterState as *const u8;
        assert_eq!(get_word(base, 0x40), 0);
        assert_eq!(get_word(base, 0x100), 0);
        assert_eq!(get_word(base, 0x184), 0);
    }

    // -- player character tests -------------------------------------------------

    #[test]
    fn player_character_layout_grown_to_0x9b8() {
        assert_eq!(std::mem::size_of::<PlayerCharacterState>(), 0x9b8);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x7b4), 0x7b4);
        assert_eq!(std::mem::offset_of!(PlayerCharacterState, field_0x918), 0x918);
    }

    #[test]
    fn player_character_empty_state_trace() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let base = &s as *const PlayerCharacterState as usize;
        {
            let raw = &mut s as *mut PlayerCharacterState as *mut u8;
            set_word(raw, 0x928, 0xdead_beef);
            set_word(raw, 0x984, 0xdead_beef);
        }
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let mut expected: Vec<String> = vec![
            "prep_first".into(),
            "prep_second".into(),
            "prep_third".into(),
            "prep_fourth:0".into(),
            "mid".into(),
            list_head_event(base + 0x604),
            list_head_event(base + 0x60c),
            list_head_event(base + 0x620),
            list_head_event(base + 0x618),
            "cleanup_first".into(),
            "cleanup_second".into(),
            "notify:0:1".into(),
            "clear_globals".into(),
            "refresh_manager".into(),
            list_head_event(base + 0x784),
            "release_global".into(),
            "reset_anim".into(),
            // The head walk frees the head's item word even when
            // it is zero.
            "free:0x0".into(),
            list_head_event(base + 0x7b4),
        ];
        for index in 0..37_usize {
            expected.push(list_head_event(base + 0x7bc + index * 8));
        }
        expected.extend([
            list_head_event(base + 0x570),
            format!("member654_fwd:{}", base + 0x654),
            "free_global_first".into(),
            "free_global_second".into(),
            format!("head_array_7bc:{}", base + 0x7bc),
            list_head_event(base + 0x7b4),
            format!("member_7b0:{}", base + 0x7b0),
            format!("map_member:{}", base + 0x78c),
            format!("map_member:{}", base + 0x78c),
            "free_bucket:0x0".into(),
            list_head_event(base + 0x784),
            format!("handle_array_73c:{}", base + 0x73c),
            list_head_event(base + 0x70c),
            list_head_event(base + 0x6c0),
            format!("member654:{}", base + 0x654),
            list_head_event(base + 0x620),
            list_head_event(base + 0x618),
            list_head_event(base + 0x60c),
            list_head_event(base + 0x604),
            list_head_event(base + 0x570),
            "base".into(),
        ]);
        assert_eq!(events(), expected);
        let raw = &s as *const PlayerCharacterState as *const u8;
        for (i, offset) in [0x00_usize, 0x18, 0x80, 0x8c, 0x9c, 0xa0].iter().enumerate() {
            assert_eq!(get_word(raw, *offset), PLAYER_TABLES[i]);
        }
        // The model block zeroed the 96-byte block at 0x928.
        assert_eq!(get_word(raw, 0x928), 0);
        assert_eq!(get_word(raw, 0x984), 0);
        // Tail table resets landed: array header table, and the
        // map member ends on its base table.
        assert_eq!(get_word(raw, 0x9a8), TAIL_TABLES[0]);
        assert_eq!(get_word(raw, 0x78c), TAIL_TABLES[2]);
    }

    #[test]
    fn player_character_full_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let base = &s as *const PlayerCharacterState as usize;
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        set_word(raw, 0x60, 0x600060);
        set_word(raw, 0x1f4, 0x1f40);
        set_word(raw, 0x1f8, 0x1f80);
        set_word(raw, 0x1d8, 0x1d80);
        set_word(raw, 0x594, 0x5940);
        set_word(raw, 0x648, 0x6480);
        set_word(raw, 0x1cc, 0x1cc0);
        set_node(0x1cc0, 0xaaaa, 0x1cc4);
        set_node(0x1cc4, 0xbbbb, 0);
        set_word(raw, 0x590, 0x5900);
        set_node(0x5900, 0xcccc, 0x5904);
        set_node(0x5904, 0, 0);
        set_word(raw, 0x600, 0x6004);
        set_word(raw, 0x5e8, 0x5e80);
        set_word(raw, 0x5ec, 0x5ec0);
        set_word(raw, 0x5f0, 0x5f00);
        set_word(raw, 0x928, 0xdead_beef);
        set_word(raw, 0x6d4, 0x6d40);
        set_word(raw, 0x6fc, 0x6fc0);
        set_array(0x6fc0, 0x6fcb, 3);
        // Sound handle at 0x730 valid, word at 0x72c holds junk.
        set_word(raw, 0x72c, 0x7777);
        set_word(raw, 0x730, 0x1111);
        set_word(raw, 0x738, 0x2222);
        VALID_HANDLES.lock().unwrap().push(base + 0x730);
        // Sound handles at 0x73c: indices 1 and 4 valid.
        for index in 0..6_usize {
            set_word(raw, 0x73c + index * 0x0c, 0x3333);
        }
        VALID_HANDLES.lock().unwrap().push(base + 0x73c + 0x0c);
        VALID_HANDLES.lock().unwrap().push(base + 0x73c + 4 * 0x0c);
        set_word(raw, 0x79c, 0x79c0);
        set_word(raw, 0x7a0, 0x7a00);
        // Head at 0x7b4: item plus one external node.
        set_word(raw, 0x7b4, 0x7b40);
        set_word(raw, 0x7b8, 0x7b44);
        set_node(0x7b44, 0x7b48, 0);
        set_word(raw, 0x578, 0x5780);
        set_word(raw, 0x57c, 0x57c0);
        set_word(raw, 0x650, 0x6500);
        // Tail-only members.
        set_word(raw, 0x9a0, 0x9a00);
        set_word(raw, 0x8f4, 0x8f40);
        set_word(raw, 0x5f8, 0x5f80);
        set_word(raw, 0x9ac, 0x9ac0);
        set_word(raw, 0x9b0, 0x9999);
        set_word(raw, 0x9b4, 0x8888);
        set_word(raw, 0x794, 0x7940);

        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());

        let mut expected: Vec<String> = vec![
            "prep_first".into(),
            "prep_second".into(),
            "prep_third".into(),
            "prep_fourth:0".into(),
            "deleting:0x600060".into(),
            list_head_event(0x1f40),
            list_head_event(0x1f40),
            "free:0x1f40".into(),
            list_head_event(0x1f80),
            list_head_event(0x1f80),
            "free:0x1f80".into(),
            "destroy_1d8:0x1d80".into(),
            "free:0x1d80".into(),
            "checked:0x5940".into(),
            "release_648:0x6480".into(),
            // Splice drain at 0x1cc: two items deleting-destroyed.
            "deleting:0xaaaa".into(),
            "write_node:0x1cc0=0xbbbb,0x0".into(),
            "write_node_next:0x1cc4=0x0".into(),
            list_head_event(0x1cc4),
            "free:0x1cc4".into(),
            "deleting:0xbbbb".into(),
            "write_node_data:0x1cc0=0x0".into(),
            list_head_event(0x1cc0),
            "free:0x1cc0".into(),
            // Splice drain at 0x590: the item is plain-freed, and
            // the drain stops at the node whose item is zero.
            "free:0xcccc".into(),
            "write_node:0x5900=0x0,0x0".into(),
            "write_node_next:0x5904=0x0".into(),
            list_head_event(0x5904),
            "free:0x5904".into(),
            list_head_event(0x5900),
            "free:0x5900".into(),
            "mid".into(),
            list_head_event(base + 0x604),
            list_head_event(base + 0x60c),
            list_head_event(base + 0x620),
            list_head_event(base + 0x618),
            "cleanup_first".into(),
            "cleanup_second".into(),
            "deleting:0x6004".into(),
            "notify:0:1".into(),
            "destroy_5e8:0x5e80".into(),
            "free:0x5e80".into(),
            "destroy_5ec:0x5ec0".into(),
            "free:0x5ec0".into(),
            "checked:0x5f00".into(),
            "clear_globals".into(),
            "refresh_manager".into(),
            "report_6d4:0x6d40".into(),
            "array_elem:0x6fcb:0".into(),
            "array_elem:0x6fcb:1".into(),
            "array_elem:0x6fcb:2".into(),
            "array_clear:0x6fc0".into(),
            "deleting:0x6fc0".into(),
            // Handle at 0x730: no event (inline stores only).
            format!("stop:{}", base + 0x73c + 0x0c),
            format!("stop:{}", base + 0x73c + 4 * 0x0c),
            list_head_event(base + 0x784),
            "checked:0x79c0".into(),
            "checked:0x7a00".into(),
            "release_global".into(),
            "reset_anim".into(),
            "free:0x7b40".into(),
            "free:0x7b48".into(),
            list_head_event(base + 0x7b4),
        ];
        for index in 0..37_usize {
            expected.push(list_head_event(base + 0x7bc + index * 8));
        }
        expected.extend([
            list_head_event(base + 0x570),
            "text:0x5780".into(),
            "text:0x57c0".into(),
            "deleting10:0x6500".into(),
            format!("member654_fwd:{}", base + 0x654),
            "free_global_first".into(),
            "free_global_second".into(),
            format!("array_buffer:{}:0x9ac0", base + 0x9a8),
            "checked:0x9a00".into(),
            "checked:0x8f40".into(),
            format!("head_array_7bc:{}", base + 0x7bc),
            list_head_event(base + 0x7b4),
            format!("member_7b0:{}", base + 0x7b0),
            // The forward pass zeroed 0x7a0/0x79c, so their tail
            // re-runs are no-ops and produce no events here.
            format!("map_member:{}", base + 0x78c),
            format!("map_member:{}", base + 0x78c),
            "free_bucket:0x7940".into(),
            list_head_event(base + 0x784),
            format!("handle_array_73c:{}", base + 0x73c),
            list_head_event(base + 0x70c),
            list_head_event(base + 0x6c0),
            format!("member654:{}", base + 0x654),
            list_head_event(base + 0x620),
            list_head_event(base + 0x618),
            list_head_event(base + 0x60c),
            list_head_event(base + 0x604),
            "checked:0x5f80".into(),
            list_head_event(base + 0x570),
            "base".into(),
        ]);
        assert_eq!(events(), expected);

        let raw = &s as *const PlayerCharacterState as *const u8;
        // Inline handle stores landed.
        assert_eq!(get_word(raw, 0x730), 0xffff_ffff);
        assert_eq!(get_word(raw, 0x738), 0);
        assert_eq!(get_word(raw, 0x72c), 0);
        assert_eq!(get_word(raw, 0x73c + 0x0c), 0xffff_ffff);
        assert_eq!(get_word(raw, 0x73c + 4 * 0x0c), 0xffff_ffff);
        // Invalid handles kept their junk.
        assert_eq!(get_word(raw, 0x73c), 0x3333);
        assert_eq!(get_word(raw, 0x73c + 2 * 0x0c), 0x3333);
        // The model block zeroed its 96-byte block.
        assert_eq!(get_word(raw, 0x928), 0);
        // Array header words zeroed in the tail.
        assert_eq!(get_word(raw, 0x9ac), 0);
        assert_eq!(get_word(raw, 0x9b4), 0);
        assert_eq!(get_word(raw, 0x9b0), 0);
    }

    #[test]
    fn player_character_model_block_blocked_skips_block() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        *MODEL_BLOCKED.lock().unwrap() = true;
        let mut s = PlayerCharacterState::default();
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        set_word(raw, 0x5e8, 0x5e80);
        set_word(raw, 0x5ec, 0x5ec0);
        set_word(raw, 0x5f0, 0x5f00);
        set_word(raw, 0x928, 0xbeef);
        set_word(raw, 0x6d4, 0x6d40);
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let ev = events();
        assert!(ev.contains(&"model_warning".to_string()));
        assert!(!ev.iter().any(|e| e == "notify:0:1"));
        assert!(!ev.iter().any(|e| e.starts_with("destroy_5e8")));
        assert!(!ev.iter().any(|e| e.starts_with("destroy_5ec")));
        assert!(!ev.iter().any(|e| e == "clear_globals"));
        assert!(!ev.iter().any(|e| e == "refresh_manager"));
        // Steps after the block still run, and the base is last.
        assert!(ev.contains(&"report_6d4:0x6d40".to_string()));
        assert_eq!(ev.last().map(|e| e.as_str()), Some("base"));
        // Nothing inside the skipped block was touched.
        let raw = &s as *const PlayerCharacterState as *const u8;
        assert_eq!(get_word(raw, 0x5e8), 0x5e80);
        assert_eq!(get_word(raw, 0x5ec), 0x5ec0);
        assert_eq!(get_word(raw, 0x5f0), 0x5f00);
        assert_eq!(get_word(raw, 0x928), 0xbeef);
    }

    #[test]
    fn player_character_first_destroy_member_is_at_0x60_not_0x48() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        set_word(raw, 0x48, 0x4800);
        set_word(raw, 0x60, 0x6000);
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let ev = events();
        assert!(ev.contains(&"deleting:0x6000".to_string()));
        assert!(!ev.iter().any(|e| e == "deleting:0x4800"));
        let raw = &s as *const PlayerCharacterState as *const u8;
        assert_eq!(get_word(raw, 0x48), 0x4800);
        assert_eq!(get_word(raw, 0x60), 0);
    }

    #[test]
    fn player_character_array_object_zero_count() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        set_word(raw, 0x6fc, 0x6fc0);
        set_array(0x6fc0, 0x6fcb, 0);
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("array_elem")));
        assert!(ev.contains(&"array_clear:0x6fc0".to_string()));
        assert!(ev.contains(&"deleting:0x6fc0".to_string()));
        let raw = &s as *const PlayerCharacterState as *const u8;
        assert_eq!(get_word(raw, 0x6fc), 0);
    }

    #[test]
    fn player_character_zero_store_map() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        for (offset, value) in [
            (0x60_usize, 0x6000_u32),
            (0x1f4, 0x1f40),
            (0x1f8, 0x1f80),
            (0x1d8, 0x1d80),
            (0x594, 0x5940),
            (0x648, 0x6480),
            (0x600, 0x6004),
            (0x5e8, 0x5e80),
            (0x5ec, 0x5ec0),
            (0x5f0, 0x5f00),
            (0x6d4, 0x6d40),
            (0x6fc, 0x6fc0),
            (0x72c, 0x7777),
            (0x79c, 0x79c0),
            (0x7a0, 0x7a00),
            (0x578, 0x5780),
            (0x57c, 0x57c0),
            (0x650, 0x6500),
            (0x9a0, 0x9a00),
            (0x8f4, 0x8f40),
            (0x5f8, 0x5f80),
        ] {
            set_word(raw, offset, value);
        }
        set_array(0x6fc0, 0x6fcb, 0);
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let raw = &s as *const PlayerCharacterState as *const u8;
        // Zeroed by the body.
        for offset in [0x60_usize, 0x594, 0x5e8, 0x5ec, 0x5f0, 0x6fc, 0x79c, 0x7a0, 0x578, 0x57c, 0x650] {
            assert_eq!(get_word(raw, offset), 0, "offset {offset:#x} must be zeroed");
        }
        // Never zero-stored: head pointers, released-only members,
        // the reported member, the deleting-destroyed member at
        // 0x600, the word before the (invalid) handle at 0x730,
        // and the tail-only decref members.
        for (offset, value) in [
            (0x1f4_usize, 0x1f40_u32),
            (0x1f8, 0x1f80),
            (0x1d8, 0x1d80),
            (0x648, 0x6480),
            (0x600, 0x6004),
            (0x6d4, 0x6d40),
            (0x72c, 0x7777),
            (0x9a0, 0x9a00),
            (0x8f4, 0x8f40),
            (0x5f8, 0x5f80),
        ] {
            assert_eq!(get_word(raw, offset), value, "offset {offset:#x} must be retained");
        }
    }

    #[test]
    fn player_character_tail_only_members() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let base = &s as *const PlayerCharacterState as usize;
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        set_word(raw, 0x9a0, 0x9a00);
        set_word(raw, 0x8f4, 0x8f40);
        set_word(raw, 0x5f8, 0x5f80);
        set_word(raw, 0x9ac, 0x9ac0);
        set_word(raw, 0x9b0, 0x9999);
        set_word(raw, 0x9b4, 0x8888);
        set_word(raw, 0x794, 0x7940);
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let ev = events();
        // Tail-only teardowns all ran, in tail order.
        let pos = |needle: &str| ev.iter().position(|e| e == needle).unwrap();
        let buffer_pos = pos(&format!("array_buffer:{}:0x9ac0", base + 0x9a8));
        assert!(buffer_pos < pos("checked:0x9a00"));
        assert!(pos("checked:0x9a00") < pos("checked:0x8f40"));
        assert!(pos("checked:0x8f40") < pos(&format!("head_array_7bc:{}", base + 0x7bc)));
        assert!(pos("checked:0x5f80") > pos(&format!("member654:{}", base + 0x654)));
        // The tail-only embedded heads at 0x70c and 0x6c0 ran.
        assert!(ev.contains(&list_head_event(base + 0x70c)));
        assert!(ev.contains(&list_head_event(base + 0x6c0)));
        assert!(ev.contains(&"free_bucket:0x7940".to_string()));
        let raw = &s as *const PlayerCharacterState as *const u8;
        assert_eq!(get_word(raw, 0x9a8), TAIL_TABLES[0]);
        assert_eq!(get_word(raw, 0x9ac), 0);
        assert_eq!(get_word(raw, 0x9b4), 0);
        assert_eq!(get_word(raw, 0x9b0), 0);
        assert_eq!(get_word(raw, 0x78c), TAIL_TABLES[2]);
    }

    #[test]
    fn player_character_splice_drains_stop_at_empty_nodes() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        set_word(raw, 0x1cc, 0x1cc0);
        set_node(0x1cc0, 0, 0);
        set_word(raw, 0x590, 0x5900);
        set_node(0x5900, 0, 0x5904);
        set_node(0x5904, 0xdddd, 0);
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let ev = events();
        // Neither drain destroys or frees any item; each ends with
        // the head destroy and free only. The second node of the
        // 0x590 chain is never reached because the head node's
        // item is zero.
        assert!(!ev.iter().any(|e| e.starts_with("deleting:0xdddd")));
        assert!(!ev.iter().any(|e| e == "free:0xdddd"));
        let first = ev.iter().position(|e| e == &list_head_event(0x1cc0)).unwrap();
        assert_eq!(ev[first + 1], "free:0x1cc0");
        let second = ev.iter().position(|e| e == &list_head_event(0x5900)).unwrap();
        assert_eq!(ev[second + 1], "free:0x5900");
    }

    #[test]
    fn player_character_handles_invalid_keep_words() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let raw = &mut s as *mut PlayerCharacterState as *mut u8;
        set_word(raw, 0x72c, 0x7777);
        set_word(raw, 0x730, 0x1111);
        set_word(raw, 0x73c, 0x3333);
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let ev = events();
        assert!(!ev.iter().any(|e| e.starts_with("stop:")));
        let raw = &s as *const PlayerCharacterState as *const u8;
        assert_eq!(get_word(raw, 0x72c), 0x7777);
        assert_eq!(get_word(raw, 0x730), 0x1111);
        assert_eq!(get_word(raw, 0x73c), 0x3333);
    }

    #[test]
    fn player_character_head_array_count_pin() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut s = PlayerCharacterState::default();
        let base = &s as *const PlayerCharacterState as usize;
        s.destroy(PLAYER_TABLES, TAIL_TABLES, &player_hooks());
        let ev = events();
        // Exactly 37 forward list-head destroys land on the head
        // array at 0x7bc (stride 8), and the tail iterator hook
        // runs exactly once over the same array.
        let in_array = ev
            .iter()
            .filter(|e| {
                e.strip_prefix("list_head:")
                    .and_then(|rest| rest.parse::<usize>().ok())
                    .map(|addr| addr >= base + 0x7bc && addr < base + 0x7bc + 37 * 8 && (addr - base - 0x7bc) % 8 == 0)
                    .unwrap_or(false)
            })
            .count();
        assert_eq!(in_array, 37);
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("head_array_7bc:")).count(),
            1
        );
        assert_eq!(
            ev.iter().filter(|e| e.starts_with("handle_array_73c:")).count(),
            1
        );
    }
}
