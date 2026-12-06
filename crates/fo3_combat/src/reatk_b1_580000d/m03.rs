//! Gradient texture build and the two scoped delegate calls
//! (addresses in MAPPING.md). Unidentified globals/callees are seam
//! parameters or seam result tokens; nothing is invented.

// ---------- 00588ee0 ----------
// Canon: the build runs only when the cached texture is null, the colour
// table is non-empty, width and height are non-zero and lower < upper.
// A converter object is constructed (destroyed at scope exit). Pixel
// count is width * height. Mode 0 writes a 3-byte image, any other mode
// a 4-byte image; pixels are consumed in table order, the cursor starts
// at the pixel array plus the pixel-offset seam. Per channel the value
// is clamped (below lower -> lower, above upper -> upper), passed
// through the conversion seam (float in, double out), and stored as
// (converted - lower) * scale truncated to a byte, channels in r,g,b
// (then a) order. When the convert seam flag is set, the image is
// converted, the original deleted, the converted image is passed to the
// post-process seam when the second flag is set, and the texture is
// created from the converted image; otherwise the post-process seam
// (when flagged) and texture creation use the original image. Texture
// creation takes (image, 0, name seam). Modes 0 and 1 cache the texture
// directly; any other mode caches the alternate-transform seam result.
// A still-null cache falls back to the created texture. The cached
// texture (possibly the pre-existing one) is returned.
pub struct GradientIn {
    pub cached: Option<i32>,
    pub colors: Vec<[f32; 4]>,
    pub width: i32,
    pub height: i32,
    pub lower: f32,
    pub upper: f32,
    pub scale: f32,
    pub mode: u32,
    pub pixel_offset: usize,
    pub convert_flag: bool,
    pub post_flag: bool,
    pub image_texture: i32,
    pub alt_texture: Option<i32>,
}
pub struct GradientOut {
    pub bytes: Vec<u8>,
    pub bytes_per_pixel: usize,
    pub cached_after: Option<i32>,
    pub converted_used: bool,
    pub log: Vec<&'static str>,
}
fn channel(value: f32, lower: f32, upper: f32, scale: f32, conv: &dyn Fn(f32) -> f64) -> u8 {
    let clamped = if value >= lower {
        if value <= upper { value } else { upper }
    } else {
        lower
    };
    ((conv(clamped) - lower as f64) * scale as f64) as u8
}
pub fn build_gradient_texture(input: &GradientIn, conv: &dyn Fn(f32) -> f64) -> GradientOut {
    let mut out = GradientOut {
        bytes: Vec::new(),
        bytes_per_pixel: 0,
        cached_after: input.cached,
        converted_used: false,
        log: Vec::new(),
    };
    if input.cached.is_some()
        || input.colors.is_empty()
        || input.width == 0
        || input.height == 0
        || !(input.lower < input.upper)
    {
        return out;
    }
    out.log.push("converter_ctor");
    let count = (input.width * input.height) as usize;
    let bpp = if input.mode == 0 { 3 } else { 4 };
    out.bytes_per_pixel = bpp;
    let mut bytes = vec![0u8; input.pixel_offset];
    for pixel in input.colors.iter().take(count) {
        for ch in 0..bpp {
            bytes.push(channel(pixel[ch], input.lower, input.upper, input.scale, conv));
        }
    }
    out.bytes = bytes;
    out.log.push("fill_image");
    if input.convert_flag {
        out.converted_used = true;
        out.log.push("convert_image");
        out.log.push("delete_image");
        if input.post_flag {
            out.log.push("post_process_converted");
        }
        out.log.push("texture_from_converted");
    } else {
        if input.post_flag {
            out.log.push("post_process_image");
        }
        out.log.push("texture_from_image");
    }
    let texture = Some(input.image_texture);
    if input.mode == 1 || input.mode == 0 {
        out.cached_after = texture;
        out.log.push("cache_direct");
    } else {
        out.cached_after = input.alt_texture;
        out.log.push("cache_alt");
    }
    if out.cached_after.is_none() {
        out.cached_after = texture;
        out.log.push("cache_fallback");
    }
    out.log.push("converter_dtor");
    out
}

// ---------- 0058d5c0 ----------
// Canon: the thread tag (initial value 59 in the source record) is saved
// and set to 56 for the whole call, restored on exit. A missing manager
// returns false; a missing service returns false; otherwise the result
// is the service delegate's result for the argument.
pub fn scoped_service_call(
    manager_present: bool,
    service_present: bool,
    delegate: &dyn Fn(i32) -> bool,
    argument: i32,
) -> (bool, u32) {
    let tag_during = 56;
    if !manager_present {
        return (false, tag_during);
    }
    if !service_present {
        return (false, tag_during);
    }
    (delegate(argument), tag_during)
}

// ---------- 0058d650 ----------
// Canon: identical shape to the 56 variant above, but the saved thread
// tag is set to 57 and the manager's target delegate is called. Kept as
// its own function because the canon has two distinct functions.
pub fn scoped_target_call(
    manager_present: bool,
    target_present: bool,
    delegate: &dyn Fn(i32) -> bool,
    argument: i32,
) -> (bool, u32) {
    let tag_during = 57;
    if !manager_present {
        return (false, tag_during);
    }
    if !target_present {
        return (false, tag_during);
    }
    (delegate(argument), tag_during)
}
