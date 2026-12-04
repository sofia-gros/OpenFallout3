//! # Runtime texturing property
//!
//! The material property holding the ordered texture maps (base, dark,
//! detail, gloss, glow, bump, normal, parallax, then decal maps from
//! index 8) plus an optional shader-map array. Each map packs its clamp
//! mode, filter mode and texture-coordinate index into one flags word
//! and may carry a texture source and a texture transform. The property
//! implements the version-gated binary load/save, the link phase, deep
//! equality, cloning, texture application and viewer strings.

use crate::geometry_data::{NiBinaryStream, ViewerStrings};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Names of the ten fixed texture map slots, in slot order.
pub const TEXTURE_MAP_NAMES: [&str; 10] = [
    "Base", "Dark", "Detail", "Gloss", "Glow", "Bump", "Normal", "Parallax", "Decal", "Shader",
];

/// Apply mode: replace.
pub const APPLY_REPLACE: u16 = 0;
/// Apply mode: decal.
pub const APPLY_DECAL: u16 = 1;
/// Apply mode: modulate.
pub const APPLY_MODULATE: u16 = 2;

/// The runtime type name.
pub fn rtti_name() -> &'static str {
    "NiTexturingProperty"
}

/// Initializes the static texture map names and the default property;
/// returns the name table.
pub fn initialize_texture_map_names() -> &'static [&'static str; 10] {
    let _ = default_property();
    &TEXTURE_MAP_NAMES
}

/// The default texturing property: a fresh property carrying the
/// default values (apply mode modulate, no maps), constructed on each
/// call. The original holds one shared instance, but that instance is
/// never mutated and carries no texture sources, so a per-call
/// construction with identical values is observably the same.
pub fn default_property() -> NiTexturingProperty {
    NiTexturingProperty::new()
}

/// The global texturing object returned by the global accessor.
pub fn global_texturing_object() -> NiTexturingProperty {
    default_property()
}

/// Creates a fresh texturing property.
pub fn create_texturing_property() -> NiTexturingProperty {
    NiTexturingProperty::new()
}

/// Fixed value reported by the property's constant query.
pub fn texturing_property_fixed_value() -> i32 {
    3
}

/// Empty stream result: the base size / result helper that returns zero.
pub fn empty_stream_result() -> i32 {
    0
}

/// Skin-graph link step: fails when the graph links did not resolve.
pub fn link_skin_graph(links_resolved: bool) -> bool {
    if !links_resolved {
        return false;
    }
    true
}

/// Finds a texture map slot by name: on a match stores the slot index in
/// `out_index` and returns true.
pub fn find_texture_map_index_by_name(name: &str, out_index: &mut u32) -> bool {
    for i in 0..10 {
        if TEXTURE_MAP_NAMES[i] == name {
            *out_index = i as u32;
            return true;
        }
    }
    false
}

/// Builds the viewer string for a texture address (clamp) mode.
pub fn build_texture_address_mode_string(prefix: &str, mode: i32) -> String {
    match mode {
        0 => format!("{} = CLAMP_S_CLAMP_T", prefix),
        1 => format!("{} = CLAMP_S_WRAP_T", prefix),
        2 => format!("{} = WRAP_S_CLAMP_T", prefix),
        3 => format!("{} = WRAP_S_WRAP_T", prefix),
        _ => format!("{} = UNKNOWN!!!", prefix),
    }
}

/// Builds the viewer string for a texture filter mode.
pub fn build_filter_mode_string(prefix: &str, mode: u32) -> String {
    match mode {
        0 => format!("{} = FILTER_NEAREST", prefix),
        1 => format!("{} = FILTER_BILERP", prefix),
        2 => format!("{} = FILTER_TRILERP", prefix),
        3 => format!("{} = FILTER_NEAREST_MIPNEAREST", prefix),
        4 => format!("{} = FILTER_NEAREST_MIPLERP", prefix),
        5 => format!("{} = FILTER_BILERP_MIPNEAREST", prefix),
        6 => format!("{} = FILTER_ANISO", prefix),
        7 => format!("{} = FILTER_MAGLERP_MINANISO", prefix),
        _ => format!("{} = UNKNOWN!!!", prefix),
    }
}

/// Element-wise equality over arrays of three-component elements, gated
/// on a base equality result and on equal element counts.
pub fn triple_array_equals(
    base_equal: bool,
    mine: &[[u32; 3]],
    theirs: &[[u32; 3]],
) -> bool {
    if !base_equal {
        return false;
    }
    if mine.len() != theirs.len() {
        return false;
    }
    for i in 0..mine.len() {
        let x = theirs[i];
        let y = mine[i];
        if y[0] != x[0] || y[1] != x[1] || y[2] != x[2] {
            return false;
        }
    }
    true
}

/// A texture source: identity plus the record of applied arguments.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextureSource {
    /// Source identity compared by the equality query.
    pub id: u32,
    /// Arguments of every apply call, in order.
    pub apply_calls: Vec<u32>,
}

impl TextureSource {
    /// Applies the texture for a render pass.
    pub fn apply(&mut self, arg: u32) {
        self.apply_calls.push(arg);
    }

    /// Identity equality against another source.
    pub fn is_equal(&self, other: &TextureSource) -> bool {
        self.id == other.id
    }
}

/// Shared handle to a texture source.
pub type SharedTextureSource = Rc<RefCell<TextureSource>>;

/// Texture transform payload (0x48 bytes), compared as a whole.
#[derive(Clone, Debug, PartialEq)]
pub struct TextureMapTransform {
    /// Raw transform bytes.
    pub raw_bytes: [u8; 0x48],
}

impl Default for TextureMapTransform {
    fn default() -> Self {
        TextureMapTransform { raw_bytes: [0; 0x48] }
    }
}

impl TextureMapTransform {
    /// Whether this transform differs from another.
    pub fn is_different(&self, other: &TextureMapTransform) -> bool {
        self.raw_bytes != other.raw_bytes
    }

    /// Loads the transform bytes from the stream.
    pub fn load_binary(&mut self, stream: &mut NiBinaryStream) {
        for byte in self.raw_bytes.iter_mut() {
            *byte = read_u8(stream);
        }
    }

    /// Saves the transform bytes to the stream.
    pub fn save_binary(&self, stream: &mut NiBinaryStream) {
        stream.serialize_bytes(&self.raw_bytes);
    }
}

/// Which map subclass a texture map behaves as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextureMapKind {
    /// Plain map.
    #[default]
    Base,
    /// Bump map (carries the luma/bump-matrix floats).
    Bump,
    /// Parallax map (carries the parallax offset).
    Parallax,
    /// Shader map (carries a shader id).
    Shader,
}

/// One texture map: flags word, optional texture source and transform,
/// and the subclass payloads.
#[derive(Clone, Debug, Default)]
pub struct TextureMap {
    /// Flags: clamp mode at bits 12-13, filter mode at bits 8-11,
    /// texture-coordinate index in the low byte.
    pub flags: u16,
    /// The texture source, when set.
    pub texture: Option<SharedTextureSource>,
    /// The texture transform, when set.
    pub transform: Option<Box<TextureMapTransform>>,
    /// Subclass behaviour of this map.
    pub kind: TextureMapKind,
    /// Bump map luma scale.
    pub luma_scale: f32,
    /// Bump map luma offset.
    pub luma_offset: f32,
    /// Bump map matrix entries (00, 01, 10, 11).
    pub bump_matrix: [f32; 4],
    /// Parallax map offset.
    pub parallax_offset: f32,
    /// Shader map id.
    pub shader_id: u32,
}

impl TextureMap {
    /// Default construction: no texture, no transform, and the flags word
    /// set to clamp wrap/wrap with bilinear filtering (0x3100).
    pub fn new() -> Self {
        let mut map = TextureMap::default();
        map.flags = (map.flags & !0x0eff) | 0x3100;
        map
    }

    /// Construction from parts: the flags word is composed from the low,
    /// middle and high parts exactly as the original packs them —
    /// ((mid << 4 | high) << 8 | (flags & 0xc0ff)) & 0xff00 | low.
    pub fn from_parts(
        texture: Option<SharedTextureSource>,
        low_flags: u16,
        mid_flags: i16,
        high_flags: u16,
        transform: Option<Box<TextureMapTransform>>,
    ) -> Self {
        let mut map = TextureMap::default();
        map.texture = texture;
        map.transform = transform;
        let composed = (((((mid_flags as u32) << 4) | high_flags as u32) << 8)
            | (map.flags as u32 & 0xc0ff))
            & 0xff00
            | low_flags as u32;
        map.flags = composed as u16;
        map
    }

    /// Bump map construction with the default luma and matrix values.
    pub fn new_bump_map() -> Self {
        let mut map = TextureMap::new();
        map.kind = TextureMapKind::Bump;
        map.luma_scale = 1.0;
        map.luma_offset = 0.0;
        map.bump_matrix = [0.5, 0.0, 0.0, 0.5];
        map
    }

    /// Parallax map construction: the parallax offset defaults to 0.5.
    pub fn new_parallax_map() -> Self {
        let mut map = TextureMap::new();
        map.kind = TextureMapKind::Parallax;
        map.parallax_offset = 0.5;
        map
    }

    /// Shader map construction with the given id.
    pub fn new_shader_map(id: u32) -> Self {
        let mut map = TextureMap::new();
        map.kind = TextureMapKind::Shader;
        map.shader_id = id;
        map
    }

    /// The clamp mode (flags bits 12-13).
    pub fn get_clamp_mode(&self) -> u32 {
        ((self.flags & 0x3000) >> 12) as u32
    }

    /// Sets the clamp mode bits.
    pub fn set_clamp_mode(&mut self, mode: u32) {
        self.flags = (self.flags & !0x3000) | ((mode as u16) << 12);
    }

    /// The filter mode (flags bits 8-11).
    pub fn get_filter_mode(&self) -> u32 {
        ((self.flags & 0x0f00) >> 8) as u32
    }

    /// Sets the filter mode bits.
    pub fn set_filter_mode(&mut self, mode: u32) {
        self.flags = (self.flags & !0x0f00) | ((mode as u16) << 8);
    }

    /// The texture-coordinate index (flags low byte).
    pub fn get_texture_index(&self) -> u32 {
        (self.flags & 0xff) as u32
    }

    /// Sets the texture-coordinate index bits.
    pub fn set_texture_index(&mut self, index: u32) {
        self.flags = (self.flags & !0xff) | index as u16;
    }

    /// Equivalence: source presence and identity, the flags word, and
    /// transform presence/agreement.
    pub fn is_equivalent(&self, other: &TextureMap) -> bool {
        match (&self.texture, &other.texture) {
            (None, Some(_)) => return false,
            (Some(mine), other_texture) => {
                let equal = match other_texture {
                    Some(theirs) => mine.borrow().is_equal(&theirs.borrow()),
                    None => false,
                };
                if !equal {
                    return false;
                }
            }
            (None, None) => {}
        }
        if self.flags != other.flags {
            return false;
        }
        match (&self.transform, &other.transform) {
            (Some(mine), Some(theirs)) => {
                if mine.is_different(theirs) {
                    return false;
                }
            }
            (None, Some(_)) => return false,
            (Some(_), None) => return false,
            (None, None) => {}
        }
        true
    }

    /// Bump map equality: equivalence plus the six bump floats.
    pub fn bump_is_equal(&self, other: &TextureMap) -> bool {
        if self.is_equivalent(other) {
            if self.luma_scale == other.luma_scale
                && self.luma_offset == other.luma_offset
                && self.bump_matrix[0] == other.bump_matrix[0]
                && self.bump_matrix[1] == other.bump_matrix[1]
                && self.bump_matrix[2] == other.bump_matrix[2]
                && self.bump_matrix[3] == other.bump_matrix[3]
            {
                return true;
            }
        }
        false
    }

    /// Shader map equality: equivalence plus the shader id.
    pub fn shader_is_equal(&self, other: &TextureMap) -> bool {
        if !self.is_equivalent(other) {
            return false;
        }
        self.shader_id == other.shader_id
    }

    /// Parallax map value match: equivalence plus the parallax offset.
    pub fn parallax_matches_value(&self, other: &TextureMap) -> bool {
        if !self.is_equivalent(other) {
            return false;
        }
        if self.parallax_offset != other.parallax_offset {
            return false;
        }
        true
    }

    /// Loads the map from the stream, honouring every version gate:
    /// pre-0x14010002 files carry clamp, filter and index as separate
    /// values; two unused values follow below 0x0a030004 and one below
    /// 0x04010010; from 0x0a00010a a transform may follow.
    pub fn load_binary(stream: &mut NiBinaryStream) -> TextureMap {
        let version = stream.nif_version;
        let mut map = TextureMap::default();
        if version < 0x14010002 {
            let clamp = read_u32(stream);
            map.set_clamp_mode(clamp);
            let filter = read_u32(stream);
            map.set_filter_mode(filter);
            let index = read_u32(stream);
            map.set_texture_index(index);
        } else {
            map.flags = read_u16(stream);
        }
        if version < 0x0a030004 {
            let _unused = read_u32(stream);
            let _unused = read_u32(stream);
        }
        if version < 0x04010010 {
            let _unused = read_u32(stream);
        }
        if version >= 0x0a00010a {
            map.transform = None;
            let has_transform = read_bool(stream);
            if has_transform {
                let mut transform = TextureMapTransform::default();
                transform.load_binary(stream);
                map.transform = Some(Box::new(transform));
            }
        }
        map
    }

    /// Loads a bump map: the base map, then the six bump floats.
    pub fn load_bump_binary(stream: &mut NiBinaryStream) -> TextureMap {
        let mut map = TextureMap::load_binary(stream);
        map.kind = TextureMapKind::Bump;
        map.luma_scale = read_f32(stream);
        map.luma_offset = read_f32(stream);
        map.bump_matrix[0] = read_f32(stream);
        map.bump_matrix[1] = read_f32(stream);
        map.bump_matrix[2] = read_f32(stream);
        map.bump_matrix[3] = read_f32(stream);
        map
    }

    /// Loads a parallax map: the base map, then the four-byte offset.
    pub fn load_parallax_binary(stream: &mut NiBinaryStream) -> TextureMap {
        let mut map = TextureMap::load_binary(stream);
        map.kind = TextureMapKind::Parallax;
        map.parallax_offset = read_f32(stream);
        map
    }

    /// Loads a shader map: the base map, then the shader id.
    pub fn load_shader_binary(stream: &mut NiBinaryStream) -> TextureMap {
        let mut map = TextureMap::load_binary(stream);
        map.kind = TextureMapKind::Shader;
        map.shader_id = read_u32(stream);
        map
    }

    /// Saves the map: the texture link id, the flags word, a
    /// has-transform byte, and the transform when present.
    pub fn save_binary(&self, stream: &mut NiBinaryStream) {
        let link_id = match &self.texture {
            Some(texture) => texture.borrow().id,
            None => 0,
        };
        stream.serialize_u32(link_id);
        stream.serialize_u16(self.flags);
        stream.serialize_bool(self.transform.is_some());
        if let Some(transform) = &self.transform {
            transform.save_binary(stream);
        }
    }

    /// Saves a shader map: the base map save, then the shader id.
    pub fn save_shader_binary(&self, stream: &mut NiBinaryStream) {
        self.save_binary(stream);
        stream.serialize_u32(self.shader_id);
    }
}

/// Destroys a texture map; flag bit 0 also releases its storage (a no-op
/// beyond the drop in this runtime).
pub fn destroy_texture_map(map: TextureMap, flags: u32) {
    drop(map);
    let _ = flags & 1;
}

/// Link-phase stream for the texturing property: a queue of counts and
/// a queue of linked texture sources, consumed in read order.
#[derive(Default)]
pub struct LinkStream {
    /// NIF version reported to the version-gated remapping.
    pub nif_version: u32,
    /// Pending count/presence values, in read order.
    pub counts: VecDeque<u32>,
    /// Pending linked texture sources, in read order.
    pub links: VecDeque<Option<SharedTextureSource>>,
}

impl LinkStream {
    /// Reads the next count value (0 when the queue is empty).
    pub fn next_count(&mut self) -> u32 {
        self.counts.pop_front().unwrap_or(0)
    }

    /// Reads the next linked texture source.
    pub fn next_link(&mut self) -> Option<SharedTextureSource> {
        self.links.pop_front().unwrap_or(None)
    }
}

/// The texturing property: flags, the map array, and the shader maps.
#[derive(Clone, Debug, Default)]
pub struct NiTexturingProperty {
    /// Base property name, compared by the base equality step.
    pub name: String,
    /// Object flags: multitexture bit 0, apply mode bits 1-3, present
    /// map count in bits 4-11.
    pub flags: u16,
    /// The map array (fixed slots first, decal maps from index 8).
    pub maps: Vec<Option<TextureMap>>,
    /// The shader map array, when present.
    pub shader_maps: Option<Vec<Option<TextureMap>>>,
    /// Property-level bump parameters reset at load: luma scale, luma
    /// offset, and the four bump matrix entries.
    pub bump_parameters: [f32; 6],
    /// Result the base property apply step reports.
    pub base_apply_result: bool,
}

impl NiTexturingProperty {
    /// Default construction: apply mode modulate, no maps.
    pub fn new() -> Self {
        let mut property = NiTexturingProperty {
            base_apply_result: true,
            ..Default::default()
        };
        property.set_apply_mode(APPLY_MODULATE);
        property
    }

    /// Construction with a base map looked up by name: the map array
    /// starts with nine slots, slot 0 holding a map built on the looked
    /// up texture and the rest empty; the flags keep only the low nibble
    /// and the top nibble, the multitexture bit is set only when a slot
    /// beyond slot 0 is occupied, and the apply mode is forced to
    /// modulate.
    pub fn new_with_base_map(base_texture: Option<SharedTextureSource>) -> Self {
        let mut property = NiTexturingProperty {
            base_apply_result: true,
            ..Default::default()
        };
        let mut first_map = TextureMap::new();
        first_map.texture = base_texture;
        property.maps = vec![
            Some(first_map),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        property.flags &= 0xf00f;
        let size = property.maps.len();
        let mut any_beyond_first = false;
        for i in 1..size {
            if property.maps[i].is_some() {
                property.flags |= 1;
                any_beyond_first = true;
                break;
            }
        }
        if !any_beyond_first {
            property.flags &= !1;
        }
        property.flags = (property.flags & !0xe) | (APPLY_MODULATE << 1);
        property
    }

    /// Sets the apply mode bits (1-3).
    pub fn set_apply_mode(&mut self, mode: u16) {
        self.flags = (self.flags & !0xe) | (mode << 1);
    }

    /// The apply mode.
    pub fn get_apply_mode(&self) -> u16 {
        (self.flags >> 1) & 7
    }

    /// Sets or clears the multitexture bit.
    pub fn set_multi_texture(&mut self, multi: bool) {
        if multi {
            self.flags |= 1;
        } else {
            self.flags &= !1;
        }
    }

    /// Recomputes the multitexture bit: set when any slot beyond slot 0
    /// holds a map.
    pub fn update_multi_texture(&mut self) {
        let size = self.maps.len();
        for i in 1..size {
            if self.maps[i].is_some() {
                self.set_multi_texture(true);
                return;
            }
        }
        self.set_multi_texture(false);
    }

    /// Increments the present-map count stored in flags bits 4-11.
    pub fn increment_map_count(&mut self) {
        let flags = self.flags;
        let mut count = (flags >> 4) & 0xff;
        count += 1;
        self.flags = ((count << 4) | (flags & 0xf00f)) as u16;
    }

    /// Decrements the present-map count stored in flags bits 4-11.
    fn decrement_map_count(&mut self) {
        let flags = self.flags;
        let mut count = (flags >> 4) & 0xff;
        count = count.wrapping_sub(1);
        self.flags = ((count << 4) | (flags & 0xf00f)) as u16;
    }

    /// Sets a decal map: the slot is the index plus 8. Inside the array
    /// the count rises when an empty slot gains a map and falls when an
    /// occupied slot is cleared; beyond the array it grows first and the
    /// count rises for a non-empty map. The multitexture bit is refreshed
    /// at the end.
    pub fn set_decal_map(&mut self, index: u32, map: Option<TextureMap>) {
        let position = (index + 8) as usize;
        if position < self.maps.len() {
            let old_map = self.maps[position].take();
            if map.is_some() {
                if old_map.is_none() {
                    self.increment_map_count();
                }
            } else if old_map.is_some() {
                self.decrement_map_count();
            }
            self.maps[position] = map;
        } else {
            if position >= self.maps.len() {
                self.maps.resize_with(position + 1, || None);
            }
            let new_map_present = map.is_some();
            self.maps[position] = map;
            if new_map_present {
                self.increment_map_count();
            }
        }
        self.update_multi_texture();
    }

    /// Sets a map slot directly, growing the array when needed.
    fn set_map_at_grow(&mut self, index: usize, map: Option<TextureMap>) {
        if index >= self.maps.len() {
            self.maps.resize_with(index + 1, || None);
        }
        self.maps[index] = map;
    }

    /// Link phase: reads the map count, clears the count bits, then for
    /// each present map assigns the linked texture (slots from 8 also
    /// raise the count). Files older than 0x14020005 then move the
    /// normal and parallax maps from slots 6 and 7 up to slots 8 and 9,
    /// shifting the decal maps up by the number moved; from 0x05000011
    /// the shader maps are linked the same way.
    pub fn link_object(&mut self, stream: &mut LinkStream) {
        let count = stream.next_count() as usize;
        self.flags &= 0xf00f;
        for i in 0..count {
            if stream.next_count() != 0 {
                let texture = stream.next_link();
                if let Some(Some(map)) = self.maps.get_mut(i) {
                    map.texture = texture;
                }
                if i >= 8 {
                    self.increment_map_count();
                }
            }
        }
        if stream.nif_version < 0x14020005 {
            let first_map = if self.maps.len() > 6 {
                self.maps[6].take()
            } else {
                None
            };
            let second_map = if self.maps.len() > 7 {
                self.maps[7].take()
            } else {
                None
            };
            if first_map.is_some() || second_map.is_some() {
                let mut added = 0usize;
                if first_map.is_some() {
                    added += 1;
                }
                if second_map.is_some() {
                    added += 1;
                }
                if (self.flags & 0xff0) > 0 && added != 0 {
                    let size = self.maps.len();
                    if size > 8 {
                        for j in (8..size).rev() {
                            let moved = self.maps[j].clone();
                            self.set_map_at_grow(added + j, moved);
                        }
                    }
                }
                if let Some(map) = first_map {
                    self.set_map_at_grow(8, Some(map));
                    self.set_map_at_grow(6, None);
                    self.increment_map_count();
                } else {
                    self.set_map_at_grow(8, None);
                }
                if let Some(map) = second_map {
                    self.set_map_at_grow(9, Some(map));
                    self.set_map_at_grow(7, None);
                    self.increment_map_count();
                } else if added == 2 {
                    self.set_map_at_grow(9, None);
                }
            } else {
                // Restore nothing: both slots were empty.
                if self.maps.len() > 6 {
                    self.maps[6] = first_map;
                }
                if self.maps.len() > 7 {
                    self.maps[7] = second_map;
                }
            }
        }
        if stream.nif_version >= 0x5000011 {
            let shader_count = stream.next_count() as usize;
            if self.shader_maps.is_none() {
                self.shader_maps = Some(Vec::new());
            }
            for i in 0..shader_count {
                if stream.next_count() != 0 {
                    let texture = stream.next_link();
                    if let Some(shader_maps) = &mut self.shader_maps {
                        if i >= shader_maps.len() {
                            shader_maps.resize_with(i + 1, || None);
                        }
                        if let Some(map) = &mut shader_maps[i] {
                            map.texture = texture;
                        }
                    }
                }
            }
        }
    }

    /// Applies every map's texture: the base apply must succeed first,
    /// then each present map in the map array and the shader map array
    /// applies its texture.
    pub fn apply_textures(&mut self, arg: u32) -> bool {
        if !self.base_apply_result {
            return false;
        }
        for slot in self.maps.iter_mut() {
            if let Some(map) = slot {
                if let Some(texture) = &map.texture {
                    texture.borrow_mut().apply(arg);
                }
            }
        }
        if let Some(shader_maps) = &mut self.shader_maps {
            for slot in shader_maps.iter_mut() {
                if let Some(map) = slot {
                    if let Some(texture) = &map.texture {
                        texture.borrow_mut().apply(arg);
                    }
                }
            }
        }
        true
    }

    /// Deep equality: base equality, the flags word, equal map counts,
    /// then per-slot comparison — the bump slot (5) by bump equality,
    /// the parallax slot (7) by value match, the rest by equivalence —
    /// and the shader maps by shader equality.
    pub fn equals(&self, other: &NiTexturingProperty) -> bool {
        if self.name != other.name {
            return false;
        }
        if self.flags != other.flags {
            return false;
        }
        let count = self.maps.len();
        if count != other.maps.len() {
            return false;
        }
        for i in 0..count {
            let mine = &self.maps[i];
            let theirs = &other.maps[i];
            match (mine, theirs) {
                (Some(a), Some(b)) => {
                    let ok = if i == 5 {
                        a.bump_is_equal(b)
                    } else if i == 7 {
                        a.parallax_matches_value(b)
                    } else {
                        a.is_equivalent(b)
                    };
                    if !ok {
                        return false;
                    }
                }
                (None, None) => {}
                _ => return false,
            }
        }
        if let Some(shader_maps) = &self.shader_maps {
            if other.shader_maps.is_none() {
                return false;
            }
            let other_shader_maps = other.shader_maps.as_ref().unwrap();
            if shader_maps.len() != other_shader_maps.len() {
                return false;
            }
            for i in 0..shader_maps.len() {
                match (&shader_maps[i], &other_shader_maps[i]) {
                    (Some(a), Some(b)) => {
                        if !a.shader_is_equal(b) {
                            return false;
                        }
                    }
                    (None, None) => {}
                    _ => return false,
                }
            }
            return true;
        }
        if other.shader_maps.is_none() {
            return true;
        }
        false
    }

    /// Loads the property from the stream with all version gates: the
    /// bump parameters reset first; pre-0x14010002 files carry an apply
    /// mode instead of the flags word (whose count bits are cleared on
    /// the new path); pre-0x14020005 files reserve two extra slots when
    /// more than six maps exist; slot 5 loads as a bump map, slot 7 (from
    /// 0x14020005) as a parallax map; from 0x05000011 the shader maps
    /// follow; the multitexture bit is recomputed at the end.
    pub fn load_binary(&mut self, stream: &mut NiBinaryStream) {
        let version = stream.nif_version;
        self.bump_parameters = [1.0, 0.0, 0.5, 0.0, 0.0, 0.5];
        if version < 0x14010002 {
            let mode = read_u32(stream);
            self.set_apply_mode(mode as u16);
        } else {
            self.flags = read_u16(stream);
            self.flags &= !0xff0;
        }
        let count = read_u32(stream) as usize;
        let mut size = count;
        if version < 0x14020005 && size > 6 {
            size += 2;
        }
        self.maps = vec![None; size];
        if version < 0x0303000d {
            stream.link_id_count = count as u32 + 1;
        } else {
            stream.link_id_count = count as u32;
        }
        for i in 0..count {
            let mut index = i;
            let exists = if version < 0x04010000 {
                read_u32(stream) != 0
            } else {
                read_bool(stream)
            };
            if version < 0x0303000d {
                if i >= 5 {
                    stream.link_id_count = 0;
                    index += 1;
                }
            } else if i == 5 {
                stream.link_id_count = exists as u32;
                if exists {
                    let map = TextureMap::load_bump_binary(stream);
                    self.set_map_at_grow(5, Some(map));
                } else {
                    self.set_map_at_grow(5, None);
                }
                continue;
            } else if i == 7 && version >= 0x14020005 {
                stream.link_id_count = exists as u32;
                if exists {
                    let map = TextureMap::load_parallax_binary(stream);
                    self.set_map_at_grow(7, Some(map));
                } else {
                    self.set_map_at_grow(7, None);
                }
                continue;
            }
            stream.link_id_count = exists as u32;
            if exists {
                let map = TextureMap::load_binary(stream);
                self.set_map_at_grow(index, Some(map));
            } else {
                self.set_map_at_grow(index, None);
            }
        }
        if version >= 0x05000011 {
            let shader_count = read_u32(stream) as usize;
            stream.link_id_count = shader_count as u32;
            if shader_count != 0 {
                let mut shader_maps: Vec<Option<TextureMap>> = vec![None; shader_count];
                for i in 0..shader_count {
                    let exists = read_bool(stream);
                    stream.link_id_count = exists as u32;
                    if exists {
                        shader_maps[i] = Some(TextureMap::load_shader_binary(stream));
                    }
                }
                self.shader_maps = Some(shader_maps);
            }
        }
        self.update_multi_texture();
    }

    /// Saves the property: the flags word, the map count, then each map
    /// preceded by a presence byte; the shader maps follow the same
    /// shape, with a zero count when no shader map array exists.
    pub fn save_binary(&self, stream: &mut NiBinaryStream) {
        stream.serialize_u16(self.flags);
        stream.serialize_u32(self.maps.len() as u32);
        for slot in &self.maps {
            stream.serialize_bool(slot.is_some());
            if let Some(map) = slot {
                map.save_binary(stream);
            }
        }
        if let Some(shader_maps) = &self.shader_maps {
            stream.serialize_u32(shader_maps.len() as u32);
            for slot in shader_maps {
                stream.serialize_bool(slot.is_some());
                if let Some(map) = slot {
                    map.save_shader_binary(stream);
                }
            }
        } else {
            stream.serialize_u32(0);
        }
    }

    /// Clones this property into `dest`: flags copied, the map array
    /// deep-cloned slot by slot (slot 5 as a bump map, slot 7 as a
    /// parallax map, the rest as plain maps), and the shader maps
    /// deep-cloned into a fresh array when the destination lacks one.
    pub fn clone_to(&self, dest: &mut NiTexturingProperty) {
        dest.name = self.name.clone();
        dest.flags = self.flags;
        dest.maps = vec![None; self.maps.len()];
        for i in 0..self.maps.len() {
            if let Some(map) = &self.maps[i] {
                let cloned = match i {
                    5 => {
                        let mut cloned = map.clone();
                        cloned.kind = TextureMapKind::Bump;
                        cloned
                    }
                    7 => {
                        let mut cloned = map.clone();
                        cloned.kind = TextureMapKind::Parallax;
                        cloned
                    }
                    _ => map.clone(),
                };
                dest.maps[i] = Some(cloned);
            }
        }
        if let Some(shader_maps) = &self.shader_maps {
            if dest.shader_maps.is_none() {
                dest.shader_maps = Some(Vec::new());
            }
            let dest_shader_maps = dest.shader_maps.as_mut().unwrap();
            *dest_shader_maps = vec![None; shader_maps.len()];
            for i in 0..shader_maps.len() {
                if let Some(map) = &shader_maps[i] {
                    dest_shader_maps[i] = Some(map.clone());
                }
            }
        }
    }

    /// Viewer strings: the class header, the apply mode, then for each
    /// present map its slot line (with the bump floats for slot 5, the
    /// parallax offset for slot 7, and a numbered decal label from slot
    /// 8), the texture line, and the clamp / filter / index lines built
    /// by the string builders; shader maps follow in the same shape.
    pub fn append_property_info(&self, strings: &mut ViewerStrings) {
        strings.append(rtti_name().to_string());
        strings.append(format!("Apply Mode: {}", self.get_apply_mode()));
        for i in 0..self.maps.len() {
            let map = match &self.maps[i] {
                Some(map) => map,
                None => continue,
            };
            match i {
                0 => strings.append(format!("Base Map: {}", i)),
                1 => strings.append(format!("Dark Map: {}", i)),
                2 => strings.append(format!("Detail Map: {}", i)),
                3 => strings.append(format!("Gloss Map: {}", i)),
                4 => strings.append(format!("Glow Map: {}", i)),
                5 => {
                    strings.append(format!("Bump Map: {}", i));
                    strings.append(format!("Luma Scale: {}", map.luma_scale));
                    strings.append(format!("Luma Offset: {}", map.luma_offset));
                    strings.append(format!("Bump Matrix 00: {}", map.bump_matrix[0]));
                    strings.append(format!("Bump Matrix 01: {}", map.bump_matrix[1]));
                    strings.append(format!("Bump Matrix 10: {}", map.bump_matrix[2]));
                    strings.append(format!("Bump Matrix 11: {}", map.bump_matrix[3]));
                }
                6 => strings.append(format!("Normal Map: {}", i)),
                7 => {
                    strings.append(format!("Parallax Map: {}", i));
                    strings.append(format!("Parallax Offset: {}", map.parallax_offset));
                }
                _ => strings.append(format!("Decal Map {}: {}", i - 8, i)),
            }
            strings.append(format!(
                "Texture: {}",
                if map.texture.is_some() { "set" } else { "null" }
            ));
            strings.append(build_texture_address_mode_string(
                "Clamp Mode",
                map.get_clamp_mode() as i32,
            ));
            strings.append(build_filter_mode_string(
                "Filter Mode",
                map.get_filter_mode(),
            ));
            strings.append(format!("Texture Index: {}", map.get_texture_index()));
        }
        if let Some(shader_maps) = &self.shader_maps {
            for j in 0..shader_maps.len() {
                let map = match &shader_maps[j] {
                    Some(map) => map,
                    None => continue,
                };
                strings.append(format!("Shader Map: {}", j));
                strings.append(format!("Shader ID: {}", map.shader_id));
                strings.append(format!(
                    "Texture: {}",
                    if map.texture.is_some() { "set" } else { "null" }
                ));
                strings.append(build_texture_address_mode_string(
                    "Clamp Mode",
                    map.get_clamp_mode() as i32,
                ));
                strings.append(build_filter_mode_string(
                    "Filter Mode",
                    map.get_filter_mode(),
                ));
                strings.append(format!("Texture Index: {}", map.get_texture_index()));
            }
        }
    }
}

/// Destroys a texturing property; flag bit 0 also releases its storage
/// (a no-op beyond the drop in this runtime).
pub fn destroy_texturing_property(property: NiTexturingProperty, flags: u32) {
    drop(property);
    let _ = flags & 1;
}

/// Reads one byte from the stream cursor (0 past the end).
fn read_u8(stream: &mut NiBinaryStream) -> u8 {
    let value = stream.written.get(stream.position).copied().unwrap_or(0);
    stream.position += 1;
    value
}

/// Reads a boolean byte from the stream cursor.
fn read_bool(stream: &mut NiBinaryStream) -> bool {
    read_u8(stream) != 0
}

/// Reads one unsigned short from the stream cursor.
fn read_u16(stream: &mut NiBinaryStream) -> u16 {
    let lo = read_u8(stream) as u16;
    let hi = read_u8(stream) as u16;
    lo | (hi << 8)
}

/// Reads one unsigned int from the stream cursor.
fn read_u32(stream: &mut NiBinaryStream) -> u32 {
    let mut value = 0u32;
    for i in 0..4 {
        value |= (read_u8(stream) as u32) << (8 * i);
    }
    value
}

/// Reads one float from the stream cursor.
fn read_f32(stream: &mut NiBinaryStream) -> f32 {
    f32::from_le_bytes(read_u32(stream).to_le_bytes())
}
