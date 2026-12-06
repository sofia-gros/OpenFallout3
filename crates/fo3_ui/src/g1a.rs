//! Group g1a: entry lookup, layout metrics, trait table registration,
//! shader conversion walk, atlas geometry build.

use crate::trait_table::{BoolSeam, TraitReg, TRAIT_TABLE};

// ---- 00be8090: return entries[index].value (canon: unchecked index) ----
pub fn entry_value(entries: &[i32], index: usize) -> i32 {
    entries[index]
}

// ---- 00bf9b50: layout metrics from the selected record ----
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct LayoutMetrics {
    pub height: i32,
    pub positions: [i32; 3],
    pub left: i32,
    pub right: i32,
    pub center: i32,
}

pub fn compute_layout_metrics(
    selected: i32,
    record_values: &[Option<f32>],
    base: i32,
    right_margin: i32,
    probe: bool,
) -> LayoutMetrics {
    let record = record_values[(selected - 1) as usize];
    let height = ((record.unwrap_or(0.0)) + 3.0) as i32;
    let step = if probe { 4 } else { 1 };
    let mut positions = [0i32; 3];
    for item in positions.iter_mut() {
        *item = base + step * height;
    }
    let right = 0x500 - right_margin;
    let left = right_margin;
    let center = ((right - left) >> 1) + left;
    LayoutMetrics { height, positions, left, right, center }
}

// ---- 00bebd10: register the full trait-name table in canon order ----
#[derive(Clone, PartialEq, Debug)]
pub enum RegEvent {
    Fixed(String, i32),
    Bool(String, bool),
}

pub fn register_trait_names(xenon: bool, widescreen: bool) -> Vec<RegEvent> {
    let mut out = Vec::with_capacity(TRAIT_TABLE.len());
    for entry in TRAIT_TABLE {
        match entry {
            TraitReg::Fixed(name, value) => out.push(RegEvent::Fixed(name.to_string(), *value)),
            TraitReg::Bool(name, seam) => {
                let v = match seam {
                    BoolSeam::Xenon => xenon,
                    BoolSeam::Widescreen => widescreen,
                };
                out.push(RegEvent::Bool(name.to_string(), v));
            }
        }
    }
    out
}

// ---- 00bfe400: recursive shader-property conversion over a node tree ----
#[derive(Default)]
pub struct ConvNode {
    pub is_geometry: bool,
    pub has_shader_prop: bool,
    pub shader_prop_is_type18: bool,
    pub has_texturing_prop: bool,
    pub children: Vec<ConvNode>,
    pub is_scene_node: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ConvEvent {
    ReplaceShader(usize),
    CopyTexture(usize),
    AllocShaderSlot(usize),
}

pub fn convert_shaders(node: &ConvNode, events: &mut Vec<ConvEvent>) {
    fn walk(node: &ConvNode, events: &mut Vec<ConvEvent>, next_id: &mut usize) {
        for child in &node.children {
            let id = *next_id;
            *next_id += 1;
            if child.is_geometry && child.has_shader_prop && !child.shader_prop_is_type18 {
                events.push(ConvEvent::ReplaceShader(id));
                if child.has_texturing_prop {
                    events.push(ConvEvent::CopyTexture(id));
                }
                events.push(ConvEvent::AllocShaderSlot(id));
            }
            if child.is_scene_node {
                walk(child, events, next_id);
            }
        }
    }
    let mut id = 0usize;
    walk(node, events, &mut id);
}

// ---- 00bf57d0: font atlas geometry build record ----
#[derive(Clone, PartialEq, Debug)]
pub struct AtlasBuild {
    pub vertex_count: u32,
    pub index_bytes: u32,
    pub tri_count: u16,
    pub keep: bool,
    pub dynamic: bool,
    pub data_flags: u32,
    pub texture_path: String,
}

pub fn build_atlas_geometry(glyph_count: u32, resource_name: &str) -> AtlasBuild {
    let vertices = glyph_count * 4;
    let mut source_name = [0u8; 260];
    let bytes = resource_name.as_bytes();
    let n = bytes.len().min(259);
    source_name[..n].copy_from_slice(&bytes[..n]);
    let source = String::from_utf8_lossy(&source_name[..n]).into_owned();
    AtlasBuild {
        vertex_count: vertices,
        index_bytes: glyph_count * 6 * 2,
        tri_count: (glyph_count * 2) as u16,
        keep: false,
        dynamic: true,
        data_flags: 0x4000,
        texture_path: format!("Data\\Textures\\{}", source),
    }
}
