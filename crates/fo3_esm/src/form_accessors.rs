//! Field accessors for the form-side classes whose virtual
//! getters are single field loads: the grass and tree object
//! forms, the light form's addressed field, the alchemy item's
//! addressed field, the texture-size class, the world space's
//! float pair, and the magic target's constant. Each struct
//! carries only the fields proven by the accessor bodies that
//! read them, at the exact byte offsets those bodies use. Byte
//! loads return the byte, the word load returns the word, float
//! loads return the 32-bit float, the integer-to-float load
//! converts the stored 32-bit integer to a 64-bit float, and
//! the address loads return a reference to the addressed field.


/// Alchemy item form state (RTTI class AlchemyItem). Its proven member is the addressed field at 0x88.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AlchemyItemState {
    _pad_0x0: [u8; 136],
    /// Field at byte offset 0x88.
    pub field_0x88: i32,
}

impl Default for AlchemyItemState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl AlchemyItemState {
    /// Address of the integer field at byte offset 0x88.
    pub fn field_0x88_ref(&self) -> &i32 {
        &self.field_0x88
    }
}

/// Grass form state (RTTI class TESGrass): three flag bytes, one word and four floats in one cluster.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesGrassState {
    _pad_0x0: [u8; 72],
    /// Field at byte offset 0x48.
    pub field_0x48: u8,
    /// Field at byte offset 0x49.
    pub field_0x49: u8,
    /// Field at byte offset 0x4a.
    pub field_0x4a: u8,
    _pad_0x4b: [u8; 1],
    /// Field at byte offset 0x4c.
    pub field_0x4c: i16,
    _pad_0x4e: [u8; 2],
    /// Field at byte offset 0x50.
    pub field_0x50: i32,
    /// Field at byte offset 0x54.
    pub field_0x54: f32,
    /// Field at byte offset 0x58.
    pub field_0x58: f32,
    /// Field at byte offset 0x5c.
    pub field_0x5c: f32,
    /// Field at byte offset 0x60.
    pub field_0x60: f32,
    /// Field at byte offset 0x64.
    pub field_0x64: u8,
}

impl Default for TesGrassState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesGrassState {
    /// Byte field at byte offset 0x48.
    pub fn field_0x48(&self) -> u8 {
        self.field_0x48
    }
    /// Byte field at byte offset 0x49.
    pub fn field_0x49(&self) -> u8 {
        self.field_0x49
    }
    /// Byte field at byte offset 0x4a.
    pub fn field_0x4a(&self) -> u8 {
        self.field_0x4a
    }
    /// Word field at byte offset 0x4c.
    pub fn field_0x4c(&self) -> i16 {
        self.field_0x4c
    }
    /// Float field at byte offset 0x54.
    pub fn field_0x54(&self) -> f32 {
        self.field_0x54
    }
    /// Float field at byte offset 0x58.
    pub fn field_0x58(&self) -> f32 {
        self.field_0x58
    }
    /// Float field at byte offset 0x5c.
    pub fn field_0x5c(&self) -> f32 {
        self.field_0x5c
    }
    /// Float field at byte offset 0x60.
    pub fn field_0x60(&self) -> f32 {
        self.field_0x60
    }
}

/// Light form state (RTTI class TESObjectLIGH). Its proven member is the addressed field at 0xbc.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesObjectLighState {
    _pad_0x0: [u8; 188],
    /// Field at byte offset 0xbc.
    pub field_0xbc: [u8; 4],
}

impl Default for TesObjectLighState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesObjectLighState {
    /// Address of the field at byte offset 0xbc.
    pub fn field_0xbc_ref(&self) -> &[u8; 4] {
        &self.field_0xbc
    }
}

/// Texture class whose size member returns its own size value
/// (RTTI class TESTexture1024). No field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct TesTexture1024State;

impl TesTexture1024State {
    /// Constant integer member: returns 1024.
    pub fn constant_int_1024(&self) -> i32 {
        1024
    }
}

/// Tree form state (RTTI class TESObjectTREE): five floats and one integer in one cluster.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesObjectTreeState {
    _pad_0x0: [u8; 108],
    /// Field at byte offset 0x6c.
    pub field_0x6c: f32,
    /// Field at byte offset 0x70.
    pub field_0x70: f32,
    /// Field at byte offset 0x74.
    pub field_0x74: f32,
    /// Field at byte offset 0x78.
    pub field_0x78: f32,
    /// Field at byte offset 0x7c.
    pub field_0x7c: f32,
    /// Field at byte offset 0x80.
    pub field_0x80: i32,
    /// Field at byte offset 0x84.
    pub field_0x84: f32,
    /// Field at byte offset 0x88.
    pub field_0x88: f32,
}

impl Default for TesObjectTreeState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesObjectTreeState {
    /// Float field at byte offset 0x6c.
    pub fn field_0x6c(&self) -> f32 {
        self.field_0x6c
    }
    /// Address of the field at byte offset 0x6c.
    pub fn field_0x6c_ref(&self) -> &f32 {
        &self.field_0x6c
    }
    /// Float field at byte offset 0x70.
    pub fn field_0x70(&self) -> f32 {
        self.field_0x70
    }
    /// Float field at byte offset 0x74.
    pub fn field_0x74(&self) -> f32 {
        self.field_0x74
    }
    /// Float field at byte offset 0x78.
    pub fn field_0x78(&self) -> f32 {
        self.field_0x78
    }
    /// Float field at byte offset 0x7c.
    pub fn field_0x7c(&self) -> f32 {
        self.field_0x7c
    }
    /// Integer field at byte offset 0x80, converted to a 64-bit float.
    pub fn field_0x80(&self) -> f64 {
        self.field_0x80 as f64
    }
}

/// World space state (RTTI class TESWorldSpace): a pair of consecutive floats.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesWorldSpaceState {
    _pad_0x0: [u8; 200],
    /// Field at byte offset 0xc8.
    pub field_0xc8: f32,
    /// Field at byte offset 0xcc.
    pub field_0xcc: f32,
}

impl Default for TesWorldSpaceState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesWorldSpaceState {
    /// Float field at byte offset 0xc8.
    pub fn field_0xc8(&self) -> f32 {
        self.field_0xc8
    }
    /// Float field at byte offset 0xcc.
    pub fn field_0xcc(&self) -> f32 {
        self.field_0xcc
    }
}


/// Magic target interface state (RTTI class MagicTarget). Its
/// proven member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct MagicTargetState;

impl MagicTargetState {
    /// Constant float member: ignores its arguments and returns 1.0.
    pub fn constant_float_one(&self, _arg0: i32, _arg1: i32, _arg2: i32) -> f32 {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form_runtime::TesForm;

    #[test]
    fn tes_form_type_byte() {
        let form = TesForm { form_type: 0x2e, flags: 0, form_id: 0, file_list: Vec::new() };
        assert_eq!(form.form_type_value(), 0x2e);
        let form = TesForm { form_type: 0xff, flags: 0, form_id: 0, file_list: Vec::new() };
        assert_eq!(form.form_type_value(), 0xff);
    }

    #[test]
    fn alchemy_item_addressed_field() {
        let mut s = AlchemyItemState::default();
        s.field_0x88 = 0x1122_3344;
        assert_eq!(s.field_0x88_ref(), &0x1122_3344);
        let base = &s as *const AlchemyItemState as usize;
        let addr = s.field_0x88_ref() as *const i32 as usize;
        assert_eq!(addr - base, 0x88);
    }

    #[test]
    fn tes_grass_fields() {
        let mut s = TesGrassState::default();
        s.field_0x48 = 0x12;
        s.field_0x49 = 0x34;
        s.field_0x4a = 0x56;
        s.field_0x4c = -12345;
        s.field_0x54 = 1.5;
        s.field_0x58 = -2.5;
        s.field_0x5c = 3.25;
        s.field_0x60 = -4.75;
        assert_eq!(s.field_0x48(), 0x12);
        assert_eq!(s.field_0x49(), 0x34);
        assert_eq!(s.field_0x4a(), 0x56);
        assert_eq!(s.field_0x4c(), -12345);
        assert_eq!(s.field_0x54().to_bits(), 0x3fc0_0000);
        assert_eq!(s.field_0x58().to_bits(), 0xc020_0000);
        assert_eq!(s.field_0x5c(), 3.25);
        assert_eq!(s.field_0x60(), -4.75);
        assert_eq!(std::mem::size_of::<TesGrassState>(), 0x68);
    }

    #[test]
    fn tes_object_ligh_addressed_field() {
        let mut s = TesObjectLighState::default();
        s.field_0xbc = [0xab, 0xcd, 0xef, 0x42];
        assert_eq!(s.field_0xbc_ref(), &[0xab, 0xcd, 0xef, 0x42]);
        let base = &s as *const TesObjectLighState as usize;
        let addr = s.field_0xbc_ref() as *const [u8; 4] as usize;
        assert_eq!(addr - base, 0xbc);
    }

    #[test]
    fn tes_texture_constant() {
        let s = TesTexture1024State;
        assert_eq!(s.constant_int_1024(), 1024);
    }

    #[test]
    fn tes_object_tree_fields() {
        let mut s = TesObjectTreeState::default();
        s.field_0x6c = 0.5;
        s.field_0x70 = 1.5;
        s.field_0x74 = 2.5;
        s.field_0x78 = 3.5;
        s.field_0x7c = 4.5;
        s.field_0x80 = -7;
        assert_eq!(s.field_0x6c(), 0.5);
        assert_eq!(s.field_0x6c_ref(), &0.5);
        assert_eq!(s.field_0x70(), 1.5);
        assert_eq!(s.field_0x74(), 2.5);
        assert_eq!(s.field_0x78(), 3.5);
        assert_eq!(s.field_0x7c(), 4.5);
        assert_eq!(s.field_0x80(), -7.0f64);
        let base = &s as *const TesObjectTreeState as usize;
        let addr = s.field_0x6c_ref() as *const f32 as usize;
        assert_eq!(addr - base, 0x6c);
        assert_eq!(std::mem::size_of::<TesObjectTreeState>(), 0x8c);
    }

    #[test]
    fn tes_world_space_fields() {
        let mut s = TesWorldSpaceState::default();
        s.field_0xc8 = 128.25;
        s.field_0xcc = -64.5;
        assert_eq!(s.field_0xc8(), 128.25);
        assert_eq!(s.field_0xcc(), -64.5);
        assert_eq!(std::mem::size_of::<TesWorldSpaceState>(), 0xd0);
    }

    #[test]
    fn magic_target_constant() {
        let s = MagicTargetState;
        assert_eq!(s.constant_float_one(1, 2, 3).to_bits(), 0x3f80_0000);
    }
}

/// Entry point perk entry form state (RTTI class BGSEntryPointPerkEntry). Its proven field is the signed byte at 0x9.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BgsEntryPointPerkEntryState {
    _pad_0x0: [u8; 9],
    /// Field at byte offset 0x9.
    pub field_0x9: i8,
}

impl Default for BgsEntryPointPerkEntryState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BgsEntryPointPerkEntryState {
    /// Signed byte field at byte offset 0x9.
    pub fn field_0x9(&self) -> i8 {
        self.field_0x9
    }
}

/// Non-player character form state (RTTI class TESNPC). Its proven
/// field is the unsigned dword at 0x1b4. The destructor proves the
/// further members named below; every one of them is a 32-bit dword
/// in the original layout, adjacent to other live dwords, so all of
/// them keep that width here.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesNpcState {
    _pad_0x0: [u8; 0x34],
    /// Flags dword at byte offset 0x34. Bit 2 gates the removal
    /// from the global list during teardown.
    pub flags: u32,
    _pad_0x38: [u8; 0xfc],
    /// Opaque element block at byte offset 0x134: four elements of
    /// 0x18 bytes each. Teardown passes the element addresses to a
    /// hook and never reads the contents.
    pub element_array: [u8; 0x60],
    _pad_0x194: [u8; 0x10],
    /// Reference-counted pointer word at byte offset 0x1a4,
    /// released last of the three during teardown.
    pub refcount_ptr_0x1a4: u32,
    /// Reference-counted pointer word at byte offset 0x1a8,
    /// released second during teardown.
    pub refcount_ptr_0x1a8: u32,
    /// Reference-counted pointer word at byte offset 0x1ac,
    /// released first of the three during teardown.
    pub refcount_ptr_0x1ac: u32,
    _pad_0x1b0: [u8; 4],
    /// Field at byte offset 0x1b4.
    pub field_0x1b4: u32,
    _pad_0x1b8: [u8; 4],
    /// Intrusive list head at byte offset 0x1bc: the head's data
    /// word followed by its next word.
    pub list_head: [u32; 2],
    _pad_0x1c4: [u8; 0x18],
    /// Table word of the embedded array header at byte offset
    /// 0x1dc. Teardown stores the header's own table word here.
    pub array_header_table: u32,
    /// Buffer word of the embedded array header at byte offset
    /// 0x1e0. Teardown passes this word to the header's release
    /// hook unconditionally.
    pub array_header_buffer: u32,
    /// Remaining word of the embedded array header at byte offset
    /// 0x1e4. Teardown does not touch it.
    pub array_header_word_0x1e4: u32,
    /// Remaining word of the embedded array header at byte offset
    /// 0x1e8. Teardown does not touch it.
    pub array_header_word_0x1e8: u32,
}

impl Default for TesNpcState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesNpcState {
    /// Unsigned dword field at byte offset 0x1b4.
    pub fn field_0x1b4(&self) -> u32 {
        self.field_0x1b4
    }
}

/// External effects of the non-player character teardown, supplied
/// by the caller because they act on objects outside this state:
/// the helper routine that runs right after the table words are
/// restored, the global list this object removes itself from, the
/// embedded array header's own release entry (a distinct entry,
/// not the general memory-manager free), the intrusive list head
/// drain, the reference-count releases, the per-element teardown
/// of the embedded element block, and the base teardown. Each entry
/// is invoked at exactly the point the original invokes the
/// corresponding effect, in the order documented on
/// `TesNpcState::destroy`.
pub struct TesNpcTeardownHooks {
    /// Runs the helper teardown on this object, immediately after
    /// the fifteen table words are restored.
    pub helper: fn(*mut TesNpcState),
    /// Removes this object from the global list. Receives the
    /// caller-supplied global list value and this object. Invoked
    /// only when bit 2 of the flags dword at offset 0x34 is set.
    pub remove_from_global_list: fn(u32, *mut TesNpcState),
    /// Releases the embedded array header's buffer. Receives the
    /// buffer word stored at offset 0x1e0, passed unconditionally:
    /// a zero buffer word is passed too. This is the header's own
    /// release entry, distinct from any memory-manager free hook.
    pub ni_free: fn(u32),
    /// Drains the intrusive list head at offset 0x1bc. Receives
    /// the address of the head inside this object.
    pub drain_list_head: fn(*mut u8),
    /// Runs the reference-count release pattern on one referenced
    /// object. Receives the stored pointer word of one of the
    /// slots at offsets 0x1ac, 0x1a8 and 0x1a4, in that order, and
    /// is invoked only for slots whose word is non-zero.
    pub decref: fn(u32),
    /// Tears down one element of the block at offset 0x134.
    /// Receives the element's address; invoked once per element,
    /// in reverse element order.
    pub element_dtor: fn(*mut u8),
    /// Runs the base teardown on this object, last.
    pub base_teardown: fn(*mut TesNpcState),
}

impl TesNpcState {
    /// Byte offsets of the fifteen table words the destructor
    /// restores, in the order it restores them.
    const TABLE_WORD_OFFSETS: [usize; 15] = [
        0x00, 0x30, 0x64, 0x70, 0x7c, 0x90, 0xb0, 0xb8, 0xc4, 0xd0, 0xdc, 0xf4, 0x100, 0x104,
        0x10c,
    ];

    /// The non-player character destructor body, in trace order:
    ///
    /// 1. Restore the fifteen table words from `table_words`, in
    ///    the order of `TABLE_WORD_OFFSETS`, each a 32-bit store.
    /// 2. Run the helper hook.
    /// 3. Only when bit 2 of the flags dword at offset 0x34 is
    ///    set: run the remove-from-global-list hook with the
    ///    caller-supplied `global_list` value.
    /// 4. Release the embedded array header at offset 0x1dc: read
    ///    the buffer word at offset 0x1e0, store
    ///    `header_table_word` at offset 0x1dc, then invoke the
    ///    header release hook with the buffer word. The hook runs
    ///    unconditionally, even when the buffer word is zero, and
    ///    no zero store to any header word follows.
    /// 5. Drain the intrusive list head at offset 0x1bc.
    /// 6. Release the reference-counted pointer words at offsets
    ///    0x1ac, 0x1a8 and 0x1a4, in that order, skipping any slot
    ///    whose word is zero. No slot is zeroed.
    /// 7. Tear down the four elements of the block at offset 0x134
    ///    in reverse element order: index 3 first, then 2, 1, 0.
    /// 8. Run the base teardown hook, last.
    pub fn destroy(
        &mut self,
        table_words: &[u32; 15],
        header_table_word: u32,
        global_list: u32,
        hooks: &TesNpcTeardownHooks,
    ) {
        let state = self as *mut TesNpcState;
        unsafe {
            let base = state as *mut u8;
            for (index, offset) in Self::TABLE_WORD_OFFSETS.iter().enumerate() {
                (base.add(*offset) as *mut u32).write(table_words[index]);
            }
            (hooks.helper)(state);
            if (self.flags >> 2) & 1 == 1 {
                (hooks.remove_from_global_list)(global_list, state);
            }
            let buffer = self.array_header_buffer;
            self.array_header_table = header_table_word;
            (hooks.ni_free)(buffer);
            (hooks.drain_list_head)(base.add(0x1bc));
            for value in [
                self.refcount_ptr_0x1ac,
                self.refcount_ptr_0x1a8,
                self.refcount_ptr_0x1a4,
            ] {
                if value != 0 {
                    (hooks.decref)(value);
                }
            }
            for index in (0..4).rev() {
                (hooks.element_dtor)(base.add(0x134 + index * 0x18));
            }
            (hooks.base_teardown)(state);
        }
    }
}

/// Actor base form state (RTTI class TESActorBase). The proven
/// member sits on the interface subobject at byte offset 0x100
/// and returns the address of the enclosing complete object:
/// the subobject address minus 0x100.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesActorBaseState {
    _pad_0x0: [u8; 256],
    /// Interface subobject at byte offset 0x100.
    pub member_0x100: TesActorBaseMemberState,
}

impl Default for TesActorBaseState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

/// The interface subobject carried at byte offset 0x100 of the
/// actor base form. It carries no proven field of its own.
#[derive(Debug, Clone, Copy, Default)]
pub struct TesActorBaseMemberState;

impl TesActorBaseMemberState {
    /// Address of the enclosing actor base object: this
    /// subobject's address minus 0x100.
    pub fn enclosing_base_ref(&self) -> &TesActorBaseState {
        unsafe {
            &*((self as *const Self as *const u8).sub(0x100) as *const TesActorBaseState)
        }
    }
}

#[cfg(test)]
mod acc4_tests {
    use super::*;

    #[test]
    fn perk_entry_signed_byte_field() {
        let mut s = BgsEntryPointPerkEntryState::default();
        s.field_0x9 = -5;
        assert_eq!(s.field_0x9(), -5);
        s.field_0x9 = 127;
        assert_eq!(s.field_0x9(), 127);
        assert_eq!(std::mem::offset_of!(BgsEntryPointPerkEntryState, field_0x9), 0x9);
        assert_eq!(std::mem::size_of::<BgsEntryPointPerkEntryState>(), 0xa);
    }

    #[test]
    fn npc_unsigned_dword_field() {
        let mut s = TesNpcState::default();
        s.field_0x1b4 = 3_735_928_559;
        assert_eq!(s.field_0x1b4(), 3_735_928_559);
        assert_eq!(std::mem::offset_of!(TesNpcState, field_0x1b4), 0x1b4);
        assert_eq!(std::mem::size_of::<TesNpcState>(), 0x1ec);
    }

    #[test]
    fn actor_base_enclosing_address() {
        let s = TesActorBaseState::default();
        assert_eq!(std::mem::offset_of!(TesActorBaseState, member_0x100), 0x100);
        assert_eq!(std::mem::size_of::<TesActorBaseState>(), 0x100);
        let base = s.member_0x100.enclosing_base_ref() as *const TesActorBaseState;
        assert_eq!(base, &s as *const TesActorBaseState);
    }
}

/// Temporary effect state (RTTI class BSTempEffect). Its proven
/// member is a constant return, so no field is proven yet.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BsTempEffectState {
    _pad_0x0: [u8; 20],
    /// Field at byte offset 0x14.
    pub field_0x14: u8,
}

impl Default for BsTempEffectState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BsTempEffectState {
    /// Constant short member: returns 12.
    pub fn constant_short_12(&self) -> i16 {
        12
    }
}

#[cfg(test)]
mod acc5_tests {
    use super::*;

    #[test]
    fn acc5_temp_effect_constant() {
        assert_eq!(BsTempEffectState::default().constant_short_12(), 12i16);
    }
}

/// Head part form state (RTTI class BGSHeadPart). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BgsHeadPartState {
    _pad_0x0: [u8; 68],
    /// Field at byte offset 0x44.
    pub field_0x44: u8,
}

impl Default for BgsHeadPartState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BgsHeadPartState {
    /// Stores the constant 0 into the field at byte offset 0x44.
    pub fn set_field_0x44_to_zero(&mut self) {
        self.field_0x44 = 0;
    }
}

/// Movable static form state (RTTI class BGSMovableStatic). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct BgsMovableStaticState {
    _pad_0x0: [u8; 80],
    /// Field at byte offset 0x50.
    pub field_0x50: i32,
}

impl Default for BgsMovableStaticState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl BgsMovableStaticState {
    /// Stores the constant 0 into the field at byte offset 0x50.
    pub fn set_field_0x50_to_zero(&mut self) {
        self.field_0x50 = 0;
    }
}

impl BsTempEffectState {
    /// Stores the constant 1 into the field at byte offset 0x14.
    pub fn set_field_0x14_to_one(&mut self) {
        self.field_0x14 = 1;
    }
}

/// Magic hit effect state (RTTI class MagicHitEffect). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MagicHitEffectState {
    _pad_0x0: [u8; 24],
    /// Owner pointer value at byte offset 0x18 (the original-width word of the pointer; the teardown reads and clears the slot at pointer width through the raw layout).
    pub owner: u32,
    /// Field at byte offset 0x1c.
    pub field_0x1c: i32,
}

impl Default for MagicHitEffectState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl MagicHitEffectState {
    /// Stores the constant 0 into the field at byte offset 0x1c.
    pub fn set_field_0x1c_to_zero(&mut self) {
        self.field_0x1c = 0;
    }
}


/// External effects of the magic hit effect's teardown, supplied by
/// the caller because they act on objects outside this state: the
/// owner's effect list and the base temp-effect teardown. Each entry
/// is invoked at exactly the point the original invokes the
/// corresponding effect, in the order documented on
/// `MagicHitEffectState::destroy`.
pub struct MagicHitEffectTeardownHooks {
    /// Removes this effect from the owner's list. The first argument
    /// is the list value read from the owner's field at offset 0x40;
    /// the second is this effect, as the original passes the address
    /// of the holder of this effect's pointer.
    pub remove_from_owner_list: fn(*mut u8, *mut MagicHitEffectState),
    /// Runs the base temp-effect teardown on this effect.
    pub destroy_base: fn(*mut MagicHitEffectState),
}

impl MagicHitEffectState {
    /// The magic hit effect's destructor body, in trace order:
    ///
    /// 1. Restore the table word at offset 0 from the caller-supplied
    ///    value.
    /// 2. Load the owner value at offset 0x18, then store zero
    ///    into the field at offset 0x1c.
    /// 3. When the owner is non-null, read the list pointer from the
    ///    owner's field at offset 0x40; when that is non-null, run
    ///    the remove-from-owner-list hook with it.
    /// 4. Store zero into the owner slot at offset 0x18.
    /// 5. Run the base teardown hook, last.
    ///
    /// The owner slot is read, tested, and cleared at its original
    /// 32-bit width: the original loads the dword at offset 0x18 and
    /// uses its zero-extended value as the owner address, zeroes the
    /// field at offset 0x1c as an independent dword, and clears the
    /// owner slot with a 4-byte store, so no access here spans into
    /// offset 0x1c. The caller guarantees the owner value, when
    /// non-null, is the address of a live owner object with a
    /// readable pointer at offset 0x40.
    pub fn destroy(&mut self, own_vtable: u32, hooks: &MagicHitEffectTeardownHooks) {
        let state = self as *mut MagicHitEffectState;
        unsafe {
            let base = state as *mut u8;
            (base as *mut u32).write(own_vtable);
            let owner = (base.add(0x18) as *const u32).read();
            (base.add(0x1c) as *mut u32).write(0);
            if owner != 0 {
                let owner = owner as usize as *const u8;
                let list = (owner.add(0x40) as *const *mut u8).read();
                if !list.is_null() {
                    (hooks.remove_from_owner_list)(list, state);
                }
            }
            (base.add(0x18) as *mut u32).write(0);
            (hooks.destroy_base)(state);
        }
    }
}

/// Creature form state (RTTI class TESCreature). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesCreatureState {
    _pad_0x0: [u8; 280],
    /// Field at byte offset 0x118.
    pub field_0x118: i32,
    _pad_0x11c: [u8; 36],
    /// Field at byte offset 0x140.
    pub field_0x140: i32,
    /// Field at byte offset 0x144.
    pub field_0x144: i32,
}

impl Default for TesCreatureState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesCreatureState {
    /// Stores the dword argument into the field at byte offset 0x118.
    pub fn set_field_0x118(&mut self, value: i32) {
        self.field_0x118 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x140.
    pub fn set_field_0x140(&mut self, value: i32) {
        self.field_0x140 = value;
    }
    /// Stores the dword argument into the field at byte offset 0x144.
    pub fn set_field_0x144(&mut self, value: i32) {
        self.field_0x144 = value;
    }
}

/// Eyes form state (RTTI class TESEyes). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesEyesState {
    _pad_0x0: [u8; 48],
    /// Field at byte offset 0x30.
    pub field_0x30: u8,
}

impl Default for TesEyesState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesEyesState {
    /// Stores the constant 0 into the field at byte offset 0x30.
    pub fn set_field_0x30_to_zero(&mut self) {
        self.field_0x30 = 0;
    }
}

impl TesGrassState {
    /// Stores the dword argument into the field at byte offset 0x50.
    pub fn set_field_0x50(&mut self, value: i32) {
        self.field_0x50 = value;
    }
    /// Sets or clears bit 0 of the flag field at byte offset 0x64, as the argument selects.
    pub fn set_field_0x64_bit_0(&mut self, on: bool) {
        if on {
            self.field_0x64 |= 0x01;
        } else {
            self.field_0x64 &= !0x01;
        }
    }
    /// Sets or clears bit 1 of the flag field at byte offset 0x64, as the argument selects.
    pub fn set_field_0x64_bit_1(&mut self, on: bool) {
        if on {
            self.field_0x64 |= 0x02;
        } else {
            self.field_0x64 &= !0x02;
        }
    }
    /// Sets or clears bit 2 of the flag field at byte offset 0x64, as the argument selects.
    pub fn set_field_0x64_bit_2(&mut self, on: bool) {
        if on {
            self.field_0x64 |= 0x04;
        } else {
            self.field_0x64 &= !0x04;
        }
    }
}

/// Hair form state (RTTI class TESHair). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesHairState {
    _pad_0x0: [u8; 72],
    /// Field at byte offset 0x48.
    pub field_0x48: u8,
}

impl Default for TesHairState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesHairState {
    /// Stores the constant 0 into the field at byte offset 0x48.
    pub fn set_field_0x48_to_zero(&mut self) {
        self.field_0x48 = 0;
    }
}

impl TesNpcState {
    /// Stores the dword argument into the field at byte offset 0x1b4.
    pub fn set_field_0x1b4(&mut self, value: i32) {
        self.field_0x1b4 = value as u32;
    }
}

/// Clothing form state (RTTI class TESObjectCLOT). Its proven fields are the setter targets below.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TesObjectClotState {
    _pad_0x0: [u8; 84],
    /// Field at byte offset 0x54.
    pub field_0x54: i32,
}

impl Default for TesObjectClotState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}

impl TesObjectClotState {
    /// Stores the constant 3 into the field at byte offset 0x54.
    pub fn set_field_0x54_to_3(&mut self) {
        self.field_0x54 = 3;
    }
}

impl TesObjectTreeState {
    /// Stores the float argument into the field at byte offset 0x6c.
    pub fn set_field_0x6c(&mut self, value: f32) {
        self.field_0x6c = value;
    }
    /// Stores the float argument into the field at byte offset 0x70.
    pub fn set_field_0x70(&mut self, value: f32) {
        self.field_0x70 = value;
    }
    /// Stores the float argument into the field at byte offset 0x74.
    pub fn set_field_0x74(&mut self, value: f32) {
        self.field_0x74 = value;
    }
    /// Stores the float argument into the field at byte offset 0x78.
    pub fn set_field_0x78(&mut self, value: f32) {
        self.field_0x78 = value;
    }
    /// Stores the float argument into the field at byte offset 0x7c.
    pub fn set_field_0x7c(&mut self, value: f32) {
        self.field_0x7c = value;
    }
    /// Stores the float argument into the field at byte offset 0x84.
    pub fn set_field_0x84(&mut self, value: f32) {
        self.field_0x84 = value;
    }
    /// Stores the float argument into the field at byte offset 0x88.
    pub fn set_field_0x88(&mut self, value: f32) {
        self.field_0x88 = value;
    }
}

#[cfg(test)]
mod gen_setters_tests {
    use super::*;
    #[test]
    fn bgsheadpartstate_setters() {
        let mut s = BgsHeadPartState::default();
        s.set_field_0x44_to_zero();
        assert_eq!(s.field_0x44, 0);
        assert_eq!(std::mem::offset_of!(BgsHeadPartState, field_0x44), 0x44);
    }

    #[test]
    fn bgsmovablestaticstate_setters() {
        let mut s = BgsMovableStaticState::default();
        s.set_field_0x50_to_zero();
        assert_eq!(s.field_0x50, 0);
        assert_eq!(std::mem::offset_of!(BgsMovableStaticState, field_0x50), 0x50);
    }

    #[test]
    fn bstempeffectstate_setters() {
        let mut s = BsTempEffectState::default();
        s.set_field_0x14_to_one();
        assert_eq!(s.field_0x14, 1);
        assert_eq!(std::mem::offset_of!(BsTempEffectState, field_0x14), 0x14);
    }

    #[test]
    fn magichiteffectstate_setters() {
        let mut s = MagicHitEffectState::default();
        s.set_field_0x1c_to_zero();
        assert_eq!(s.field_0x1c, 0);
        assert_eq!(std::mem::offset_of!(MagicHitEffectState, field_0x1c), 0x1c);
    }

    #[test]
    fn tescreaturestate_setters() {
        let mut s = TesCreatureState::default();
        s.set_field_0x118(-987_654_321);
        assert_eq!(s.field_0x118, -987_654_321);
        assert_eq!(std::mem::offset_of!(TesCreatureState, field_0x118), 0x118);
        s.set_field_0x140(-987_654_321);
        assert_eq!(s.field_0x140, -987_654_321);
        assert_eq!(std::mem::offset_of!(TesCreatureState, field_0x140), 0x140);
        s.set_field_0x144(-987_654_321);
        assert_eq!(s.field_0x144, -987_654_321);
        assert_eq!(std::mem::offset_of!(TesCreatureState, field_0x144), 0x144);
    }

    #[test]
    fn teseyesstate_setters() {
        let mut s = TesEyesState::default();
        s.set_field_0x30_to_zero();
        assert_eq!(s.field_0x30, 0);
        assert_eq!(std::mem::offset_of!(TesEyesState, field_0x30), 0x30);
    }

    #[test]
    fn tesgrassstate_setters() {
        let mut s = TesGrassState::default();
        s.set_field_0x50(-987_654_321);
        assert_eq!(s.field_0x50, -987_654_321);
        assert_eq!(std::mem::offset_of!(TesGrassState, field_0x50), 0x50);
        s.field_0x64 = 0;
        s.set_field_0x64_bit_0(true);
        assert_eq!(s.field_0x64, 0x01);
        s.set_field_0x64_bit_0(false);
        assert_eq!(s.field_0x64, 0);
        assert_eq!(std::mem::offset_of!(TesGrassState, field_0x64), 0x64);
        s.field_0x64 = 0;
        s.set_field_0x64_bit_1(true);
        assert_eq!(s.field_0x64, 0x02);
        s.set_field_0x64_bit_1(false);
        assert_eq!(s.field_0x64, 0);
        assert_eq!(std::mem::offset_of!(TesGrassState, field_0x64), 0x64);
        s.field_0x64 = 0;
        s.set_field_0x64_bit_2(true);
        assert_eq!(s.field_0x64, 0x04);
        s.set_field_0x64_bit_2(false);
        assert_eq!(s.field_0x64, 0);
        assert_eq!(std::mem::offset_of!(TesGrassState, field_0x64), 0x64);
    }

    #[test]
    fn teshairstate_setters() {
        let mut s = TesHairState::default();
        s.set_field_0x48_to_zero();
        assert_eq!(s.field_0x48, 0);
        assert_eq!(std::mem::offset_of!(TesHairState, field_0x48), 0x48);
    }

    #[test]
    fn tesnpcstate_setters() {
        let mut s = TesNpcState::default();
        s.set_field_0x1b4(-987_654_321);
        assert_eq!(s.field_0x1b4, (-987_654_321i32) as u32);
        assert_eq!(std::mem::offset_of!(TesNpcState, field_0x1b4), 0x1b4);
    }

    #[test]
    fn tesobjectclotstate_setters() {
        let mut s = TesObjectClotState::default();
        s.set_field_0x54_to_3();
        assert_eq!(s.field_0x54, 3);
        assert_eq!(std::mem::offset_of!(TesObjectClotState, field_0x54), 0x54);
    }

    #[test]
    fn tesobjecttreestate_setters() {
        let mut s = TesObjectTreeState::default();
        s.set_field_0x6c(-5.25);
        assert_eq!(s.field_0x6c.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(TesObjectTreeState, field_0x6c), 0x6c);
        s.set_field_0x70(-5.25);
        assert_eq!(s.field_0x70.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(TesObjectTreeState, field_0x70), 0x70);
        s.set_field_0x74(-5.25);
        assert_eq!(s.field_0x74.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(TesObjectTreeState, field_0x74), 0x74);
        s.set_field_0x78(-5.25);
        assert_eq!(s.field_0x78.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(TesObjectTreeState, field_0x78), 0x78);
        s.set_field_0x7c(-5.25);
        assert_eq!(s.field_0x7c.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(TesObjectTreeState, field_0x7c), 0x7c);
        s.set_field_0x84(-5.25);
        assert_eq!(s.field_0x84.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(TesObjectTreeState, field_0x84), 0x84);
        s.set_field_0x88(-5.25);
        assert_eq!(s.field_0x88.to_bits(), 0xc0a8_0000);
        assert_eq!(std::mem::offset_of!(TesObjectTreeState, field_0x88), 0x88);
    }
}

// 4 GiB 未満の低位アドレス確保 (VirtualAlloc / Linux x86_64 MAP_32BIT) を前提とするため、
// ARM64 (Android 等) や macOS でのテスト実行時はコンパイル対象から除外する。
#[cfg(all(test, any(windows, all(target_os = "linux", target_arch = "x86_64"))))]
mod magic_hit_effect_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    static REMOVE_LISTS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static FIELD_1C_AT_REMOVE: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static OWNER_SLOT_NONZERO_AT_REMOVE: Mutex<Vec<bool>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn hook_remove_from_owner_list(list: *mut u8, state: *mut MagicHitEffectState) {
        EVENTS.lock().unwrap().push("remove");
        REMOVE_LISTS.lock().unwrap().push(list as usize);
        unsafe {
            let base = state as *mut u8;
            // The field at 0x1c is already zero when the removal
            // runs, and the owner slot is not yet cleared.
            FIELD_1C_AT_REMOVE
                .lock()
                .unwrap()
                .push((base.add(0x1c) as *const u32).read());
            OWNER_SLOT_NONZERO_AT_REMOVE
                .lock()
                .unwrap()
                .push((base.add(0x18) as *const u32).read() != 0);
        }
    }

    fn hook_destroy_base(_state: *mut MagicHitEffectState) {
        EVENTS.lock().unwrap().push("base");
    }

    fn hooks() -> MagicHitEffectTeardownHooks {
        MagicHitEffectTeardownHooks {
            remove_from_owner_list: hook_remove_from_owner_list,
            destroy_base: hook_destroy_base,
        }
    }

    /// Allocates one zeroed page below the 4 GiB line and returns
    /// its base, for fake owner blocks: the owner slot holds a
    /// 32-bit value, so a fake owner must live at an address that
    /// fits the dword, the way every address in the original's
    /// 32-bit process does (this host's heap sits above 4 GiB).
    /// The page is deliberately leaked; each test run is short.
    fn low_page() -> *mut u8 {
        #[cfg(windows)]
        unsafe {
            extern "system" {
                fn VirtualAlloc(
                    address: *mut u8,
                    size: usize,
                    allocation_type: u32,
                    protect: u32,
                ) -> *mut u8;
            }
            // MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE.
            for i in 0..32_usize {
                let hint = 0x1000_0000 + i * 0x0100_0000;
                let page = VirtualAlloc(hint as *mut u8, 0x1000, 0x3000, 0x04);
                if !page.is_null() {
                    return page;
                }
            }
            panic!("no page below 4 GiB could be allocated");
        }
        #[cfg(not(windows))]
        unsafe {
            extern "C" {
                fn mmap(
                    address: *mut u8,
                    length: usize,
                    prot: i32,
                    flags: i32,
                    fd: i32,
                    offset: i64,
                ) -> *mut u8;
            }
            // PROT_READ | PROT_WRITE,
            // MAP_PRIVATE | MAP_ANONYMOUS | MAP_32BIT.
            let page = mmap(std::ptr::null_mut(), 0x1000, 0x03, 0x02 | 0x20 | 0x40, -1, 0);
            assert!(
                !page.is_null() && page as usize != usize::MAX,
                "mmap below 4 GiB failed"
            );
            page
        }
    }

    fn reset() {
        EVENTS.lock().unwrap().clear();
        REMOVE_LISTS.lock().unwrap().clear();
        FIELD_1C_AT_REMOVE.lock().unwrap().clear();
        OWNER_SLOT_NONZERO_AT_REMOVE.lock().unwrap().clear();
    }

    fn events() -> Vec<&'static str> {
        EVENTS.lock().unwrap().clone()
    }

    #[test]
    fn destroy_full_path_removes_from_owner_list_then_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        // Owner block with a list pointer at its offset 0x40.
        let mut list_block = vec![0_u8; 0x10];
        let list_ptr = list_block.as_mut_ptr();
        let owner_ptr = low_page();
        unsafe {
            (owner_ptr.add(0x40) as *mut *mut u8).write(list_ptr);
        }
        // Effect block in the original layout: the owner value is
        // the 32-bit dword at offset 0x18, and offset 0x1c holds an
        // independent nonzero dword; both are planted at dword
        // width so the entry state is the original's.
        let mut block = vec![0_u8; 0x20];
        let base = block.as_mut_ptr();
        unsafe {
            (base.add(0x1c) as *mut u32).write(0x77);
            (base.add(0x18) as *mut u32).write(owner_ptr as u32);
        }
        let state = unsafe { &mut *(base as *mut MagicHitEffectState) };
        state.destroy(0xe0b30c, &hooks());
        assert_eq!(events(), vec!["remove", "base"]);
        // The hook received the owner's list value from offset 0x40.
        assert_eq!(*REMOVE_LISTS.lock().unwrap(), vec![list_ptr as usize]);
        // Zeroing order: the 0x1c field was zeroed before the
        // removal, and the owner slot was cleared only after it.
        assert_eq!(*FIELD_1C_AT_REMOVE.lock().unwrap(), vec![0]);
        assert_eq!(*OWNER_SLOT_NONZERO_AT_REMOVE.lock().unwrap(), vec![true]);
        unsafe {
            assert_eq!((base as *const u32).read(), 0xe0b30c);
            assert_eq!((base.add(0x1c) as *const u32).read(), 0);
            assert!((base.add(0x18) as *const *mut u8).read().is_null());
        }
        let _ = &mut list_block;
    }

    #[test]
    fn destroy_with_owner_and_nonzero_field_0x1c_uses_real_owner() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        // Owner block whose offset 0x40 holds a distinctive list
        // value, reachable only through the real owner address.
        let mut list_block = vec![0_u8; 0x10];
        let list_ptr = list_block.as_mut_ptr();
        let owner_ptr = low_page();
        unsafe {
            (owner_ptr.add(0x40) as *mut *mut u8).write(list_ptr);
        }
        // Entry state: nonzero owner dword at offset 0x18 AND a
        // nonzero dword at offset 0x1c. The original dereferences
        // the 32-bit owner value alone, so the removal must receive
        // the list read from the real owner's offset 0x40.
        let mut block = vec![0_u8; 0x20];
        let base = block.as_mut_ptr();
        unsafe {
            (base.add(0x18) as *mut u32).write(owner_ptr as u32);
            (base.add(0x1c) as *mut u32).write(0xa5a5_a5a5);
        }
        let state = unsafe { &mut *(base as *mut MagicHitEffectState) };
        state.destroy(0xe0b30c, &hooks());
        assert_eq!(events(), vec!["remove", "base"]);
        // The hook received the list from the real owner's +0x40.
        assert_eq!(*REMOVE_LISTS.lock().unwrap(), vec![list_ptr as usize]);
        // At removal time the 0x1c field was already zeroed and the
        // owner slot was not yet cleared.
        assert_eq!(*FIELD_1C_AT_REMOVE.lock().unwrap(), vec![0]);
        assert_eq!(*OWNER_SLOT_NONZERO_AT_REMOVE.lock().unwrap(), vec![true]);
        unsafe {
            assert_eq!((base as *const u32).read(), 0xe0b30c);
            assert_eq!((base.add(0x18) as *const u32).read(), 0);
            assert_eq!((base.add(0x1c) as *const u32).read(), 0);
        }
        let _ = &mut list_block;
    }

    #[test]
    fn destroy_with_null_owner_skips_removal_but_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        // Null owner dword at offset 0x18 with a nonzero dword at
        // offset 0x1c: the original takes the null-owner path (no
        // list read, no removal) and still zeroes offset 0x1c on its
        // own schedule.
        let mut block = vec![0_u8; 0x20];
        let base = block.as_mut_ptr();
        unsafe {
            (base.add(0x1c) as *mut u32).write(0x1122_3344);
        }
        let state = unsafe { &mut *(base as *mut MagicHitEffectState) };
        state.destroy(0xe0b30c, &hooks());
        assert_eq!(events(), vec!["base"]);
        assert!(REMOVE_LISTS.lock().unwrap().is_empty());
        unsafe {
            assert_eq!((base as *const u32).read(), 0xe0b30c);
            assert_eq!((base.add(0x1c) as *const u32).read(), 0);
            assert!((base.add(0x18) as *const *mut u8).read().is_null());
        }
    }

    #[test]
    fn destroy_with_null_owner_list_skips_removal_but_runs_base() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        // Owner present, but its list pointer at offset 0x40 is null.
        let owner_ptr = low_page();
        let mut block = vec![0_u8; 0x20];
        let base = block.as_mut_ptr();
        unsafe {
            (base.add(0x18) as *mut u32).write(owner_ptr as u32);
        }
        let state = unsafe { &mut *(base as *mut MagicHitEffectState) };
        state.destroy(0xe0b30c, &hooks());
        assert_eq!(events(), vec!["base"]);
        assert!(REMOVE_LISTS.lock().unwrap().is_empty());
        unsafe {
            // The owner slot is still cleared on this path.
            assert!((base.add(0x18) as *const *mut u8).read().is_null());
            assert_eq!((base.add(0x1c) as *const u32).read(), 0);
        }
    }
}

#[cfg(test)]
mod fam4_m3_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    static TABLE_WORDS_AT_HELPER: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static REMOVE_LIST_VALUES: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static NI_FREE_VALUES: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static HEADER_TABLE_AT_NI_FREE: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static DRAIN_ADDRESSES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static DECREF_VALUES: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static ELEMENT_ADDRESSES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    const TABLE_OFFSETS: [usize; 15] = [
        0x00, 0x30, 0x64, 0x70, 0x7c, 0x90, 0xb0, 0xb8, 0xc4, 0xd0, 0xdc, 0xf4, 0x100, 0x104,
        0x10c,
    ];
    const HEADER_TABLE_WORD: u32 = 0x5eed_1dc0;
    const GLOBAL_LIST: u32 = 0x5eed_1157;

    fn record(event: &'static str) {
        EVENTS.lock().unwrap().push(event);
    }

    fn table_words() -> [u32; 15] {
        let mut words = [0_u32; 15];
        for (index, word) in words.iter_mut().enumerate() {
            *word = 0x7ab1_e000 + index as u32;
        }
        words
    }

    unsafe fn read_dword(state: &TesNpcState, offset: usize) -> u32 {
        let base = state as *const TesNpcState as *const u8;
        (base.add(offset) as *const u32).read()
    }

    fn hook_helper(state: *mut TesNpcState) {
        record("helper");
        // All fifteen table words must already be restored when
        // the helper runs.
        let state_ref = unsafe { &*state };
        let mut seen = Vec::new();
        for offset in TABLE_OFFSETS {
            seen.push(unsafe { read_dword(state_ref, offset) });
        }
        *TABLE_WORDS_AT_HELPER.lock().unwrap() = seen;
    }

    fn hook_remove_from_global_list(list: u32, _state: *mut TesNpcState) {
        record("remove");
        REMOVE_LIST_VALUES.lock().unwrap().push(list);
    }

    fn hook_ni_free(buffer: u32) {
        record("ni_free");
        NI_FREE_VALUES.lock().unwrap().push(buffer);
    }

    fn hook_drain_list_head(head: *mut u8) {
        record("drain");
        DRAIN_ADDRESSES.lock().unwrap().push(head as usize);
    }

    fn hook_decref(value: u32) {
        record("decref");
        DECREF_VALUES.lock().unwrap().push(value);
    }

    fn hook_element_dtor(element: *mut u8) {
        record("element");
        ELEMENT_ADDRESSES.lock().unwrap().push(element as usize);
    }

    fn hook_base_teardown(_state: *mut TesNpcState) {
        record("base");
    }

    fn hooks() -> TesNpcTeardownHooks {
        TesNpcTeardownHooks {
            helper: hook_helper,
            remove_from_global_list: hook_remove_from_global_list,
            ni_free: hook_ni_free,
            drain_list_head: hook_drain_list_head,
            decref: hook_decref,
            element_dtor: hook_element_dtor,
            base_teardown: hook_base_teardown,
        }
    }

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        TABLE_WORDS_AT_HELPER.lock().unwrap().clear();
        REMOVE_LIST_VALUES.lock().unwrap().clear();
        NI_FREE_VALUES.lock().unwrap().clear();
        HEADER_TABLE_AT_NI_FREE.lock().unwrap().clear();
        DRAIN_ADDRESSES.lock().unwrap().clear();
        DECREF_VALUES.lock().unwrap().clear();
        ELEMENT_ADDRESSES.lock().unwrap().clear();
    }

    fn events() -> Vec<&'static str> {
        EVENTS.lock().unwrap().clone()
    }

    /// A state with every teardown-relevant slot planted: flags
    /// bit 2 set, a header buffer word, three non-zero refcount
    /// words and distinct header tail words.
    fn planted_state() -> TesNpcState {
        let mut s = TesNpcState::default();
        s.flags = 1 << 2;
        s.array_header_buffer = 0xb0ff_e700;
        s.array_header_word_0x1e4 = 0xe4e4_e4e4;
        s.array_header_word_0x1e8 = 0xe8e8_e8e8;
        s.refcount_ptr_0x1a4 = 0xa400_0004;
        s.refcount_ptr_0x1a8 = 0xa800_0008;
        s.refcount_ptr_0x1ac = 0xac00_000c;
        s.list_head = [0x11bc_0001, 0x11bc_0002];
        s.field_0x1b4 = 0x1b41_b41b;
        s
    }

    #[test]
    fn npc_state_layout_growth() {
        assert_eq!(std::mem::size_of::<TesNpcState>(), 0x1ec);
        assert_eq!(std::mem::offset_of!(TesNpcState, flags), 0x34);
        assert_eq!(std::mem::offset_of!(TesNpcState, element_array), 0x134);
        assert_eq!(std::mem::offset_of!(TesNpcState, refcount_ptr_0x1a4), 0x1a4);
        assert_eq!(std::mem::offset_of!(TesNpcState, refcount_ptr_0x1a8), 0x1a8);
        assert_eq!(std::mem::offset_of!(TesNpcState, refcount_ptr_0x1ac), 0x1ac);
        // The proven field keeps its offset and type.
        assert_eq!(std::mem::offset_of!(TesNpcState, field_0x1b4), 0x1b4);
        assert_eq!(std::mem::offset_of!(TesNpcState, list_head), 0x1bc);
        assert_eq!(std::mem::offset_of!(TesNpcState, array_header_table), 0x1dc);
        assert_eq!(std::mem::offset_of!(TesNpcState, array_header_buffer), 0x1e0);
        assert_eq!(std::mem::offset_of!(TesNpcState, array_header_word_0x1e4), 0x1e4);
        assert_eq!(std::mem::offset_of!(TesNpcState, array_header_word_0x1e8), 0x1e8);
    }

    #[test]
    fn destroy_full_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut s = planted_state();
        let base = &s as *const TesNpcState as usize;
        s.destroy(&table_words(), HEADER_TABLE_WORD, GLOBAL_LIST, &hooks());
        assert_eq!(
            events(),
            vec![
                "helper", "remove", "ni_free", "drain", "decref", "decref", "decref",
                "element", "element", "element", "element", "base",
            ]
        );
        // The fifteen table words were restored before the helper
        // hook ran, and are still in place afterwards.
        assert_eq!(*TABLE_WORDS_AT_HELPER.lock().unwrap(), table_words());
        for (index, offset) in TABLE_OFFSETS.iter().enumerate() {
            assert_eq!(unsafe { read_dword(&s, *offset) }, table_words()[index]);
        }
        assert_eq!(*REMOVE_LIST_VALUES.lock().unwrap(), vec![GLOBAL_LIST]);
        assert_eq!(*NI_FREE_VALUES.lock().unwrap(), vec![0xb0ff_e700]);
        assert_eq!(*DRAIN_ADDRESSES.lock().unwrap(), vec![base + 0x1bc]);
        assert_eq!(
            *DECREF_VALUES.lock().unwrap(),
            vec![0xac00_000c, 0xa800_0008, 0xa400_0004]
        );
        // No zero stores: the header words and the refcount slots
        // keep their planted values apart from the header table
        // word the teardown itself stores.
        assert_eq!(s.array_header_table, HEADER_TABLE_WORD);
        assert_eq!(s.array_header_buffer, 0xb0ff_e700);
        assert_eq!(s.array_header_word_0x1e4, 0xe4e4_e4e4);
        assert_eq!(s.array_header_word_0x1e8, 0xe8e8_e8e8);
        assert_eq!(s.refcount_ptr_0x1a4, 0xa400_0004);
        assert_eq!(s.refcount_ptr_0x1a8, 0xa800_0008);
        assert_eq!(s.refcount_ptr_0x1ac, 0xac00_000c);
        assert_eq!(s.list_head, [0x11bc_0001, 0x11bc_0002]);
        assert_eq!(s.field_0x1b4, 0x1b41_b41b);
    }

    #[test]
    fn destroy_flags_gate_clear_skips_remove() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut s = planted_state();
        // Every flag bit except bit 2: the gate stays closed.
        s.flags = !4_u32;
        s.destroy(&table_words(), HEADER_TABLE_WORD, GLOBAL_LIST, &hooks());
        assert_eq!(
            events(),
            vec![
                "helper", "ni_free", "drain", "decref", "decref", "decref", "element",
                "element", "element", "element", "base",
            ]
        );
        assert!(REMOVE_LIST_VALUES.lock().unwrap().is_empty());
    }

    #[test]
    fn destroy_ni_free_unconditional_zero_buffer_after_table_store() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // A dedicated hook pair: the release hook reads the header
        // table word out of the state through a saved pointer, so
        // the store-before-call order is observed, not assumed.
        static STATE_PTR: Mutex<usize> = Mutex::new(0);
        fn ni_free_observing(buffer: u32) {
            record("ni_free");
            NI_FREE_VALUES.lock().unwrap().push(buffer);
            let ptr = *STATE_PTR.lock().unwrap() as *const TesNpcState;
            let word = unsafe { read_dword(&*ptr, 0x1dc) };
            HEADER_TABLE_AT_NI_FREE.lock().unwrap().push(word);
        }
        let mut observing_hooks = hooks();
        observing_hooks.ni_free = ni_free_observing;
        let mut s = planted_state();
        s.array_header_buffer = 0;
        *STATE_PTR.lock().unwrap() = &s as *const TesNpcState as usize;
        s.destroy(&table_words(), HEADER_TABLE_WORD, GLOBAL_LIST, &observing_hooks);
        // The release hook ran even though the buffer word is zero,
        // it received the zero, and the header table word was
        // already stored when it ran.
        assert_eq!(*NI_FREE_VALUES.lock().unwrap(), vec![0]);
        assert_eq!(
            *HEADER_TABLE_AT_NI_FREE.lock().unwrap(),
            vec![HEADER_TABLE_WORD]
        );
        assert_eq!(s.array_header_table, HEADER_TABLE_WORD);
        assert_eq!(s.array_header_buffer, 0);
    }

    #[test]
    fn destroy_refcount_null_slots_skipped_without_zero_stores() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut s = planted_state();
        s.refcount_ptr_0x1a8 = 0;
        s.destroy(&table_words(), HEADER_TABLE_WORD, GLOBAL_LIST, &hooks());
        // Only the two non-zero slots are released, in canon order.
        assert_eq!(
            *DECREF_VALUES.lock().unwrap(),
            vec![0xac00_000c, 0xa400_0004]
        );
        assert_eq!(
            events(),
            vec![
                "helper", "remove", "ni_free", "drain", "decref", "decref", "element",
                "element", "element", "element", "base",
            ]
        );
        // The slots themselves are never written.
        assert_eq!(s.refcount_ptr_0x1ac, 0xac00_000c);
        assert_eq!(s.refcount_ptr_0x1a8, 0);
        assert_eq!(s.refcount_ptr_0x1a4, 0xa400_0004);
    }

    #[test]
    fn destroy_element_dtor_reverse_order_exact_addresses() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut s = planted_state();
        let base = &s as *const TesNpcState as usize;
        s.destroy(&table_words(), HEADER_TABLE_WORD, GLOBAL_LIST, &hooks());
        assert_eq!(
            *ELEMENT_ADDRESSES.lock().unwrap(),
            vec![
                base + 0x134 + 0x48,
                base + 0x134 + 0x30,
                base + 0x134 + 0x18,
                base + 0x134,
            ]
        );
        // The base teardown hook is the last effect of all.
        assert_eq!(events().last(), Some(&"base"));
    }
}
