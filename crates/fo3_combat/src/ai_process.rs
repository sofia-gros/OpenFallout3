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

/// Per-actor AI state owned by the MiddleHighProcess level.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MiddleHighProcessState {
    _pad_0x0: [u8; 312],
    /// Field at byte offset 0x138.
    pub field_0x138: i32,
    _pad_0x13c: [u8; 8],
    /// Field at byte offset 0x144.
    pub field_0x144: u8,
    _pad_0x145: [u8; 211],
    /// Field at byte offset 0x218.
    pub field_0x218: i32,
    /// Field at byte offset 0x21c.
    pub field_0x21c: i32,
    /// Field at byte offset 0x220.
    pub field_0x220: i32,
    _pad_0x224: [u8; 24],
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
    _pad_0x2c4: [u8; 40],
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
    _pad_0x399: [u8; 24],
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

#[cfg(test)]
mod tests {
    use super::*;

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
