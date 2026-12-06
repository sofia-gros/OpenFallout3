//! Explicit-cluster callees, wave A2: five functions whose
//! names appear directly in hold reasons.
//!
//! Canon evidence (f3_decomp, community match, verified in
//! file; FUNCTION-INVENTORY rows for each address):
//! - Type predicate: f3blk_00540000, owner struct with a
//!   type byte at +0x04 and a flags byte at +0x34, body is
//!   18 bytes in the inventory.
//! - Lazy getter: f3blk_00440000, owner with the cached slot
//!   at +0x258 and an ensure helper; 33 inventory bytes.
//! - State copy: f3blk_00440000, 196 inventory bytes; the
//!   body builds two 152-byte stack states, loads each side
//!   into one, then merges.
//! - Gated build: f3blk_00440000, 130 inventory bytes; the
//!   owner carries kind at +0x04, a gated word at +0x08 and
//!   a copied word at +0x0C, and ends with a virtual call
//!   through slot +0xDC.
//! - Dynamic cast: f3twins small unit; the MSVC runtime
//!   dynamic-cast helper (213 bytes). This is a CRT/RTTI
//!   internal, classed as modernisation layer in the
//!   inventory, so only its null contract is ported here
//!   and the RTTI walk itself stays a named seam.

// ----------------------------------------------------------------
// Type predicate (0054a930)
// ----------------------------------------------------------------

/// A value with a type-tag byte and a flags byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TypeFlagged {
    /// Type tag (canon offset +0x04).
    pub type_tag: u8,
    /// Flags byte (canon offset +0x34).
    pub flags: u8,
}

/// When the type tag is 0x2A, return the lowest flag bit as
/// an integer; otherwise return -1. No other state is read.
pub fn type_flag_predicate(value: &TypeFlagged) -> i32 {
    if value.type_tag == 0x2A {
        return (value.flags & 1) as i32;
    }
    -1
}

// ----------------------------------------------------------------
// Lazy getter (004487d0)
// ----------------------------------------------------------------

/// An owner holding one cached slot (canon offset +0x258).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LazySlot<T> {
    /// The cached value, when present.
    pub cached: Option<T>,
}

/// Return the cached slot when it is present. Otherwise run
/// the ensure helper (canon callee at 00448030, a named seam
/// here): on success return the slot as it then stands, on
/// failure return None. The helper runs only when the slot
/// is empty (short-circuit, as in canon).
pub fn lazy_cached_or_ensure<T: Copy>(
    owner: &LazySlot<T>,
    ensure: &mut dyn FnMut() -> bool,
) -> Option<T> {
    if owner.cached.is_some() || ensure() {
        return owner.cached;
    }
    None
}

// ----------------------------------------------------------------
// State copy (00454480)
// ----------------------------------------------------------------

/// The two seam operations of the state copy: `load` fills
/// one temporary state from a side ("self" first, then
/// "other"; canon callees at 0044ed20), and `merge` folds
/// the other-side temporary into the self temporary (canon
/// callee at 0044ec70). The temporaries themselves are
/// stack state in canon and carry no observable result
/// beyond these calls, so they are not materialised here.
pub struct StateCopyOps {
    /// Load one side into its temporary state.
    pub load: Box<dyn FnMut(&'static str)>,
    /// Merge the other temporary into the self temporary.
    pub merge: Box<dyn FnMut()>,
}

/// Copy by snapshot: load self, load other, then merge, in
/// exactly that order.
pub fn copy_state_via_temps(ops: &mut StateCopyOps) {
    (ops.load)("self");
    (ops.load)("other");
    (ops.merge)();
}

// ----------------------------------------------------------------
// Gated build (004547d0)
// ----------------------------------------------------------------

/// The gated-build owner fields the body reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GatedOwner {
    /// Kind byte (canon offset +0x04, read as a byte and
    /// also used as the table index scale).
    pub kind: u8,
    /// Gated word (canon offset +0x08).
    pub field08: u32,
    /// Copied word (canon offset +0x0C).
    pub field0c: u32,
}

/// The 0x18-byte record the body allocates and fills.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltRecord {
    /// Word at +0x00: table word for the owner's kind.
    pub field00: u32,
    /// Word at +0x04: always zero.
    pub field04: u32,
    /// Word at +0x08: gated word, masked when kind != 1.
    pub field08: u32,
    /// Word at +0x0C: owner's copied word.
    pub field0c: u32,
    /// Word at +0x10: always zero.
    pub field10: u32,
    /// Halfword at +0x14: stamp seam result.
    pub field14: u16,
    /// Halfword at +0x16: always zero.
    pub field16: u16,
}

/// Observable effects of the gated build, in canon order:
/// the size global is stored before the allocation, and
/// the allocation result becomes the current record (the
/// canon globals at the fixed data addresses are modelled
/// as this environment, a named seam).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuildEnv {
    /// The size global after the store (0x18), when it ran.
    pub stored_size_global: Option<u32>,
    /// The allocation size requested, when it ran.
    pub allocated_size: Option<u32>,
    /// The filled record, when the build ran.
    pub data: Option<BuiltRecord>,
}

/// Build the record when the gate bit is clear.
///
/// Trace: `b = (field08 >> 14) as u8`; if `b & 1` is set,
/// nothing happens. Otherwise, in order: store 0x18 to the
/// size global; allocate 0x18 bytes through the heap seam
/// (result kept in `env` and as the record); store the
/// gated word into record+0x08; if kind != 1, mask that
/// stored word with 0x30032FE0 and store again; store the
/// table word at byte offset kind*12 into record+0x00;
/// store field0c into record+0x0C; zero record+0x04; store
/// the stamp seam result (canon callee at 00446eb0) into
/// record+0x14; zero record+0x10; zero record+0x16; finally
/// call the owner's virtual slot (canon slot +0xDC) through
/// `on_virtual`.
pub fn gated_build(
    owner: &GatedOwner,
    env: &mut BuildEnv,
    table: &[u32],
    stamp: &mut dyn FnMut() -> u16,
    on_virtual: &mut dyn FnMut(),
) {
    let b = (owner.field08 >> 14) as u8;
    if (b & 1) == 0 {
        env.stored_size_global = Some(0x18);
        env.allocated_size = Some(0x18);
        let mut data = BuiltRecord::default();
        let mut value = owner.field08;
        data.field08 = value;
        if owner.kind != 1 {
            value &= 0x3003_2FE0;
            data.field08 = value;
        }
        data.field00 = table[(owner.kind as usize) * 3];
        data.field0c = owner.field0c;
        data.field04 = 0;
        data.field14 = stamp();
        data.field10 = 0;
        data.field16 = 0;
        env.data = Some(data);
        on_virtual();
    }
}

// ----------------------------------------------------------------
// Dynamic cast (00c0050a) — modernisation-layer seam
// ----------------------------------------------------------------

/// The dynamic-cast contract that is trace-certain: a null
/// input yields a null output without touching RTTI. Any
/// non-null input is delegated to the runtime seam, which
/// the integration layer supplies from the port's own type
/// system (the canon RTTI walk over complete-object
/// locators is a CRT internal and is not re-implemented;
/// its failure modes in canon are a bad-cast throw for
/// references and a non-RTTI-object throw on access
/// violation, both recorded in MAPPING.md as holds).
pub fn dynamic_cast_seam<T>(
    input: Option<T>,
    delegate: &mut dyn FnMut(T) -> Option<T>,
) -> Option<T> {
    match input {
        None => None,
        Some(v) => delegate(v),
    }
}
