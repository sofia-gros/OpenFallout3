//! Group g1j: text tile build parameters, tile refresh sizing math.

// ---- 00bfea20: text tile build ----
#[derive(Clone, PartialEq, Debug)]
pub struct TextTileParams {
    pub x: f32,
    pub k_pos: f32,
    pub max_x: i32,
    pub count: i32,
    pub max_lines: i32,
    pub entry: i32,
    pub allowed: bool,
    pub scale: f32,
    pub color: f32,
}

pub fn text_tile_params(
    trait_float: &dyn Fn(i32) -> f32,
    clamp_font: &dyn Fn(i32) -> i32,
    screen_width: i32,
) -> TextTileParams {
    let x = trait_float(0xfa1);
    let k_pos = -trait_float(0xfa2);
    let mut max_x = trait_float(0xfba) as i32;
    let count = trait_float(0xfbb) as i32;
    let mut max_lines = trait_float(0xfbc) as i32;
    let entry = clamp_font(trait_float(0xfb9) as i32) - 1;
    let allowed = trait_float(0xfbe) > 0.0;
    let scale = trait_float(0xfa9);
    if max_x < 1 {
        max_x = screen_width;
    }
    if max_lines < 1 {
        max_lines = i32::MAX;
    }
    let color = if scale != 0.0 { scale / 255.0 } else { 0.0 };
    TextTileParams { x, k_pos, max_x, count, max_lines, entry, allowed, scale, color }
}

/// Canon: multibyte params substitute i32::MAX for zero width/height.
pub fn multibyte_extent(v: i32) -> i32 {
    if v != 0 { v } else { i32::MAX }
}

/// Canon vertical position factor for text child nodes.
pub fn text_child_y(depth_trait: f32) -> f32 {
    depth_trait * -0.00800000037997961f32
}

// ---- 00bf1eb0: image sizing sections of the tile refresh ----
pub const PERCENT_SENTINEL: f32 = 1.0; // seam value standing for the canon global

/// Percent branch of the 0x20 section: returns (width_trait, height_trait) to set,
/// or None when percent < 0 and not the sentinel branch.
pub fn percent_size(
    percent_in: f32,
    tex_w: f32,
    tex_h: f32,
    scale: f32,
    useful_name: bool,
    sentinel: f32,
) -> Option<(f32, f32)> {
    if percent_in == sentinel {
        if useful_name {
            Some((tex_w / scale, tex_h / scale))
        } else {
            Some((tex_w, tex_h))
        }
    } else if percent_in >= 0.0 {
        let mut percent = percent_in;
        if percent == 0.0 {
            percent = 100.0;
        }
        if useful_name {
            Some(((percent / 100.0) * tex_w / scale, (percent / 100.0) * tex_h / scale))
        } else {
            Some(((percent / 100.0) * tex_w, (percent / 100.0) * tex_h))
        }
    } else {
        None
    }
}

/// UV computation of the 0x10 section (no atlas override).
pub fn compute_uvs(
    width: f32,
    height: f32,
    crop_w: f32,
    crop_h: f32,
    actual_w: f32,
    actual_h: f32,
) -> [[f32; 2]; 4] {
    let u0 = crop_w / actual_w;
    let v0 = crop_h / actual_h;
    let u_size = width / actual_w;
    let v_size = height / actual_h;
    [
        [u0, v0],
        [u0, v0 + v_size],
        [u0 + u_size, v0],
        [u0 + u_size, v0 + v_size],
    ]
}

/// Atlas override of UVs when rect width/height are positive.
pub fn apply_atlas_uv(
    u0: f32,
    v0: f32,
    rect: [f32; 4], // left, top, right, bottom
) -> Option<(f32, f32, f32, f32)> {
    let rw = rect[2] - rect[0];
    let rh = rect[3] - rect[1];
    if rw > 0.0 && rh > 0.0 {
        Some((rect[0] + rw * u0, rect[1] + rh * v0, rw, rh))
    } else {
        None
    }
}

/// Flag-section order of the refresh: which sections run for a flags word.
pub fn refresh_sections(flags: u32) -> Vec<u32> {
    let mut out = Vec::new();
    if flags & 0x3ff == 0 {
        return out;
    }
    if flags & 2 != 0 {
        out.push(2);
    }
    if flags & 4 != 0 {
        out.push(4);
    }
    out.push(0); // canon: global-seam texture-clear check runs here unconditionally
    if flags & 0x20 != 0 {
        out.push(0x20);
    }
    if flags & 0x10 != 0 {
        out.push(0x10);
    }
    if flags & 0x40 != 0 {
        out.push(0x40);
    }
    if flags & 1 != 0 {
        out.push(1);
    }
    out.push(0x200); // canon: reset-clear of 0x200 happens here when reset
    if flags & 0x80 != 0 {
        out.push(0x80);
    }
    if flags & 0x100 != 0 {
        out.push(0x100);
    }
    if flags & 8 != 0 {
        out.push(8);
    }
    out
}

/// End-of-refresh accounting: reset with remaining flags -> finalize seam;
/// otherwise the global counter increments.
pub fn refresh_end(reset: bool, flags: u32) -> &'static str {
    if reset && flags & 0x3ff != 0 {
        "finalize"
    } else {
        "counter-increment"
    }
}
