//! Load/SaveBinary field sequences for the straight-line interpolator
//! classes: each function calls the base class's LoadBinary/SaveBinary
//! first (supplied by the caller, mirroring the virtual base call in the
//! original), then reads or writes the class's own fields in canon order
//! against the stream's underlying (load) or backing (save) binary stream.
//!
//! The quaternion-transform sub-object value is represented by its own
//! field sequence (translation, rotation, scale), which is the sequence
//! its LoadBinary/SaveBinary performs for the modern stream layout.

use crate::stream::BinaryStream;

/// One step of a class's LoadBinary/SaveBinary field sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamOp {
    /// Call the base class's LoadBinary/SaveBinary first.
    BaseCall,
    /// Typed primitive stream read/write of the named field.
    Field(&'static str),
    /// Sub-object's own LoadBinary/SaveBinary on the named field.
    SubObject(&'static str),
}

/// The field sequence of one class's LoadBinary or SaveBinary.
#[derive(Clone, Copy, Debug)]
pub struct LoadSaveSpec {
    pub class_name: &'static str,
    pub is_load: bool,
    pub canon_va: u32,
    pub ops: &'static [StreamOp],
}

/// Field sequences for the twelve functions implemented in this module,
/// in canon order.
pub static LOAD_SAVE_SPECS: &[LoadSaveSpec] = &[
    LoadSaveSpec {
        class_name: "NiBlendQuaternionInterpolator",
        is_load: true,
        canon_va: 0x004a_f650,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("quaternion_value")],
    },
    LoadSaveSpec {
        class_name: "NiBlendQuaternionInterpolator",
        is_load: false,
        canon_va: 0x004a_f670,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("quaternion_value")],
    },
    LoadSaveSpec {
        class_name: "NiBlendPoint3Interpolator",
        is_load: false,
        canon_va: 0x004a_fa50,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("point3_value")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineTransformInterpolator",
        is_load: false,
        canon_va: 0x008c_a2c0,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("transform"),
            StreamOp::Field("translation_handle"),
            StreamOp::Field("rotation_handle"),
            StreamOp::Field("scale_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplineTransformInterpolator",
        is_load: true,
        canon_va: 0x008c_a350,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("transform"),
            StreamOp::Field("translation_handle"),
            StreamOp::Field("rotation_handle"),
            StreamOp::Field("scale_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplinePoint3Interpolator",
        is_load: false,
        canon_va: 0x008c_a750,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("point3_value"),
            StreamOp::Field("point3_control_point_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplinePoint3Interpolator",
        is_load: true,
        canon_va: 0x008c_a7e0,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("point3_value"),
            StreamOp::Field("point3_control_point_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplineFloatInterpolator",
        is_load: true,
        canon_va: 0x008c_ab70,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("float_value"),
            StreamOp::Field("float_control_point_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompTransformInterpolator",
        is_load: true,
        canon_va: 0x008c_aff0,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompPoint3Interpolator",
        is_load: true,
        canon_va: 0x008c_b2b0,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompFloatInterpolator",
        is_load: true,
        canon_va: 0x008c_b520,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompColorInterpolator",
        is_load: false,
        canon_va: 0x008c_b830,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
];

fn read_float(stream: &mut BinaryStream) -> f32 {
    f32::from_bits(stream.read_u32())
}

fn write_float(stream: &mut BinaryStream, value: f32) {
    stream.write_u32(value.to_bits());
}

fn read_float_array<const N: usize>(stream: &mut BinaryStream) -> [f32; N] {
    let mut values = [0.0f32; N];
    for value in values.iter_mut() {
        *value = read_float(stream);
    }
    values
}

fn write_float_array<const N: usize>(stream: &mut BinaryStream, values: &[f32; N]) {
    for value in values.iter() {
        write_float(stream, *value);
    }
}

/// A quaternion-transform value: translation (3 floats), rotation
/// quaternion (4 floats), then the uniform scale, in sub-object order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QuatTransformValue {
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: f32,
}

fn load_quat_transform(stream: &mut BinaryStream) -> QuatTransformValue {
    let translation = read_float_array(stream);
    let rotation = read_float_array(stream);
    let scale = read_float(stream);
    QuatTransformValue {
        translation,
        rotation,
        scale,
    }
}

fn save_quat_transform(stream: &mut BinaryStream, value: &QuatTransformValue) {
    write_float_array(stream, &value.translation);
    write_float_array(stream, &value.rotation);
    write_float(stream, value.scale);
}

/// NiBlendQuaternionInterpolator's own field: the quaternion value stored
/// after the blend-interpolator base portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendQuaternionFields {
    pub quaternion_value: [f32; 4],
}

pub fn load_blend_quaternion_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BlendQuaternionFields {
    base_load(stream);
    BlendQuaternionFields {
        quaternion_value: read_float_array(stream),
    }
}

pub fn save_blend_quaternion_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendQuaternionFields,
) {
    base_save(stream);
    write_float_array(stream, &fields.quaternion_value);
}

/// NiBlendPoint3Interpolator's own field: the point-3 value stored after
/// the blend-interpolator base portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendPoint3Fields {
    pub point3_value: [f32; 3],
}

pub fn save_blend_point3_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendPoint3Fields,
) {
    base_save(stream);
    write_float_array(stream, &fields.point3_value);
}

/// NiBSplineTransformInterpolator's own fields: the transform value, then
/// the translation, rotation and scale control-point handles.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineTransformFields {
    pub transform: QuatTransformValue,
    pub translation_handle: u32,
    pub rotation_handle: u32,
    pub scale_handle: u32,
}

pub fn load_bspline_transform_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplineTransformFields {
    base_load(stream);
    let transform = load_quat_transform(stream);
    let translation_handle = stream.read_u32();
    let rotation_handle = stream.read_u32();
    let scale_handle = stream.read_u32();
    BSplineTransformFields {
        transform,
        translation_handle,
        rotation_handle,
        scale_handle,
    }
}

pub fn save_bspline_transform_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineTransformFields,
) {
    base_save(stream);
    save_quat_transform(stream, &fields.transform);
    stream.write_u32(fields.translation_handle);
    stream.write_u32(fields.rotation_handle);
    stream.write_u32(fields.scale_handle);
}

/// NiBSplinePoint3Interpolator's own fields: the point-3 value, then its
/// control-point handle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplinePoint3Fields {
    pub point3_value: [f32; 3],
    pub point3_control_point_handle: u32,
}

pub fn load_bspline_point3_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplinePoint3Fields {
    base_load(stream);
    let point3_value = read_float_array(stream);
    let point3_control_point_handle = stream.read_u32();
    BSplinePoint3Fields {
        point3_value,
        point3_control_point_handle,
    }
}

pub fn save_bspline_point3_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplinePoint3Fields,
) {
    base_save(stream);
    write_float_array(stream, &fields.point3_value);
    stream.write_u32(fields.point3_control_point_handle);
}

/// NiBSplineFloatInterpolator's own fields: the float value, then its
/// control-point handle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineFloatFields {
    pub float_value: f32,
    pub float_control_point_handle: u32,
}

pub fn load_bspline_float_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplineFloatFields {
    base_load(stream);
    let float_value = read_float(stream);
    let float_control_point_handle = stream.read_u32();
    BSplineFloatFields {
        float_value,
        float_control_point_handle,
    }
}

/// NiBSplineCompTransformInterpolator's own field, read after the whole
/// transform-interpolator chain: six floats holding the translation,
/// rotation and scale offset/half-range pairs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineCompTransformFields {
    pub base: BSplineTransformFields,
    pub offset_and_half_range: [f32; 6],
}

pub fn load_bspline_comp_transform_interpolator(
    stream: &mut BinaryStream,
    spline_base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplineCompTransformFields {
    let base = load_bspline_transform_interpolator(stream, spline_base_load);
    BSplineCompTransformFields {
        base,
        offset_and_half_range: read_float_array(stream),
    }
}

/// NiBSplineCompPoint3Interpolator's own field, read after the whole
/// point-3-interpolator chain: the two-float offset/half-range pair stored
/// at the sequence-offset field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineCompPoint3Fields {
    pub base: BSplinePoint3Fields,
    pub offset_and_half_range: [f32; 2],
}

pub fn load_bspline_comp_point3_interpolator(
    stream: &mut BinaryStream,
    spline_base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplineCompPoint3Fields {
    let base = load_bspline_point3_interpolator(stream, spline_base_load);
    BSplineCompPoint3Fields {
        base,
        offset_and_half_range: read_float_array(stream),
    }
}

/// NiBSplineCompFloatInterpolator's own field, read after the whole
/// float-interpolator chain: the two-float offset/half-range pair.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineCompFloatFields {
    pub base: BSplineFloatFields,
    pub offset_and_half_range: [f32; 2],
}

pub fn load_bspline_comp_float_interpolator(
    stream: &mut BinaryStream,
    spline_base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplineCompFloatFields {
    let base = load_bspline_float_interpolator(stream, spline_base_load);
    BSplineCompFloatFields {
        base,
        offset_and_half_range: read_float_array(stream),
    }
}

/// NiBSplineCompColorInterpolator's own field, written after the whole
/// colour-interpolator base chain: the two-float offset/half-range pair
/// (8 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineCompColorFields {
    pub offset_and_half_range: [f32; 2],
}

pub fn save_bspline_comp_color_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineCompColorFields,
) {
    base_save(stream);
    write_float_array(stream, &fields.offset_and_half_range);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floats_bytes(values: &[f32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn sorted(bytes: &[u8]) -> Vec<u8> {
        let mut copy = bytes.to_vec();
        copy.sort_unstable();
        copy
    }

    #[test]
    fn spec_table_covers_twelve_rows_with_unique_vas() {
        assert_eq!(LOAD_SAVE_SPECS.len(), 12);
        let mut vas: Vec<u32> = LOAD_SAVE_SPECS.iter().map(|s| s.canon_va).collect();
        vas.sort_unstable();
        vas.dedup();
        assert_eq!(vas.len(), 12);
        assert!(LOAD_SAVE_SPECS.iter().all(|s| !s.ops.is_empty()));
        assert!(LOAD_SAVE_SPECS
            .iter()
            .all(|s| s.ops[0] == StreamOp::BaseCall));
    }

    #[test]
    fn blend_quaternion_load_reads_base_then_four_floats() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[1.0, 2.0, 3.0, 4.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_quaternion_interpolator(&mut stream, &mut base);
        assert_eq!(fields.quaternion_value, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(stream.position(), 17);
    }

    #[test]
    fn blend_quaternion_save_writes_base_then_four_floats() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let fields = BlendQuaternionFields {
            quaternion_value: [1.0, 2.0, 3.0, 4.0],
        };
        save_blend_quaternion_interpolator(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[1.0, 2.0, 3.0, 4.0]));
        assert_eq!(sorted(stream.buffer()), sorted(&expected));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn blend_point3_save_writes_base_then_three_floats() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xBB);
        };
        let fields = BlendPoint3Fields {
            point3_value: [5.0, 6.0, 7.0],
        };
        save_blend_point3_interpolator(&mut stream, &mut base, &fields);
        let mut expected = vec![0xBBu8];
        expected.extend(floats_bytes(&[5.0, 6.0, 7.0]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn bspline_transform_round_trip_preserves_order() {
        let fields = BSplineTransformFields {
            transform: QuatTransformValue {
                translation: [1.0, 2.0, 3.0],
                rotation: [0.0, 0.0, 0.0, 1.0],
                scale: 2.5,
            },
            translation_handle: 11,
            rotation_handle: 22,
            scale_handle: 33,
        };
        let mut stream = BinaryStream::new_empty();
        let mut save_base = |s: &mut BinaryStream| {
            s.write_u32(0xDEAD_BEEF);
        };
        save_bspline_transform_interpolator(&mut stream, &mut save_base, &fields);
        assert_eq!(stream.buffer().len(), 4 + 32 + 12);

        let mut read_stream = BinaryStream::from_buffer(stream.into_buffer());
        let mut load_base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u32(), 0xDEAD_BEEF);
        };
        let loaded = load_bspline_transform_interpolator(&mut read_stream, &mut load_base);
        assert_eq!(loaded, fields);
    }

    #[test]
    fn bspline_point3_round_trip() {
        let fields = BSplinePoint3Fields {
            point3_value: [9.0, 8.0, 7.0],
            point3_control_point_handle: 42,
        };
        let mut stream = BinaryStream::new_empty();
        let mut save_base = |s: &mut BinaryStream| {
            s.write_u8(1);
        };
        save_bspline_point3_interpolator(&mut stream, &mut save_base, &fields);
        let mut read_stream = BinaryStream::from_buffer(stream.into_buffer());
        let mut load_base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 1);
        };
        assert_eq!(
            load_bspline_point3_interpolator(&mut read_stream, &mut load_base),
            fields
        );
    }

    #[test]
    fn bspline_float_load_reads_value_then_handle() {
        let mut data = floats_bytes(&[3.25]);
        data.extend(77u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |_: &mut BinaryStream| {};
        let fields = load_bspline_float_interpolator(&mut stream, &mut base);
        assert_eq!(fields.float_value, 3.25);
        assert_eq!(fields.float_control_point_handle, 77);
    }

    #[test]
    fn comp_transform_load_reads_six_floats_after_base_chain() {
        // Base chain: spline base sentinel (1 byte) + transform chain.
        let mut data = vec![0xCCu8];
        data.extend(floats_bytes(&[1.0, 2.0, 3.0])); // translation
        data.extend(floats_bytes(&[0.0, 0.0, 0.0, 1.0])); // rotation
        data.extend(floats_bytes(&[1.5])); // scale
        data.extend(5u32.to_le_bytes());
        data.extend(6u32.to_le_bytes());
        data.extend(7u32.to_le_bytes());
        data.extend(floats_bytes(&[10.0, 11.0, 12.0, 13.0, 14.0, 15.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xCC);
        };
        let fields = load_bspline_comp_transform_interpolator(&mut stream, &mut base);
        assert_eq!(fields.base.translation_handle, 5);
        assert_eq!(fields.base.scale_handle, 7);
        assert_eq!(
            fields.offset_and_half_range,
            [10.0, 11.0, 12.0, 13.0, 14.0, 15.0]
        );
        assert_eq!(stream.position() as usize, 1 + 32 + 12 + 24);
    }

    #[test]
    fn comp_point3_and_comp_float_load_read_two_float_pairs() {
        let mut data = floats_bytes(&[1.0, 2.0, 3.0]);
        data.extend(9u32.to_le_bytes());
        data.extend(floats_bytes(&[20.0, 21.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |_: &mut BinaryStream| {};
        let point3 = load_bspline_comp_point3_interpolator(&mut stream, &mut base);
        assert_eq!(point3.offset_and_half_range, [20.0, 21.0]);

        let mut data = floats_bytes(&[4.5]);
        data.extend(3u32.to_le_bytes());
        data.extend(floats_bytes(&[30.0, 31.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |_: &mut BinaryStream| {};
        let float_fields = load_bspline_comp_float_interpolator(&mut stream, &mut base);
        assert_eq!(float_fields.base.float_value, 4.5);
        assert_eq!(float_fields.offset_and_half_range, [30.0, 31.0]);
    }

    #[test]
    fn comp_color_save_writes_eight_bytes_after_base() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xDD);
        };
        let fields = BSplineCompColorFields {
            offset_and_half_range: [40.0, 41.0],
        };
        save_bspline_comp_color_interpolator(&mut stream, &mut base, &fields);
        let mut expected = vec![0xDDu8];
        expected.extend(floats_bytes(&[40.0, 41.0]));
        assert_eq!(stream.buffer().len(), 9);
        assert_eq!(stream.buffer(), expected.as_slice());
    }
}
