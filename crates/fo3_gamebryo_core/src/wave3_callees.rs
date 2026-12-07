//! Wave-3 blocker callees: bodies whose layouts were element-confirmed from
//! the canon text in this wave.

use crate::wave2_callees_a::SmallStringState;

/// Owner with a 3-component float vector at offsets 0x1C, 0x20, 0x24.
#[repr(C)]
pub struct VectorMagnitudeOwner {
    pub words_00_18: [u32; 7],
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Returns sqrt(x*x + y*y + z*z): the sum is computed in single precision,
/// the square root in double precision, and the result truncated back to
/// single precision, matching the canon evaluation.
pub fn vector_magnitude(owner: &VectorMagnitudeOwner) -> f32 {
    let square = owner.x * owner.x + owner.y * owner.y + owner.z * owner.z;
    (square as f64).sqrt() as f32
}

/// Owner with a flag byte at offset 0x10.
#[repr(C)]
pub struct FlagByteOwner {
    pub pad_00_0f: [u8; 16],
    pub flag: u8,
}

/// Returns the flag byte widened to int.
pub fn flag_byte(owner: &FlagByteOwner) -> i32 {
    owner.flag as i32
}

/// A 3-component point.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Transforms each source point by the 3x3 matrix plus translation into the
/// destination array, preserving the canon summation order per component.
pub fn transform_points(
    matrix: &[f32; 9],
    translation: &[f32; 3],
    source: &[Point3],
    destination: &mut [Point3],
) {
    let count = source.len();
    let mut i = 0usize;
    while i < count {
        let s = source[i];
        let d = &mut destination[i];
        d.x = matrix[0] * s.x + translation[0] + matrix[1] * s.y + s.z * matrix[2];
        d.y = matrix[3] * s.x + translation[1] + matrix[4] * s.y + matrix[5] * s.z;
        d.z = matrix[6] * s.x + translation[2] + s.y * matrix[7] + matrix[8] * s.z;
        i += 1;
    }
}

/// If the model pointer and the flag are both non-zero, invokes the model's
/// tail sub-object call with the flag, the form obtained by casting the
/// model, and the model's computed value, in that argument order.
pub unsafe fn model_tail_dispatch(
    model: *mut u8,
    flag: i32,
    cast_to_form: unsafe fn(*mut u8) -> *mut u8,
    compute_value: unsafe fn(*mut u8) -> i32,
    tail_call: unsafe fn(*mut u8, i32, *mut u8, i32),
) {
    if !model.is_null() && flag != 0 {
        tail_call(model, flag, cast_to_form(model), compute_value(model));
    }
}

/// Owner holding a controller pointer at offset 0x184.
pub const CONTROLLER_PTR_OFFSET: usize = 0x184;

/// If the controller pointer is non-null, returns its query result;
/// otherwise returns 0.
pub unsafe fn controller_query(
    owner: *const u8,
    query: unsafe fn(*mut u8) -> i32,
) -> i32 {
    let controller = std::ptr::read_unaligned(owner.add(CONTROLLER_PTR_OFFSET) as *const *mut u8);
    if !controller.is_null() {
        return query(controller);
    }
    0
}

/// Owner of a scaled value: base float at 0x38, form pointer at 0x1C.
pub const SCALED_FORM_PTR_OFFSET: usize = 0x1c;
pub const SCALED_BASE_OFFSET: usize = 0x38;
/// Form layout: type byte at offset 4, scale floats at 0x13C and 0x1D4.
pub const FORM_TYPE_OFFSET: usize = 4;
pub const FORM_SCALE_TYPE_2B_OFFSET: usize = 0x13c;
pub const FORM_SCALE_TYPE_2A_OFFSET: usize = 0x1d4;
pub const FORM_TYPE_2A: u8 = 0x2a;
pub const FORM_TYPE_2B: u8 = 0x2b;

/// Returns the base value, multiplied by the form's scale when a form is
/// present and its type byte selects one of the two scale fields.
pub unsafe fn scaled_value(owner: *const u8) -> f32 {
    let mut result = *(owner.add(SCALED_BASE_OFFSET) as *const f32);
    let form = std::ptr::read_unaligned(owner.add(SCALED_FORM_PTR_OFFSET) as *const *mut u8);
    if !form.is_null() {
        match *(form.add(FORM_TYPE_OFFSET)) {
            FORM_TYPE_2A => {
                result *= *(form.add(FORM_SCALE_TYPE_2A_OFFSET) as *const f32);
            }
            FORM_TYPE_2B => {
                result *= *(form.add(FORM_SCALE_TYPE_2B_OFFSET) as *const f32);
            }
            _ => {}
        }
    }
    result
}

/// Owner with an embedded list at offset 0x40 whose first element carries an
/// int field at offset 4.
pub const FIRST_LIST_OFFSET: usize = 0x40;
pub const FIRST_VALUE_OFFSET: usize = 4;

/// Returns the address of the first list element's value field when the list
/// yields an element; otherwise returns the owner's fallback virtual result.
pub unsafe fn first_value_address(
    owner: *mut u8,
    list_first: unsafe fn(*mut u8) -> *mut u8,
    fallback: unsafe fn(*mut u8) -> *mut i32,
) -> *mut i32 {
    let result = list_first(owner.add(FIRST_LIST_OFFSET));
    if !result.is_null() {
        return result.add(FIRST_VALUE_OFFSET) as *mut i32;
    }
    fallback(owner)
}

/// Reader layout for the named-text load: stored length at offset 0x25C.
pub const READER_LENGTH_OFFSET: usize = 0x25c;
/// Object layout for the named-text load: text string at offset 4.
pub const TEXT_OBJECT_TEXT_OFFSET: usize = 4;
/// The chunk id that selects the text path ('FULL').
pub const TEXT_CHUNK_ID: u32 = 0x4c4c_5546;

/// Loads a named text string from the reader when both pointers are non-null
/// and the reader's current chunk id is the text chunk: with a non-zero
/// stored length, reads that many bytes into a scratch buffer and assigns
/// them to the object's text; with a zero length, clears the text (freeing
/// its buffer through the heap first when present).
#[allow(clippy::too_many_arguments)]
pub unsafe fn load_named_text(
    object: *mut u8,
    reader: *mut u8,
    heap: *mut u8,
    chunk_id: unsafe fn(*mut u8) -> u32,
    read_into: unsafe fn(*mut u8, *mut u8, i32),
    heap_alloc: unsafe fn(*mut u8, u32) -> *mut u8,
    heap_free: unsafe fn(*mut u8, *mut u8),
) {
    if !reader.is_null() && !object.is_null() && chunk_id(reader) == TEXT_CHUNK_ID {
        let text = &mut *(object.add(TEXT_OBJECT_TEXT_OFFSET) as *mut SmallStringState);
        let length = *(reader.add(READER_LENGTH_OFFSET) as *const u32);
        if length != 0 {
            let mut buffer = vec![0u8; length as usize];
            read_into(reader, buffer.as_mut_ptr(), 0);
            text.assign_text(
                buffer.as_ptr(),
                0,
                |n| heap_alloc(heap, n),
                |p| heap_free(heap, p),
            );
        } else {
            if !text.buffer.is_null() {
                heap_free(heap, text.buffer);
            }
            text.buffer = std::ptr::null_mut();
            text.capacity = 0;
            text.length = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magnitude_matches() {
        let owner = VectorMagnitudeOwner { words_00_18: [0; 7], x: 3.0, y: 4.0, z: 0.0 };
        assert_eq!(vector_magnitude(&owner), 5.0);
        let zero = VectorMagnitudeOwner { words_00_18: [0; 7], x: 0.0, y: 0.0, z: 0.0 };
        assert_eq!(vector_magnitude(&zero), 0.0);
    }

    #[test]
    fn flag_byte_widens() {
        let owner = FlagByteOwner { pad_00_0f: [0; 16], flag: 0x7f };
        assert_eq!(flag_byte(&owner), 0x7f);
    }

    #[test]
    fn transform_identity_and_scale() {
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let src = [Point3 { x: 1.0, y: 2.0, z: 3.0 }];
        let mut dst = [Point3::default()];
        transform_points(&identity, &[10.0, 20.0, 30.0], &src, &mut dst);
        assert_eq!(dst[0], Point3 { x: 11.0, y: 22.0, z: 33.0 });
    }

    #[test]
    fn scaled_value_forms() {
        unsafe {
            let mut form = vec![0u8; 0x1d8];
            let mut owner = vec![0u8; 0x40];
            *(owner.as_mut_ptr().add(SCALED_BASE_OFFSET) as *mut f32) = 2.0;
            assert_eq!(scaled_value(owner.as_ptr()), 2.0);
            *(form.as_mut_ptr().add(FORM_TYPE_OFFSET)) = FORM_TYPE_2A;
            *(form.as_mut_ptr().add(FORM_SCALE_TYPE_2A_OFFSET) as *mut f32) = 3.0;
            std::ptr::write_unaligned(
                owner.as_mut_ptr().add(SCALED_FORM_PTR_OFFSET) as *mut *mut u8,
                form.as_mut_ptr(),
            );
            assert_eq!(scaled_value(owner.as_ptr()), 6.0);
            *(form.as_mut_ptr().add(FORM_TYPE_OFFSET)) = FORM_TYPE_2B;
            *(form.as_mut_ptr().add(FORM_SCALE_TYPE_2B_OFFSET) as *mut f32) = 4.0;
            assert_eq!(scaled_value(owner.as_ptr()), 8.0);
            *(form.as_mut_ptr().add(FORM_TYPE_OFFSET)) = 0x10;
            assert_eq!(scaled_value(owner.as_ptr()), 2.0);
        }
    }

    static mut ELEM: *mut u8 = std::ptr::null_mut();

    #[test]
    fn first_value_paths() {
        unsafe fn first_some(_: *mut u8) -> *mut u8 {
            unsafe { ELEM }
        }
        unsafe fn first_none(_: *mut u8) -> *mut u8 {
            std::ptr::null_mut()
        }
        unsafe fn fb(owner: *mut u8) -> *mut i32 {
            owner as *mut i32
        }
        unsafe {
            let mut elem = vec![0u8; 8];
            *(elem.as_mut_ptr().add(4) as *mut i32) = 42;
            ELEM = elem.as_mut_ptr();
            let mut owner = vec![0u8; 0x48];
            let r = first_value_address(owner.as_mut_ptr(), first_some, fb);
            assert_eq!(r, elem.as_mut_ptr().add(4) as *mut i32);
            assert_eq!(*r, 42);
            let r2 = first_value_address(owner.as_mut_ptr(), first_none, fb);
            assert_eq!(r2, owner.as_mut_ptr() as *mut i32);
        }
    }
}
