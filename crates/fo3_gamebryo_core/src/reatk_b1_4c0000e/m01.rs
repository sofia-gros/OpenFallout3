//! Cell record chunk loader (canon body at 0x004d9470).
//!
//! Trace notes: the form-type byte is read first and a mismatch
//! returns false before anything else. The saved source is fetched
//! only when the file reports one. Then the begin-load seam fires and
//! chunks are consumed in a do/while loop driven by the file's
//! more-chunks predicate, dispatching on the four-character chunk id.
//! After the loop the end-load seam fires with `false` and the result
//! is true. All file operations are named seams; nothing is invented.

#[derive(Default)]
pub struct CellLoad {
    pub flags: u8,
    pub water_height: u32,
    pub lighting_template: u32,
    pub lighting_inheritance: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn load_cell_record(
    st: &mut CellLoad,
    form_type: u8,
    has_saved: bool,
    saved: Option<u32>,
    global_float: f32,
    ev: &mut dyn FnMut(&str),
    next_chunk: &mut dyn FnMut() -> u32,
    more_chunks: &mut dyn FnMut() -> bool,
    field_size: &mut dyn FnMut() -> u32,
    read_u32: &mut dyn FnMut() -> u32,
    read_byte: &mut dyn FnMut() -> u8,
    check_flag: &mut dyn FnMut() -> bool,
    env_enabled: &mut dyn FnMut() -> bool,
    image_present: &mut dyn FnMut() -> bool,
    exterior_present: &mut dyn FnMut() -> bool,
    interior_present: &mut dyn FnMut() -> bool,
) -> bool {
    if form_type != 0x39 {
        return false;
    }
    let saved_source = if has_saved { saved } else { None };
    ev("begin_load");
    loop {
        let chunk = next_chunk();
        match chunk {
            // EDID: allocate the field size, read with cap 512, set id.
            0x4449_4445 => {
                let _alloc_size = field_size();
                ev("read_chunk_text:512");
                ev("set_editor_id");
            }
            // OBND
            0x444e_424f => ev("load_bound"),
            // FULL
            0x4c4c_5546 => ev("load_full_name"),
            // The extra-data chunk group: all ids route to the same
            // extra-list load, in the canon's case order.
            0x4150_5058 | 0x4247_5258 | 0x424c_4758 | 0x424d_4c58 | 0x434d_4158
            | 0x434f_4c58 | 0x4352_4d58 | 0x4441_5258 | 0x4445_5358 | 0x4447_5258
            | 0x444f_4c58 | 0x444f_5058 | 0x4450_4158 | 0x4452_4f58 | 0x4452_5058
            | 0x4553_5558 | 0x4748_4358 | 0x4752_5458 | 0x4943_5058 | 0x494d_4558
            | 0x4952_5458 | 0x4b4e_5258 | 0x4b52_4d58 | 0x4c44_4558 | 0x4c45_5458
            | 0x4c4f_5358 | 0x4c53_5058 | 0x4c54_5058 | 0x4d41_4e52 | 0x4d43_4358
            | 0x4d43_4c58 | 0x4d49_4358 | 0x4d49_5458 | 0x4d4c_4358 | 0x4d52_5058
            | 0x4d54_5258 | 0x4e53_5058 | 0x4e57_4f58 | 0x4e5a_4558 | 0x4f42_4d58
            | 0x4f44_5258 | 0x4f4d_4358 | 0x4f4f_5258 | 0x5042_4d58 | 0x5043_4f58
            | 0x5044_4e58 | 0x504c_4358 | 0x504c_4858 | 0x5053_4558 | 0x5056_4e58
            | 0x5242_4d58 | 0x5243_4158 | 0x5243_4458 | 0x524b_4c58 | 0x524c_4358
            | 0x524d_5258 | 0x5250_4158 | 0x5257_5058 | 0x5341_4358 | 0x5342_4958
            | 0x5344_5258 | 0x5352_4858 | 0x5443_4158 | 0x5445_4358 | 0x544c_4858
            | 0x544c_5758 | 0x544d_4158 | 0x544d_4358 | 0x544e_4358 | 0x5457_4358
            | 0x5754_4c58 => ev("extra_load"),
            // XCLW: read a u32 into the water height.
            0x574c_4358 => st.water_height = read_u32(),
            // IMPF / IMPS: fetch the image-space entry; create and add
            // it only when absent; then load it from the file.
            0x4650_4d49 | 0x5350_4d49 => {
                if !image_present() {
                    ev("image_create");
                    ev("image_add");
                }
                ev("image_load");
            }
            // LTMP: read a u32 into the lighting template.
            0x504d_544c => st.lighting_template = read_u32(),
            // XNAM: only when the field size is non-zero, read that
            // many bytes and set the name from the text.
            0x4d41_4e58 => {
                let size = field_size();
                if size != 0 {
                    ev(&format!("read_chunk_text:{size}"));
                    ev("name_set");
                }
            }
            // LNAM: read a u32 into the lighting inheritance.
            0x4d41_4e4c => st.lighting_inheritance = read_u32(),
            // DATA: a 4-byte field reads a full u32 into the flags
            // byte; any other size reads a single byte. Then the flag
            // fix-ups run in canon order.
            0x4154_4144 => {
                if field_size() == 4 {
                    st.flags = read_u32() as u8;
                } else {
                    st.flags = read_byte();
                }
                if st.flags & 1 == 0 {
                    st.flags |= 2;
                }
                if st.flags & 1 != 0 && st.flags & 0x80 != 0 {
                    ev(&format!("sky_adjust:{global_float}"));
                }
                if !env_enabled() {
                    st.flags &= !0x40;
                }
                ev("post_data");
                if st.flags & 1 != 0 {
                    if let Some(src) = saved_source {
                        ev(&format!("apply_saved:{src}"));
                    }
                }
            }
            // XCLC: with an exterior block, reset it when the size
            // check fails, read 12 bytes, then repeat the check.
            0x434c_4358 => {
                if exterior_present() {
                    if check_flag() && field_size() != 12 {
                        ev("exterior_reset");
                    }
                    ev("read_into:12");
                    if check_flag() && field_size() != 12 {
                        ev("exterior_reset");
                    }
                }
            }
            // XCLL: same shape for the interior block, 44 bytes.
            0x4c4c_4358 => {
                if interior_present() {
                    if check_flag() && field_size() != 44 {
                        ev("interior_reset");
                    }
                    ev("read_into:44");
                    if check_flag() && field_size() != 44 {
                        ev("interior_reset");
                    }
                }
            }
            _ => {}
        }
        if !more_chunks() {
            break;
        }
    }
    ev("end_load:false");
    true
}
