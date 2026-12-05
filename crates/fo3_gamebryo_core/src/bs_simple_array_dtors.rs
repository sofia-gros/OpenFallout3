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
pub const BS_SIMPLE_ARRAY_DESTRUCTOR_OWNER_COUNT: usize = 73;

/// Number of destructor functions covered by this registry slice: the
/// plain bodies plus the scalar deleting destructors across all
/// owners.
pub const BS_SIMPLE_ARRAY_DESTRUCTOR_FUNCTION_COUNT: usize = 98;

/// Number of distinct array owners added by the second registry
/// slice.
pub const BS_SIMPLE_ARRAY_DESTRUCTOR_SLICE2_OWNER_COUNT: usize = 28;

/// Number of destructor functions covered by the second registry
/// slice.
pub const BS_SIMPLE_ARRAY_DESTRUCTOR_SLICE2_FUNCTION_COUNT: usize = 37;

/// Index of the first entry of the second registry slice within
/// `BS_SIMPLE_ARRAY_DESTRUCTORS`.
pub const BS_SIMPLE_ARRAY_DESTRUCTOR_SLICE2_START: usize = 45;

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
    entry("TESBoundObject*", "PAVTESBoundObject@@", true, false),
    entry(
        "HUDMainMenu::SubtitleData*",
        "PAUSubtitleData@HUDMainMenu@@",
        true,
        false,
    ),
    entry("TESLoadScreen*", "PAVTESLoadScreen@@", true, false),
    entry(
        "MessageMenu::MessageMenuEntry*",
        "PAUMessageMenuEntry@MessageMenu@@",
        false,
        true,
    ),
    entry("StartMenu::Option*", "PAVOption@StartMenu@@", false, true),
    entry(
        "StartMenu::UserOption*",
        "PAVUserOption@StartMenu@@",
        false,
        true,
    ),
    entry("Actor*", "PAVActor@@", true, false),
    entry("TESIdleForm*", "PAVTESIdleForm@@", true, true),
    entry("ItemChange*", "PAVItemChange@@", true, true),
    entry("BGSBodyPart*", "PAVBGSBodyPart@@", true, true),
    entry(
        "DetailedActorPathHandler::ActorAvoidanceData",
        "UActorAvoidanceData@DetailedActorPathHandler@@",
        true,
        true,
    ),
    entry("SandBoxChoiceListItem", "VSandBoxChoiceListItem@@", true, false),
    entry("const char*", "PBD", true, true),
    entry("short", "F", false, true),
    entry(
        "LookIK_DATA::LookIK_Head_DATA",
        "ULookIK_Head_DATA@LookIK_DATA@@",
        false,
        true,
    ),
    entry("BGSHeadPart*", "PAVBGSHeadPart@@", true, false),
    entry(
        "SPECIALBookMenu::SpecialBookTextItem*",
        "PAVSpecialBookTextItem@SPECIALBookMenu@@",
        true,
        false,
    ),
    entry(
        "SPECIALBookMenu::SpecialBookButton*",
        "PAVSpecialBookButton@SPECIALBookMenu@@",
        true,
        false,
    ),
    entry("char*", "PAD", true, true),
    entry("ReconstructFormData", "UReconstructFormData@@", true, false),
    entry("OffsetData", "UOffsetData@@", true, false),
    entry("BGSLoadFormBuffer*", "PAVBGSLoadFormBuffer@@", true, false),
    entry("CoverReservation", "VCoverReservation@@", true, true),
    entry("NiFrustumPlanes", "VNiFrustumPlanes@@", true, false),
    entry("BSHash*", "PAVBSHash@@", false, true),
    entry("ButtonIcon", "UButtonIcon@@", true, true),
    entry(
        "DebugText::sPrintData*",
        "PAUsPrintData@DebugText@@",
        true,
        true,
    ),
    entry(
        "bhkRagdollController::BoneTransf",
        "UBoneTransf@bhkRagdollController@@",
        true,
        false,
    ),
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
    #[test]
    fn slice2_registry_matches_census() {
        // The second slice adds exactly its own owners and functions
        // on top of the first slice, with no identity repeated
        // anywhere in the combined registry.
        let slice2 = &BS_SIMPLE_ARRAY_DESTRUCTORS
            [BS_SIMPLE_ARRAY_DESTRUCTOR_SLICE2_START..];
        assert_eq!(
            slice2.len(),
            BS_SIMPLE_ARRAY_DESTRUCTOR_SLICE2_OWNER_COUNT
        );
        let function_count: usize = slice2
            .iter()
            .map(|entry| {
                entry.has_destructor_body as usize
                    + entry.has_scalar_deleting_destructor as usize
            })
            .sum();
        assert_eq!(
            function_count,
            BS_SIMPLE_ARRAY_DESTRUCTOR_SLICE2_FUNCTION_COUNT
        );
        // The slice's element type identities, exactly as recorded
        // for each instantiation in the measured census.
        const EXPECTED_IDENTITIES: [&str; 28] = [
            "PAVTESBoundObject@@",
            "PAUSubtitleData@HUDMainMenu@@",
            "PAVTESLoadScreen@@",
            "PAUMessageMenuEntry@MessageMenu@@",
            "PAVOption@StartMenu@@",
            "PAVUserOption@StartMenu@@",
            "PAVActor@@",
            "PAVTESIdleForm@@",
            "PAVItemChange@@",
            "PAVBGSBodyPart@@",
            "UActorAvoidanceData@DetailedActorPathHandler@@",
            "VSandBoxChoiceListItem@@",
            "PBD",
            "F",
            "ULookIK_Head_DATA@LookIK_DATA@@",
            "PAVBGSHeadPart@@",
            "PAVSpecialBookTextItem@SPECIALBookMenu@@",
            "PAVSpecialBookButton@SPECIALBookMenu@@",
            "PAD",
            "UReconstructFormData@@",
            "UOffsetData@@",
            "PAVBGSLoadFormBuffer@@",
            "VCoverReservation@@",
            "VNiFrustumPlanes@@",
            "PAVBSHash@@",
            "UButtonIcon@@",
            "PAUsPrintData@DebugText@@",
            "UBoneTransf@bhkRagdollController@@",
        ];
        for (entry, expected) in
            slice2.iter().zip(EXPECTED_IDENTITIES.iter())
        {
            assert_eq!(entry.element_type_identity, *expected);
            assert!(entry.has_destructor_body
                || entry.has_scalar_deleting_destructor);
        }
        // No slice-two identity duplicates an earlier entry.
        let earlier = &BS_SIMPLE_ARRAY_DESTRUCTORS
            [..BS_SIMPLE_ARRAY_DESTRUCTOR_SLICE2_START];
        for entry in slice2 {
            assert!(earlier
                .iter()
                .all(|prior| prior.element_type_identity
                    != entry.element_type_identity));
        }
    }

    #[test]
    fn slice2_destroy_buffer_releases_buffer_then_zeroes_in_order() {
        let _serial = BEHAVIOUR_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut buffer_word = 0_u32;
        let mut header = BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 11,
            capacity: 24,
        };
        let buffer = header.buffer;
        reset_recording(&mut header as *mut BsSimpleArrayHeader);
        header.destroy_buffer(0x1111, recording_free);
        assert_eq!(header.vtable, 0x1111);
        assert_eq!(released_blocks(), vec![buffer as usize]);
        assert_eq!(
            HEADER_AT_BUFFER_RELEASE.lock().unwrap().clone(),
            vec![(11, 24)]
        );
        assert!(header.buffer.is_null());
        assert_eq!(header.capacity, 0);
        assert_eq!(header.size, 0);
        reset_recording(ptr::null_mut());
    }

    #[test]
    fn slice2_destroy_buffer_with_null_buffer_writes_nothing_beyond_vtable() {
        let _serial = BEHAVIOUR_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut header = BsSimpleArrayHeader {
            vtable: 0,
            buffer: ptr::null_mut(),
            size: 6,
            capacity: 13,
        };
        reset_recording(&mut header as *mut BsSimpleArrayHeader);
        header.destroy_buffer(0x2222, recording_free);
        assert_eq!(header.vtable, 0x2222);
        assert!(released_blocks().is_empty());
        assert_eq!(header.size, 6);
        assert_eq!(header.capacity, 13);
        assert!(header.buffer.is_null());
        reset_recording(ptr::null_mut());
    }

    #[test]
    fn slice2_scalar_deleting_destructor_flag_controls_self_release() {
        let _serial = BEHAVIOUR_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        // Flag bit set: buffer release first, then the object itself.
        let mut buffer_word = 0_u32;
        let mut boxed = Box::new(BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 9,
            capacity: 10,
        });
        let array = &mut *boxed as *mut BsSimpleArrayHeader;
        let buffer = boxed.buffer;
        reset_recording(array);
        let returned = scalar_deleting_destructor(array, 0x3333, 1, recording_free);
        assert_eq!(returned, array);
        assert_eq!(released_blocks(), vec![buffer as usize, array as usize]);
        let _ = Box::into_raw(boxed);
        reset_recording(ptr::null_mut());

        // Flag bit clear: only the buffer is released.
        let mut buffer_word = 0_u32;
        let mut header = BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 4,
            capacity: 12,
        };
        let array = &mut header as *mut BsSimpleArrayHeader;
        let buffer = header.buffer;
        reset_recording(array);
        let returned = scalar_deleting_destructor(array, 0x4444, 0, recording_free);
        assert_eq!(returned, array);
        assert_eq!(released_blocks(), vec![buffer as usize]);
        assert_eq!(header.vtable, 0x4444);
        assert!(header.buffer.is_null());
        assert_eq!(header.capacity, 0);
        assert_eq!(header.size, 0);
        reset_recording(ptr::null_mut());
    }
}

/// Teardown for an object that carries two simple-array headers: a
/// member array header at byte offset 0x10 from the object base,
/// destroyed first, and the object's own base array header at offset
/// 0, destroyed second. Each header follows the shared destructor
/// body with its own table word: the table word is restored
/// unconditionally, and a non-null buffer is released and then
/// cleared in the order buffer, capacity, size. The member header
/// is fully destroyed before the base header's table word is
/// restored.
pub fn destroy_member_then_base_simple_array(
    member: &mut BsSimpleArrayHeader,
    member_vtable: usize,
    base: &mut BsSimpleArrayHeader,
    base_vtable: usize,
    free: MemoryManagerFreeFn,
) {
    member.destroy_buffer(member_vtable, free);
    base.destroy_buffer(base_vtable, free);
}

/// Element-destroying simple-array teardown. The table word is
/// restored first, unconditionally. When the buffer is non-null,
/// every stored element is destroyed in forward order (first element
/// first), the buffer is then released through the memory manager,
/// and the header fields are cleared in the order buffer, capacity,
/// size. On the null-buffer path nothing beyond the table word is
/// written.
pub fn destroy_simple_array_with_element_destructor<T>(
    array: &mut BSSimpleArray<T>,
    own_vtable: usize,
    destroy_element: fn(&mut T),
    free: MemoryManagerFreeFn,
) {
    array.vtable = own_vtable;
    if !array.buffer.is_null() {
        let count = array.size as usize;
        for index in 0..count {
            // The caller guarantees the buffer holds `size` live
            // elements in a contiguous block.
            unsafe {
                destroy_element(&mut *array.buffer.add(index));
            }
        }
        free(array.buffer as *mut u8);
        array.buffer = ptr::null_mut();
        array.capacity = 0;
        array.size = 0;
    }
}

#[cfg(test)]
mod fam4_1b_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Blocks handed to the recording memory-manager entry, in call
    /// order.
    static RELEASED_BLOCKS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entry.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn recording_free(block: *mut u8) {
        RELEASED_BLOCKS.lock().unwrap().push(block as usize);
    }

    fn released_blocks() -> Vec<usize> {
        RELEASED_BLOCKS.lock().unwrap().clone()
    }

    #[test]
    fn member_then_base_headers_destroy_in_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        RELEASED_BLOCKS.lock().unwrap().clear();
        let mut base_word = 0_u32;
        let mut member_word = 0_u32;
        let mut base = BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut base_word as *mut u32 as *mut u8,
            size: 3,
            capacity: 9,
        };
        let mut member = BsSimpleArrayHeader {
            vtable: 0,
            buffer: &mut member_word as *mut u32 as *mut u8,
            size: 5,
            capacity: 12,
        };
        let base_buffer = base.buffer;
        let member_buffer = member.buffer;
        destroy_member_then_base_simple_array(
            &mut member,
            0xBBBB,
            &mut base,
            0xAAAA,
            recording_free,
        );
        // The member buffer is released before the base buffer.
        assert_eq!(
            released_blocks(),
            vec![member_buffer as usize, base_buffer as usize]
        );
        assert_eq!(member.vtable, 0xBBBB);
        assert!(member.buffer.is_null());
        assert_eq!(member.capacity, 0);
        assert_eq!(member.size, 0);
        assert_eq!(base.vtable, 0xAAAA);
        assert!(base.buffer.is_null());
        assert_eq!(base.capacity, 0);
        assert_eq!(base.size, 0);
    }

    #[test]
    fn member_then_base_with_null_buffers_resets_tables_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        RELEASED_BLOCKS.lock().unwrap().clear();
        let mut base = BsSimpleArrayHeader {
            vtable: 0,
            buffer: ptr::null_mut(),
            size: 4,
            capacity: 6,
        };
        let mut member = BsSimpleArrayHeader {
            vtable: 0,
            buffer: ptr::null_mut(),
            size: 7,
            capacity: 8,
        };
        destroy_member_then_base_simple_array(
            &mut member,
            0xBBBB,
            &mut base,
            0xAAAA,
            recording_free,
        );
        // No release happens; sizes and capacities keep their values.
        assert!(released_blocks().is_empty());
        assert_eq!(member.vtable, 0xBBBB);
        assert_eq!(member.size, 7);
        assert_eq!(member.capacity, 8);
        assert_eq!(base.vtable, 0xAAAA);
        assert_eq!(base.size, 4);
        assert_eq!(base.capacity, 6);
    }

    /// Test element carrying the order index the destructor records.
    #[repr(C)]
    struct RecordedElement {
        index: u32,
        _pad: [u8; 0x30],
    }

    static DESTROYED_ELEMENTS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static ELEMENT_EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

    fn recording_destroy_element(element: &mut RecordedElement) {
        DESTROYED_ELEMENTS.lock().unwrap().push(element.index);
        ELEMENT_EVENTS.lock().unwrap().push("element");
    }

    fn recording_free_after_elements(block: *mut u8) {
        ELEMENT_EVENTS.lock().unwrap().push("free");
        recording_free(block);
    }

    #[test]
    fn element_destroying_teardown_destroys_forward_then_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        RELEASED_BLOCKS.lock().unwrap().clear();
        DESTROYED_ELEMENTS.lock().unwrap().clear();
        ELEMENT_EVENTS.lock().unwrap().clear();
        // The canon element type is 0x34 bytes; the test element
        // matches that size so the walk covers the same strides.
        assert_eq!(std::mem::size_of::<RecordedElement>(), 0x34);
        let mut elements: Vec<RecordedElement> = (0..3)
            .map(|index| RecordedElement { index, _pad: [0; 0x30] })
            .collect();
        let buffer = elements.as_mut_ptr();
        let mut array = BSSimpleArray::<RecordedElement>::new();
        array.buffer = buffer;
        array.size = 3;
        array.capacity = 16;
        destroy_simple_array_with_element_destructor(
            &mut array,
            0xCCCC,
            recording_destroy_element,
            recording_free_after_elements,
        );
        // Elements are destroyed in forward order, and the buffer
        // release happens only after every element destruction.
        assert_eq!(*DESTROYED_ELEMENTS.lock().unwrap(), vec![0, 1, 2]);
        assert_eq!(
            *ELEMENT_EVENTS.lock().unwrap(),
            vec!["element", "element", "element", "free"]
        );
        assert_eq!(released_blocks(), vec![buffer as usize]);
        assert_eq!(array.vtable, 0xCCCC);
        assert!(array.buffer.is_null());
        assert_eq!(array.capacity, 0);
        assert_eq!(array.size, 0);
        // Keep the backing store alive until after the assertions.
        drop(elements);
    }

    #[test]
    fn element_destroying_teardown_with_null_buffer_writes_table_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        RELEASED_BLOCKS.lock().unwrap().clear();
        DESTROYED_ELEMENTS.lock().unwrap().clear();
        let mut array = BSSimpleArray::<RecordedElement>::new();
        array.size = 5;
        array.capacity = 9;
        destroy_simple_array_with_element_destructor(
            &mut array,
            0xDDDD,
            recording_destroy_element,
            recording_free,
        );
        assert!(DESTROYED_ELEMENTS.lock().unwrap().is_empty());
        assert!(released_blocks().is_empty());
        assert_eq!(array.vtable, 0xDDDD);
        assert_eq!(array.size, 5);
        assert_eq!(array.capacity, 9);
    }
}

/// Signature of the release entry stored in a simple-array table's
/// third word (byte offset 8 of the table). Unlike the memory
/// manager entry, which receives only the block, a table release
/// entry receives the header itself together with the buffer being
/// released.
pub type TableReleaseEntryFn = fn(*mut BsSimpleArrayHeader, *mut u8);

/// Signature of the item-release pass some array owners run over
/// their stored elements before the buffer itself is released. The
/// pass receives the header, its buffer and the stored element
/// count.
pub type ItemReleasePassFn = fn(*mut BsSimpleArrayHeader, *mut u8, u32);

/// Reads the release entry from a table word: the entry lives in
/// the table's third word, at byte offset 8. The caller guarantees
/// the table word points at a live table whose third word holds an
/// entry of this shape.
fn release_entry_from_table(table_word: usize) -> TableReleaseEntryFn {
    // The table word addresses the table's first word; the release
    // entry is the word at byte offset 8 within the table.
    unsafe {
        let slot = (table_word as *const u8).add(8) as *const usize;
        std::mem::transmute::<usize, TableReleaseEntryFn>(*slot)
    }
}

/// Simple-array teardown with an item-release pass. The object is
/// the array header itself. The table word is restored first,
/// unconditionally. When the buffer is non-null, the item-release
/// pass runs over the stored elements first, and only then is the
/// buffer released through the entry read from the NEW table word's
/// third word; the header fields are cleared afterwards in the
/// order buffer, capacity, size. On the null-buffer path nothing
/// beyond the table word is written: no pass runs, no entry is
/// called and the size and capacity keep their values.
pub fn destroy_simple_array_with_item_release_pass(
    array: &mut BsSimpleArrayHeader,
    own_vtable: usize,
    release_items: ItemReleasePassFn,
) {
    array.vtable = own_vtable;
    if !array.buffer.is_null() {
        release_items(
            array as *mut BsSimpleArrayHeader,
            array.buffer,
            array.size,
        );
        // The buffer pointer is read again after the pass, matching
        // the original trace, and the release entry comes from the
        // table word stored above, not from the previous table.
        let buffer = array.buffer;
        let release = release_entry_from_table(array.vtable);
        release(array as *mut BsSimpleArrayHeader, buffer);
        array.buffer = ptr::null_mut();
        array.capacity = 0;
        array.size = 0;
    }
}

/// State of an object carrying two embedded simple-array headers,
/// at byte offsets 0x18 and 0x28, with no table word of its own:
/// the bytes before the first header belong to other members the
/// destructor does not touch. Both headers share one table word.
#[repr(C)]
pub struct TwoArrayObjectState {
    /// Bytes before the first embedded header (offsets 0..0x18);
    /// the destructor never touches them.
    pub reserved_0x00: [u8; 0x18],
    /// Embedded array header at offset 0x18.
    pub header_0x18: BsSimpleArrayHeader,
    /// Embedded array header at offset 0x28.
    pub header_0x28: BsSimpleArrayHeader,
}

impl TwoArrayObjectState {
    /// An empty object: no reserved bytes set, both headers empty.
    pub const fn new() -> Self {
        Self {
            reserved_0x00: [0; 0x18],
            header_0x18: BsSimpleArrayHeader::new(),
            header_0x28: BsSimpleArrayHeader::new(),
        }
    }
}

/// Teardown for the two-array object: the header at offset 0x28 is
/// destroyed first and the header at offset 0x18 second, each with
/// the shared destructor body and the same table word. There is no
/// table word of the object's own to restore.
pub fn destroy_two_array_object(
    state: &mut TwoArrayObjectState,
    array_vtable: usize,
    free: MemoryManagerFreeFn,
) {
    state.header_0x28.destroy_buffer(array_vtable, free);
    state.header_0x18.destroy_buffer(array_vtable, free);
}

/// State of a compound frustum object: a leading word the
/// destructor never touches, followed by two embedded simple-array
/// headers, the first at byte offset 0x04 and the second at byte
/// offset 0x14, each with its own table word.
#[repr(C)]
pub struct CompoundFrustumState {
    /// Leading word (offset 0); the destructor never touches it.
    pub field_0x00: u32,
    /// First embedded array header (offset 0x04).
    pub header_a: BsSimpleArrayHeader,
    /// Second embedded array header (offset 0x14).
    pub header_b: BsSimpleArrayHeader,
}

impl CompoundFrustumState {
    /// An empty object: leading word zero, both headers empty.
    pub const fn new() -> Self {
        Self {
            field_0x00: 0,
            header_a: BsSimpleArrayHeader::new(),
            header_b: BsSimpleArrayHeader::new(),
        }
    }
}

/// Releases one embedded header's buffer through the entry read
/// from the header's CURRENT table word, then clears the header
/// fields in the order buffer, capacity, size. A null buffer writes
/// nothing at all.
fn release_header_buffer_through_table(header: &mut BsSimpleArrayHeader) {
    if !header.buffer.is_null() {
        let buffer = header.buffer;
        let release = release_entry_from_table(header.vtable);
        release(header as *mut BsSimpleArrayHeader, buffer);
        header.buffer = ptr::null_mut();
        header.capacity = 0;
        header.size = 0;
    }
}

/// Teardown for the compound frustum object. The two headers are
/// NOT destroyed one after the other; the steps interleave exactly:
/// first the first header's buffer is released through its current
/// table entry and its fields are cleared, then the second
/// header's buffer is released the same way, then the second
/// header's table word is restored (its conditional re-release is
/// a no-op, the buffer already being cleared), and only then is
/// the first header's table word restored, again with a no-op
/// conditional re-release. The leading word is never touched.
pub fn destroy_compound_frustum(
    state: &mut CompoundFrustumState,
    header_a_vtable: usize,
    header_b_vtable: usize,
) {
    release_header_buffer_through_table(&mut state.header_a);
    release_header_buffer_through_table(&mut state.header_b);
    state.header_b.vtable = header_b_vtable;
    release_header_buffer_through_table(&mut state.header_b);
    state.header_a.vtable = header_a_vtable;
    release_header_buffer_through_table(&mut state.header_a);
}

#[cfg(test)]
mod fam4_m4a_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    /// Arguments observed by the recording item-release pass:
    /// (header, buffer, count).
    static PASS_ARGS: Mutex<Vec<(usize, usize, u32)>> = Mutex::new(Vec::new());
    /// Arguments observed by the recording table release entries:
    /// (header, buffer).
    static ENTRY_ARGS: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
    /// Header (size, capacity) snapshots taken inside the recording
    /// entries, proving the zero stores happen after the release.
    static ENTRY_SNAPSHOTS: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
    /// Blocks handed to the recording memory-manager entry, in call
    /// order.
    static RELEASED_BLOCKS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        PASS_ARGS.lock().unwrap().clear();
        ENTRY_ARGS.lock().unwrap().clear();
        ENTRY_SNAPSHOTS.lock().unwrap().clear();
        RELEASED_BLOCKS.lock().unwrap().clear();
    }

    fn events() -> Vec<&'static str> {
        EVENTS.lock().unwrap().clone()
    }

    fn recording_free(block: *mut u8) {
        RELEASED_BLOCKS.lock().unwrap().push(block as usize);
    }

    fn recording_release_items(header: *mut BsSimpleArrayHeader, buffer: *mut u8, count: u32) {
        EVENTS.lock().unwrap().push("release_items");
        PASS_ARGS
            .lock()
            .unwrap()
            .push((header as usize, buffer as usize, count));
    }

    fn snapshot(header: *mut BsSimpleArrayHeader) -> (u32, u32) {
        // The recording entries only observe the header; they never
        // mutate it.
        let header = unsafe { &*header };
        (header.size, header.capacity)
    }

    fn recording_entry_new(header: *mut BsSimpleArrayHeader, buffer: *mut u8) {
        EVENTS.lock().unwrap().push("release_new_table");
        ENTRY_ARGS
            .lock()
            .unwrap()
            .push((header as usize, buffer as usize));
        ENTRY_SNAPSHOTS.lock().unwrap().push(snapshot(header));
    }

    fn recording_entry_old(header: *mut BsSimpleArrayHeader, _buffer: *mut u8) {
        EVENTS.lock().unwrap().push("release_old_table");
        ENTRY_ARGS
            .lock()
            .unwrap()
            .push((header as usize, _buffer as usize));
    }

    fn recording_entry_a(header: *mut BsSimpleArrayHeader, buffer: *mut u8) {
        EVENTS.lock().unwrap().push("release_a");
        ENTRY_ARGS
            .lock()
            .unwrap()
            .push((header as usize, buffer as usize));
        ENTRY_SNAPSHOTS.lock().unwrap().push(snapshot(header));
    }

    fn recording_entry_b(header: *mut BsSimpleArrayHeader, buffer: *mut u8) {
        EVENTS.lock().unwrap().push("release_b");
        ENTRY_ARGS
            .lock()
            .unwrap()
            .push((header as usize, buffer as usize));
        ENTRY_SNAPSHOTS.lock().unwrap().push(snapshot(header));
    }

    fn recording_entry_a_new(header: *mut BsSimpleArrayHeader, _buffer: *mut u8) {
        EVENTS.lock().unwrap().push("release_a_new_table");
    }

    fn recording_entry_b_new(header: *mut BsSimpleArrayHeader, _buffer: *mut u8) {
        EVENTS.lock().unwrap().push("release_b_new_table");
    }

    /// Builds a two-word table whose release entry (the word at
    /// byte offset 8) is `entry`.
    fn table_with_entry(entry: TableReleaseEntryFn) -> [usize; 2] {
        [0, entry as usize]
    }

    #[test]
    fn item_release_pass_runs_before_new_table_release() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let old_table = table_with_entry(recording_entry_old);
        let new_table = table_with_entry(recording_entry_new);
        let mut buffer_word = 0_u32;
        let mut header = BsSimpleArrayHeader {
            vtable: old_table.as_ptr() as usize,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 3,
            capacity: 7,
        };
        let header_addr = &mut header as *mut BsSimpleArrayHeader as usize;
        let buffer = header.buffer;
        destroy_simple_array_with_item_release_pass(
            &mut header,
            new_table.as_ptr() as usize,
            recording_release_items,
        );
        // The pass runs first, with the header, the buffer and the
        // stored count; the release that follows is the NEW table's
        // entry (the old table's entry never runs), called with the
        // header and the buffer while size and capacity still hold
        // their original values.
        assert_eq!(events(), vec!["release_items", "release_new_table"]);
        assert_eq!(
            PASS_ARGS.lock().unwrap().clone(),
            vec![(header_addr, buffer as usize, 3)]
        );
        assert_eq!(
            ENTRY_ARGS.lock().unwrap().clone(),
            vec![(header_addr, buffer as usize)]
        );
        assert_eq!(ENTRY_SNAPSHOTS.lock().unwrap().clone(), vec![(3, 7)]);
        // Final state: table restored, then buffer, capacity and
        // size cleared.
        assert_eq!(header.vtable, new_table.as_ptr() as usize);
        assert!(header.buffer.is_null());
        assert_eq!(header.capacity, 0);
        assert_eq!(header.size, 0);
    }

    #[test]
    fn item_release_pass_with_empty_buffer_still_releases_through_table() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let old_table = table_with_entry(recording_entry_old);
        let new_table = table_with_entry(recording_entry_new);
        let mut buffer_word = 0_u32;
        let mut header = BsSimpleArrayHeader {
            vtable: old_table.as_ptr() as usize,
            buffer: &mut buffer_word as *mut u32 as *mut u8,
            size: 0,
            capacity: 4,
        };
        let header_addr = &mut header as *mut BsSimpleArrayHeader as usize;
        let buffer = header.buffer;
        destroy_simple_array_with_item_release_pass(
            &mut header,
            new_table.as_ptr() as usize,
            recording_release_items,
        );
        // The branch is on the buffer pointer alone: a live buffer
        // with a zero count still runs the pass (with count zero)
        // and the table release.
        assert_eq!(events(), vec!["release_items", "release_new_table"]);
        assert_eq!(
            PASS_ARGS.lock().unwrap().clone(),
            vec![(header_addr, buffer as usize, 0)]
        );
        assert_eq!(header.vtable, new_table.as_ptr() as usize);
        assert!(header.buffer.is_null());
        assert_eq!(header.capacity, 0);
        assert_eq!(header.size, 0);
    }

    #[test]
    fn item_release_pass_with_null_buffer_writes_table_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let old_table = table_with_entry(recording_entry_old);
        let new_table = table_with_entry(recording_entry_new);
        let mut header = BsSimpleArrayHeader {
            vtable: old_table.as_ptr() as usize,
            buffer: ptr::null_mut(),
            size: 5,
            capacity: 9,
        };
        destroy_simple_array_with_item_release_pass(
            &mut header,
            new_table.as_ptr() as usize,
            recording_release_items,
        );
        // No pass and no release run, and the zero stores do not
        // happen either: size and capacity keep their values.
        assert!(events().is_empty());
        assert_eq!(header.vtable, new_table.as_ptr() as usize);
        assert!(header.buffer.is_null());
        assert_eq!(header.size, 5);
        assert_eq!(header.capacity, 9);
    }

    #[test]
    fn two_array_object_destroys_second_header_first() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut word_0x18 = 0_u32;
        let mut word_0x28 = 0_u32;
        let mut state = TwoArrayObjectState::new();
        state.header_0x18.buffer = &mut word_0x18 as *mut u32 as *mut u8;
        state.header_0x18.size = 2;
        state.header_0x18.capacity = 6;
        state.header_0x28.buffer = &mut word_0x28 as *mut u32 as *mut u8;
        state.header_0x28.size = 4;
        state.header_0x28.capacity = 11;
        let buffer_0x18 = state.header_0x18.buffer;
        let buffer_0x28 = state.header_0x28.buffer;
        destroy_two_array_object(&mut state, 0xAAAA, recording_free);
        // The 0x28 header's buffer is released before the 0x18
        // header's; both headers end with the shared table word and
        // cleared fields.
        assert_eq!(
            RELEASED_BLOCKS.lock().unwrap().clone(),
            vec![buffer_0x28 as usize, buffer_0x18 as usize]
        );
        assert_eq!(state.header_0x28.vtable, 0xAAAA);
        assert!(state.header_0x28.buffer.is_null());
        assert_eq!(state.header_0x28.capacity, 0);
        assert_eq!(state.header_0x28.size, 0);
        assert_eq!(state.header_0x18.vtable, 0xAAAA);
        assert!(state.header_0x18.buffer.is_null());
        assert_eq!(state.header_0x18.capacity, 0);
        assert_eq!(state.header_0x18.size, 0);
    }

    #[test]
    fn two_array_object_with_null_second_header_buffer() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut word_0x18 = 0_u32;
        let mut state = TwoArrayObjectState::new();
        state.header_0x18.buffer = &mut word_0x18 as *mut u32 as *mut u8;
        state.header_0x18.size = 1;
        state.header_0x18.capacity = 3;
        state.header_0x28.size = 8;
        state.header_0x28.capacity = 13;
        let buffer_0x18 = state.header_0x18.buffer;
        destroy_two_array_object(&mut state, 0xBBBB, recording_free);
        // Only the live buffer is released. The null-buffer header
        // still gets its table word restored, and its size and
        // capacity keep their values.
        assert_eq!(
            RELEASED_BLOCKS.lock().unwrap().clone(),
            vec![buffer_0x18 as usize]
        );
        assert_eq!(state.header_0x28.vtable, 0xBBBB);
        assert_eq!(state.header_0x28.size, 8);
        assert_eq!(state.header_0x28.capacity, 13);
        assert_eq!(state.header_0x18.vtable, 0xBBBB);
        assert!(state.header_0x18.buffer.is_null());
        assert_eq!(state.header_0x18.capacity, 0);
        assert_eq!(state.header_0x18.size, 0);
    }

    #[test]
    fn two_array_object_with_both_buffers_null_resets_tables_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = TwoArrayObjectState::new();
        state.header_0x18.size = 6;
        state.header_0x18.capacity = 10;
        state.header_0x28.size = 7;
        state.header_0x28.capacity = 12;
        destroy_two_array_object(&mut state, 0xCCCC, recording_free);
        assert!(RELEASED_BLOCKS.lock().unwrap().is_empty());
        assert_eq!(state.header_0x28.vtable, 0xCCCC);
        assert_eq!(state.header_0x28.size, 7);
        assert_eq!(state.header_0x28.capacity, 12);
        assert_eq!(state.header_0x18.vtable, 0xCCCC);
        assert_eq!(state.header_0x18.size, 6);
        assert_eq!(state.header_0x18.capacity, 10);
    }

    #[test]
    fn compound_frustum_interleaves_release_and_table_reset() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let table_a = table_with_entry(recording_entry_a);
        let table_b = table_with_entry(recording_entry_b);
        let table_a_new = table_with_entry(recording_entry_a_new);
        let table_b_new = table_with_entry(recording_entry_b_new);
        let mut word_a = 0_u32;
        let mut word_b = 0_u32;
        let mut state = CompoundFrustumState::new();
        state.field_0x00 = 0xDEAD_BEEF;
        state.header_a.vtable = table_a.as_ptr() as usize;
        state.header_a.buffer = &mut word_a as *mut u32 as *mut u8;
        state.header_a.size = 2;
        state.header_a.capacity = 5;
        state.header_b.vtable = table_b.as_ptr() as usize;
        state.header_b.buffer = &mut word_b as *mut u32 as *mut u8;
        state.header_b.size = 3;
        state.header_b.capacity = 8;
        let header_a_addr = &mut state.header_a as *mut BsSimpleArrayHeader as usize;
        let header_b_addr = &mut state.header_b as *mut BsSimpleArrayHeader as usize;
        let buffer_a = state.header_a.buffer;
        let buffer_b = state.header_b.buffer;
        destroy_compound_frustum(
            &mut state,
            table_a_new.as_ptr() as usize,
            table_b_new.as_ptr() as usize,
        );
        // Release of the first header, then release of the second,
        // each through its own current table entry and before its
        // zero stores; the table resets that follow call nothing
        // (the new tables' entries never run), because both buffers
        // are already cleared.
        assert_eq!(events(), vec!["release_a", "release_b"]);
        assert_eq!(
            ENTRY_ARGS.lock().unwrap().clone(),
            vec![
                (header_a_addr, buffer_a as usize),
                (header_b_addr, buffer_b as usize)
            ]
        );
        assert_eq!(
            ENTRY_SNAPSHOTS.lock().unwrap().clone(),
            vec![(2, 5), (3, 8)]
        );
        // Both table words end restored, both headers cleared, and
        // the leading word is untouched.
        assert_eq!(state.header_a.vtable, table_a_new.as_ptr() as usize);
        assert!(state.header_a.buffer.is_null());
        assert_eq!(state.header_a.capacity, 0);
        assert_eq!(state.header_a.size, 0);
        assert_eq!(state.header_b.vtable, table_b_new.as_ptr() as usize);
        assert!(state.header_b.buffer.is_null());
        assert_eq!(state.header_b.capacity, 0);
        assert_eq!(state.header_b.size, 0);
        assert_eq!(state.field_0x00, 0xDEAD_BEEF);
    }

    #[test]
    fn compound_frustum_with_null_first_buffer() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let table_a = table_with_entry(recording_entry_a);
        let table_b = table_with_entry(recording_entry_b);
        let table_a_new = table_with_entry(recording_entry_a_new);
        let table_b_new = table_with_entry(recording_entry_b_new);
        let mut word_b = 0_u32;
        let mut state = CompoundFrustumState::new();
        state.field_0x00 = 0x1234_5678;
        state.header_a.vtable = table_a.as_ptr() as usize;
        state.header_a.size = 6;
        state.header_a.capacity = 9;
        state.header_b.vtable = table_b.as_ptr() as usize;
        state.header_b.buffer = &mut word_b as *mut u32 as *mut u8;
        state.header_b.size = 1;
        state.header_b.capacity = 4;
        destroy_compound_frustum(
            &mut state,
            table_a_new.as_ptr() as usize,
            table_b_new.as_ptr() as usize,
        );
        // Only the second header releases. The first header's table
        // word is still restored by the final step, and its size
        // and capacity keep their values.
        assert_eq!(events(), vec!["release_b"]);
        assert_eq!(state.header_a.vtable, table_a_new.as_ptr() as usize);
        assert_eq!(state.header_a.size, 6);
        assert_eq!(state.header_a.capacity, 9);
        assert_eq!(state.header_b.vtable, table_b_new.as_ptr() as usize);
        assert!(state.header_b.buffer.is_null());
        assert_eq!(state.header_b.capacity, 0);
        assert_eq!(state.header_b.size, 0);
        assert_eq!(state.field_0x00, 0x1234_5678);
    }

    #[test]
    fn compound_frustum_with_both_buffers_null_resets_tables_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let table_a = table_with_entry(recording_entry_a);
        let table_b = table_with_entry(recording_entry_b);
        let table_a_new = table_with_entry(recording_entry_a_new);
        let table_b_new = table_with_entry(recording_entry_b_new);
        let mut state = CompoundFrustumState::new();
        state.field_0x00 = 0x0BAD_F00D;
        state.header_a.vtable = table_a.as_ptr() as usize;
        state.header_a.size = 4;
        state.header_a.capacity = 7;
        state.header_b.vtable = table_b.as_ptr() as usize;
        state.header_b.size = 5;
        state.header_b.capacity = 10;
        destroy_compound_frustum(
            &mut state,
            table_a_new.as_ptr() as usize,
            table_b_new.as_ptr() as usize,
        );
        // Nothing is released, yet both table words are restored
        // and every other field keeps its value.
        assert!(events().is_empty());
        assert_eq!(state.header_a.vtable, table_a_new.as_ptr() as usize);
        assert_eq!(state.header_a.size, 4);
        assert_eq!(state.header_a.capacity, 7);
        assert_eq!(state.header_b.vtable, table_b_new.as_ptr() as usize);
        assert_eq!(state.header_b.size, 5);
        assert_eq!(state.header_b.capacity, 10);
        assert_eq!(state.field_0x00, 0x0BAD_F00D);
    }
}

/// Teardown for the cell-owner object. The object is itself a
/// simple-array header whose stored elements are pointers to owned
/// cells. Each cell embeds its own simple-array header at byte
/// offset 4 of the cell block.
///
/// The trace runs in two phases. First the stored cells are visited
/// in forward order (first element first): a null cell is skipped
/// entirely, and for a live cell the embedded header is destroyed
/// with the shared destructor body (its own table word restored,
/// its buffer released if non-null, its fields cleared in the order
/// buffer, capacity, size) and only then is the cell block itself
/// released through the memory manager. Only after every cell does
/// the owner's own header follow the shared destructor body: table
/// word restored, buffer released if non-null, fields cleared in
/// the order buffer, capacity, size. The owner's table word is NOT
/// restored before the element phase; the restore is part of the
/// final phase.
pub fn destroy_cell_owner(
    owner: &mut BSSimpleArray<*mut u8>,
    own_vtable: usize,
    element_vtable: usize,
    free: MemoryManagerFreeFn,
) {
    if !owner.buffer.is_null() {
        let count = owner.size as usize;
        for index in 0..count {
            // The caller guarantees the buffer holds `size` live
            // element slots in a contiguous block.
            let cell = unsafe { *owner.buffer.add(index) };
            if !cell.is_null() {
                // The embedded header sits at byte offset 4 of the
                // cell block, which is not a natural alignment for
                // the header on every target, so it is moved out,
                // destroyed, and written back.
                let mut header = unsafe {
                    ptr::read_unaligned(cell.add(4) as *const BsSimpleArrayHeader)
                };
                header.destroy_buffer(element_vtable, free);
                unsafe {
                    ptr::write_unaligned(
                        cell.add(4) as *mut BsSimpleArrayHeader,
                        header,
                    );
                }
                free(cell);
            }
        }
    }
    owner.destroy_buffer(own_vtable, free);
}

/// Signature of the manager callback the combat group object runs
/// over the stored elements of one of its arrays. The callback
/// receives the owner object and the first word of the element
/// block being visited.
pub type CombatGroupElementHookFn = fn(*mut CombatGroupState, usize);

/// Signature of the helper the combat group object invokes in the
/// middle of its teardown. The helper receives the owner object
/// and a single argument word whose value is fixed by the trace.
pub type CombatGroupHelperHookFn = fn(*mut CombatGroupState, u32);

/// Signature of the reference-count release entry. It is invoked
/// with a live reference-counted object: the object's count (the
/// word at byte offset 4 of the object) is decremented as an
/// interlocked operation, and when the decrement reaches zero the
/// object's own deleting teardown runs. Releasing a slot never
/// writes back to the slot itself.
pub type RefCountReleaseFn = fn(*mut u8);

/// The caller-supplied hooks for the combat group teardown, one
/// per distinct external effect in the trace. The two element
/// callbacks are distinct effects and are never merged: elements
/// of the first array only ever reach `on_cluster_element`, and
/// elements of the second array only ever reach
/// `on_member_element`.
pub struct CombatGroupTeardownHooks {
    /// Runs over each element of the array at offset 0x08.
    pub on_cluster_element: CombatGroupElementHookFn,
    /// Runs over each element of the array at offset 0x18.
    pub on_member_element: CombatGroupElementHookFn,
    /// The mid-teardown helper, invoked with the fixed argument 1.
    pub run_helper: CombatGroupHelperHookFn,
    /// Releases one reference-counted object (see
    /// `RefCountReleaseFn`).
    pub release_refcount: RefCountReleaseFn,
}

/// The table words restored into the combat group object's five
/// array headers during its teardown, one per header.
pub struct CombatGroupTableWords {
    /// Table word for the header at offset 0x08.
    pub header_0x08: usize,
    /// Table word for the header at offset 0x18.
    pub header_0x18: usize,
    /// Table word for the member header at offset 0x110.
    pub member_0x110: usize,
    /// Table word for the member header at offset 0x120.
    pub member_0x120: usize,
    /// Table word for the header at offset 0x138.
    pub header_0x138: usize,
}

/// State of the combat group object. The object carries three
/// simple-array headers (at byte offsets 0x08, 0x18 and 0x138),
/// two further member array headers (at offsets 0x110 and 0x120),
/// and three reference-counted object pointers (at offsets 0xd4,
/// 0x130 and 0x158). The remaining bytes belong to members the
/// destructor does not touch. The object's extent is 0x15c bytes.
#[repr(C)]
pub struct CombatGroupState {
    /// Bytes before the first header (offsets 0..0x08); the
    /// destructor never touches them.
    pub reserved_0x00: [u8; 0x08],
    /// Array header at offset 0x08. Its elements are inline blocks
    /// of 0x68 bytes; teardown runs the cluster element hook over
    /// the first word of each block.
    pub header_0x08: BsSimpleArrayHeader,
    /// Array header at offset 0x18. Its elements are inline blocks
    /// of 0x14 bytes; teardown runs the member element hook over
    /// the first word of each block.
    pub header_0x18: BsSimpleArrayHeader,
    /// Bytes between the second header and the first
    /// reference-counted pointer (offsets 0x28..0xd4).
    pub reserved_0x28: [u8; 0xac],
    /// Reference-counted object pointer at offset 0xd4, released
    /// late in the teardown.
    pub refcount_ptr_0xd4: *mut u8,
    /// Bytes between that pointer and the member header at offset
    /// 0x110 (offsets 0xd8..0x110).
    pub reserved_0xd8: [u8; 0x38],
    /// Member array header at offset 0x110.
    pub member_0x110: BsSimpleArrayHeader,
    /// Member array header at offset 0x120.
    pub member_0x120: BsSimpleArrayHeader,
    /// Reference-counted object pointer at offset 0x130.
    pub refcount_ptr_0x130: *mut u8,
    /// Bytes between that pointer and the header at offset 0x138
    /// (offsets 0x134..0x138).
    pub reserved_0x134: [u8; 0x04],
    /// Array header at offset 0x138. Its elements are owned blocks
    /// released through the memory manager one by one.
    pub header_0x138: BsSimpleArrayHeader,
    /// Bytes between that header and the last reference-counted
    /// pointer (offsets 0x148..0x158).
    pub reserved_0x148: [u8; 0x10],
    /// Reference-counted object pointer at offset 0x158, released
    /// first among the three.
    pub refcount_ptr_0x158: *mut u8,
}

impl CombatGroupState {
    /// An empty object: every header empty, every pointer null.
    pub const fn new() -> Self {
        Self {
            reserved_0x00: [0; 0x08],
            header_0x08: BsSimpleArrayHeader::new(),
            header_0x18: BsSimpleArrayHeader::new(),
            reserved_0x28: [0; 0xac],
            refcount_ptr_0xd4: ptr::null_mut(),
            reserved_0xd8: [0; 0x38],
            member_0x110: BsSimpleArrayHeader::new(),
            member_0x120: BsSimpleArrayHeader::new(),
            refcount_ptr_0x130: ptr::null_mut(),
            reserved_0x134: [0; 0x04],
            header_0x138: BsSimpleArrayHeader::new(),
            reserved_0x148: [0; 0x10],
            refcount_ptr_0x158: ptr::null_mut(),
        }
    }
}

/// Releases one reference-counted slot of the combat group object:
/// a null slot is skipped entirely, and a live slot is handed to
/// the release entry. The slot itself is never written.
fn release_combat_group_refcount_slot(
    slot: *mut u8,
    hooks: &CombatGroupTeardownHooks,
) {
    if !slot.is_null() {
        (hooks.release_refcount)(slot);
    }
}

/// Teardown for the combat group object. The steps run in exactly
/// this order:
///
/// 1. The cluster element hook runs over the elements of the array
///    at offset 0x08, in forward order, one call per element block
///    of 0x68 bytes, receiving the block's first word.
/// 2. The member element hook runs over the elements of the array
///    at offset 0x18, in forward order, one call per element block
///    of 0x14 bytes, receiving the block's first word.
/// 3. Every element block stored in the array at offset 0x138 is
///    released through the memory manager, in forward order; the
///    release is unconditional, with no null test per element.
/// 4. The helper hook is invoked with the argument 1.
/// 5. The reference-counted pointer at offset 0x158 is released.
/// 6. The header at offset 0x138 is destroyed (shared body).
/// 7. The reference-counted pointer at offset 0x130 is released.
/// 8. The member header at offset 0x120 is destroyed (shared body).
/// 9. The member header at offset 0x110 is destroyed (shared body).
/// 10. The reference-counted pointer at offset 0xd4 is released.
/// 11. The header at offset 0x18 is destroyed (shared body).
/// 12. The header at offset 0x08 is destroyed (shared body).
///
/// The interleaving of the releases and the header destructions is
/// part of the trace: the steps are not grouped by kind.
pub fn destroy_combat_group(
    state: &mut CombatGroupState,
    tables: &CombatGroupTableWords,
    hooks: &CombatGroupTeardownHooks,
    free: MemoryManagerFreeFn,
) {
    let owner = state as *mut CombatGroupState;
    if !state.header_0x08.buffer.is_null() {
        let count = state.header_0x08.size as usize;
        for index in 0..count {
            // The caller guarantees the buffer holds `size` element
            // blocks of 0x68 bytes in a contiguous block. The first
            // word of each block is read unaligned: the block stride
            // keeps it aligned, but the read does not rely on it.
            let first_word = unsafe {
                ptr::read_unaligned(
                    state.header_0x08.buffer.add(index * 0x68) as *const usize,
                )
            };
            (hooks.on_cluster_element)(owner, first_word);
        }
    }
    if !state.header_0x18.buffer.is_null() {
        let count = state.header_0x18.size as usize;
        for index in 0..count {
            // Element blocks here are 0x14 bytes, so later blocks
            // are not naturally aligned; the first word is read
            // unaligned.
            let first_word = unsafe {
                ptr::read_unaligned(
                    state.header_0x18.buffer.add(index * 0x14) as *const usize,
                )
            };
            (hooks.on_member_element)(owner, first_word);
        }
    }
    if !state.header_0x138.buffer.is_null() {
        let count = state.header_0x138.size as usize;
        for index in 0..count {
            // The caller guarantees the buffer holds `size` owned
            // block pointers in a contiguous block.
            let block = unsafe {
                *(state.header_0x138.buffer as *const *mut u8).add(index)
            };
            free(block);
        }
    }
    (hooks.run_helper)(owner, 1);
    release_combat_group_refcount_slot(state.refcount_ptr_0x158, hooks);
    state
        .header_0x138
        .destroy_buffer(tables.header_0x138, free);
    release_combat_group_refcount_slot(state.refcount_ptr_0x130, hooks);
    state
        .member_0x120
        .destroy_buffer(tables.member_0x120, free);
    state
        .member_0x110
        .destroy_buffer(tables.member_0x110, free);
    release_combat_group_refcount_slot(state.refcount_ptr_0xd4, hooks);
    state.header_0x18.destroy_buffer(tables.header_0x18, free);
    state.header_0x08.destroy_buffer(tables.header_0x08, free);
}

#[cfg(test)]
mod fam4_m4b_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect and the value it carried.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// First words observed by the cluster element hook.
    static CLUSTER_VALUES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// First words observed by the member element hook.
    static MEMBER_VALUES: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
        CLUSTER_VALUES.lock().unwrap().clear();
        MEMBER_VALUES.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn recording_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("free:{}", block as usize));
    }

    fn recording_cluster(_owner: *mut CombatGroupState, first_word: usize) {
        CLUSTER_VALUES.lock().unwrap().push(first_word);
        EVENTS
            .lock()
            .unwrap()
            .push(format!("cluster:{}", first_word));
    }

    fn recording_member(_owner: *mut CombatGroupState, first_word: usize) {
        MEMBER_VALUES.lock().unwrap().push(first_word);
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member:{}", first_word));
    }

    fn recording_helper(_owner: *mut CombatGroupState, argument: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("helper:{}", argument));
    }

    fn recording_decref(object: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("decref:{}", object as usize));
    }

    fn test_hooks() -> CombatGroupTeardownHooks {
        CombatGroupTeardownHooks {
            on_cluster_element: recording_cluster,
            on_member_element: recording_member,
            run_helper: recording_helper,
            release_refcount: recording_decref,
        }
    }

    fn test_tables() -> CombatGroupTableWords {
        CombatGroupTableWords {
            header_0x08: 0x1008,
            header_0x18: 0x1018,
            member_0x110: 0x1110,
            member_0x120: 0x1120,
            header_0x138: 0x1138,
        }
    }

    /// Writes a header into a cell block at byte offset 4, the
    /// position the cell-owner teardown reads it from.
    fn write_cell_header(cell: *mut u8, header: BsSimpleArrayHeader) {
        unsafe {
            ptr::write_unaligned(cell.add(4) as *mut BsSimpleArrayHeader, header);
        }
    }

    fn read_cell_header(cell: *mut u8) -> BsSimpleArrayHeader {
        unsafe { ptr::read_unaligned(cell.add(4) as *const BsSimpleArrayHeader) }
    }

    #[test]
    fn cell_owner_destroys_cells_forward_then_own_header() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        // Two live cells with a null cell between them. The first
        // cell's embedded header owns a buffer; the second cell's
        // embedded header has none.
        let mut cell_a_block = vec![0_u8; 0x40];
        let mut cell_b_block = vec![0_u8; 0x40];
        let mut word_a = 0_u32;
        let cell_a = cell_a_block.as_mut_ptr();
        let cell_b = cell_b_block.as_mut_ptr();
        write_cell_header(
            cell_a,
            BsSimpleArrayHeader {
                vtable: 0,
                buffer: &mut word_a as *mut u32 as *mut u8,
                size: 2,
                capacity: 3,
            },
        );
        write_cell_header(
            cell_b,
            BsSimpleArrayHeader {
                vtable: 0,
                buffer: ptr::null_mut(),
                size: 5,
                capacity: 6,
            },
        );
        let cell_a_buffer = read_cell_header(cell_a).buffer;
        let mut cells: Vec<*mut u8> = vec![cell_a, ptr::null_mut(), cell_b];
        let mut owner = BSSimpleArray::<*mut u8>::new();
        owner.buffer = cells.as_mut_ptr();
        owner.size = 3;
        owner.capacity = 4;
        let own_buffer = owner.buffer;
        destroy_cell_owner(&mut owner, 0x1111, 0x2222, recording_free);
        // Forward order with exact addresses: the first cell's
        // embedded buffer, then the first cell itself, then the
        // second cell (its embedded header owns no buffer, so no
        // release precedes it), and the owner's own buffer last.
        // The null cell produces no event at all.
        assert_eq!(
            events(),
            vec![
                format!("free:{}", cell_a_buffer as usize),
                format!("free:{}", cell_a as usize),
                format!("free:{}", cell_b as usize),
                format!("free:{}", own_buffer as usize),
            ]
        );
        // Each embedded header was destroyed before its cell was
        // released: the first is fully cleared with its table word
        // restored; the second kept its size and capacity because
        // its buffer was null, with only the table word restored.
        let header_a = read_cell_header(cell_a);
        assert_eq!(header_a.vtable, 0x2222);
        assert!(header_a.buffer.is_null());
        assert_eq!(header_a.capacity, 0);
        assert_eq!(header_a.size, 0);
        let header_b = read_cell_header(cell_b);
        assert_eq!(header_b.vtable, 0x2222);
        assert_eq!(header_b.size, 5);
        assert_eq!(header_b.capacity, 6);
        // The owner's own header followed the shared body last,
        // with its own table word.
        assert_eq!(owner.vtable, 0x1111);
        assert!(owner.buffer.is_null());
        assert_eq!(owner.capacity, 0);
        assert_eq!(owner.size, 0);
    }

    #[test]
    fn cell_owner_with_empty_array_releases_own_buffer_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut cells: Vec<*mut u8> = Vec::new();
        let mut owner = BSSimpleArray::<*mut u8>::new();
        owner.buffer = cells.as_mut_ptr();
        owner.size = 0;
        owner.capacity = 8;
        let own_buffer = owner.buffer;
        destroy_cell_owner(&mut owner, 0x3333, 0x4444, recording_free);
        // No cell is visited; the only effect is the owner's own
        // buffer release and header clearing.
        assert_eq!(events(), vec![format!("free:{}", own_buffer as usize)]);
        assert_eq!(owner.vtable, 0x3333);
        assert!(owner.buffer.is_null());
        assert_eq!(owner.capacity, 0);
        assert_eq!(owner.size, 0);
    }

    #[test]
    fn cell_owner_with_null_buffer_writes_table_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut owner = BSSimpleArray::<*mut u8>::new();
        owner.size = 0;
        owner.capacity = 9;
        destroy_cell_owner(&mut owner, 0x5555, 0x6666, recording_free);
        // Nothing is released and nothing is cleared; only the
        // owner's table word is restored.
        assert!(events().is_empty());
        assert_eq!(owner.vtable, 0x5555);
        assert!(owner.buffer.is_null());
        assert_eq!(owner.size, 0);
        assert_eq!(owner.capacity, 9);
    }

    /// Builds an inline element block buffer with the given stride,
    /// writing each value as the first word of its block.
    fn element_block_buffer(stride: usize, values: &[usize]) -> Vec<u8> {
        let mut buffer = vec![0_u8; stride * values.len()];
        for (index, value) in values.iter().enumerate() {
            unsafe {
                ptr::write_unaligned(
                    buffer.as_mut_ptr().add(index * stride) as *mut usize,
                    *value,
                );
            }
        }
        buffer
    }

    #[test]
    fn combat_group_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut clusters = element_block_buffer(0x68, &[0xC001, 0xC002]);
        let mut members = element_block_buffer(0x14, &[0xD001, 0xD002]);
        let mut block_x = 0_u32;
        let mut block_y = 0_u32;
        let mut blocks: Vec<*mut u8> = vec![
            &mut block_x as *mut u32 as *mut u8,
            ptr::null_mut(),
            &mut block_y as *mut u32 as *mut u8,
        ];
        let mut word_0x110 = 0_u32;
        let mut word_0x120 = 0_u32;
        let mut counted_0xd4 = 0_u32;
        let mut counted_0x130 = 0_u32;
        let mut counted_0x158 = 0_u32;
        let mut state = CombatGroupState::new();
        state.header_0x08.buffer = clusters.as_mut_ptr();
        state.header_0x08.size = 2;
        state.header_0x08.capacity = 2;
        state.header_0x18.buffer = members.as_mut_ptr();
        state.header_0x18.size = 2;
        state.header_0x18.capacity = 2;
        state.header_0x138.buffer = blocks.as_mut_ptr() as *mut u8;
        state.header_0x138.size = 3;
        state.header_0x138.capacity = 3;
        state.member_0x110.buffer = &mut word_0x110 as *mut u32 as *mut u8;
        state.member_0x110.size = 1;
        state.member_0x110.capacity = 1;
        state.member_0x120.buffer = &mut word_0x120 as *mut u32 as *mut u8;
        state.member_0x120.size = 1;
        state.member_0x120.capacity = 1;
        state.refcount_ptr_0xd4 = &mut counted_0xd4 as *mut u32 as *mut u8;
        state.refcount_ptr_0x130 = &mut counted_0x130 as *mut u32 as *mut u8;
        state.refcount_ptr_0x158 = &mut counted_0x158 as *mut u32 as *mut u8;
        let buffer_0x08 = state.header_0x08.buffer;
        let buffer_0x18 = state.header_0x18.buffer;
        let buffer_0x138 = state.header_0x138.buffer;
        let buffer_0x110 = state.member_0x110.buffer;
        let buffer_0x120 = state.member_0x120.buffer;
        let ptr_0xd4 = state.refcount_ptr_0xd4;
        let ptr_0x130 = state.refcount_ptr_0x130;
        let ptr_0x158 = state.refcount_ptr_0x158;
        destroy_combat_group(&mut state, &test_tables(), &test_hooks(), recording_free);
        // The whole teardown as one event log: element hooks first
        // (clusters, then members, each forward), the stored blocks
        // of the third array freed unconditionally (the null block
        // included), the helper with argument 1, then the releases
        // and header destructions interleaved exactly as traced,
        // ending with the header at offset 0x08.
        assert_eq!(
            events(),
            vec![
                "cluster:49153".to_string(),
                "cluster:49154".to_string(),
                "member:53249".to_string(),
                "member:53250".to_string(),
                format!("free:{}", blocks[0] as usize),
                "free:0".to_string(),
                format!("free:{}", blocks[2] as usize),
                "helper:1".to_string(),
                format!("decref:{}", ptr_0x158 as usize),
                format!("free:{}", buffer_0x138 as usize),
                format!("decref:{}", ptr_0x130 as usize),
                format!("free:{}", buffer_0x120 as usize),
                format!("free:{}", buffer_0x110 as usize),
                format!("decref:{}", ptr_0xd4 as usize),
                format!("free:{}", buffer_0x18 as usize),
                format!("free:{}", buffer_0x08 as usize),
            ]
        );
        // All five headers end destroyed with their own table words.
        assert_eq!(state.header_0x08.vtable, 0x1008);
        assert!(state.header_0x08.buffer.is_null());
        assert_eq!(state.header_0x08.size, 0);
        assert_eq!(state.header_0x18.vtable, 0x1018);
        assert!(state.header_0x18.buffer.is_null());
        assert_eq!(state.header_0x18.size, 0);
        assert_eq!(state.member_0x110.vtable, 0x1110);
        assert!(state.member_0x110.buffer.is_null());
        assert_eq!(state.member_0x120.vtable, 0x1120);
        assert!(state.member_0x120.buffer.is_null());
        assert_eq!(state.header_0x138.vtable, 0x1138);
        assert!(state.header_0x138.buffer.is_null());
        assert_eq!(state.header_0x138.size, 0);
        // The release of a reference-counted slot never writes back
        // to the slot: all three pointers keep their values.
        assert_eq!(state.refcount_ptr_0xd4, ptr_0xd4);
        assert_eq!(state.refcount_ptr_0x130, ptr_0x130);
        assert_eq!(state.refcount_ptr_0x158, ptr_0x158);
    }

    #[test]
    fn combat_group_element_hooks_are_distinct() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut clusters = element_block_buffer(0x68, &[0xE001]);
        let mut members = element_block_buffer(0x14, &[0xE002]);
        let mut state = CombatGroupState::new();
        state.header_0x08.buffer = clusters.as_mut_ptr();
        state.header_0x08.size = 1;
        state.header_0x08.capacity = 1;
        state.header_0x18.buffer = members.as_mut_ptr();
        state.header_0x18.size = 1;
        state.header_0x18.capacity = 1;
        destroy_combat_group(&mut state, &test_tables(), &test_hooks(), recording_free);
        // The first array's element reached only the cluster hook
        // and the second array's element only the member hook.
        assert_eq!(*CLUSTER_VALUES.lock().unwrap(), vec![0xE001]);
        assert_eq!(*MEMBER_VALUES.lock().unwrap(), vec![0xE002]);
    }

    #[test]
    fn combat_group_with_zero_refcount_slots_skips_releases() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = CombatGroupState::new();
        state.header_0x08.size = 4;
        state.header_0x08.capacity = 7;
        state.header_0x138.size = 2;
        state.header_0x138.capacity = 3;
        destroy_combat_group(&mut state, &test_tables(), &test_hooks(), recording_free);
        // Every array is empty of a buffer and every
        // reference-counted slot is null: the helper is the only
        // effect, and the null-buffer headers keep their sizes and
        // capacities while their table words are restored.
        assert_eq!(events(), vec!["helper:1".to_string()]);
        assert_eq!(state.header_0x08.vtable, 0x1008);
        assert_eq!(state.header_0x08.size, 4);
        assert_eq!(state.header_0x08.capacity, 7);
        assert_eq!(state.header_0x138.vtable, 0x1138);
        assert_eq!(state.header_0x138.size, 2);
        assert_eq!(state.header_0x138.capacity, 3);
        assert_eq!(state.member_0x110.vtable, 0x1110);
        assert_eq!(state.member_0x120.vtable, 0x1120);
        assert_eq!(state.header_0x18.vtable, 0x1018);
    }

    #[test]
    fn combat_group_with_empty_arrays_destroys_headers_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut word_0x08 = 0_u32;
        let mut word_0x18 = 0_u32;
        let mut word_0x110 = 0_u32;
        let mut word_0x120 = 0_u32;
        let mut word_0x138 = 0_u32;
        let mut state = CombatGroupState::new();
        state.header_0x08.buffer = &mut word_0x08 as *mut u32 as *mut u8;
        state.header_0x08.capacity = 5;
        state.header_0x18.buffer = &mut word_0x18 as *mut u32 as *mut u8;
        state.header_0x18.capacity = 5;
        state.member_0x110.buffer = &mut word_0x110 as *mut u32 as *mut u8;
        state.member_0x110.capacity = 5;
        state.member_0x120.buffer = &mut word_0x120 as *mut u32 as *mut u8;
        state.member_0x120.capacity = 5;
        state.header_0x138.buffer = &mut word_0x138 as *mut u32 as *mut u8;
        state.header_0x138.capacity = 5;
        let buffer_0x08 = state.header_0x08.buffer;
        let buffer_0x18 = state.header_0x18.buffer;
        let buffer_0x110 = state.member_0x110.buffer;
        let buffer_0x120 = state.member_0x120.buffer;
        let buffer_0x138 = state.header_0x138.buffer;
        destroy_combat_group(&mut state, &test_tables(), &test_hooks(), recording_free);
        // Sizes are all zero, so no element effect runs; the
        // helper still runs, and the five buffers are released in
        // the traced interleaved order (the null reference-counted
        // slots between them stay silent).
        assert_eq!(
            events(),
            vec![
                "helper:1".to_string(),
                format!("free:{}", buffer_0x138 as usize),
                format!("free:{}", buffer_0x120 as usize),
                format!("free:{}", buffer_0x110 as usize),
                format!("free:{}", buffer_0x18 as usize),
                format!("free:{}", buffer_0x08 as usize),
            ]
        );
    }
}

/// Signature of the call made on the first owned pointer of the
/// owned-pair object. The call receives the pointer and a single
/// argument word whose value is fixed at zero by the trace.
pub type OwnedPointerCallFn = fn(*mut u8, u32);

/// Signature of the teardown run on the second owned pointer of
/// the owned-pair object before the pointer block itself is
/// released through the memory manager.
pub type OwnedPointerDestroyFn = fn(*mut u8);

/// The caller-supplied hooks for the owned-pair teardown, one per
/// distinct external effect in the trace.
pub struct OwnedPairTeardownHooks {
    /// The call made on the pointer at offset 0x54, with the fixed
    /// argument zero.
    pub call_first_pointer: OwnedPointerCallFn,
    /// The teardown run on the pointer at offset 0x58.
    pub destroy_second_pointer: OwnedPointerDestroyFn,
}

/// The table words restored into the owned-pair object's three
/// array headers during its teardown, one per header.
pub struct OwnedPairTableWords {
    /// Table word for the header at offset 0x24.
    pub header_0x24: usize,
    /// Table word for the header at offset 0x34.
    pub header_0x34: usize,
    /// Table word for the header at offset 0x44.
    pub header_0x44: usize,
}

/// State of an object carrying two owned pointers (at byte
/// offsets 0x54 and 0x58) and three embedded simple-array headers
/// (at offsets 0x24, 0x34 and 0x44). The remaining bytes belong
/// to members the destructor does not touch. The object's extent
/// is 0x5c bytes.
#[repr(C)]
pub struct OwnedPairObjectState {
    /// Bytes before the first embedded header (offsets 0..0x24);
    /// the destructor never touches them.
    pub reserved_0x00: [u8; 0x24],
    /// Embedded array header at offset 0x24.
    pub header_0x24: BsSimpleArrayHeader,
    /// Embedded array header at offset 0x34.
    pub header_0x34: BsSimpleArrayHeader,
    /// Embedded array header at offset 0x44.
    pub header_0x44: BsSimpleArrayHeader,
    /// Owned pointer at offset 0x54. The teardown calls a
    /// caller-supplied entry on it; the slot itself is never
    /// written.
    pub owned_ptr_0x54: *mut u8,
    /// Owned pointer at offset 0x58. The teardown runs a
    /// caller-supplied teardown on it and then releases the block
    /// through the memory manager; the slot itself is never
    /// written.
    pub owned_ptr_0x58: *mut u8,
}

impl OwnedPairObjectState {
    /// An empty object: every header empty, both pointers null.
    pub const fn new() -> Self {
        Self {
            reserved_0x00: [0; 0x24],
            header_0x24: BsSimpleArrayHeader::new(),
            header_0x34: BsSimpleArrayHeader::new(),
            header_0x44: BsSimpleArrayHeader::new(),
            owned_ptr_0x54: ptr::null_mut(),
            owned_ptr_0x58: ptr::null_mut(),
        }
    }
}

/// Teardown for the owned-pair object. The steps run in exactly
/// this order:
///
/// 1. If the pointer at offset 0x54 is non-null, the first-pointer
///    call hook is invoked on it with the fixed argument zero.
/// 2. If the pointer at offset 0x58 is non-null, the
///    second-pointer teardown hook runs on it, and the block is
///    then released through the memory manager.
/// 3. The header at offset 0x44 is destroyed (shared body).
/// 4. The header at offset 0x34 is destroyed (shared body).
/// 5. The header at offset 0x24 is destroyed (shared body).
///
/// Neither pointer slot is ever written by this teardown.
pub fn destroy_owned_pair_object(
    state: &mut OwnedPairObjectState,
    tables: &OwnedPairTableWords,
    hooks: &OwnedPairTeardownHooks,
    free: MemoryManagerFreeFn,
) {
    if !state.owned_ptr_0x54.is_null() {
        (hooks.call_first_pointer)(state.owned_ptr_0x54, 0);
    }
    if !state.owned_ptr_0x58.is_null() {
        (hooks.destroy_second_pointer)(state.owned_ptr_0x58);
        free(state.owned_ptr_0x58);
    }
    state.header_0x44.destroy_buffer(tables.header_0x44, free);
    state.header_0x34.destroy_buffer(tables.header_0x34, free);
    state.header_0x24.destroy_buffer(tables.header_0x24, free);
}

/// Signature of the global counter decrement the parent-linked
/// object performs as the first step of its teardown. In the
/// original body the decrement is a single inline instruction on
/// a global word; it is modelled as a hook so the position is
/// explicit.
pub type GlobalCounterDecrementFn = fn();

/// Signature of the helper the parent-linked object invokes near
/// the start of its teardown. The helper receives the owner
/// object.
pub type ParentLinkedHelperFn = fn(*mut ParentLinkedObjectState);

/// Signature of the manager unregister call made for the parent
/// pointer. The call receives the parent pointer and a single
/// argument word whose value is fixed at zero by the trace.
pub type ParentUnregisterFn = fn(*mut u8, u32);

/// Signature of the parent release entry. It is invoked with a
/// live parent object: the object's reference count (the word at
/// byte offset 8 of the object) is decremented as an interlocked
/// operation, and when the decrement reaches zero the object's
/// own deleting teardown runs through the first word of its
/// table with the argument 1. Releasing the parent never writes
/// back to the slot it was read from; clearing the slot is the
/// destroy's own store.
pub type ParentRefCountReleaseFn = fn(*mut u8);

/// Signature of a member teardown of the parent-linked object.
/// The entry receives the address of the member inside the owner
/// object.
pub type MemberTeardownFn = fn(*mut u8);

/// The caller-supplied hooks for the parent-linked teardown, one
/// per distinct external effect in the trace.
pub struct ParentLinkedTeardownHooks {
    /// Decrements the global counter; runs first.
    pub decrement_global_counter: GlobalCounterDecrementFn,
    /// The helper invoked second.
    pub run_helper: ParentLinkedHelperFn,
    /// Unregisters the parent from its manager, with the fixed
    /// argument zero.
    pub unregister_parent: ParentUnregisterFn,
    /// Releases one parent reference (see
    /// `ParentRefCountReleaseFn`).
    pub release_parent: ParentRefCountReleaseFn,
    /// Tears down the member at offset 0x24.
    pub destroy_member_0x24: MemberTeardownFn,
    /// Tears down the member at offset 0x14.
    pub destroy_member_0x14: MemberTeardownFn,
}

/// The table words restored into the parent-linked object's
/// headers during its teardown.
pub struct ParentLinkedTableWords {
    /// Table word restored into the header at offset 0x34 at its
    /// second destruction position.
    pub header_0x34: usize,
    /// Table word restored into the header at offset 0x04.
    pub header_0x04: usize,
}

/// State of an object linked to a parent object through the
/// pointer at byte offset 0, carrying two embedded simple-array
/// headers (at offsets 0x04 and 0x34) and two opaque members (at
/// offsets 0x14 and 0x24, sixteen bytes each). The object's
/// extent is 0x44 bytes.
#[repr(C)]
pub struct ParentLinkedObjectState {
    /// Parent object pointer at offset 0. The teardown
    /// unregisters and releases it, then stores zero into the
    /// slot.
    pub parent_ptr: *mut u8,
    /// Embedded array header at offset 0x04.
    pub header_0x04: BsSimpleArrayHeader,
    /// Opaque member at offset 0x14; only its address is handed
    /// to its teardown entry.
    pub member_0x14: [u8; 0x10],
    /// Opaque member at offset 0x24; only its address is handed
    /// to its teardown entry.
    pub member_0x24: [u8; 0x10],
    /// Embedded array header at offset 0x34. Its buffer is
    /// released twice in the teardown sequence: once through the
    /// header's current table entry near the start, and once at
    /// the table-reset position after the parent block, where the
    /// release is a no-op because the buffer is already cleared.
    pub header_0x34: BsSimpleArrayHeader,
}

impl ParentLinkedObjectState {
    /// An empty object: parent null, both headers empty, both
    /// members zeroed.
    pub const fn new() -> Self {
        Self {
            parent_ptr: ptr::null_mut(),
            header_0x04: BsSimpleArrayHeader::new(),
            member_0x14: [0; 0x10],
            member_0x24: [0; 0x10],
            header_0x34: BsSimpleArrayHeader::new(),
        }
    }
}

/// Teardown for the parent-linked object. The steps run in
/// exactly this order:
///
/// 1. The global counter decrement hook runs.
/// 2. The helper hook runs on the object.
/// 3. The buffer of the header at offset 0x34 is released through
///    the entry read from the header's CURRENT table word, and
///    the header fields are cleared in the order buffer,
///    capacity, size. The table word is NOT restored at this
///    position. A null buffer writes nothing.
/// 4. The parent block: if the pointer at offset 0 is non-null,
///    the manager unregister hook is invoked on it with the
///    fixed argument zero, the parent release entry runs on it,
///    and zero is stored into the slot.
/// 5. The header at offset 0x34 again: its table word is
///    restored, and the conditional release through the new
///    table's entry runs (a no-op, the buffer already being
///    cleared), with the same field clearing as step 3.
/// 6. The member at offset 0x24 is torn down.
/// 7. The member at offset 0x14 is torn down.
/// 8. The header at offset 0x04: its table word is restored and
///    the conditional release through the new table's entry
///    runs, with the field clearing in the order buffer,
///    capacity, size.
/// 9. Trailing step: the parent slot is read once more at the
///    parent member's own release position. The slot was
///    cleared at step 4, so the read always finds it empty and
///    nothing runs; the step is kept explicit so the ordering
///    is visible.
pub fn destroy_parent_linked_object(
    state: &mut ParentLinkedObjectState,
    tables: &ParentLinkedTableWords,
    hooks: &ParentLinkedTeardownHooks,
) {
    (hooks.decrement_global_counter)();
    let owner = state as *mut ParentLinkedObjectState;
    (hooks.run_helper)(owner);
    release_header_buffer_through_table(&mut state.header_0x34);
    if !state.parent_ptr.is_null() {
        (hooks.unregister_parent)(state.parent_ptr, 0);
        (hooks.release_parent)(state.parent_ptr);
        state.parent_ptr = ptr::null_mut();
    }
    state.header_0x34.vtable = tables.header_0x34;
    release_header_buffer_through_table(&mut state.header_0x34);
    (hooks.destroy_member_0x24)(state.member_0x24.as_mut_ptr());
    (hooks.destroy_member_0x14)(state.member_0x14.as_mut_ptr());
    state.header_0x04.vtable = tables.header_0x04;
    release_header_buffer_through_table(&mut state.header_0x04);
    // Trailing parent-member release position: the slot is
    // always empty here, so this never runs.
    if !state.parent_ptr.is_null() {
        (hooks.release_parent)(state.parent_ptr);
    }
}

/// Signature of the global-words clearing the icon-set object
/// performs right after the global buffer is released. In the
/// original body two global words are stored zero, the second
/// word first and the buffer word second; the hook stands for
/// both stores at this position.
pub type GlobalWordsZeroFn = fn();

/// Signature of the helper the icon-set object invokes after
/// the global steps. The helper receives the owner object.
pub type IconSetHelperFn = fn(*mut IconSetObjectState);

/// Signature of the element teardown the icon-set object runs
/// over each of its four stored elements. The entry receives
/// the address of one element; each element is eight bytes.
pub type IconElementDestroyFn = fn(*mut u8);

/// The caller-supplied hooks for the icon-set teardown, one per
/// distinct external effect in the trace.
pub struct IconSetTeardownHooks {
    /// Zeroes the two global words; runs immediately after the
    /// global buffer release.
    pub zero_global_words: GlobalWordsZeroFn,
    /// The helper invoked after the global steps.
    pub run_helper: IconSetHelperFn,
    /// Tears down one stored element.
    pub destroy_element: IconElementDestroyFn,
}

/// State of an object owning a file block (pointer at byte
/// offset 0x04), four stored elements of eight bytes each (at
/// offset 0x0c), a further owned pointer stored as a single
/// word at offset 0x3c with two neighbouring word fields at
/// offsets 0x40 and 0x42, and one embedded simple-array header
/// at offset 0x44. The object's extent is 0x54 bytes.
#[repr(C)]
pub struct IconSetObjectState {
    /// Leading word (offset 0); the destructor never touches
    /// it.
    pub field_0x00: u32,
    /// File block pointer at offset 0x04. The teardown releases
    /// it through the memory manager unconditionally; the slot
    /// itself is never written.
    pub file_ptr: *mut u8,
    /// The four stored elements at offset 0x0c, eight bytes
    /// each, as one opaque block. Teardown runs the element
    /// teardown entry over each element in reverse order.
    pub elements_0x0c: [u8; 0x20],
    /// Bytes between the elements and the word at offset 0x3c
    /// (offsets 0x2c..0x3c); the destructor never touches them.
    pub reserved_0x2c: [u8; 0x10],
    /// Owned pointer at offset 0x3c, stored at word width: the
    /// field's neighbours at offsets 0x40 and 0x42 are live word
    /// fields, so the slot is kept at exactly the original
    /// four-byte width. The teardown releases the block through
    /// the memory manager when the value is non-zero, then
    /// stores zero into the slot.
    pub ptr_0x3c: u32,
    /// Word field at offset 0x40. The teardown stores zero into
    /// it at exactly two-byte width.
    pub field_0x40: u16,
    /// Word field at offset 0x42. The teardown stores zero into
    /// it at exactly two-byte width.
    pub field_0x42: u16,
    /// Embedded array header at offset 0x44.
    pub header_0x44: BsSimpleArrayHeader,
}

impl IconSetObjectState {
    /// An empty object: file pointer null, elements and fields
    /// zero, header empty.
    pub const fn new() -> Self {
        Self {
            field_0x00: 0,
            file_ptr: ptr::null_mut(),
            elements_0x0c: [0; 0x20],
            reserved_0x2c: [0; 0x10],
            ptr_0x3c: 0,
            field_0x40: 0,
            field_0x42: 0,
            header_0x44: BsSimpleArrayHeader::new(),
        }
    }
}

/// Teardown for the icon-set object. The steps run in exactly
/// this order:
///
/// 1. The global buffer block whose current value is passed in
///    as `global_buffer` is released through the memory manager.
///    The release is unconditional: it runs even when the value
///    is null. The zero-global-words hook then runs, standing
///    for the two global zero stores.
/// 2. The helper hook runs on the object.
/// 3. The file block at offset 0x04 is released through the
///    memory manager, unconditionally. The slot is not written.
/// 4. The header at offset 0x44 is destroyed (shared body).
/// 5. If the word at offset 0x3c is non-zero, the block it
///    names is released through the memory manager. Then zero
///    is stored into the word at offset 0x3c, into the word
///    field at offset 0x42, and into the word field at offset
///    0x40, in that order and each at its own width; these
///    stores are unconditional.
/// 6. The element teardown entry runs over the four stored
///    elements at offset 0x0c in REVERSE order (last element
///    first), one call per eight-byte element. The order comes
///    from the shared element-teardown iterator's own body,
///    which starts past the last element and steps backwards.
pub fn destroy_icon_set_object(
    state: &mut IconSetObjectState,
    global_buffer: *mut u8,
    header_vtable: usize,
    hooks: &IconSetTeardownHooks,
    free: MemoryManagerFreeFn,
) {
    free(global_buffer);
    (hooks.zero_global_words)();
    let owner = state as *mut IconSetObjectState;
    (hooks.run_helper)(owner);
    free(state.file_ptr);
    state.header_0x44.destroy_buffer(header_vtable, free);
    if state.ptr_0x3c != 0 {
        free(state.ptr_0x3c as *mut u8);
    }
    state.ptr_0x3c = 0;
    state.field_0x42 = 0;
    state.field_0x40 = 0;
    let elements = state.elements_0x0c.as_mut_ptr();
    for index in (0..4).rev() {
        // The caller guarantees the block holds four live
        // elements of eight bytes each.
        let element = unsafe { elements.add(index * 8) };
        (hooks.destroy_element)(element);
    }
}

#[cfg(test)]
mod fam4_m4c_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    /// Ordered event log shared by the recording entries below.
    /// Each entry names the effect and the value it carried.
    static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    /// Serialises these tests, which share the recording entries.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn reset_events() {
        EVENTS.lock().unwrap().clear();
    }

    fn events() -> Vec<String> {
        EVENTS.lock().unwrap().clone()
    }

    fn recording_free(block: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("free:{}", block as usize));
    }

    fn recording_call_first(pointer: *mut u8, argument: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("call_first:{}:{}", pointer as usize, argument));
    }

    fn recording_destroy_second(pointer: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("destroy_second:{}", pointer as usize));
    }

    fn recording_counter() {
        EVENTS.lock().unwrap().push("counter_dec".to_string());
    }

    fn recording_helper_parent(_owner: *mut ParentLinkedObjectState) {
        EVENTS.lock().unwrap().push("helper".to_string());
    }

    fn recording_unregister(parent: *mut u8, argument: u32) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("unregister:{}:{}", parent as usize, argument));
    }

    fn recording_release_parent(parent: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release_parent:{}", parent as usize));
    }

    fn recording_member_0x24(member: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_0x24:{}", member as usize));
    }

    fn recording_member_0x14(member: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("member_0x14:{}", member as usize));
    }

    fn recording_entry_current_0x34(header: *mut BsSimpleArrayHeader, buffer: *mut u8) {
        let _ = header;
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release_0x34_current:{}", buffer as usize));
    }

    fn recording_entry_new_0x34(header: *mut BsSimpleArrayHeader, buffer: *mut u8) {
        let _ = header;
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release_0x34_new:{}", buffer as usize));
    }

    fn recording_entry_0x04(header: *mut BsSimpleArrayHeader, buffer: *mut u8) {
        let _ = header;
        EVENTS
            .lock()
            .unwrap()
            .push(format!("release_0x04:{}", buffer as usize));
    }

    fn recording_zero_globals() {
        EVENTS.lock().unwrap().push("zero_globals".to_string());
    }

    fn recording_helper_icon(_owner: *mut IconSetObjectState) {
        EVENTS.lock().unwrap().push("helper".to_string());
    }

    fn recording_element(element: *mut u8) {
        EVENTS
            .lock()
            .unwrap()
            .push(format!("elem:{}", element as usize));
    }

    /// Builds a two-word table whose release entry (the word at
    /// byte offset 8) is `entry`.
    fn table_with_entry(entry: TableReleaseEntryFn) -> [usize; 2] {
        [0, entry as usize]
    }

    fn owned_pair_hooks() -> OwnedPairTeardownHooks {
        OwnedPairTeardownHooks {
            call_first_pointer: recording_call_first,
            destroy_second_pointer: recording_destroy_second,
        }
    }

    fn owned_pair_tables() -> OwnedPairTableWords {
        OwnedPairTableWords {
            header_0x24: 0x2424,
            header_0x34: 0x3434,
            header_0x44: 0x4444,
        }
    }

    #[test]
    fn owned_pair_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut first_block = 0_u32;
        let mut second_block = 0_u32;
        let mut word_0x24 = 0_u32;
        let mut word_0x34 = 0_u32;
        let mut word_0x44 = 0_u32;
        let mut state = OwnedPairObjectState::new();
        state.owned_ptr_0x54 = &mut first_block as *mut u32 as *mut u8;
        state.owned_ptr_0x58 = &mut second_block as *mut u32 as *mut u8;
        state.header_0x24.buffer = &mut word_0x24 as *mut u32 as *mut u8;
        state.header_0x24.size = 1;
        state.header_0x24.capacity = 1;
        state.header_0x34.buffer = &mut word_0x34 as *mut u32 as *mut u8;
        state.header_0x34.size = 2;
        state.header_0x34.capacity = 2;
        state.header_0x44.buffer = &mut word_0x44 as *mut u32 as *mut u8;
        state.header_0x44.size = 3;
        state.header_0x44.capacity = 3;
        let first = state.owned_ptr_0x54;
        let second = state.owned_ptr_0x58;
        let buffer_0x24 = state.header_0x24.buffer;
        let buffer_0x34 = state.header_0x34.buffer;
        let buffer_0x44 = state.header_0x44.buffer;
        destroy_owned_pair_object(
            &mut state,
            &owned_pair_tables(),
            &owned_pair_hooks(),
            recording_free,
        );
        // The whole teardown as one event log: the first pointer
        // call with argument zero, the second pointer's teardown
        // and release, then the three header buffers in the
        // order 0x44, 0x34, 0x24.
        assert_eq!(
            events(),
            vec![
                format!("call_first:{}:0", first as usize),
                format!("destroy_second:{}", second as usize),
                format!("free:{}", second as usize),
                format!("free:{}", buffer_0x44 as usize),
                format!("free:{}", buffer_0x34 as usize),
                format!("free:{}", buffer_0x24 as usize),
            ]
        );
        // The pointer slots are never written by the teardown.
        assert_eq!(state.owned_ptr_0x54, first);
        assert_eq!(state.owned_ptr_0x58, second);
        // Each header took its own table word and was cleared.
        assert_eq!(state.header_0x44.vtable, 0x4444);
        assert_eq!(state.header_0x34.vtable, 0x3434);
        assert_eq!(state.header_0x24.vtable, 0x2424);
        assert!(state.header_0x44.buffer.is_null());
        assert!(state.header_0x34.buffer.is_null());
        assert!(state.header_0x24.buffer.is_null());
        assert_eq!(state.header_0x44.size, 0);
        assert_eq!(state.header_0x34.capacity, 0);
        assert_eq!(state.header_0x24.size, 0);
    }

    #[test]
    fn owned_pair_with_null_pointers_and_buffers_only_resets_tables() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = OwnedPairObjectState::new();
        state.header_0x24.size = 5;
        state.header_0x24.capacity = 6;
        state.header_0x34.size = 7;
        state.header_0x34.capacity = 8;
        state.header_0x44.size = 9;
        state.header_0x44.capacity = 10;
        destroy_owned_pair_object(
            &mut state,
            &owned_pair_tables(),
            &owned_pair_hooks(),
            recording_free,
        );
        // Both pointer gates skip their effects entirely and no
        // header owns a buffer, so nothing is recorded; only the
        // three table words are restored and the sizes and
        // capacities keep their values.
        assert!(events().is_empty());
        assert_eq!(state.header_0x44.vtable, 0x4444);
        assert_eq!(state.header_0x34.vtable, 0x3434);
        assert_eq!(state.header_0x24.vtable, 0x2424);
        assert_eq!(state.header_0x24.size, 5);
        assert_eq!(state.header_0x34.capacity, 8);
        assert_eq!(state.header_0x44.size, 9);
    }

    #[test]
    fn owned_pair_skips_first_pointer_call_when_null() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut second_block = 0_u32;
        let mut word_0x34 = 0_u32;
        let mut state = OwnedPairObjectState::new();
        state.owned_ptr_0x58 = &mut second_block as *mut u32 as *mut u8;
        state.header_0x34.buffer = &mut word_0x34 as *mut u32 as *mut u8;
        state.header_0x34.size = 1;
        state.header_0x34.capacity = 1;
        let second = state.owned_ptr_0x58;
        let buffer_0x34 = state.header_0x34.buffer;
        destroy_owned_pair_object(
            &mut state,
            &owned_pair_tables(),
            &owned_pair_hooks(),
            recording_free,
        );
        // The null first pointer produces no call; the second
        // pointer is torn down and released, and of the headers
        // only the one at offset 0x34 owns a buffer.
        assert_eq!(
            events(),
            vec![
                format!("destroy_second:{}", second as usize),
                format!("free:{}", second as usize),
                format!("free:{}", buffer_0x34 as usize),
            ]
        );
    }

    fn parent_linked_hooks() -> ParentLinkedTeardownHooks {
        ParentLinkedTeardownHooks {
            decrement_global_counter: recording_counter,
            run_helper: recording_helper_parent,
            unregister_parent: recording_unregister,
            release_parent: recording_release_parent,
            destroy_member_0x24: recording_member_0x24,
            destroy_member_0x14: recording_member_0x14,
        }
    }

    #[test]
    fn parent_linked_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let current_table = table_with_entry(recording_entry_current_0x34);
        let new_table = table_with_entry(recording_entry_new_0x34);
        let table_0x04 = table_with_entry(recording_entry_0x04);
        let mut parent_block = vec![0_u8; 0x10];
        let mut word_0x04 = 0_u32;
        let mut word_0x34 = 0_u32;
        let mut state = ParentLinkedObjectState::new();
        state.parent_ptr = parent_block.as_mut_ptr();
        state.header_0x34.vtable = current_table.as_ptr() as usize;
        state.header_0x34.buffer = &mut word_0x34 as *mut u32 as *mut u8;
        state.header_0x34.size = 2;
        state.header_0x34.capacity = 3;
        state.header_0x04.buffer = &mut word_0x04 as *mut u32 as *mut u8;
        state.header_0x04.size = 1;
        state.header_0x04.capacity = 1;
        let parent = state.parent_ptr;
        let buffer_0x04 = state.header_0x04.buffer;
        let buffer_0x34 = state.header_0x34.buffer;
        let member_0x24 = state.member_0x24.as_ptr() as usize;
        let member_0x14 = state.member_0x14.as_ptr() as usize;
        let tables = ParentLinkedTableWords {
            header_0x34: new_table.as_ptr() as usize,
            header_0x04: table_0x04.as_ptr() as usize,
        };
        destroy_parent_linked_object(&mut state, &tables, &parent_linked_hooks());
        // The whole teardown as one event log: counter first,
        // helper, the 0x34 header released through its CURRENT
        // table, the parent block (unregister with argument
        // zero, then the release), the member teardowns in the
        // order 0x24 then 0x14, and the 0x04 header released
        // through its new table. The 0x34 header's second
        // position records nothing (its buffer is already
        // cleared, so the new table's entry never runs), and
        // the trailing parent position records nothing either:
        // the release entry runs exactly once.
        assert_eq!(
            events(),
            vec![
                "counter_dec".to_string(),
                "helper".to_string(),
                format!("release_0x34_current:{}", buffer_0x34 as usize),
                format!("unregister:{}:0", parent as usize),
                format!("release_parent:{}", parent as usize),
                format!("member_0x24:{}", member_0x24),
                format!("member_0x14:{}", member_0x14),
                format!("release_0x04:{}", buffer_0x04 as usize),
            ]
        );
        // The parent slot was stored zero by the parent block.
        assert!(state.parent_ptr.is_null());
        // The 0x34 header took the new table word at its second
        // position and stayed cleared.
        assert_eq!(state.header_0x34.vtable, new_table.as_ptr() as usize);
        assert!(state.header_0x34.buffer.is_null());
        assert_eq!(state.header_0x34.size, 0);
        assert_eq!(state.header_0x34.capacity, 0);
        // The 0x04 header took its table word and was cleared.
        assert_eq!(state.header_0x04.vtable, table_0x04.as_ptr() as usize);
        assert!(state.header_0x04.buffer.is_null());
        assert_eq!(state.header_0x04.size, 0);
        assert_eq!(state.header_0x04.capacity, 0);
    }

    #[test]
    fn parent_linked_with_null_parent_and_buffers_records_hooks_only() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let new_table = table_with_entry(recording_entry_new_0x34);
        let table_0x04 = table_with_entry(recording_entry_0x04);
        let mut state = ParentLinkedObjectState::new();
        state.header_0x34.size = 4;
        state.header_0x34.capacity = 5;
        state.header_0x04.size = 6;
        state.header_0x04.capacity = 7;
        let member_0x24 = state.member_0x24.as_ptr() as usize;
        let member_0x14 = state.member_0x14.as_ptr() as usize;
        let tables = ParentLinkedTableWords {
            header_0x34: new_table.as_ptr() as usize,
            header_0x04: table_0x04.as_ptr() as usize,
        };
        destroy_parent_linked_object(&mut state, &tables, &parent_linked_hooks());
        // No parent and no buffers: only the counter, the helper
        // and the two member teardowns run. The table words are
        // still restored at their positions, and the null-buffer
        // headers keep their sizes and capacities.
        assert_eq!(
            events(),
            vec![
                "counter_dec".to_string(),
                "helper".to_string(),
                format!("member_0x24:{}", member_0x24),
                format!("member_0x14:{}", member_0x14),
            ]
        );
        assert!(state.parent_ptr.is_null());
        assert_eq!(state.header_0x34.vtable, new_table.as_ptr() as usize);
        assert_eq!(state.header_0x34.size, 4);
        assert_eq!(state.header_0x34.capacity, 5);
        assert_eq!(state.header_0x04.vtable, table_0x04.as_ptr() as usize);
        assert_eq!(state.header_0x04.size, 6);
        assert_eq!(state.header_0x04.capacity, 7);
    }

    #[test]
    fn parent_linked_parent_block_unregisters_releases_and_clears_slot() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let new_table = table_with_entry(recording_entry_new_0x34);
        let table_0x04 = table_with_entry(recording_entry_0x04);
        let mut parent_block = vec![0_u8; 0x10];
        let mut state = ParentLinkedObjectState::new();
        state.parent_ptr = parent_block.as_mut_ptr();
        let parent = state.parent_ptr;
        let member_0x24 = state.member_0x24.as_ptr() as usize;
        let member_0x14 = state.member_0x14.as_ptr() as usize;
        let tables = ParentLinkedTableWords {
            header_0x34: new_table.as_ptr() as usize,
            header_0x04: table_0x04.as_ptr() as usize,
        };
        destroy_parent_linked_object(&mut state, &tables, &parent_linked_hooks());
        // With a parent but no buffers, the parent block is the
        // only release: unregister (argument zero) before the
        // release entry, exactly one release in total (the
        // trailing position is a no-op), and the slot cleared.
        assert_eq!(
            events(),
            vec![
                "counter_dec".to_string(),
                "helper".to_string(),
                format!("unregister:{}:0", parent as usize),
                format!("release_parent:{}", parent as usize),
                format!("member_0x24:{}", member_0x24),
                format!("member_0x14:{}", member_0x14),
            ]
        );
        assert!(state.parent_ptr.is_null());
    }

    fn icon_set_hooks() -> IconSetTeardownHooks {
        IconSetTeardownHooks {
            zero_global_words: recording_zero_globals,
            run_helper: recording_helper_icon,
            destroy_element: recording_element,
        }
    }

    #[test]
    fn icon_set_runs_full_teardown_in_trace_order() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut global_block = 0_u32;
        let mut file_block = 0_u32;
        let mut word_0x44 = 0_u32;
        let mut state = IconSetObjectState::new();
        state.file_ptr = &mut file_block as *mut u32 as *mut u8;
        state.header_0x44.buffer = &mut word_0x44 as *mut u32 as *mut u8;
        state.header_0x44.size = 2;
        state.header_0x44.capacity = 2;
        state.ptr_0x3c = 0x1122_3344;
        state.field_0x40 = 0xBEEF;
        state.field_0x42 = 0xCAFE;
        state.reserved_0x2c[0x0f] = 0xA5;
        let global_buffer = &mut global_block as *mut u32 as *mut u8;
        let file = state.file_ptr;
        let buffer_0x44 = state.header_0x44.buffer;
        let elements_base = state.elements_0x0c.as_ptr() as usize;
        destroy_icon_set_object(
            &mut state,
            global_buffer,
            0x4444,
            &icon_set_hooks(),
            recording_free,
        );
        // The whole teardown as one event log: the global buffer
        // release and the global zeroing first, the helper, the
        // file release, the header buffer, the word-named block
        // at offset 0x3c, and the four elements in REVERSE order
        // (the shared element iterator steps backwards).
        assert_eq!(
            events(),
            vec![
                format!("free:{}", global_buffer as usize),
                "zero_globals".to_string(),
                "helper".to_string(),
                format!("free:{}", file as usize),
                format!("free:{}", buffer_0x44 as usize),
                format!("free:{}", 0x1122_3344_usize),
                format!("elem:{}", elements_base + 24),
                format!("elem:{}", elements_base + 16),
                format!("elem:{}", elements_base + 8),
                format!("elem:{}", elements_base),
            ]
        );
        // The word at 0x3c and both word fields were stored zero;
        // the neighbouring reserved byte kept its value.
        assert_eq!(state.ptr_0x3c, 0);
        assert_eq!(state.field_0x40, 0);
        assert_eq!(state.field_0x42, 0);
        assert_eq!(state.reserved_0x2c[0x0f], 0xA5);
        // The file slot is never written by the teardown.
        assert_eq!(state.file_ptr, file);
        // The header took its table word and was cleared.
        assert_eq!(state.header_0x44.vtable, 0x4444);
        assert!(state.header_0x44.buffer.is_null());
        assert_eq!(state.header_0x44.size, 0);
        assert_eq!(state.header_0x44.capacity, 0);
    }

    #[test]
    fn icon_set_releases_globals_and_file_even_when_null() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = IconSetObjectState::new();
        state.field_0x40 = 0x1234;
        state.field_0x42 = 0x5678;
        let elements_base = state.elements_0x0c.as_ptr() as usize;
        destroy_icon_set_object(
            &mut state,
            ptr::null_mut(),
            0x4444,
            &icon_set_hooks(),
            recording_free,
        );
        // The global release and the file release are
        // unconditional: both run with a null block. The word at
        // 0x3c is zero, so no release is recorded for it, but
        // its zero stores still ran (asserted below), and the
        // elements are still torn down in reverse order.
        assert_eq!(
            events(),
            vec![
                "free:0".to_string(),
                "zero_globals".to_string(),
                "helper".to_string(),
                "free:0".to_string(),
                format!("elem:{}", elements_base + 24),
                format!("elem:{}", elements_base + 16),
                format!("elem:{}", elements_base + 8),
                format!("elem:{}", elements_base),
            ]
        );
        assert_eq!(state.ptr_0x3c, 0);
        assert_eq!(state.field_0x40, 0);
        assert_eq!(state.field_0x42, 0);
        assert_eq!(state.header_0x44.vtable, 0x4444);
    }

    #[test]
    fn icon_set_word_stores_keep_neighbouring_fields() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset_events();
        let mut state = IconSetObjectState::new();
        state.ptr_0x3c = 0xAABB_CCDD;
        state.field_0x40 = 0xFFFF;
        state.field_0x42 = 0xFFFF;
        // Neighbours of the three stored words: the reserved
        // byte just before offset 0x3c, and the header just
        // after offset 0x44, whose size and capacity must
        // survive because its buffer is null.
        state.reserved_0x2c[0x0f] = 0x5A;
        state.header_0x44.size = 7;
        state.header_0x44.capacity = 9;
        destroy_icon_set_object(
            &mut state,
            ptr::null_mut(),
            0x4444,
            &icon_set_hooks(),
            recording_free,
        );
        // The block named by the word at 0x3c was released with
        // exactly that word value.
        assert!(events().contains(&format!("free:{}", 0xAABB_CCDD_usize)));
        // All three stores landed at their own widths: the word
        // at 0x3c and both word fields are zero, and nothing
        // around them changed.
        assert_eq!(state.ptr_0x3c, 0);
        assert_eq!(state.field_0x40, 0);
        assert_eq!(state.field_0x42, 0);
        assert_eq!(state.reserved_0x2c[0x0f], 0x5A);
        assert_eq!(state.header_0x44.size, 7);
        assert_eq!(state.header_0x44.capacity, 9);
    }
}
