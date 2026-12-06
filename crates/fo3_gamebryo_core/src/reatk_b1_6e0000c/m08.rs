// Screenshot capture. Evidence: body 006efbe0.

/// Pure pixel packing from 006efbe0: rows are emitted bottom-up
/// (y = height-1 down to 0); each output pixel copies the first three
/// bytes of the source pixel at offset width*bpp*y + x*bpp.
pub fn pack_rgb_rows(width: u32, height: u32, bytes_per_pixel: u32, pixels: &[u8]) -> Vec<u8> {
    let mut buffer = vec![0u8; (width * height * 3) as usize];
    let mut out = 0usize;
    let mut y = height as i32 - 1;
    while y >= 0 {
        let mut x = 0u32;
        while x < width {
            let offset = (width * bytes_per_pixel * y as u32 + x * bytes_per_pixel) as usize;
            buffer[out] = pixels[offset];
            buffer[out + 1] = pixels[offset + 1];
            buffer[out + 2] = pixels[offset + 2];
            out += 3;
            x += 1;
        }
        y -= 1;
    }
    buffer
}

/// Header field values from 006efbe0 (file header + info header, 0x36
/// bytes total): type 0x4d42, file size = w*h*3 + 0x36, data offset 0x36,
/// info size 0x28, planes 1, bits 24, compression 0, image size w*h*3,
/// all remaining fields 0.
pub fn bmp_header_fields(width: u32, height: u32) -> [u32; 9] {
    let image_size = width * height * 3;
    [
        0x4d42,
        image_size + 0x36,
        0x36,
        0x28,
        width,
        height,
        1,
        24,
        image_size,
    ]
}

/// Failure stages of the capture flow, in original check order.
pub enum CaptureStage {
    BackBuffer,
    Describe,
    Lock,
}

/// 0x006efbe0: capture flow. Each early failure logs its distinct error
/// message seam and returns (releasing the surface where the original
/// does). On success the rows are copied pitch-wise into the image
/// (modelled by the log), the path is the argument copy or the formatted
/// default (with the two counter globals), the file is opened; on success
/// the header and packed buffer are written and, for the default path
/// only, the message seam runs, the counter increments, and the viewer
/// seam opens. On open failure the error seam runs with the path. The
/// image is deleted at the end on every success-path exit.
pub fn capture_screenshot(
    fail_stage: Option<CaptureStage>,
    multisampling: bool,
    has_path_arg: bool,
    file_ok: bool,
    width: u32,
    height: u32,
    bytes_per_pixel: u32,
    pixels: &[u8],
    log: &mut Vec<String>,
) -> Option<Vec<u8>> {
    log.push("device_get".to_string());
    log.push("format_copy".to_string());
    log.push("format_adjust".to_string());
    match fail_stage {
        Some(CaptureStage::BackBuffer) => {
            log.push("error:backbuffer".to_string());
            return None;
        }
        Some(CaptureStage::Describe) => {
            log.push("error:describe".to_string());
            log.push("surface_release".to_string());
            return None;
        }
        Some(CaptureStage::Lock) => {
            log.push(if multisampling { "error:lock_msaa" } else { "error:lock" }.to_string());
            log.push("surface_release".to_string());
            return None;
        }
        None => {}
    }
    log.push(format!("image_new:{width}:{height}"));
    log.push(format!("rows_copy:{height}"));
    log.push("surface_unlock".to_string());
    log.push("surface_release".to_string());
    log.push(if has_path_arg { "path:arg".to_string() } else { "path:default".to_string() });
    let mut packed = None;
    if file_ok {
        let buffer = pack_rgb_rows(width, height, bytes_per_pixel, pixels);
        log.push("file_write:header:54".to_string());
        log.push(format!("file_write:buffer:{}", width * height * 3));
        log.push("heap_free:buffer".to_string());
        if !has_path_arg {
            log.push("message:path".to_string());
            log.push("counter_increment".to_string());
            log.push("viewer_open".to_string());
        }
        packed = Some(buffer);
    } else {
        log.push("error:file:path".to_string());
    }
    log.push("image_delete".to_string());
    packed
}
