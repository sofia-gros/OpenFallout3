//! NB5 segment F drafts, core side: the GPU shader-model
//! detection family (recovered from the instruction traces), the
//! world-to-skin transform builder, the extra-data binary search
//! and the console file stream operations. Unported callees are
//! seam closures.

use crate::nb5_h::{vendor_word_check, VendorState};

/// The shared GPU capability state words written by the detection
/// family.
#[derive(Clone, Copy, Default)]
pub struct GpuState {
    pub level_a: u32,
    pub level_b: u32,
    pub level_c: u32,
    pub caps_word: u32,
    pub flag294: u8,
    pub flag296: u8,
    pub byte20e: u8,
    pub word_bac: u32,
    pub flag4e: u8,
    pub flag2c8: u8,
    pub byte2d4: u8,
    pub byte_ef94: u8,
    pub float_out: f32,
}

/// The shared detection epilogue, transcribed from the instruction
/// trace. Entry points: 0 = full (the float constant is copied to
/// the output word, then the caps word loses bit 4 when the level
/// in the accumulator is below 2), 1 = from the caps-word AND, 2 =
/// from the shader check only. The shader check forces level_c to
/// 1 when shaders are used and the accumulator is nonzero. The
/// closing block copies the mode byte into the result byte and
/// sets the ready flag only when the ready flag, the 294 flag and
/// the 2c8 flag are all set.
pub fn shader_model_epilogue(state: &mut GpuState, eax: u32, use_shader: u8, float_const: f32, entry: u8) {
    if entry == 0 {
        state.float_out = float_const;
        if (eax as i32) < 2 {
            state.caps_word &= 0xffff_ffef;
        }
    } else if entry == 1 {
        state.caps_word &= 0xffff_ffef;
    }
    if use_shader != 0 && eax != 0 {
        state.level_c = 1;
    }
    if state.flag4e != 0 && state.flag294 != 0 && state.flag2c8 != 0 {
        state.flag4e = 1;
        state.byte_ef94 = state.byte2d4;
    } else {
        state.flag4e = 0;
        state.byte_ef94 = state.byte2d4;
    }
}

fn strncmp_prefix(s: &[u8], needle: &[u8]) -> bool {
    s.len() >= needle.len() && &s[..needle.len()] == needle
}

/// The shader-model detection entry, transcribed from the
/// instruction trace: the second bytes of the pixel and vertex
/// versions select the base level (both at least 2: level 2 with
/// the 0x2f caps word, plus the 294 flag when both reach 3; both
/// at least 1: level 1 with the 0xf caps word; otherwise level 0),
/// then — only on the level-2 path with both device and driver
/// present — the driver string picks the vendor path ("ati"
/// prefix, then "nv" prefix, otherwise the vendor-word fallthrough
/// of the companion function), each adjusting the levels by the
/// instruction count thresholds 0x60 and 0xff before joining the
/// shared epilogue.
#[allow(clippy::too_many_arguments)]
pub fn shader_model_detect(
    state: &mut GpuState,
    pixel_version: u32,
    vertex_version: u32,
    use_shader: u8,
    has_device: bool,
    driver: Option<&[u8]>,
    instructions: i32,
    float_const: f32,
) {
    let ch = ((pixel_version >> 8) & 0xff) as u32;
    let dh = ((vertex_version >> 8) & 0xff) as u32;
    if ch >= 2 && dh >= 2 {
        let mut eax: u32 = 2;
        state.level_c = eax;
        state.caps_word = 0x2f;
        if ch >= 3 && dh >= 3 {
            state.flag294 = 1;
        }
        // vendor section
        if !has_device {
            shader_model_epilogue(state, eax, use_shader, float_const, 2);
            return;
        }
        let driver = match driver {
            Some(d) => d,
            None => {
                shader_model_epilogue(state, eax, use_shader, float_const, 2);
                return;
            }
        };
        if strncmp_prefix(driver, b"ati") {
            let ecx = instructions;
            eax = state.level_c;
            if ecx > 0x60 {
                if eax == 2 {
                    eax = 6;
                    state.level_c = eax;
                }
                state.level_a = 6;
                if ecx > 0xff {
                    state.flag296 = 1;
                }
            } else {
                if eax == 2 {
                    eax = 4;
                    state.level_c = eax;
                }
                state.level_a = 6;
            }
            state.word_bac = 0x15;
            state.level_b = 2;
            shader_model_epilogue(state, eax, use_shader, float_const, 0);
            return;
        }
        if strncmp_prefix(driver, b"nv") {
            let ecx = instructions;
            eax = state.level_c;
            if ecx > 0x60 {
                if eax == 2 {
                    eax = 5;
                    state.level_c = eax;
                }
                state.level_a = 5;
                if ecx > 0xff {
                    state.flag296 = 1;
                    state.level_b = 1;
                    shader_model_epilogue(state, eax, use_shader, float_const, 0);
                    return;
                }
            } else {
                if eax == 2 {
                    eax = 3;
                    state.level_c = eax;
                }
                state.level_a = 5;
            }
            state.level_b = 1;
            shader_model_epilogue(state, eax, use_shader, float_const, 0);
            return;
        }
        // other vendors: fall through into the vendor-word check,
        // whose own tail joins the same epilogue
        let word = if driver.len() >= 2 {
            u16::from_le_bytes([driver[0], driver[1]]) as u32
        } else {
            0
        };
        let mut view = VendorState {
            level_a: state.level_a,
            level_b: state.level_b,
            level_c: state.level_c,
            flag: state.flag296,
        };
        vendor_word_check(word, instructions, &mut view);
        state.level_a = view.level_a;
        state.level_b = view.level_b;
        state.level_c = view.level_c;
        state.flag296 = view.flag;
        shader_model_epilogue(state, state.level_c, use_shader, float_const, 0);
        return;
    }
    // low version path
    let eax: u32;
    if ch >= 1 && dh >= 1 {
        eax = 1;
        state.level_c = eax;
        state.byte20e = 0;
        state.caps_word = 0xf;
    } else {
        eax = 0;
        state.level_c = eax;
        state.byte20e = eax as u8;
    }
    shader_model_epilogue(state, eax, use_shader, float_const, 1);
}

/// The world-to-skin transform: orientation rows scaled (stored
/// transposed into the output columns), the translation first
/// stored raw then rebased by the global origin point, and the
/// unit scale.
pub fn build_world_to_skin_transform(
    orientation: &[[f32; 3]; 3],
    translation: &[f32; 3],
    origin: &[f32; 3],
    scale_factor: f32,
) -> ([[f32; 3]; 3], [f32; 3], f32) {
    let mut out = [[0.0f32; 3]; 3];
    out[0][0] = orientation[0][0] * scale_factor;
    out[0][1] = orientation[0][1] * scale_factor;
    out[0][2] = orientation[0][2] * scale_factor;
    let mut t = [translation[0], 0.0, 0.0];
    out[1][0] = orientation[1][0] * scale_factor;
    out[1][1] = orientation[1][1] * scale_factor;
    out[1][2] = orientation[1][2] * scale_factor;
    t[1] = translation[1];
    out[2][0] = orientation[2][0] * scale_factor;
    out[2][1] = orientation[2][1] * scale_factor;
    out[2][2] = orientation[2][2] * scale_factor;
    t[2] = translation[2];
    t[0] = translation[0] - origin[0];
    t[1] = translation[1] - origin[1];
    t[2] = translation[2] - origin[2];
    (out, t, 1.0)
}

/// Binary search over the sorted extra-data filename values under
/// the lock; the empty key short-circuits to nothing.
pub fn get_extra_data(
    values: &[i64],
    key: i64,
    empty_key: i64,
    enter_lock: &mut dyn FnMut(),
    leave_lock: &mut dyn FnMut(),
) -> Option<usize> {
    if key == empty_key {
        return None;
    }
    enter_lock();
    let mut low: i32 = 0;
    let mut high: i32 = values.len() as i32 - 1;
    while low <= high {
        let mid = (high + low) >> 1;
        let diff = key - values[mid as usize];
        if diff == 0 {
            leave_lock();
            return Some(mid as usize);
        }
        if diff > 0 {
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    leave_lock();
    None
}

/// The console file state for flushing.
#[derive(Clone, Copy, Default)]
pub struct ConsoleFile {
    pub read_only: bool,
    pub pos: u32,
    pub buffer_read_size: u32,
    pub good: bool,
}

/// Flushes the file buffer: read-only files just drop their read
/// size; otherwise pending bytes are written and a short write
/// marks the file bad and fails.
pub fn console_file_flush(file: &mut ConsoleFile, write: &mut dyn FnMut(u32) -> u32) -> bool {
    if file.read_only {
        file.buffer_read_size = 0;
    } else if file.pos > 0 {
        if write(file.pos) != file.pos {
            file.good = false;
            return false;
        }
    }
    file.pos = 0;
    true
}

/// Measures a file by its end position, restoring the current
/// position; failures yield zero.
pub fn console_file_size(tell: &mut dyn FnMut() -> i32, seek: &mut dyn FnMut(i32, i32)) -> i32 {
    let cur = tell();
    if cur < 0 {
        return 0;
    }
    seek(0, 2);
    let len = tell();
    seek(cur, 0);
    if len < 0 {
        0
    } else {
        len
    }
}

/// Reads one line: single bytes until newline or exhaustion,
/// carriage returns skipped, the buffer NUL-terminated; returns
/// the total bytes consumed from the stream.
pub fn console_read_line(
    buffer: &mut [u8],
    max_bytes: u32,
    read_byte: &mut dyn FnMut() -> Option<u8>,
) -> u32 {
    let mut bytes_read: u32 = 0;
    let mut i: u32 = 0;
    while i + 1 < max_bytes {
        let got = read_byte();
        let ui_read = if got.is_some() { 1 } else { 0 };
        bytes_read += ui_read;
        let c = got.unwrap_or(0);
        if ui_read != 1 || c == b'\n' {
            break;
        }
        if c != b'\r' {
            buffer[i as usize] = c;
            i += 1;
        }
    }
    buffer[i as usize] = 0;
    bytes_read
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_ati_high() {
        let mut s = GpuState::default();
        shader_model_detect(&mut s, 0x0300, 0x0300, 0, true, Some(b"ati"), 0x100, 0.5);
        assert_eq!(s.level_c, 6);
        assert_eq!(s.level_a, 6);
        assert_eq!(s.level_b, 2);
        assert_eq!(s.flag296, 1);
        assert_eq!(s.flag294, 1);
        assert_eq!(s.word_bac, 0x15);
        assert_eq!(s.float_out, 0.5);
    }

    #[test]
    fn detect_low() {
        let mut s = GpuState::default();
        shader_model_detect(&mut s, 0x0100, 0x0100, 0, true, Some(b"ati"), 0, 0.5);
        assert_eq!(s.level_c, 1);
        assert_eq!(s.caps_word, 0xf);
        assert_eq!(s.float_out, 0.0);
    }

    #[test]
    fn read_line_basic() {
        let data = b"ab\r\ncd";
        let mut pos = 0usize;
        let mut buf = [0u8; 16];
        let n = console_read_line(&mut buf, 16, &mut || {
            if pos < data.len() {
                let c = data[pos];
                pos += 1;
                Some(c)
            } else {
                None
            }
        });
        assert_eq!(n, 4);
        assert_eq!(&buf[..3], b"ab\0");
    }
}
