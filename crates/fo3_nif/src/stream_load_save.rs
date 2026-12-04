//! Load/SaveBinary field sequences for the straight-line classes: each
//! function calls the base class's LoadBinary/SaveBinary first (supplied
//! by the caller, mirroring the virtual base call in the original), then
//! reads or writes the class's own fields in canon order against the
//! stream's underlying (load) or backing (save) binary stream. Two rows
//! (NiColor SaveBinary, NiPoint2 LoadBinary) have no base call at all, and
//! two load rows end with a stream-level epilogue call, also supplied by
//! the caller.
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
    /// Constant assigned to the named field (no stream bytes).
    ConstAssign(&'static str),
    /// Stream-level epilogue call after the class's own fields.
    StreamCall,
}

/// The field sequence of one class's LoadBinary or SaveBinary.
#[derive(Clone, Copy, Debug)]
pub struct LoadSaveSpec {
    pub class_name: &'static str,
    pub is_load: bool,
    pub canon_va: u32,
    pub ops: &'static [StreamOp],
}

/// Field sequences for the functions implemented in this module,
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
    LoadSaveSpec {
        class_name: "NiPSysMeshUpdateModifier",
        is_load: true,
        canon_va: 0x00ac_00d0,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConstAssign("update_order"),
            StreamOp::StreamCall,
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendFloatInterpolator",
        is_load: true,
        canon_va: 0x008b_aab0,
        ops: &[StreamOp::BaseCall, StreamOp::Field("float_value")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineBasisData",
        is_load: false,
        canon_va: 0x008c_cb60,
        ops: &[StreamOp::BaseCall, StreamOp::Field("num_control_points")],
    },
    LoadSaveSpec {
        class_name: "NiBlendColorInterpolator",
        is_load: true,
        canon_va: 0x008c_f0d0,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("color_value")],
    },
    LoadSaveSpec {
        class_name: "NiBlendBoolInterpolator",
        is_load: true,
        canon_va: 0x008d_0500,
        ops: &[StreamOp::BaseCall, StreamOp::Field("bool_value")],
    },
    LoadSaveSpec {
        class_name: "NiFloatInterpController",
        is_load: true,
        canon_va: 0x0061_aa60,
        ops: &[StreamOp::BaseCall],
    },
    LoadSaveSpec {
        class_name: "NiCollisionObject",
        is_load: true,
        canon_va: 0x0094_5080,
        ops: &[StreamOp::BaseCall, StreamOp::StreamCall],
    },
    LoadSaveSpec {
        class_name: "BSPackedAdditionalGeometryData",
        is_load: true,
        canon_va: 0x0084_9ce0,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("first_value"),
            StreamOp::Field("second_value"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiIntegerExtraData",
        is_load: true,
        canon_va: 0x0086_3fa0,
        ops: &[StreamOp::BaseCall, StreamOp::Field("value")],
    },
    LoadSaveSpec {
        class_name: "NiLight",
        is_load: true,
        canon_va: 0x0083_c460,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("dimmer"),
            StreamOp::SubObject("ambient_color"),
            StreamOp::SubObject("diffuse_color"),
            StreamOp::SubObject("specular_color"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiColor",
        is_load: false,
        canon_va: 0x0083_fa20,
        ops: &[
            StreamOp::Field("red"),
            StreamOp::Field("green"),
            StreamOp::Field("blue"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPoint2",
        is_load: true,
        canon_va: 0x0083_3ab0,
        ops: &[StreamOp::Field("x"), StreamOp::Field("y")],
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

/// NiPSysMeshUpdateModifier's own step: after the particle-modifier base
/// portion, the update-order field is assigned the constant 6500 (no
/// stream bytes), then the stream-level epilogue call runs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshUpdateModifierFields {
    pub update_order: u32,
}

pub fn load_psys_mesh_update_modifier(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) -> MeshUpdateModifierFields {
    base_load(stream);
    let fields = MeshUpdateModifierFields {
        update_order: 6500,
    };
    stream_epilogue(stream);
    fields
}

/// NiBlendFloatInterpolator's own field: the float value stored after
/// the blend-interpolator base portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendFloatFields {
    pub float_value: f32,
}

pub fn load_blend_float_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BlendFloatFields {
    base_load(stream);
    BlendFloatFields {
        float_value: read_float(stream),
    }
}

/// NiBSplineBasisData's own field, written after the object base
/// portion: the spline basis's signed control-point count.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineBasisDataFields {
    pub num_control_points: i32,
}

pub fn save_bspline_basis_data(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineBasisDataFields,
) {
    base_save(stream);
    stream.write_u32(fields.num_control_points as u32);
}

/// NiBlendColorInterpolator's own field: the four-component colour
/// value stored after the blend-interpolator base portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendColorFields {
    pub color_value: [f32; 4],
}

pub fn load_blend_color_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BlendColorFields {
    base_load(stream);
    BlendColorFields {
        color_value: read_float_array(stream),
    }
}

/// NiBlendBoolInterpolator's own field: the single bool byte stored
/// after the blend-interpolator base portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendBoolFields {
    pub bool_value: bool,
}

pub fn load_blend_bool_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BlendBoolFields {
    base_load(stream);
    BlendBoolFields {
        bool_value: stream.read_u8() != 0,
    }
}

/// NiFloatInterpController's LoadBinary has no fields of its own: the
/// whole body is the single-interpolator-controller base call.
pub fn load_float_interp_controller(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) {
    base_load(stream);
}

/// NiCollisionObject's LoadBinary has no fields of its own: the object
/// base call, then the stream-level epilogue call.
pub fn load_collision_object(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) {
    base_load(stream);
    stream_epilogue(stream);
}

/// BSPackedAdditionalGeometryData's own fields: the two floats stored
/// after the additional-geometry-data base portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackedAdditionalGeometryDataFields {
    pub first_value: f32,
    pub second_value: f32,
}

pub fn load_bs_packed_additional_geometry_data(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> PackedAdditionalGeometryDataFields {
    base_load(stream);
    let first_value = read_float(stream);
    let second_value = read_float(stream);
    PackedAdditionalGeometryDataFields {
        first_value,
        second_value,
    }
}

/// NiIntegerExtraData's own field: the signed integer value stored
/// after the extra-data base portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IntegerExtraDataFields {
    pub value: i32,
}

pub fn load_integer_extra_data(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> IntegerExtraDataFields {
    base_load(stream);
    IntegerExtraDataFields {
        value: stream.read_i32(),
    }
}

/// NiLight's own fields, read after the dynamic-effect base portion:
/// the dimmer, then the ambient, diffuse and specular colours (three
/// floats each, in that order).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LightFields {
    pub dimmer: f32,
    pub ambient_color: [f32; 3],
    pub diffuse_color: [f32; 3],
    pub specular_color: [f32; 3],
}

pub fn load_light(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> LightFields {
    base_load(stream);
    let dimmer = read_float(stream);
    let ambient_color = read_float_array(stream);
    let diffuse_color = read_float_array(stream);
    let specular_color = read_float_array(stream);
    LightFields {
        dimmer,
        ambient_color,
        diffuse_color,
        specular_color,
    }
}

/// NiColor's SaveBinary has no base call: it writes the red, green and
/// blue components, in that order, to the backing stream.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorFields {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

pub fn save_color(stream: &mut BinaryStream, fields: &ColorFields) {
    write_float(stream, fields.red);
    write_float(stream, fields.green);
    write_float(stream, fields.blue);
}

/// NiPoint2's LoadBinary has no base call: it reads the x and y
/// coordinates, in that order, from the underlying stream.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point2Fields {
    pub x: f32,
    pub y: f32,
}

pub fn load_point2(stream: &mut BinaryStream) -> Point2Fields {
    let x = read_float(stream);
    let y = read_float(stream);
    Point2Fields { x, y }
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
    fn spec_table_covers_twenty_four_rows_with_unique_vas() {
        assert_eq!(LOAD_SAVE_SPECS.len(), 24);
        let mut vas: Vec<u32> = LOAD_SAVE_SPECS.iter().map(|s| s.canon_va).collect();
        vas.sort_unstable();
        vas.dedup();
        assert_eq!(vas.len(), 24);
        assert!(LOAD_SAVE_SPECS.iter().all(|s| !s.ops.is_empty()));
        // Every row except NiColor SaveBinary and NiPoint2 LoadBinary
        // (which have no base call) starts with the base call.
        assert!(LOAD_SAVE_SPECS
            .iter()
            .filter(|s| s.class_name != "NiColor" && s.class_name != "NiPoint2")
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
    fn mesh_update_modifier_assigns_constant_between_base_and_epilogue() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xEE]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        let fields = load_psys_mesh_update_modifier(&mut stream, &mut base, &mut epilogue);
        assert_eq!(fields.update_order, 6500);
        assert_eq!(stream.position(), 2);
    }

    #[test]
    fn blend_float_load_reads_one_float_after_base() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[2.5]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_float_interpolator(&mut stream, &mut base);
        assert_eq!(fields.float_value, 2.5);
        assert_eq!(stream.position(), 5);
    }

    #[test]
    fn bspline_basis_data_save_writes_signed_count_after_base() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let fields = BSplineBasisDataFields {
            num_control_points: -7,
        };
        save_bspline_basis_data(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend((-7i32).to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn blend_color_load_reads_four_floats_after_base() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[0.25, 0.5, 0.75, 1.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_color_interpolator(&mut stream, &mut base);
        assert_eq!(fields.color_value, [0.25, 0.5, 0.75, 1.0]);
        assert_eq!(stream.position(), 17);
    }

    #[test]
    fn blend_bool_load_reads_one_byte_after_base() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 1, 0xEE]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_bool_interpolator(&mut stream, &mut base);
        assert!(fields.bool_value);
        assert_eq!(stream.position(), 2);

        let mut stream = BinaryStream::from_buffer(vec![0]);
        let mut base = |_: &mut BinaryStream| {};
        let fields = load_blend_bool_interpolator(&mut stream, &mut base);
        assert!(!fields.bool_value);
    }

    #[test]
    fn float_interp_controller_load_is_base_call_only() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xEE]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        load_float_interp_controller(&mut stream, &mut base);
        assert_eq!(stream.position(), 1);
    }

    #[test]
    fn collision_object_load_is_base_then_epilogue() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xEE]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        load_collision_object(&mut stream, &mut base, &mut epilogue);
        assert_eq!(stream.position(), 2);
    }

    #[test]
    fn packed_additional_geometry_data_load_reads_two_floats() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[3.5, -1.25]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_bs_packed_additional_geometry_data(&mut stream, &mut base);
        assert_eq!(fields.first_value, 3.5);
        assert_eq!(fields.second_value, -1.25);
        assert_eq!(stream.position(), 9);
    }

    #[test]
    fn integer_extra_data_load_reads_signed_value() {
        let mut data = vec![0xAAu8];
        data.extend((-123i32).to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_integer_extra_data(&mut stream, &mut base);
        assert_eq!(fields.value, -123);
        assert_eq!(stream.position(), 5);
    }

    #[test]
    fn light_load_reads_dimmer_then_three_colors() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[0.75]));
        data.extend(floats_bytes(&[0.1, 0.2, 0.3]));
        data.extend(floats_bytes(&[0.4, 0.5, 0.6]));
        data.extend(floats_bytes(&[0.7, 0.8, 0.9]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_light(&mut stream, &mut base);
        assert_eq!(fields.dimmer, 0.75);
        assert_eq!(fields.ambient_color, [0.1, 0.2, 0.3]);
        assert_eq!(fields.diffuse_color, [0.4, 0.5, 0.6]);
        assert_eq!(fields.specular_color, [0.7, 0.8, 0.9]);
        assert_eq!(stream.position(), 41);
    }

    #[test]
    fn color_save_writes_three_components_without_base() {
        let mut stream = BinaryStream::new_empty();
        let fields = ColorFields {
            red: 1.0,
            green: 0.5,
            blue: 0.25,
        };
        save_color(&mut stream, &fields);
        assert_eq!(stream.buffer(), floats_bytes(&[1.0, 0.5, 0.25]).as_slice());
    }

    #[test]
    fn point2_load_reads_two_floats_without_base() {
        let mut stream = BinaryStream::from_buffer(floats_bytes(&[8.5, -9.5]));
        let fields = load_point2(&mut stream);
        assert_eq!(fields.x, 8.5);
        assert_eq!(fields.y, -9.5);
        assert_eq!(stream.position(), 8);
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
