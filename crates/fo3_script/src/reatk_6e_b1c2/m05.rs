//! Screenshot pixel work plus two actor actions.

// VA 0x006ef5a0 (pure part 1): swap R and B of each 4-byte group, in order, writing the
// three produced bytes consecutively (the fourth input byte is skipped).
pub fn swap_rb_groups(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < input.len() {
        out.push(input[i + 2]);
        out.push(input[i + 1]);
        out.push(input[i]);
        i += 4;
    }
    out
}

// VA 0x006ef5a0 (pure part 2): build the bottom-up BGR buffer (rows from last to first,
// each pixel R/B swapped) and the 54-byte BMP header field set.
pub fn bmp_rows(pixels: &[u8], width: usize, height: usize, stride: usize) -> Vec<u8> {
    let mut buffer = Vec::new();
    let mut y = height as i64 - 1;
    while y >= 0 {
        for x in 0..width {
            let offset = width * stride * (y as usize) + x * stride;
            buffer.push(pixels[offset + 2]);
            buffer.push(pixels[offset + 1]);
            buffer.push(pixels[offset]);
        }
        y -= 1;
    }
    buffer
}

pub fn bmp_header_fields(width: u32, height: u32) -> (u16, u32, u32, u32, u16, u32) {
    let bpp = 3u32;
    (
        0x4d42,
        width * height * bpp + 0x36,
        0x36,
        0x28,
        (bpp * 8) as u16,
        width * height * bpp,
    )
}

// VA 0x006ef5a0 (flow): ordered event log of the capture; early returns where the
// original returns null.
pub struct CaptureSeams {
    pub has_texture: bool,
    pub surface_ok: bool,
    pub filename: Option<String>,
    pub file_open_ok: bool,
    /// Renderer dimensions whose quotient is the aspect ratio.
    pub surface_width: u32,
    pub surface_height: u32,
}

pub fn capture_flow(
    seams: &CaptureSeams,
    width: &mut i32,
    height: &mut i32,
    make_pixel_data: &mut dyn FnMut(i32, i32) -> u32,
    log: &mut Vec<String>,
) -> Option<u32> {
    log.push("renderer_begin".to_string());
    if !seams.has_texture {
        log.push("error_no_texture".to_string());
        return None;
    }
    let aspect = (seams.surface_width as f64 / seams.surface_height as f64) as f32;
    *height = (*height as f32 * aspect) as i32;
    log.push(format!("aspect:{aspect}"));
    log.push("present_frame".to_string());
    if !seams.surface_ok {
        log.push("error_no_surface".to_string());
        return None;
    }
    log.push("copy_pixels".to_string());
    if let Some(name) = &seams.filename {
        if !name.is_empty() {
            log.push("prepare_file".to_string());
            if seams.file_open_ok {
                log.push("write_header".to_string());
                log.push("write_pixels".to_string());
                log.push("free_buffer".to_string());
            } else {
                log.push("error_open_failed".to_string());
            }
            log.push("delete_file".to_string());
        }
    }
    Some(make_pixel_data(*width, *height))
}

// VA 0x006fdfb0: proximity action. Guard order: early-out seam, process range test,
// holder presence, target presence, distance test; then the flagged branch or the
// default call.
pub struct ProximitySeams {
    pub early_out: bool,
    pub process_range: Option<f32>, // None = no process
    pub limit: f32,
    pub has_holder: bool,
    pub has_target: bool,
    pub distance: f32,
    pub flagged: bool,
    pub predicate_true: bool,
    pub has_f8: bool,
    pub inner_check: bool, // holder sub-check result (both parts negated in the original)
    pub has_holder_again: bool,
}

pub fn proximity_action(seams: &ProximitySeams, log: &mut Vec<String>) {
    if seams.early_out {
        return;
    }
    if let Some(range) = seams.process_range {
        if range < 0.0 || range > seams.limit {
            return;
        }
    }
    if !seams.has_holder {
        return;
    }
    if !seams.has_target {
        return;
    }
    if seams.distance > seams.limit {
        return;
    }
    if seams.flagged {
        if seams.predicate_true {
            log.push("call_1_1.0".to_string());
            return;
        }
        if seams.has_f8 {
            log.push("call_14_1.0".to_string());
            return;
        }
        if seams.has_holder_again {
            if seams.inner_check {
                log.push("call_m9c".to_string());
            }
        } else {
            log.push("call_m9c".to_string());
        }
        return;
    }
    log.push("call_default".to_string());
}

// VA 0x006f9480: listener notification. Null listener returns at once; the process
// calls happen in order, then the middle flag clear (mask ~0x400).
pub fn listener_notify(
    has_listener: bool,
    has_process: bool,
    flag_call: bool,
    middle_flags: Option<u32>,
    log: &mut Vec<String>,
) -> Option<u32> {
    if !has_listener {
        return middle_flags;
    }
    if has_process {
        if flag_call {
            log.push("flag125=true".to_string());
        }
        log.push("process_a".to_string());
        log.push("process_b".to_string());
    }
    if has_process {
        if let Some(flags) = middle_flags {
            return Some(flags & !0x400u32);
        }
    }
    middle_flags
}