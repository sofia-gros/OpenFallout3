//! Group g1e: text shape build, image quad build, floating text.

// ---- 00bf6260: build a glyph shape for a text string ----
pub struct TextShapeInput {
    pub text: Vec<u32>, // string characters via the canon string-char seam (0 = end)
    pub has_data: bool,
    pub space_extent: f32,
    pub line_height: f32,
    pub tab_width: f64, // seam global
    pub measure: Box<dyn Fn(usize) -> f32>, // seam: measure from start index -> width
    pub char_at_ok: Box<dyn Fn(usize) -> bool>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct TextShapeOut {
    pub glyphs: Vec<u32>,
    pub width: i32,
    pub position: [f32; 3],
    pub shape_created: bool,
}

pub fn build_text_shape(
    input: &TextShapeInput,
    x: f32,
    y: f32,
    z: f32,
    width_in: i32,
    adjust: bool,
) -> Option<TextShapeOut> {
    if input.text.is_empty() || !input.has_data {
        return None;
    }
    let w = (input.measure)(0);
    let mut cursor_x = w + x;
    let mut cursor_z = y;
    let cursor_y = z;
    if adjust {
        cursor_z = y - (input.space_extent - input.line_height) * 2.0;
    }
    let mut count = 0usize;
    while count < input.text.len() {
        if !(input.char_at_ok)(count) {
            break;
        }
        count += 1;
    }
    if count == 0 {
        return None;
    }
    let start_x = cursor_x;
    let mut width = 0i32;
    let mut current_highlight = false;
    let mut glyphs = Vec::new();
    let mut i = 0usize;
    loop {
        let ch = input.text.get(i).copied().unwrap_or(0);
        if ch == 0 {
            break;
        }
        if ch == 3 {
            current_highlight = false;
        }
        match ch {
            0x09 => {
                let r = (cursor_x as f64) % input.tab_width;
                cursor_x = ((input.tab_width - r) as f32) + cursor_x;
            }
            0x0a => {
                let nx = (input.measure)(i + 1);
                cursor_x = nx;
                cursor_z -= input.line_height;
            }
            _ => {}
        }
        let mut c = ch;
        match c {
            0x91 | 0x92 => c = 0x27,
            0x93 | 0x94 => c = 0x22,
            _ => {}
        }
        if c > 0x100 {
            c = 0;
        }
        glyphs.push(c);
        let _ = current_highlight;
        let extent = (cursor_x - start_x) as i32;
        if extent > width {
            width = extent;
        }
        if ch == 2 {
            current_highlight = true;
        }
        i += 1;
    }
    let _ = cursor_y;
    Some(TextShapeOut {
        glyphs,
        width,
        position: [x, z, cursor_z],
        shape_created: true,
    })
}

// ---- 00bfd920: build the image quad node ----
#[derive(Clone, PartialEq, Debug)]
pub struct ImageQuad {
    pub vertices: [[f32; 3]; 4],
    pub triangles: [u16; 6],
    pub uvs: [[f32; 2]; 4],
    pub wide: bool,
    pub name: String,
    pub data_flags: u32,
    pub events: Vec<String>,
}

pub fn build_image_quad(wide_flag: bool, has_parent: bool) -> ImageQuad {
    let mut events = Vec::new();
    let vertices = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, -1.0],
    ];
    let triangles = [0u16, 1, 2, 2, 1, 3];
    let uvs = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
    if wide_flag {
        events.push("shape-a".to_string());
    } else {
        events.push("shape-b".to_string());
    }
    events.push("attach-shader".to_string());
    events.push("node-create".to_string());
    if !has_parent {
        events.push("parent-fallback".to_string());
    }
    events.push("attach-to-parent".to_string());
    events.push("update".to_string());
    events.push("extra-data".to_string());
    events.push("trait-change:fad".to_string());
    if wide_flag {
        events.push("mark:100".to_string());
    }
    events.push("mark:3d".to_string());
    ImageQuad {
        vertices,
        triangles,
        uvs,
        wide: wide_flag,
        name: "Interface: TileImage".to_string(),
        data_flags: 0,
        events,
    }
}

// ---- 00bfbad0: add or refresh floating text ----
#[derive(Clone, PartialEq, Debug)]
pub enum FloatEvent {
    RefreshLine(f32),
    DetachOld,
    CreatePlainNode,
    CreateTextNode,
    CreateItem,
    ShapeFailed,
    AttachShape,
    AddExtraData,
    AttachObject,
    Update,
    AppendLine,
}

pub fn add_floating_text(
    has_node: bool,
    cfg_height: f32,
    found_item: Option<(i32, bool)>, // (item height, line-found-for-item)
    shape_ok: bool,
    offset: i32,
    lifetime: f32,
    events: &mut Vec<FloatEvent>,
) -> bool {
    if !has_node {
        return false;
    }
    let _value = cfg_height as i32;
    let mut existing = false;
    let item_height;
    match found_item {
        Some((h, line_found)) => {
            if line_found {
                events.push(FloatEvent::RefreshLine(lifetime));
                return true;
            }
            events.push(FloatEvent::DetachOld);
            events.push(FloatEvent::CreatePlainNode);
            existing = true;
            item_height = h;
        }
        None => {
            events.push(FloatEvent::CreateTextNode);
            events.push(FloatEvent::CreateItem);
            item_height = _value;
        }
    }
    let height = item_height + offset;
    if !shape_ok {
        events.push(FloatEvent::ShapeFailed);
        return false;
    }
    events.push(FloatEvent::AttachShape);
    let _ = height;
    if !existing {
        events.push(FloatEvent::AddExtraData);
    }
    events.push(FloatEvent::AttachObject);
    events.push(FloatEvent::Update);
    events.push(FloatEvent::AppendLine);
    true
}

/// Z-prop flag computation from canon: (flags & 0xdfff) | 1.
pub fn zprop_flags(flags: u16) -> u16 {
    (flags & 0xdfff) | 1
}
