//! Bundle B096, part 3: stream save/load bodies of the
//! 0x00CA staging block.
//!
//! The stream objects of the original are modelled as seam
//! function pointers gathered in one table per body family;
//! the call order, sizes and branch structure follow the
//! ledger traces exactly. Type-tag words written to the
//! stream are value seams (their contents live in the
//! original's data section).

use std::ptr;

/// Writer seam set for the save bodies: `save_one` writes one
/// element of the pointed-to value, `write` writes a raw run.
pub struct SaveSeams {
    pub save_one: fn(*mut u8, *const u8),
    pub write: fn(*mut u8, *const u8, u32, u32),
}

// ---------------------------------------------------------------------------
// Line 235: multi-array save (VA 0090fb20).
// ---------------------------------------------------------------------------

/// Owner of the arrays saved by line 235.
#[repr(C)]
pub struct MultiArraySave {
    pub _pad_0x00: [u8; 0x08],
    pub count_0x08: u32,
    pub count_0x0c: u32,
    pub count_0x10: u32,
    pub arr_0x14: *const u8,
    pub arr_0x18: *const u8,
    pub alt_0x20: *const u8,
    pub arr_0x24: *const u8,
}

/// The stream wrapper: the underlying writer sits at 0x250.
#[repr(C)]
pub struct SaveStream {
    pub _pad_0x00: [u8; 0x250],
    pub writer: *mut u8,
}

/// Saves, in trace order: count at 0x08 (one element), the
/// 0x14 array with `count*8` and tag A; count at 0x0c; the
/// boolean `alt != 0`; then either the 0x18 array with
/// `count0c*12` and tag B (when the boolean is false) or the
/// 0x20 array with `count0c*6` and a 2-valued tag word (when
/// true); finally count at 0x10 and the 0x24 array with
/// `count10*12` and tag B.
pub unsafe fn multi_array_save(
    this: *const MultiArraySave,
    stream: *const SaveStream,
    tag_a: u32,
    tag_b: u32,
    seams: &SaveSeams,
) {
    unsafe {
        let writer = (*stream).writer;
        (seams.save_one)(writer, ptr::addr_of!((*this).count_0x08) as *const u8);
        (seams.write)(writer, (*this).arr_0x14, (*this).count_0x08 * 8, tag_a);
        (seams.save_one)(writer, ptr::addr_of!((*this).count_0x0c) as *const u8);
        let v: u8 = ((*this).alt_0x20 != ptr::null_mut()) as u8;
        (seams.save_one)(writer, ptr::addr_of!(v));
        if v == 0 {
            (seams.write)(writer, (*this).arr_0x18, (*this).count_0x0c * 12, tag_b);
        } else {
            let cs: u8 = 2;
            (seams.write)(writer, (*this).alt_0x20, (*this).count_0x0c * 6, cs as u32);
        }
        (seams.save_one)(writer, ptr::addr_of!((*this).count_0x10) as *const u8);
        (seams.write)(writer, (*this).arr_0x24, (*this).count_0x10 * 12, tag_b);
    }
}

// ---------------------------------------------------------------------------
// Line 236: geometry stream load (VA 0090fc70).
// ---------------------------------------------------------------------------

/// Triangle record: two words modelled (the rest is opaque).
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LoadTriangle {
    pub verts01: u32,
    pub vert2_welding: u32,
}

/// Old-format triangle record read one by one.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct OldTriangle {
    pub tri: LoadTriangle,
}

/// Geometry data owner loaded by line 236.
#[repr(C)]
pub struct GeometryLoad {
    pub triangles: *mut LoadTriangle,
    pub triangle_count: u32,
    pub vertices: *mut u8,
    pub vertex_count: u32,
    pub normals: *mut u8,
    pub normal_count: u16,
}

/// Stream state for line 236: format version, flags and the
/// function-pointer read entry.
#[repr(C)]
pub struct GeometryStream {
    pub format_version: u32,
    pub stream_flags: u32,
    pub read_fn: fn(*mut u8, *mut u8, u32, *mut u32, u32) -> u32,
    pub underlying: *mut u8,
}

/// Seams for the geometry load body.
pub struct GeometryLoadSeams {
    pub load_count: fn(*mut u8, &mut u32),
    pub load_count16: fn(*mut u8, &mut u16),
    pub binary_read: fn(*mut u8, *mut u8, u32, u32, u32),
    pub alloc_triangles: fn(u32) -> *mut LoadTriangle,
    pub alloc_bytes: fn(u32, u32) -> *mut u8,
}

/// Loads triangles (old per-record path below version 0x21,
/// one bulk read otherwise), then vertices (version 0x22 and
/// up first performs the one-byte function-pointer read whose
/// result is added to the stream flags), then normals.
pub unsafe fn geometry_load(
    this: *mut GeometryLoad,
    stream: *mut GeometryStream,
    tri_tag: u32,
    vert_tag: u32,
    seams: &GeometryLoadSeams,
) {
    unsafe {
        let underlying = (*stream).underlying;
        (seams.load_count)(underlying, &mut (*this).triangle_count);
        (*this).triangles = (seams.alloc_triangles)((*this).triangle_count);
        if (*stream).format_version < 0x21 {
            let mut i: u32 = 0;
            while i < (*this).triangle_count {
                let mut old = OldTriangle::default();
                (seams.binary_read)(
                    underlying,
                    ptr::addr_of_mut!(old) as *mut u8,
                    std::mem::size_of::<OldTriangle>() as u32,
                    tri_tag,
                    7,
                );
                let tri = &mut *(*this).triangles.add(i as usize);
                tri.verts01 = old.tri.verts01;
                tri.vert2_welding = old.tri.vert2_welding;
                i += 1;
            }
        } else {
            (seams.binary_read)(
                underlying,
                (*this).triangles as *mut u8,
                (*this).triangle_count * (std::mem::size_of::<LoadTriangle>() as u32),
                tri_tag,
                4,
            );
        }
        (seams.load_count)(underlying, &mut (*this).vertex_count);
        if (*stream).format_version >= 0x22 {
            let mut unused: u8 = 0;
            let mut size: u32 = 1;
            let read = ((*stream).read_fn)(
                underlying,
                ptr::addr_of_mut!(unused),
                1,
                &mut size,
                1,
            );
            (*stream).stream_flags += read;
            let verts = (seams.alloc_bytes)((*this).vertex_count, 16);
            let bytes = (*this).vertex_count * 16;
            (*this).vertices = verts;
            (seams.binary_read)(underlying, verts, bytes, vert_tag, 1);
        } else {
            let verts = (seams.alloc_bytes)((*this).vertex_count, 16);
            let bytes = (*this).vertex_count * 16;
            (*this).vertices = verts;
            (seams.binary_read)(underlying, verts, bytes, vert_tag, 1);
        }
        (seams.load_count16)(underlying, &mut (*this).normal_count);
        (*this).normals = (seams.alloc_bytes)((*this).normal_count as u32, 12);
        (seams.binary_read)(
            underlying,
            (*this).normals,
            ((*this).normal_count as u32) * 12,
            vert_tag,
            1,
        );
    }
}

// ---------------------------------------------------------------------------
// Line 246: base call plus virtual-14 offset result (VA 00910dc0).
// ---------------------------------------------------------------------------

/// Output record: the computed pointer lands at offset 0x04.
#[repr(C)]
pub struct OffsetOut {
    pub _word_0x00: usize,
    pub result_0x04: *mut u8,
}

/// Owner whose word at 0x08 may hold the virtual object.
#[repr(C)]
pub struct OffsetOwner {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *mut u8,
}

/// Runs the base call, then — when the owner and its inner
/// object are non-null and the virtual-14 result is non-null —
/// the result is that pointer minus 0x10, else 0. The result
/// is stored into the output and returned.
pub unsafe fn offset_result(
    this: *mut OffsetOwner,
    out: *mut OffsetOut,
    base_call: fn(*mut u8, *mut OffsetOut),
    v14: fn(*mut u8) -> *mut u8,
) -> *mut u8 {
    unsafe {
        base_call(this as *mut u8, out);
        let mut r: *mut u8 = ptr::null_mut();
        if !this.is_null() && !(*this).inner_0x08.is_null() {
            let p = v14((*this).inner_0x08);
            if !p.is_null() {
                r = p.sub(0x10);
            }
        }
        (*out).result_0x04 = r;
        r
    }
}

// ---------------------------------------------------------------------------
// Line 255: single-object save (VA 00911820).
// ---------------------------------------------------------------------------

/// Owner saved by line 255.
#[repr(C)]
pub struct SingleSave {
    pub _pad_0x00: [u8; 0x08],
    pub inner_0x08: *mut InnerSave,
}

/// Inner record: three saved words.
#[repr(C)]
pub struct InnerSave {
    pub _pad_0x00: [u8; 0x84],
    pub word_0x84: i32,
    pub _pad_0x88: [u8; 0x08],
    pub word_0x90: u32,
    pub _pad_0x94: [u8; 0x0c],
    pub word_0xa0: u32,
}

/// Runs: virtual-45 producing an output token, reads the
/// inner pointer, the stream base call, saves the 0xa0 word,
/// saves the 0x90 word, passes the 0x84 word to the stream's
/// link entry, then runs virtual-41 on the token.
pub unsafe fn single_save(
    this: *const SingleSave,
    stream: *mut u8,
    writer: *mut u8,
    v45: fn(*mut u8) -> *mut u8,
    base_call: fn(*mut u8),
    save_one: fn(*mut u8, *const u8),
    stream_link: fn(*mut u8, i32),
    v41: fn(*mut u8),
) {
    unsafe {
        let out = v45(this as *mut u8);
        let m = (*this).inner_0x08;
        base_call(stream);
        let f = (*m).word_0xa0;
        save_one(writer, ptr::addr_of!(f) as *const u8);
        save_one(writer, ptr::addr_of!((*m).word_0x90) as *const u8);
        stream_link(stream, (*m).word_0x84);
        v41(out);
    }
}

// ---------------------------------------------------------------------------
// Line 284: wrapper save (VA 0091bcd0).
// ---------------------------------------------------------------------------

/// User data of the line 284 wrapper.
#[repr(C)]
pub struct WrapperData {
    pub pointer: *mut u8,
    pub value: f32,
}

/// Runs the base save, then the pointer save and the float
/// save in that order.
pub unsafe fn wrapper_save(
    this: *mut u8,
    stream: *mut u8,
    user_data: *const WrapperData,
    base_save: fn(*mut u8, *mut u8),
    save_pointer: fn(*mut u8, *mut u8),
    save_float: fn(*mut u8, f32),
) {
    unsafe {
        base_save(this, stream);
        save_pointer(stream, (*user_data).pointer);
        save_float(stream, (*user_data).value);
    }
}

// ---------------------------------------------------------------------------
// Line 293: chained offset computation (VA 00921ba0).
// ---------------------------------------------------------------------------

/// Source record read by line 293.
#[repr(C)]
pub struct ChainSource {
    pub f_0x10: f32,
    pub f_0x14: f32,
    pub f_0x18: f32,
    pub f_0x20: f32,
    pub f_0x24: f32,
    pub f_0x28: f32,
    pub f_0x2c: f32,
    pub _pad_0x30: [u8; 0x28],
    pub f_0x58: f32,
    pub f_0x60: f32,
}

/// Output record written by line 293.
#[repr(C)]
pub struct ChainOut {
    pub _pad_0x00: [u8; 0x10],
    pub vec_0x10: [f32; 4],
    pub w_0x20: f32,
    pub w_0x24: f32,
    pub w_0x28: f32,
    pub w_0x2c: f32,
    pub _pad_0x30: [u8; 0x10],
    pub w_0x40: f32,
}

/// Runs the base offset call, then follows the two-step chain
/// from the word at 0x08; when both links are non-null the
/// output fields are filled in trace order.
pub unsafe fn chained_offsets(
    this: *mut u8,
    inner_0x08: *mut u8,
    out: *mut ChainOut,
    base_call: fn(*mut u8, *mut ChainOut),
    step_a: fn(*mut u8) -> *mut u8,
    step_b: fn(*mut u8) -> *const ChainSource,
) {
    unsafe {
        base_call(this, out);
        if !inner_0x08.is_null() {
            let a = step_a(inner_0x08);
            if !a.is_null() {
                let b = step_b(a);
                if !b.is_null() {
                    (*out).w_0x2c = (*b).f_0x58 + (*b).f_0x18;
                    (*out).w_0x28 = (*b).f_0x18 - (*b).f_0x58;
                    (*out).vec_0x10 = [(*b).f_0x20, (*b).f_0x24, (*b).f_0x28, (*b).f_0x2c];
                    (*out).w_0x20 = (*b).f_0x10;
                    (*out).w_0x24 = (*b).f_0x14;
                    (*out).w_0x40 = (*b).f_0x60;
                }
            }
        }
    }
}

