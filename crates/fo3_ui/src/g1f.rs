//! Group g1f: pending print flush, font loader statistics.

// ---- 00bfa6f0: flush queued print requests into 200 text slots ----
#[derive(Clone, PartialEq, Debug)]
pub struct Slot {
    pub node: bool,
    pub justify: i32,
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub duration: f32,
    pub color: u32,
}

impl Default for Slot {
    fn default() -> Self {
        Slot { node: false, justify: 0, x: 0.0, y: 0.0, text: String::new(), duration: -1.0, color: 0 }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct PrintRequest {
    pub kind: i32,
    pub slot: usize,
    pub font: i32,
    pub line: i32,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub justify: i32,
    pub duration: f32,
    pub color: u32,
}

pub struct FlushSeams {
    pub has_root: bool,
    pub default_font: i32,
    pub wide_screen: bool,
    pub create_ok: bool, // seam: node creation result
}

/// Returns true if the queue was fully processed and cleared.
pub fn flush_prints(
    slots: &mut [Slot; 200],
    pending: &[PrintRequest],
    seams: &FlushSeams,
    measure: &dyn Fn(&str, &mut i32, &mut i32),
) -> bool {
    for req in pending {
        match req.kind {
            0 => {
                let slot = &mut slots[req.slot];
                if slot.node {
                    slot.node = false;
                    slot.justify = 0;
                    slot.x = 0.0;
                    slot.y = 0.0;
                    slot.text.clear();
                    slot.duration = -1.0;
                }
                // Canon re-reads slot.node (now cleared) so `same` stays false.
                let same = false;
                if !same {
                    let (x, y, j) = (slot.x, slot.y, slot.justify);
                    slot.node = seams.create_ok;
                    let _ = (x, y, j);
                }
            }
            1 => {
                if !seams.has_root {
                    return false;
                }
                let mut font = req.font;
                if font == 0 {
                    font = seams.default_font;
                }
                let _ = font;
                let mut empty = false;
                let mut text = req.text.clone();
                let line = req.line;
                if !text.is_empty() {
                    let mut width: i32 = if seams.wide_screen { 1599 } else { 1200 };
                    let mut height: i32 = 0;
                    measure(&text, &mut width, &mut height);
                } else {
                    empty = true;
                }
                let mut eff_line = line;
                if empty {
                    eff_line = 0;
                }
                if eff_line > 0 {
                    let chars: Vec<char> = text.chars().collect();
                    let mut seen = 0i32;
                    let mut pos = 0usize;
                    while pos < chars.len() && seen < eff_line - 1 {
                        if chars[pos] == '\n' {
                            seen += 1;
                        }
                        pos += 1;
                    }
                    if pos == chars.len() {
                        return false;
                    }
                    let mut out = String::new();
                    while pos < chars.len() && chars[pos] != '\n' {
                        out.push(chars[pos]);
                        pos += 1;
                    }
                    text = out;
                }
                let mut slot_idx: Option<usize> = None;
                for (idx, s) in slots.iter().enumerate() {
                    if s.x == req.x && s.y == req.y && s.justify == req.justify {
                        slot_idx = Some(idx);
                        break;
                    }
                }
                let position_matched = slot_idx.is_some();
                let slot_idx = match slot_idx {
                    Some(i) => i,
                    None => {
                        let mut found = None;
                        for (idx, s) in slots.iter().enumerate() {
                            if s.justify == 0 {
                                found = Some(idx);
                                break;
                            }
                        }
                        match found {
                            Some(i) => i,
                            None => return false,
                        }
                    }
                };
                let mut same = false;
                if position_matched {
                    let s = &slots[slot_idx];
                    if !empty && s.node && s.text == text && s.color == req.color {
                        same = true;
                    }
                }
                if !same && slots[slot_idx].node {
                    slots[slot_idx].node = false;
                }
                if !same {
                    let slot = &mut slots[slot_idx];
                    if !empty {
                        slot.node = seams.create_ok;
                    } else {
                        slot.node = false;
                    }
                    if slot.node {
                        slot.text = text.clone();
                        slot.x = req.x;
                        slot.y = req.y;
                        slot.justify = req.justify;
                        slot.duration = req.duration;
                        slot.color = req.color;
                    } else {
                        slot.justify = 0;
                        slot.x = 0.0;
                        slot.y = 0.0;
                        slot.duration = -1.0;
                    }
                }
            }
            _ => {}
        }
    }
    true
}

// ---- 00bf4120: font data load statistics ----
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct GlyphStat {
    pub spacing: f32,
    pub width: f32,
}

#[derive(Clone, PartialEq, Debug)]
pub struct FontStats {
    pub height: f32,
    pub max_width: f32,
    pub drop: f32,
    pub f0850: f32,
    pub f085c: f32,
    pub textures_loaded: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LoadError {
    FileOpen,
    TooManyTextures(u32),
    TextureOpen(usize),
}

pub fn compute_font_stats(
    base: f32, // data f0000
    glyphs: &[GlyphStat; 256],
    texture_count: u32,
    texture_open_ok: &[bool],
) -> Result<FontStats, LoadError> {
    let mut height = 0.0f32;
    let mut max_width = 0.0f32;
    let mut drop = 0.0f32;
    for g in glyphs.iter() {
        let extent = base - g.spacing + g.width;
        if extent > height {
            height = extent;
        }
        if g.width > max_width {
            max_width = g.width;
        }
        let d = g.spacing - g.width;
        if d < drop {
            drop = d;
        }
    }
    if texture_count > 8 {
        return Err(LoadError::TooManyTextures(texture_count));
    }
    let mut loaded = 0usize;
    for i in 0..texture_count as usize {
        if !texture_open_ok.get(i).copied().unwrap_or(false) {
            return Err(LoadError::TextureOpen(i));
        }
        loaded += 1;
    }
    Ok(FontStats {
        height,
        max_width,
        drop,
        f0850: max_width,
        f085c: drop + max_width,
        textures_loaded: loaded,
    })
}
