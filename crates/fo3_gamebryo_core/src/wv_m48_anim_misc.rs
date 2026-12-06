//! Factories, clones, deleting destructors and stream
//! save/load sequences from the animation library. Allocation
//! is modelled by constructing the value; member copying,
//! destruction and stream operations that belong to separate
//! work rows are reached through seam closures, in exactly the
//! order the original bodies call them.

/// A freshly created multi-target transform controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MultiTargetTransformController {
    pub initialised: bool,
}

pub fn create_multi_target_transform_controller() -> MultiTargetTransformController {
    MultiTargetTransformController { initialised: true }
}

/// A freshly created transform controller object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TransformControllerObject {
    pub initialised: bool,
}

pub fn create_transform_controller_object() -> TransformControllerObject {
    TransformControllerObject { initialised: true }
}

/// A freshly created spline component float object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SplineComponentFloatObject {
    pub initialised: bool,
}

pub fn create_spline_component_float_object() -> SplineComponentFloatObject {
    SplineComponentFloatObject { initialised: true }
}

/// A freshly created point interpolator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PointInterpolatorObject {
    pub initialised: bool,
}

pub fn create_point_interpolator() -> PointInterpolatorObject {
    PointInterpolatorObject { initialised: true }
}

/// A freshly created string palette object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StringPaletteObject {
    pub initialised: bool,
}

pub fn create_string_palette_object() -> StringPaletteObject {
    StringPaletteObject { initialised: true }
}

/// An array of geometry morpher update tasks, created with the
/// requested element count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MorpherUpdateTask {
    pub initialised: bool,
}

pub fn create_morpher_update_task_array(count: u32) -> Vec<MorpherUpdateTask> {
    vec![
        MorpherUpdateTask { initialised: true };
        count as usize
    ]
}

/// Generic clone shape shared by several interpolator and
/// controller bodies: a fresh destination is created, the
/// source's member data is copied into it through the seam,
/// and the destination is returned.
pub fn clone_by_member_copy<T: Default>(
    copy_members: &mut dyn FnMut(&mut T),
) -> T {
    let mut dest = T::default();
    copy_members(&mut dest);
    dest
}

/// Deleting-destructor shape for transform data: the destroy
/// step runs first; when flag bit 0 is set the storage is then
/// released with size 0x2c. The object marker is returned.
pub fn destroy_transform_data(
    flags: u32,
    destroy: &mut dyn FnMut(),
    release: &mut dyn FnMut(u32),
) -> bool {
    destroy();
    if flags & 1 != 0 {
        release(0x2c);
    }
    true
}

/// Deleting-destructor shape for a controller sequence: the
/// base destroy step runs first; when flag bit 0 is set the
/// storage is then released with size 0x74.
pub fn destroy_controller_sequence(
    flags: u32,
    destroy: &mut dyn FnMut(),
    release: &mut dyn FnMut(u32),
) -> bool {
    destroy();
    if flags & 1 != 0 {
        release(0x74);
    }
    true
}

/// Deleting-destructor shape for a key-based interpolator: the
/// initialise step runs first; when flag bit 0 is set the
/// storage is then released with size 0xc.
pub fn destroy_key_based_interpolator(
    flags: u32,
    initialise: &mut dyn FnMut(),
    release: &mut dyn FnMut(u32),
) -> bool {
    initialise();
    if flags & 1 != 0 {
        release(0xc);
    }
    true
}

/// Deleting-destructor shape for a point interpolator: the held
/// position data's reference is released first when present,
/// the base destroy step runs next, and when flag bit 0 is set
/// the storage is released with size 0x20.
pub fn destroy_point_interpolator(
    has_position_data: bool,
    flags: u32,
    release_data_ref: &mut dyn FnMut(),
    destroy: &mut dyn FnMut(),
    release: &mut dyn FnMut(u32),
) -> bool {
    if has_position_data {
        release_data_ref();
    }
    destroy();
    if flags & 1 != 0 {
        release(0x20);
    }
    true
}

/// Blend quaternion save sequence: the base interpolator save
/// runs first, then the quaternion member's save.
pub fn save_blend_quaternion(
    save_base: &mut dyn FnMut(),
    save_quaternion: &mut dyn FnMut(),
) {
    save_base();
    save_quaternion();
}

/// Point interpolator save sequence: the base save runs first,
/// then the colour member's save, then the link identifier for
/// the stored target is saved.
pub fn save_point_interpolator(
    save_base: &mut dyn FnMut(),
    save_colour: &mut dyn FnMut(),
    save_link: &mut dyn FnMut(),
) {
    save_base();
    save_colour();
    save_link();
}

/// Registers the streamable sub-object four bytes into the
/// holder with the stream.
pub fn register_streamable_sub_object(register: &mut dyn FnMut(u32)) {
    register(4);
}

/// Transform controller load sequence: the base load runs
/// first; when the stream version is below 0x0a010068 the
/// stream state is reset.
pub fn load_transform_controller(stream_version: u32, load_base: &mut dyn FnMut(), reset_state: &mut dyn FnMut()) {
    load_base();
    if stream_version < 0x0a01_0068 {
        reset_state();
    }
}

/// Sequence entry release: a non-null pointer is handed to the
/// entry object with the constants 9 and -1; a null pointer
/// does nothing.
pub fn release_sequence_entry(pointer: usize, release_entry: &mut dyn FnMut(usize, i32, i32)) {
    if pointer != 0 {
        release_entry(pointer, 9, -1);
    }
}

/// Viewer strings for a blend transform interpolator: the base
/// strings are gathered first, then the looked-up name string
/// is appended.
pub fn gather_blend_transform_viewer_strings(
    gather_base: &mut dyn FnMut(),
    look_up_name: &mut dyn FnMut() -> String,
    strings: &mut Vec<String>,
) {
    gather_base();
    let name = look_up_name();
    strings.push(name);
}

/// Text key load sequence: the base load runs first, the key
/// count is read, and each key is loaded in index order.
pub fn load_text_keys(
    load_base: &mut dyn FnMut(),
    read_count: &mut dyn FnMut() -> u32,
    load_key: &mut dyn FnMut(u32),
) -> u32 {
    load_base();
    let count = read_count();
    let mut index = 0;
    while index < count {
        load_key(index);
        index += 1;
    }
    count
}

/// An animation note load that forwards to the base note load
/// and returns its result.
pub fn load_animation_note(load_base: &mut dyn FnMut() -> bool) -> bool {
    load_base()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factories_create_initialised_values() {
        assert!(create_multi_target_transform_controller().initialised);
        assert!(create_transform_controller_object().initialised);
        assert!(create_point_interpolator().initialised);
        assert_eq!(create_morpher_update_task_array(3).len(), 3);
        assert_eq!(create_morpher_update_task_array(0).len(), 0);
    }

    #[test]
    fn deleting_destructors_match() {
        let mut released = Vec::new();
        destroy_transform_data(1, &mut || {}, &mut |size| released.push(size));
        assert_eq!(released, vec![0x2c]);
        let mut released = Vec::new();
        destroy_transform_data(0, &mut || {}, &mut |size| released.push(size));
        assert!(released.is_empty());
        let order = std::cell::RefCell::new(Vec::new());
        destroy_point_interpolator(
            true,
            1,
            &mut || order.borrow_mut().push("data"),
            &mut || order.borrow_mut().push("destroy"),
            &mut |_| order.borrow_mut().push("release"),
        );
        assert_eq!(*order.borrow(), vec!["data", "destroy", "release"]);
    }

    #[test]
    fn save_and_load_sequences_match() {
        let order = std::cell::RefCell::new(Vec::new());
        save_blend_quaternion(
            &mut || order.borrow_mut().push(1),
            &mut || order.borrow_mut().push(2),
        );
        assert_eq!(*order.borrow(), vec![1, 2]);
        let mut resets = 0;
        load_transform_controller(0x0a01_0067, &mut || {}, &mut || resets += 1);
        assert_eq!(resets, 1);
        load_transform_controller(0x0a01_0068, &mut || {}, &mut || resets += 1);
        assert_eq!(resets, 1);
        let mut keys = Vec::new();
        let count = load_text_keys(&mut || {}, &mut || 3, &mut |i| keys.push(i));
        assert_eq!(count, 3);
        assert_eq!(keys, vec![0, 1, 2]);
    }
}
