//! BSSimpleArray destructor core.
//!
//! The original engine's simple array container carries a sixteen-byte
//! header: a vtable word, a heap buffer pointer, a size and a capacity.
//! Every instantiation shares one destructor shape. The destructor body
//! first restores the object's own vtable word (unconditionally, even
//! when the buffer is null), and only when the buffer pointer is
//! non-null does it hand the buffer back to the memory manager and then
//! clear the header fields in the order buffer, capacity, size. On the
//! null-buffer path nothing beyond the vtable word is written. The
//! scalar deleting destructor runs the same body and then, only when
//! bit zero of its flags argument is set, returns the object itself to
//! the memory manager as well; either way it returns the object pointer.
//!
//! This module models that header, the two shared helpers, and a
//! registry with one entry per array owner whose destructor follows
//! this shape. Each entry is keyed by the owner's element type: the
//! readable element name plus the exact type identity recorded for the
//! instantiation. An entry records whether the plain destructor body,
//! the scalar deleting destructor, or both exist for that owner.

use std::marker::PhantomData;
use std::ptr;

/// Function signature of the memory manager's block release entry. The
/// buffer (or, for a deleting destructor, the object itself) is handed
/// to the manager, which owns the underlying allocation.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Header of a simple array, independent of the element type. The field
/// order is the storage order: vtable word, buffer pointer, size,
/// capacity.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BsSimpleArrayHeader {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Heap buffer pointer (offset 4); null when the array owns no
    /// buffer.
    pub buffer: *mut u8,
    /// Number of elements currently stored (offset 8).
    pub size: u32,
    /// Number of elements the buffer can hold (offset 12).
    pub capacity: u32,
}

impl BsSimpleArrayHeader {
    /// An empty header: no vtable word, no buffer, zero size and
    /// capacity.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            buffer: ptr::null_mut(),
            size: 0,
            capacity: 0,
        }
    }

    /// The shared destructor body. The vtable word is restored to the
    /// owner's own table first, unconditionally. If the buffer pointer
    /// is non-null, the buffer is released through the memory manager
    /// and the header fields are then cleared in the order buffer,
    /// capacity, size. If the buffer is null, no field besides the
    /// vtable word is written.
    pub fn destroy_buffer(&mut self, own_vtable: usize, free: MemoryManagerFreeFn) {
        self.vtable = own_vtable;
        if !self.buffer.is_null() {
            free(self.buffer);
            self.buffer = ptr::null_mut();
            self.capacity = 0;
            self.size = 0;
        }
    }
}

/// A simple array of `T` with the shared sixteen-byte header. The
/// element type only fixes the buffer's element type; the destructor
/// behaviour is the shared one for every instantiation.
#[repr(C)]
pub struct BSSimpleArray<T> {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Heap buffer pointer (offset 4); null when the array owns no
    /// buffer.
    pub buffer: *mut T,
    /// Number of elements currently stored (offset 8).
    pub size: u32,
    /// Number of elements the buffer can hold (offset 12).
    pub capacity: u32,
    marker: PhantomData<T>,
}

impl<T> BSSimpleArray<T> {
    /// An empty array: no vtable word, no buffer, zero size and
    /// capacity.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            buffer: ptr::null_mut(),
            size: 0,
            capacity: 0,
            marker: PhantomData,
        }
    }

    /// The shared destructor body, with the same trace as the raw
    /// header form: vtable reset first and unconditionally; a non-null
    /// buffer is released through the memory manager, followed by the
    /// zero stores in the order buffer, capacity, size; a null buffer
    /// leaves every other field untouched.
    pub fn destroy_buffer(&mut self, own_vtable: usize, free: MemoryManagerFreeFn) {
        self.vtable = own_vtable;
        if !self.buffer.is_null() {
            free(self.buffer as *mut u8);
            self.buffer = ptr::null_mut();
            self.capacity = 0;
            self.size = 0;
        }
    }
}

/// The scalar deleting destructor shared by every instantiation: run
/// the destructor body, then, only when bit zero of `flags` is set,
/// release the object itself through the memory manager. Returns the
/// object pointer either way.
pub fn scalar_deleting_destructor(
    array: *mut BsSimpleArrayHeader,
    own_vtable: usize,
    flags: u32,
    free: MemoryManagerFreeFn,
) -> *mut BsSimpleArrayHeader {
    // The caller guarantees `array` points at a live header.
    unsafe {
        (*array).destroy_buffer(own_vtable, free);
    }
    if flags & 1 != 0 {
        free(array as *mut u8);
    }
    array
}

/// One registry entry: a single array owner whose destructor follows
/// the shared shape, keyed by its element type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BsSimpleArrayDestructorEntry {
    /// Readable name of the element type.
    pub element_type_name: &'static str,
    /// The element type identity exactly as recorded for the
    /// instantiation.
    pub element_type_identity: &'static str,
    /// Whether the plain destructor body exists for this owner.
    pub has_destructor_body: bool,
    /// Whether the scalar deleting destructor exists for this owner.
    pub has_scalar_deleting_destructor: bool,
}

const fn entry(
    element_type_name: &'static str,
    element_type_identity: &'static str,
    has_destructor_body: bool,
    has_scalar_deleting_destructor: bool,
) -> BsSimpleArrayDestructorEntry {
    BsSimpleArrayDestructorEntry {
        element_type_name,
        element_type_identity,
        has_destructor_body,
        has_scalar_deleting_destructor,
    }
}

/// Number of distinct array owners in this registry slice.
pub const BS_SIMPLE_ARRAY_DESTRUCTOR_OWNER_COUNT: usize = 45;

/// Number of destructor functions covered by this registry slice: the
/// plain bodies plus the scalar deleting destructors across all
/// owners.
pub const BS_SIMPLE_ARRAY_DESTRUCTOR_FUNCTION_COUNT: usize = 61;

/// Registry of the array owners in this slice, one entry per owner.
pub static BS_SIMPLE_ARRAY_DESTRUCTORS: [BsSimpleArrayDestructorEntry;
    BS_SIMPLE_ARRAY_DESTRUCTOR_OWNER_COUNT] = [
    entry("NavMeshObstacleEdge*", "PAUNavMeshObstacleEdge@@", true, false),
    entry("ObstacleTaskData*", "PAVObstacleTaskData@@", true, false),
    entry("TESObjectCELL*", "PAVTESObjectCELL@@", true, false),
    entry("NavMeshEdgeLocation", "UNavMeshEdgeLocation@@", true, false),
    entry(
        "PathBuilder::VirtualNodeSegment",
        "UVirtualNodeSegment@PathBuilder@@",
        true,
        true,
    ),
    entry("FastNavMeshTriHandle", "UFastNavMeshTriHandle@@", true, false),
    entry("PathingNode*", "PAVPathingNode@@", true, false),
    entry(
        "FastNavMeshEdgeLocationProxy",
        "UFastNavMeshEdgeLocationProxy@@",
        true,
        false,
    ),
    entry("NavmeshTriFan", "UNavmeshTriFan@@", true, false),
    entry("float", "M", true, false),
    entry("CrossedTriangle", "UCrossedTriangle@@", true, true),
    entry("NavMeshTriHandle", "UNavMeshTriHandle@@", true, false),
    entry("PathingLOSGridCell*", "PAVPathingLOSGridCell@@", true, false),
    entry("char", "D", false, true),
    entry("DecalVertex*", "PAUDecalVertex@@", true, false),
    entry("NavMeshVertex", "UNavMeshVertex@@", true, false),
    entry("EdgeExtraInfo", "UEdgeExtraInfo@@", true, false),
    entry(
        "NavMeshTriangleDoorPortal",
        "UNavMeshTriangleDoorPortal@@",
        true,
        false,
    ),
    entry(
        "NavMeshClosedDoorInfo",
        "UNavMeshClosedDoorInfo@@",
        true,
        false,
    ),
    entry("NavMeshStaticAvoidNode", "VNavMeshStaticAvoidNode@@", true, false),
    entry("int", "H", true, false),
    entry("NavMeshInfo*", "PAVNavMeshInfo@@", true, false),
    entry("bool", "_N", true, false),
    entry("PathingAvoidNode", "VPathingAvoidNode@@", true, false),
    entry("RayCastPathRequest*", "PAURayCastPathRequest@@", true, false),
    entry("RayCastPath*", "PAURayCastPath@@", true, true),
    entry(
        "PathSmoother::AvoidNode",
        "UAvoidNode@PathSmoother@@",
        true,
        true,
    ),
    entry(
        "AStarNode<ParentSpaceNode, TeleportLink>*",
        "PAV?$AStarNode@UParentSpaceNode@@UTeleportLink@@@@",
        true,
        false,
    ),
    entry("ParentSpaceNode", "UParentSpaceNode@@", true, true),
    entry("TeleportLink", "UTeleportLink@@", false, true),
    entry(
        "BGSDistantTreeBlock::TreeGroup*",
        "PAUTreeGroup@BGSDistantTreeBlock@@",
        true,
        false,
    ),
    entry("CombatTarget", "VCombatTarget@@", true, true),
    entry("CombatMember", "VCombatMember@@", true, true),
    entry("CombatSearchLocation", "VCombatSearchLocation@@", true, true),
    entry("CombatSearchDoor", "VCombatSearchDoor@@", true, true),
    entry("CombatGroupCluster*", "PAVCombatGroupCluster@@", true, true),
    entry("GroupMemberData", "VGroupMemberData@@", true, false),
    entry("CombatPlanNode*", "PAVCombatPlanNode@@", true, true),
    entry("CombatPlanLink*", "PAVCombatPlanLink@@", true, true),
    entry(
        "AStarNode<CombatPlanNode*, CombatPlanLink*>*",
        "PAV?$AStarNode@PAVCombatPlanNode@@PAVCombatPlanLink@@@@",
        true,
        false,
    ),
    entry("TESObjectWEAP*", "PAVTESObjectWEAP@@", true, true),
    entry(
        "UnreachableCoverLocation",
        "VUnreachableCoverLocation@@",
        true,
        true,
    ),
    entry("UnreachableLocation", "VUnreachableLocation@@", true, true),
    entry("WeaponData", "UWeaponData@@", true, false),
    entry("TESAmmo*", "PAVTESAmmo@@", true, true),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Every block handed to the recording memory-manager entry, in
    /// call order, together with the header state observed at the
    /// moment of the buffer release.
    static RELEASED_BLOCKS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static HEADER_AT_BUFFER_RELEASE: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
    static OBSERVED_HEADER: Mutex<usize> = Mutex::new(0);
    /// Serialises the behaviour tests, which share the recording
    /// entry above.
    static BEHAVIOUR_TEST_LOCK: Mutex<()> = Mutex::new(());

    fn recording_free(block: *mut u8) {
        RELEASED_BLOCKS.lock().unwrap().push(block as usize);
        let observed = *OBSERVED_HEADER.lock().unwrap();
        if observed != 0 && block as usize != observed {
            // A buffer release: the header must still hold its
            // pre-destructor size and capacity, because the zero
            // stores come after the release in the shared trace.
            let header = unsafe { &*(observed as *const BsSimpleArrayHeader) };
            HEADER_AT_BUFFER_RELEASE
                .lock()
                .unwrap()
                .push((header.size, header.capacity));
        }
    }

    fn reset_recording(observed: *mut BsSimpleArrayHeader) {
        RELEASED_BLOCKS.lock().unwrap().clear();
        HEADER_AT_BUFFER_RELEASE.lock().unwrap().clear();
        *OBSERVED_HEADER.lock().unwrap() = observed as usize;
    }

    fn released_blocks() -> Vec<usize> {
        RELEASED_BLOCKS.lock().unwrap().clone()
    }

    #[test]
    fn registry_matches_slice_census() {
        // One entry per owner, and the entries together cover exactly
        // the slice's destructor functions.
        assert_eq!(
            BS_SIMPLE_ARRAY_DESTRUCTORS.len(),
            BS_SIMPLE_ARRAY_DESTRUCTOR_OWNER_COUNT
        );
        let function_count: usize = BS_SIMPLE_ARRAY_DESTRUCTORS
            .iter()
            .map(|entry| {
                entry.has_destructor_body as usize
                    + entry.has_scalar_deleting_destructor as usize
            })
            .sum();
        assert_eq!(
            function_count,
            BS_SIMPLE_ARRAY_DESTRUCTOR_FUNCTION_COUNT
        );
        // Element type identities are unique per owner.
        for (index, entry) in BS_SIMPLE_ARRAY_DESTRUCTORS.iter().enumerate() {
            assert!(BS_SIMPLE_ARRAY_DESTRUCTORS[..index]
                .iter()
                .all(|earlier| earlier.element_type_identity
                    != entry.element_type_identity));
            assert!(entry.has_destructor_body
                || entry.has_scalar_deleting_destructor);
        }
    }

    #[test]
    fn destroy_buffer_releases_buffer_then_zeroes_in_order() {
        let _serial = BEHAVIOUR_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut buffer_word = 0_u32;
        let mut header = BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 7,
            capacity: 16,
        };
        let buffer = header.buffer;
        reset_recording(&mut header as *mut BsSimpleArrayHeader);
        header.destroy_buffer(0xAAAA, recording_free);
        // The vtable word is restored and the buffer was released
        // exactly once, before any zero store: at release time the
        // header still showed the original size and capacity.
        assert_eq!(header.vtable, 0xAAAA);
        assert_eq!(released_blocks(), vec![buffer as usize]);
        assert_eq!(
            HEADER_AT_BUFFER_RELEASE.lock().unwrap().clone(),
            vec![(7, 16)]
        );
        // Final state: buffer, capacity and size are all cleared.
        assert!(header.buffer.is_null());
        assert_eq!(header.capacity, 0);
        assert_eq!(header.size, 0);
        reset_recording(ptr::null_mut());
    }

    #[test]
    fn destroy_buffer_with_null_buffer_writes_nothing_beyond_vtable() {
        let _serial = BEHAVIOUR_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut header = BsSimpleArrayHeader {
            vtable: 0,
            buffer: ptr::null_mut(),
            size: 5,
            capacity: 9,
        };
        reset_recording(&mut header as *mut BsSimpleArrayHeader);
        header.destroy_buffer(0xBBBB, recording_free);
        // No release happens, and size and capacity keep their values:
        // the null path writes nothing beyond the vtable reset.
        assert_eq!(header.vtable, 0xBBBB);
        assert!(released_blocks().is_empty());
        assert_eq!(header.size, 5);
        assert_eq!(header.capacity, 9);
        assert!(header.buffer.is_null());
        reset_recording(ptr::null_mut());
    }

    #[test]
    fn scalar_deleting_destructor_flag_controls_self_release() {
        let _serial = BEHAVIOUR_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        // Flag bit set: buffer release first, then the object itself.
        let mut buffer_word = 0_u32;
        let mut boxed = Box::new(BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 3,
            capacity: 4,
        });
        let array = &mut *boxed as *mut BsSimpleArrayHeader;
        let buffer = boxed.buffer;
        reset_recording(array);
        let returned = scalar_deleting_destructor(array, 0xCCCC, 1, recording_free);
        assert_eq!(returned, array);
        assert_eq!(released_blocks(), vec![buffer as usize, array as usize]);
        // The deleting destructor already released the object block
        // through the manager entry; forget the box so the test
        // allocator does not release it a second time.
        let _ = Box::into_raw(boxed);
        reset_recording(ptr::null_mut());

        // Flag bit clear: only the buffer is released, the object is
        // not, and the return value is still the object pointer.
        let mut buffer_word = 0_u32;
        let mut header = BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 2,
            capacity: 8,
        };
        let array = &mut header as *mut BsSimpleArrayHeader;
        let buffer = header.buffer;
        reset_recording(array);
        let returned = scalar_deleting_destructor(array, 0xDDDD, 0, recording_free);
        assert_eq!(returned, array);
        assert_eq!(released_blocks(), vec![buffer as usize]);
        assert_eq!(header.vtable, 0xDDDD);
        assert!(header.buffer.is_null());
        assert_eq!(header.capacity, 0);
        assert_eq!(header.size, 0);
        reset_recording(ptr::null_mut());
    }
}
