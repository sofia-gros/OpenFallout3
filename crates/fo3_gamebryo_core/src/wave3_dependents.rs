//! Wave-3 dependent rows whose blocker callees were drafted in this wave.

use crate::wave3_callees::{first_value_address, Point3};

/// Performs the one-time initialization registration call: the init object
/// receives three table pointers interleaved with fixed integer arguments
/// (six zeros, then the second table, the constant 12, the third table, and
/// two zeros), in the canon argument order.
pub unsafe fn run_init_registration(
    table_a: *mut u8,
    table_b: *mut u8,
    table_c: *mut u8,
    register: unsafe fn(
        *mut u8,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        *mut u8,
        i32,
        *mut u8,
        i32,
        i32,
    ),
) {
    register(table_a, 0, 0, 0, 0, 0, 0, table_b, 12, table_c, 0, 0);
}

/// Seams for the reference-position query. All function pointers are the
/// canon callees, supplied by the caller.
pub struct RefPositionSeams {
    /// Returns the current process object, or null.
    pub current_process: unsafe fn() -> *mut u8,
    /// Returns the process mode (queried again for the dispatch, as in canon).
    pub process_mode: unsafe fn(*mut u8) -> i32,
    /// Returns the process's base object.
    pub base_object: unsafe fn(*mut u8) -> *mut u8,
    /// Returns the base object's reference.
    pub base_ref: unsafe fn(*mut u8) -> *mut u8,
    /// Returns the process's own reference (mode 0 path).
    pub process_ref: unsafe fn(*mut u8) -> *mut u8,
    /// Returns the reference's linked target (mode 6 path).
    pub ref_link_target: unsafe fn(*mut u8) -> *mut u8,
    /// Copies out the position of the given reference.
    pub position_of: unsafe fn(*mut u8) -> Point3,
    /// The reference's virtual position query (mode 3 path).
    pub ref_position_virtual: unsafe fn(*mut u8) -> Point3,
    /// The link's owner query: returns the owner it points back to.
    pub link_owner: unsafe fn(*mut u8) -> *mut u8,
    /// The link's target reference query.
    pub link_target_ref: unsafe fn(*mut u8) -> *mut u8,
    /// Returns the base object's first cell coordinate.
    pub cell_x: unsafe fn(*mut u8) -> i32,
    /// Returns the base object's second cell coordinate.
    pub cell_y: unsafe fn(*mut u8) -> i32,
    /// Returns the first element of the reference's embedded list.
    pub list_first: unsafe fn(*mut u8) -> *mut u8,
    /// The reference's fallback virtual for the value-address query.
    pub value_fallback: unsafe fn(*mut u8) -> *mut i32,
}

/// Owner layout for the reference-position query: cell flag word at 0x20
/// (on the base object: the flag word at 0x24), partner pointer at 0x9C.
pub const OWNER_MARKER_OFFSET: usize = 0x20;
pub const OWNER_PARTNER_OFFSET: usize = 0x9c;
pub const BASE_FLAGS_OFFSET: usize = 0x24;
pub const REF_LINK_OFFSET: usize = 0x60;

/// Computes the effective position for a reference: starts from the default
/// point, then follows the canon dispatch on the current process mode. The
/// mode is queried once for the early-out test and again for the dispatch,
/// exactly as in canon; the base object is likewise re-queried inside the
/// cell-coordinate fallback.
pub unsafe fn reference_position(
    owner: *mut u8,
    reference: *mut u8,
    default_point: Point3,
    player_reference: *mut u8,
    seams: &RefPositionSeams,
) -> Point3 {
    let current = (seams.current_process)();
    let mut result = default_point;
    if current.is_null() || (seams.process_mode)(current) == 2 {
        if !reference.is_null() {
            result = *(first_value_address(reference, seams.list_first, seams.value_fallback)
                as *const Point3);
        }
    } else {
        match (seams.process_mode)(current) {
            1 => {
                let base = (seams.base_object)(current);
                if !base.is_null() {
                    let r = (seams.base_ref)(base);
                    if !r.is_null() {
                        result = (seams.position_of)(r);
                    } else if *(base.add(BASE_FLAGS_OFFSET) as *const i32) & 1 == 0 {
                        result.x = ((seams.cell_x)((seams.base_object)(current)) << 12) as f32;
                        result.y = ((seams.cell_y)((seams.base_object)(current)) << 12) as f32;
                        result.z = 0.0;
                    }
                }
            }
            0 => {
                let p = (seams.process_ref)(current);
                if !p.is_null() {
                    result = (seams.position_of)(p);
                }
            }
            6 => {
                if !reference.is_null() {
                    let q = (seams.ref_link_target)(reference);
                    if !q.is_null() {
                        result = (seams.position_of)(q);
                    }
                }
            }
            3 => {
                if !reference.is_null() {
                    result = (seams.ref_position_virtual)(reference);
                }
            }
            4 | 5 => {
                let mut handled = false;
                if !reference.is_null() {
                    let link = std::ptr::read_unaligned(reference.add(REF_LINK_OFFSET) as *const *mut u8);
                    if !link.is_null() && (seams.link_owner)(link) == owner {
                        let t = (seams.link_target_ref)(link);
                        if !t.is_null() {
                            result = (seams.position_of)(t);
                        } else {
                            result = (seams.position_of)(reference);
                        }
                        handled = true;
                    }
                }
                if !handled
                    && reference == player_reference
                    && *(owner.add(OWNER_MARKER_OFFSET) as *const i32) == 0x1c
                {
                    let partner = std::ptr::read_unaligned(owner.add(OWNER_PARTNER_OFFSET) as *const *mut u8);
                    if !partner.is_null() {
                        result = (seams.position_of)(partner);
                    }
                }
            }
            _ => {}
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_registration_arg_order() {
        static mut SEEN: [i32; 9] = [0; 9];
        static mut TABLES: [*mut u8; 3] = [std::ptr::null_mut(); 3];
        unsafe fn reg(
            a: *mut u8,
            v1: i32,
            v2: i32,
            v3: i32,
            v4: i32,
            v5: i32,
            v6: i32,
            b: *mut u8,
            v7: i32,
            c: *mut u8,
            v8: i32,
            v9: i32,
        ) {
            unsafe {
                SEEN = [v1, v2, v3, v4, v5, v6, v7, v8, v9];
                TABLES = [a, b, c];
            }
        }
        unsafe {
            let mut x = vec![0u8; 4];
            let mut y = vec![0u8; 4];
            let mut z = vec![0u8; 4];
            run_init_registration(x.as_mut_ptr(), y.as_mut_ptr(), z.as_mut_ptr(), reg);
            assert_eq!(SEEN, [0, 0, 0, 0, 0, 0, 12, 0, 0]);
            assert_eq!(TABLES, [x.as_mut_ptr(), y.as_mut_ptr(), z.as_mut_ptr()]);
        }
    }
}
