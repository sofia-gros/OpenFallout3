//! Havok physics object state: the field-access layer of the
//! rigid body and shape phantom classes.
//!
//! Each struct carries only the fields proven by the accessor
//! bodies that read them, at the exact byte offsets those bodies
//! use. Every accessor below returns the address of the field
//! its body computes, exactly as the original does.

/// Rigid body state (RTTI class hkpRigidBody, on the entity
/// layout it inherits). Its proven fields are the pointer-sized
/// members at 0x98 and 0xa0 and the member at 0xe0, each proven
/// by an address-returning accessor.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HkpRigidBodyState {
    _pad_0x0: [u8; 152],
    /// Field at byte offset 0x98.
    pub field_0x98: i32,
    _pad_0x9c: [u8; 4],
    /// Field at byte offset 0xa0.
    pub field_0xa0: i32,
    _pad_0xa4: [u8; 60],
    /// Field at byte offset 0xe0.
    pub field_0xe0: i32,
}

impl Default for HkpRigidBodyState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl HkpRigidBodyState {
    /// Address of the field at byte offset 0x98.
    pub fn field_0x98_ref(&self) -> &i32 {
        &self.field_0x98
    }
    /// Address of the field at byte offset 0x98, returned by the
    /// second of the two original functions that compute it.
    pub fn field_0x98_ref_second(&self) -> &i32 {
        &self.field_0x98
    }
    /// Address of the field at byte offset 0xa0.
    pub fn field_0xa0_ref(&self) -> &i32 {
        &self.field_0xa0
    }
    /// Address of the field at byte offset 0xe0.
    pub fn field_0xe0_ref(&self) -> &i32 {
        &self.field_0xe0
    }
}

/// Shape phantom state (RTTI class hkpShapePhantom). Its proven
/// field is the member at 0xa0, proven by an address-returning
/// accessor.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HkpShapePhantomState {
    _pad_0x0: [u8; 160],
    /// Field at byte offset 0xa0.
    pub field_0xa0: i32,
}

impl Default for HkpShapePhantomState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl HkpShapePhantomState {
    /// Address of the field at byte offset 0xa0.
    pub fn field_0xa0_ref(&self) -> &i32 {
        &self.field_0xa0
    }
}

#[cfg(test)]
mod acc5_tests {
    use super::*;

    #[test]
    fn acc5_rigid_body_addresses() {
        let mut s = HkpRigidBodyState::default();
        s.field_0x98 = 101;
        s.field_0xa0 = 202;
        s.field_0xe0 = 303;
        assert_eq!(s.field_0x98_ref(), &101);
        assert_eq!(s.field_0x98_ref_second(), &101);
        assert_eq!(s.field_0xa0_ref(), &202);
        assert_eq!(s.field_0xe0_ref(), &303);
        let base = &s as *const HkpRigidBodyState as usize;
        assert_eq!(s.field_0x98_ref() as *const i32 as usize - base, 0x98);
        assert_eq!(s.field_0xa0_ref() as *const i32 as usize - base, 0xa0);
        assert_eq!(s.field_0xe0_ref() as *const i32 as usize - base, 0xe0);
        assert_eq!(std::mem::size_of::<HkpRigidBodyState>(), 0xe4);
    }

    #[test]
    fn acc5_shape_phantom_address() {
        let mut s = HkpShapePhantomState::default();
        s.field_0xa0 = -77;
        assert_eq!(s.field_0xa0_ref(), &-77);
        let base = &s as *const HkpShapePhantomState as usize;
        assert_eq!(s.field_0xa0_ref() as *const i32 as usize - base, 0xa0);
        assert_eq!(std::mem::size_of::<HkpShapePhantomState>(), 0xa4);
    }
}

/// Motion state (RTTI class hkpMotion). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HkpMotionState {
    _pad_0x0: [u8; 204],
    /// Field at byte offset 0xcc.
    pub field_0xcc: f32,
}

impl Default for HkpMotionState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl HkpMotionState {
    /// Stores the float argument into the field at byte offset 0xcc.
    pub fn set_field_0xcc(&mut self, value: f32) {
        self.field_0xcc = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn hkpmotionstate_setters() {
        let mut s = HkpMotionState::default();
        s.set_field_0xcc(-5.25);
        assert_eq!(s.field_0xcc.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(HkpMotionState, field_0xcc), 0xcc);
    }
}

/// Class reflection state (RTTI class hkClass). Its proven field
/// is the dword at 0x14: the element count of the declared-enum
/// array whose data pointer sits at 0x10, proven by a
/// value-returning accessor that loads the dword at 0x14.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HkClassState {
    _pad_0x0: [u8; 20],
    /// Field at byte offset 0x14.
    pub field_0x14: i32,
}

impl Default for HkClassState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl HkClassState {
    /// Value of the field at byte offset 0x14.
    pub fn field_0x14(&self) -> i32 {
        self.field_0x14
    }
}

/// Packfile reader state (RTTI class hkPackfileReader). Its
/// proven field is the dword at 0x14, proven by a value-returning
/// accessor that loads it.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HkPackfileReaderState {
    _pad_0x0: [u8; 20],
    /// Field at byte offset 0x14.
    pub field_0x14: i32,
}

impl Default for HkPackfileReaderState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl HkPackfileReaderState {
    /// Value of the field at byte offset 0x14.
    pub fn field_0x14(&self) -> i32 {
        self.field_0x14
    }
}

/// XML packfile reader state (RTTI class hkXmlPackfileReader).
/// Its proven field is the member at 0x38, proven by an
/// address-returning accessor that computes its address.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct HkXmlPackfileReaderState {
    _pad_0x0: [u8; 56],
    /// Field at byte offset 0x38.
    pub field_0x38: i32,
}

impl Default for HkXmlPackfileReaderState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl HkXmlPackfileReaderState {
    /// Address of the field at byte offset 0x38.
    pub fn field_0x38_ref(&self) -> &i32 {
        &self.field_0x38
    }
}

/// Rigid body wrapper state (RTTI class bhkRigidBody, the
/// Gamebryo-side wrapper of the Havok rigid body). No field
/// accessor is proven for it in this slice; its proven behaviour
/// is the constant 224 returned by its constant accessor.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BhkRigidBodyState {
    _pad_0x0: [u8; 0],
}

impl Default for BhkRigidBodyState {
    fn default() -> Self {
        // The state carries no proven fields, so the all-zero
        // value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BhkRigidBodyState {
    /// The constant 224.
    pub fn constant_int_224(&self) -> i32 {
        224
    }
}

#[cfg(test)]
mod acc6_tests {
    use super::*;

    #[test]
    fn acc6_hk_class_field() {
        let mut s = HkClassState::default();
        s.field_0x14 = 0x0102_0304;
        assert_eq!(s.field_0x14(), 0x0102_0304);
        let base = &s as *const HkClassState as usize;
        let addr = &s.field_0x14 as *const i32 as usize;
        assert_eq!(addr - base, 0x14);
        assert_eq!(std::mem::size_of::<HkClassState>(), 0x18);
    }

    #[test]
    fn acc6_packfile_reader_fields() {
        let mut s = HkPackfileReaderState::default();
        s.field_0x14 = -123_456;
        assert_eq!(s.field_0x14(), -123_456);
        let base = &s as *const HkPackfileReaderState as usize;
        let addr = &s.field_0x14 as *const i32 as usize;
        assert_eq!(addr - base, 0x14);
        assert_eq!(std::mem::size_of::<HkPackfileReaderState>(), 0x18);

        let mut x = HkXmlPackfileReaderState::default();
        x.field_0x38 = 987_654;
        assert_eq!(x.field_0x38_ref(), &987_654);
        let xbase = &x as *const HkXmlPackfileReaderState as usize;
        assert_eq!(x.field_0x38_ref() as *const i32 as usize - xbase, 0x38);
        assert_eq!(std::mem::size_of::<HkXmlPackfileReaderState>(), 0x3c);
    }

    #[test]
    fn acc6_bhk_rigid_body_constant() {
        let s = BhkRigidBodyState::default();
        assert_eq!(s.constant_int_224(), 224);
    }
}
