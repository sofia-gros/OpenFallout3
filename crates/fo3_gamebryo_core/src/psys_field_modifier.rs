//! Particle-system field modifier: a particle modifier whose field object
//! exerts a force on the particles of its target system. The modifier
//! carries a magnitude and an attenuation for the field, plus an optional
//! maximum distance beyond which the field no longer applies (the squared
//! maximum distance is cached when the modifier is loaded).
//!
//! Field layout (byte offsets in the original object, total size 0x30):
//! base modifier part — name handle +0x08, order +0x0c, target +0x10,
//! active flag +0x14; field part — field object +0x18, magnitude +0x1c,
//! attenuation +0x20, use-max-distance flag +0x24, max distance +0x28,
//! max distance squared +0x2c.

use std::rc::Rc;

/// The scene object that acts as the source of the field. Its own equality
/// comparison is the field object's own operation; only the name is needed
/// by the field modifier itself (for the viewer strings).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldObjectState {
    /// Object ID, used when saving the field object as a stream link.
    pub object_id: usize,
    /// Object name.
    pub name: String,
}

impl FieldObjectState {
    /// Whether this field object equals another one.
    pub fn is_equal_to(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

/// Loading stream state: the version, the string table, the byte source
/// with its read position counter, and call counters for the stream-state
/// reset and the object-level base load.
#[derive(Default)]
pub struct LoadStreamState {
    /// Stream (NIF) version, consulted by the base load for the name read.
    pub nif_version: u32,
    /// String table entries the name read can resolve.
    pub string_table: Vec<String>,
    /// Byte source.
    pub data: Vec<u8>,
    /// Read cursor into the byte source.
    pub cursor: usize,
    /// Accumulated number of bytes the read function reported.
    pub bytes_read: u32,
    /// Number of stream-state resets performed.
    pub reset_count: u32,
    /// Number of object-level base loads performed.
    pub base_load_count: u32,
}

impl LoadStreamState {
    /// Reads exactly `buffer.len()` bytes if available; the number of bytes
    /// actually read is added to the position counter and returned.
    fn read_into(&mut self, buffer: &mut [u8]) -> u32 {
        let available = self.data.len().saturating_sub(self.cursor);
        let count = available.min(buffer.len());
        buffer[..count].copy_from_slice(&self.data[self.cursor..self.cursor + count]);
        self.cursor += count;
        self.bytes_read += count as u32;
        count as u32
    }

    /// Reads one little-endian u32.
    pub fn read_u32(&mut self) -> u32 {
        let mut bytes = [0u8; 4];
        self.read_into(&mut bytes);
        u32::from_le_bytes(bytes)
    }

    /// Reads one little-endian f32.
    pub fn read_f32(&mut self) -> f32 {
        let mut bytes = [0u8; 4];
        self.read_into(&mut bytes);
        f32::from_le_bytes(bytes)
    }

    /// Reads one byte.
    pub fn read_u8(&mut self) -> u8 {
        let mut byte = [0u8; 1];
        self.read_into(&mut byte);
        byte[0]
    }

    /// Resets the stream state (called by the base load after the order
    /// read, and again by the field modifier load before its own reads).
    pub fn reset_stream_state(&mut self) {
        self.reset_count += 1;
    }

    /// Reads a length-prefixed fixed string (the pre-string-table form of
    /// the base name read).
    fn read_fixed_string(&mut self) -> String {
        let length = self.read_u32() as usize;
        let mut bytes = vec![0u8; length];
        self.read_into(&mut bytes);
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Reads a string table entry (an index into the string table) for the
    /// base name read.
    fn read_string_table_entry(&mut self) -> String {
        let index = self.read_u32() as usize;
        self.string_table.get(index).cloned().unwrap_or_default()
    }
}

/// One recorded save operation, in call order.
#[derive(Clone, Debug, PartialEq)]
pub enum SaveEvent {
    /// The object-level base save was called.
    BaseSave,
    /// An object link for a name was written.
    NameLink(String),
    /// A link ID was saved for an object reference.
    LinkId(Option<usize>),
    /// A u32 was written.
    U32(u32),
    /// An f32 was written (recorded by its bit pattern).
    F32(u32),
    /// A single byte was written.
    U8(u8),
}

/// Saving stream state: the ordered record of save operations.
#[derive(Default)]
pub struct SaveStreamState {
    /// Save operations in call order.
    pub events: Vec<SaveEvent>,
}

impl SaveStreamState {
    /// Records the object-level base save.
    pub fn base_save(&mut self) {
        self.events.push(SaveEvent::BaseSave);
    }

    /// Writes an object link for a name.
    pub fn write_object_link(&mut self, name: &str) {
        self.events.push(SaveEvent::NameLink(name.to_string()));
    }

    /// Saves the link ID of an object reference.
    pub fn save_link_id(&mut self, object_id: Option<usize>) {
        self.events.push(SaveEvent::LinkId(object_id));
    }

    /// Writes one u32.
    pub fn write_u32(&mut self, value: u32) {
        self.events.push(SaveEvent::U32(value));
    }

    /// Writes one f32.
    pub fn write_f32(&mut self, value: f32) {
        self.events.push(SaveEvent::F32(value.to_bits()));
    }

    /// Writes one byte.
    pub fn write_u8(&mut self, value: u8) {
        self.events.push(SaveEvent::U8(value));
    }

    /// Writes one boolean as a single byte.
    pub fn write_bool(&mut self, value: bool) {
        self.write_u8(value as u8);
    }
}

/// The base particle modifier state shared by every particle modifier:
/// a name, an update order, the target particle system, and the active
/// flag.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleModifierState {
    /// Runtime type name, used by the same-type check in the equality
    /// comparison.
    pub type_name: String,
    /// Modifier name.
    pub name: String,
    /// Update order.
    pub order: u32,
    /// Target particle system (object ID), resolved outside the load.
    pub target: Option<usize>,
    /// Whether the modifier is active.
    pub active: bool,
}

impl ParticleModifierState {
    /// Whether the other object is of the same runtime type.
    pub fn is_same_as(&self, other: &Self) -> bool {
        self.type_name == other.type_name
    }

    /// Base equality: same type, then equal name, order and active flag
    /// (the target is not compared), short-circuiting in that order.
    pub fn is_equal_to(&self, other: &Self) -> bool {
        self.is_same_as(other)
            && self.name == other.name
            && self.order == other.order
            && self.active == other.active
    }

    /// Base load: the object-level base load, then the name (a fixed
    /// string for stream versions below 0x14010001, a string table entry
    /// otherwise), then the order, a stream-state reset, and the active
    /// byte. The target is not read here; it is resolved by the link step.
    pub fn load_binary(&mut self, stream: &mut LoadStreamState) {
        stream.base_load_count += 1;
        if stream.nif_version < 0x1401_0001 {
            self.name = stream.read_fixed_string();
        } else {
            self.name = stream.read_string_table_entry();
        }
        self.order = stream.read_u32();
        stream.reset_stream_state();
        let active_byte = stream.read_u8();
        self.active = active_byte != 0;
    }

    /// Base save: the object-level base save, then the name link, the
    /// order, the target link, and the active byte.
    pub fn save_binary(&self, stream: &mut SaveStreamState) {
        stream.base_save();
        stream.write_object_link(&self.name);
        stream.write_u32(self.order);
        stream.save_link_id(self.target);
        stream.write_bool(self.active);
    }

    /// Base viewer strings: the modifier class heading, then the name and
    /// the order entries (after the object-level base entries, which are
    /// produced by the object level itself).
    pub fn get_viewer_strings(&self, strings: &mut Vec<String>) {
        strings.push("--- NiPSysModifier ---".to_string());
        strings.push(format!("m_kName = {}", self.name));
        strings.push(format!("m_uiOrder = {}", self.order));
    }
}

/// The field modifier: a base particle modifier plus the field object,
/// the field magnitude and attenuation, and the optional maximum
/// distance (with its cached square).
#[derive(Clone, Debug, Default)]
pub struct ParticleFieldModifierState {
    /// Base particle modifier part.
    pub modifier: ParticleModifierState,
    /// The field object (resolved by the link step, not by the load).
    pub field_object: Option<Rc<FieldObjectState>>,
    /// Field magnitude.
    pub magnitude: f32,
    /// Field attenuation.
    pub attenuation: f32,
    /// Whether the maximum distance is applied.
    pub use_max_distance: bool,
    /// Maximum distance.
    pub max_distance: f32,
    /// Cached square of the maximum distance (set by the load).
    pub max_distance_squared: f32,
}

impl ParticleFieldModifierState {
    /// Equality: the base comparison first; then the field objects must
    /// either both be absent, or both be present and equal; then
    /// magnitude, attenuation, the use-max-distance flag and the max
    /// distance must all match. The cached squared distance is not
    /// compared.
    pub fn is_equal_to(&self, other: &Self) -> bool {
        if !self.modifier.is_equal_to(&other.modifier) {
            return false;
        }
        if (self.field_object.is_some() && other.field_object.is_none())
            || (self.field_object.is_none() && other.field_object.is_some())
            || (self.field_object.is_some()
                && other.field_object.is_some()
                && !self
                    .field_object
                    .as_ref()
                    .unwrap()
                    .is_equal_to(other.field_object.as_ref().unwrap()))
        {
            return false;
        }
        if other.magnitude != self.magnitude
            || other.attenuation != self.attenuation
            || other.use_max_distance != self.use_max_distance
            || other.max_distance != self.max_distance
        {
            return false;
        }
        true
    }

    /// Load: the base load, a stream-state reset, then magnitude,
    /// attenuation, the use-max-distance byte and the max distance, in
    /// that order; finally the squared max distance is cached as the
    /// product of the max distance with itself. The field object is not
    /// read here; it is resolved by the link step.
    pub fn load_binary(&mut self, stream: &mut LoadStreamState) {
        self.modifier.load_binary(stream);
        stream.reset_stream_state();
        self.magnitude = stream.read_f32();
        self.attenuation = stream.read_f32();
        let flag = stream.read_u8();
        self.use_max_distance = flag != 0;
        self.max_distance = stream.read_f32();
        self.max_distance_squared = self.max_distance * self.max_distance;
    }

    /// Save: the base save, then the field object link, the magnitude,
    /// the attenuation, the use-max-distance flag as one byte, and the
    /// max distance. The cached squared distance is not saved.
    pub fn save_binary(&self, stream: &mut SaveStreamState) {
        self.modifier.save_binary(stream);
        stream.save_link_id(self.field_object.as_ref().map(|object| object.object_id));
        stream.write_f32(self.magnitude);
        stream.write_f32(self.attenuation);
        let use_max_distance_byte = self.use_max_distance as u8;
        stream.write_u8(use_max_distance_byte);
        stream.write_f32(self.max_distance);
    }

    /// Viewer strings: the base entries first, then the field modifier
    /// class heading and the field object (its name, or "None"), the
    /// magnitude, the attenuation, the use-max-distance flag and the max
    /// distance entries.
    pub fn get_viewer_strings(&self, strings: &mut Vec<String>) {
        self.modifier.get_viewer_strings(strings);
        strings.push("--- NiPSysFieldModifier ---".to_string());
        strings.push(format!(
            "Field Object = {}",
            match &self.field_object {
                Some(object) => object.name.as_str(),
                None => "None",
            }
        ));
        strings.push(format!("Magnitude = {}", format_float_g(self.magnitude)));
        strings.push(format!(
            "Attenuation = {}",
            format_float_g(self.attenuation)
        ));
        strings.push(format!(
            "Use Max Distance = {}",
            if self.use_max_distance {
                "true"
            } else {
                "false"
            }
        ));
        strings.push(format!(
            "Max Distance = {}",
            format_float_g(self.max_distance)
        ));
    }
}

/// Formats a float the way C's `%g` conversion does (six significant
/// digits, trailing zeros removed, exponent form outside [1e-4, 1e6)).
fn format_float_g(value: f32) -> String {
    let value = value as f64;
    if value == 0.0 {
        return if value.is_sign_negative() {
            "-0".to_string()
        } else {
            "0".to_string()
        };
    }
    if !value.is_finite() {
        return format!("{}", value);
    }
    let scientific = format!("{:.5e}", value);
    let (mantissa_text, exponent_text) = scientific
        .split_once('e')
        .expect("scientific notation contains exponent");
    let exponent: i32 = exponent_text.parse().expect("exponent is numeric");
    if (-4..6).contains(&exponent) {
        let decimals = (5 - exponent) as usize;
        let fixed = format!("{:.*}", decimals, value);
        trim_trailing_zeros(fixed)
    } else {
        let mantissa = trim_trailing_zeros(mantissa_text.to_string());
        let sign = if exponent < 0 { "-" } else { "+" };
        format!("{}e{}{:02}", mantissa, sign, exponent.abs())
    }
}

fn trim_trailing_zeros(mut text: String) -> String {
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_modifier() -> ParticleFieldModifierState {
        ParticleFieldModifierState {
            modifier: ParticleModifierState {
                type_name: "NiPSysFieldModifier".to_string(),
                name: "FieldMod".to_string(),
                order: 7,
                target: Some(42),
                active: true,
            },
            field_object: Some(Rc::new(FieldObjectState {
                object_id: 99,
                name: "FieldObj".to_string(),
            })),
            magnitude: 2.5,
            attenuation: 0.5,
            use_max_distance: true,
            max_distance: 3.0,
            max_distance_squared: 9.0,
        }
    }

    #[test]
    fn load_reads_fields_in_order_and_caches_squared_distance() {
        let mut data = Vec::new();
        data.extend_from_slice(&1u32.to_le_bytes()); // string table index
        data.extend_from_slice(&7u32.to_le_bytes()); // order
        data.push(1); // active byte
        data.extend_from_slice(&2.5f32.to_le_bytes()); // magnitude
        data.extend_from_slice(&0.5f32.to_le_bytes()); // attenuation
        data.push(1); // use-max-distance flag
        data.extend_from_slice(&3.0f32.to_le_bytes()); // max distance
        let mut stream = LoadStreamState {
            nif_version: 0x1402_0007,
            string_table: vec!["Other".to_string(), "FieldMod".to_string()],
            data,
            ..Default::default()
        };
        let mut modifier = ParticleFieldModifierState::default();
        modifier.load_binary(&mut stream);
        assert_eq!(modifier.modifier.name, "FieldMod");
        assert_eq!(modifier.modifier.order, 7);
        assert!(modifier.modifier.active);
        assert_eq!(modifier.magnitude, 2.5);
        assert_eq!(modifier.attenuation, 0.5);
        assert!(modifier.use_max_distance);
        assert_eq!(modifier.max_distance, 3.0);
        assert_eq!(modifier.max_distance_squared, 9.0);
        // One reset inside the base load, one after it in this load.
        assert_eq!(stream.reset_count, 2);
        assert_eq!(stream.base_load_count, 1);
        assert_eq!(stream.bytes_read, 22);
        assert!(modifier.field_object.is_none());
    }

    #[test]
    fn load_old_version_reads_fixed_string_and_zero_flag() {
        let mut data = Vec::new();
        data.extend_from_slice(&3u32.to_le_bytes()); // fixed string length
        data.extend_from_slice(b"Old"); // fixed string bytes
        data.extend_from_slice(&2u32.to_le_bytes()); // order
        data.push(0); // active byte
        data.extend_from_slice(&1.25f32.to_le_bytes());
        data.extend_from_slice(&0.25f32.to_le_bytes());
        data.push(0); // use-max-distance flag
        data.extend_from_slice(&(-2.0f32).to_le_bytes());
        let mut stream = LoadStreamState {
            nif_version: 0x0a01_0001,
            data,
            ..Default::default()
        };
        let mut modifier = ParticleFieldModifierState::default();
        modifier.load_binary(&mut stream);
        assert_eq!(modifier.modifier.name, "Old");
        assert!(!modifier.modifier.active);
        assert!(!modifier.use_max_distance);
        assert_eq!(modifier.max_distance, -2.0);
        assert_eq!(modifier.max_distance_squared, 4.0);
    }

    #[test]
    fn save_writes_base_then_field_values_in_order() {
        let modifier = sample_modifier();
        let mut stream = SaveStreamState::default();
        modifier.save_binary(&mut stream);
        assert_eq!(
            stream.events,
            vec![
                SaveEvent::BaseSave,
                SaveEvent::NameLink("FieldMod".to_string()),
                SaveEvent::U32(7),
                SaveEvent::LinkId(Some(42)),
                SaveEvent::U8(1),
                SaveEvent::LinkId(Some(99)),
                SaveEvent::F32(2.5f32.to_bits()),
                SaveEvent::F32(0.5f32.to_bits()),
                SaveEvent::U8(1),
                SaveEvent::F32(3.0f32.to_bits()),
            ]
        );
    }

    #[test]
    fn is_equal_requires_base_field_object_and_all_four_values() {
        let base = sample_modifier();
        assert!(base.is_equal_to(&sample_modifier()));

        // The cached squared distance is not part of the comparison.
        let mut other = sample_modifier();
        other.max_distance_squared = 123.0;
        assert!(base.is_equal_to(&other));

        // Base differences fail first.
        let mut other = sample_modifier();
        other.modifier.order = 8;
        assert!(!base.is_equal_to(&other));
        let mut other = sample_modifier();
        other.modifier.active = false;
        assert!(!base.is_equal_to(&other));

        // Field object presence must match on both sides.
        let mut other = sample_modifier();
        other.field_object = None;
        assert!(!base.is_equal_to(&other));
        let mut no_object = sample_modifier();
        no_object.field_object = None;
        assert!(!no_object.is_equal_to(&base));
        assert!(no_object.is_equal_to(&{
            let mut copy = sample_modifier();
            copy.field_object = None;
            copy
        }));

        // Present field objects must themselves be equal.
        let mut other = sample_modifier();
        other.field_object = Some(Rc::new(FieldObjectState {
            object_id: 100,
            name: "Different".to_string(),
        }));
        assert!(!base.is_equal_to(&other));

        // Each of the four compared values decides on its own.
        let mut other = sample_modifier();
        other.magnitude = 2.6;
        assert!(!base.is_equal_to(&other));
        let mut other = sample_modifier();
        other.attenuation = 0.6;
        assert!(!base.is_equal_to(&other));
        let mut other = sample_modifier();
        other.use_max_distance = false;
        assert!(!base.is_equal_to(&other));
        let mut other = sample_modifier();
        other.max_distance = 3.5;
        assert!(!base.is_equal_to(&other));
    }

    #[test]
    fn viewer_strings_list_base_then_field_entries() {
        let modifier = sample_modifier();
        let mut strings = Vec::new();
        modifier.get_viewer_strings(&mut strings);
        assert_eq!(
            strings,
            vec![
                "--- NiPSysModifier ---".to_string(),
                "m_kName = FieldMod".to_string(),
                "m_uiOrder = 7".to_string(),
                "--- NiPSysFieldModifier ---".to_string(),
                "Field Object = FieldObj".to_string(),
                "Magnitude = 2.5".to_string(),
                "Attenuation = 0.5".to_string(),
                "Use Max Distance = true".to_string(),
                "Max Distance = 3".to_string(),
            ]
        );

        let mut no_object = sample_modifier();
        no_object.field_object = None;
        no_object.use_max_distance = false;
        let mut strings = Vec::new();
        no_object.get_viewer_strings(&mut strings);
        assert_eq!(strings[4], "Field Object = None");
        assert_eq!(strings[7], "Use Max Distance = false");
    }
}
