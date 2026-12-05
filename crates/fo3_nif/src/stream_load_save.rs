//! Load/SaveBinary field sequences for the straight-line classes: each
//! function calls the base class's LoadBinary/SaveBinary first (supplied
//! by the caller, mirroring the virtual base call in the original), then
//! reads or writes the class's own fields in canon order against the
//! stream's underlying (load) or backing (save) binary stream. Three rows
//! (NiColor SaveBinary, NiPoint2 LoadBinary, NiTransform LoadBinary) have
//! no base call at all, and several load rows carry a stream-level
//! epilogue call, also supplied by the caller: for NiPSysVolumeEmitter,
//! NiPSysPlanarCollider, NiPSysDragModifier and NiPSysEmitterCtlr it sits
//! immediately after the base call, before any of the class's own fields;
//! NiPSysCollider instead carries three epilogue calls after its own
//! fields. BooleanKey, like NiPoint2, is a standalone key value with no
//! base call.
//!
//! A second group of rows is version-gated: the caller supplies the
//! stream version and the gated steps run only inside their version
//! range, in the original order. In this group the interpolator
//! controller chain is implemented concretely (the single-interpolator
//! controller builds on the interpolator controller, and the particle
//! system modifier controller builds on both), resolved objects are
//! stored as their resolved object index (the reference-count swap in
//! the original is the caller's ownership model, as with the link
//! steps above), and version-selected string reads are supplied by the
//! caller as callbacks, one per reader kind.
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
    /// Stream link step for the named field: on save the stream
    /// records the field object's link ID; on load the stream resolves
    /// the field object from the link ID it reads.
    Link(&'static str),
    /// Field step that runs only when the body's version gate or
    /// value condition holds.
    ConditionalField(&'static str),
    /// Link resolution step that runs only when the body's version
    /// gate holds.
    ConditionalLink(&'static str),
}

/// The field sequence of one class's LoadBinary or SaveBinary.
#[derive(Clone, Copy, Debug)]
pub struct LoadSaveSpec {
    pub class_name: &'static str,
    pub is_load: bool,
    pub ops: &'static [StreamOp],
}

/// Field sequences for the functions implemented in this module,
/// in canon order.
pub static LOAD_SAVE_SPECS: &[LoadSaveSpec] = &[
    LoadSaveSpec {
        class_name: "NiBlendQuaternionInterpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("quaternion_value")],
    },
    LoadSaveSpec {
        class_name: "NiBlendQuaternionInterpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("quaternion_value")],
    },
    LoadSaveSpec {
        class_name: "NiBlendPoint3Interpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("point3_value")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineTransformInterpolator",
        is_load: false,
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
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("point3_value"),
            StreamOp::Field("point3_control_point_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplinePoint3Interpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("point3_value"),
            StreamOp::Field("point3_control_point_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplineFloatInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("float_value"),
            StreamOp::Field("float_control_point_handle"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompTransformInterpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompPoint3Interpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompFloatInterpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompColorInterpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiPSysMeshUpdateModifier",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConstAssign("update_order"),
            StreamOp::StreamCall,
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendFloatInterpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("float_value")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineBasisData",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::Field("num_control_points")],
    },
    LoadSaveSpec {
        class_name: "NiBlendBoolInterpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("bool_value")],
    },
    LoadSaveSpec {
        class_name: "NiFloatInterpController",
        is_load: true,
        ops: &[StreamOp::BaseCall],
    },
    LoadSaveSpec {
        class_name: "NiCollisionObject",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::StreamCall],
    },
    LoadSaveSpec {
        class_name: "BSPackedAdditionalGeometryData",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("first_value"),
            StreamOp::Field("second_value"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiIntegerExtraData",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("value")],
    },
    LoadSaveSpec {
        class_name: "NiLight",
        is_load: true,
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
        ops: &[
            StreamOp::Field("red"),
            StreamOp::Field("green"),
            StreamOp::Field("blue"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPoint2",
        is_load: true,
        ops: &[StreamOp::Field("x"), StreamOp::Field("y")],
    },
    LoadSaveSpec {
        class_name: "NiTransform",
        is_load: true,
        ops: &[
            StreamOp::SubObject("orientation"),
            StreamOp::SubObject("translation"),
            StreamOp::Field("scale"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPSysVolumeEmitter",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::StreamCall],
    },
    LoadSaveSpec {
        class_name: "NiPSysCylinderEmitter",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("cylinder_radius"),
            StreamOp::Field("cylinder_height"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPSysBoxEmitter",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("width"),
            StreamOp::Field("height"),
            StreamOp::Field("depth"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPSysPlanarCollider",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::StreamCall,
            StreamOp::Field("origin_x"),
            StreamOp::Field("origin_z"),
            StreamOp::SubObject("first_vector"),
            StreamOp::SubObject("second_plane_vector"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPSysDragModifier",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::StreamCall,
            StreamOp::SubObject("drag_direction"),
            StreamOp::Field("drag_strength"),
            StreamOp::Field("first_light_parameter"),
            StreamOp::Field("second_light_parameter"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPSysEmitterCtlr",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::StreamCall],
    },
    LoadSaveSpec {
        class_name: "NiBlendInterpolator::InterpArrayItem",
        is_load: false,
        ops: &[
            StreamOp::Link("controller_interpolator"),
            StreamOp::Field("weight"),
            StreamOp::Field("normalized_weight"),
            StreamOp::Field("priority"),
            StreamOp::Field("ease_spinner"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiColorInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("color_value"),
            StreamOp::Link("color_data"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiColorInterpolator",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("color_value"),
            StreamOp::Link("color_data"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendFloatInterpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::Field("float_value")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompTransformInterpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompFloatInterpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineCompColorInterpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("offset_and_half_range")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineColorInterpolator",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("color_value"),
            StreamOp::Field("key_index"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplineColorInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("color_value"),
            StreamOp::Field("key_index"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendBoolInterpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::Field("bool_value")],
    },
    LoadSaveSpec {
        class_name: "NiBSplineInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("start_time"),
            StreamOp::Field("end_time"),
            StreamOp::Link("transform_data"),
            StreamOp::Link("spline_basis_data"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBSplineInterpolator",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("start_time"),
            StreamOp::Field("end_time"),
            StreamOp::Link("transform_data"),
            StreamOp::Link("spline_basis_data"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiCamera",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConstAssign("flags"),
            StreamOp::Field("frustum_left"),
            StreamOp::Field("frustum_right"),
            StreamOp::Field("frustum_top"),
            StreamOp::Field("frustum_bottom"),
            StreamOp::Field("frustum_near"),
            StreamOp::Field("frustum_far"),
            StreamOp::Field("orthographic"),
            StreamOp::Field("port_minimum_u"),
            StreamOp::Field("port_maximum_u"),
            StreamOp::Field("port_minimum_v"),
            StreamOp::Field("port_maximum_v"),
            StreamOp::Field("trailing_value"),
            StreamOp::Link("scene"),
            StreamOp::ConstAssign("item_update_count"),
            StreamOp::ConstAssign("item_update_count"),
        ],
    },
    LoadSaveSpec {
        class_name: "BSPackedAdditionalGeometryData",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("first_value"),
            StreamOp::Field("second_value"),
        ],
    },
    LoadSaveSpec {
        class_name: "BSResizableTriShape",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::Field("extra_value")],
    },
    LoadSaveSpec {
        class_name: "BSResizableTriShape",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("extra_value")],
    },
    LoadSaveSpec {
        class_name: "NiPSysCollider",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("bounce_factor"),
            StreamOp::Field("spawn_on_collision"),
            StreamOp::Field("die_on_collision"),
            StreamOp::StreamCall,
            StreamOp::StreamCall,
            StreamOp::StreamCall,
        ],
    },
    LoadSaveSpec {
        class_name: "NiPSysSphereEmitter",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::Field("bound_radius")],
    },
    LoadSaveSpec {
        class_name: "BooleanKey",
        is_load: true,
        ops: &[StreamOp::Field("time"), StreamOp::Field("value")],
    },
    LoadSaveSpec {
        class_name: "NiBlendPoint3Interpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("point3_value"),
            StreamOp::ConditionalField("value_valid"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendColorInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("color_value"),
            StreamOp::ConditionalField("value_valid"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendColorInterpolator",
        is_load: false,
        ops: &[StreamOp::BaseCall, StreamOp::SubObject("color_value")],
    },
    LoadSaveSpec {
        class_name: "NiInterpController",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConditionalField("manager_controlled"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiSingleInterpController",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConditionalLink("controller_interpolator"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiFloatInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("float_value"),
            StreamOp::Link("float_data"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPSysModifierCtlr",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConditionalField("target_modifier_name"),
        ],
    },
    LoadSaveSpec {
        class_name: "LoadBinaryWithVersionCheck",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::StreamCall],
    },
    LoadSaveSpec {
        class_name: "NiQuatTransform",
        is_load: true,
        ops: &[
            StreamOp::SubObject("translation"),
            StreamOp::SubObject("rotation"),
            StreamOp::Field("scale"),
            StreamOp::ConditionalField("translation_validity"),
            StreamOp::ConditionalField("rotation_validity"),
            StreamOp::ConditionalField("scale_validity"),
        ],
    },
    LoadSaveSpec {
        class_name: "TimedTextEntry",
        is_load: true,
        ops: &[
            StreamOp::Field("time"),
            StreamOp::ConditionalField("text"),
        ],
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

/// NiTransform's LoadBinary has no base call (it is a standalone value
/// type): the orientation matrix (nine floats, row by row), then the
/// translation point (three floats), then the uniform scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformFields {
    pub orientation: [f32; 9],
    pub translation: [f32; 3],
    pub scale: f32,
}

pub fn load_transform(stream: &mut BinaryStream) -> TransformFields {
    let orientation = read_float_array(stream);
    let translation = read_float_array(stream);
    let scale = read_float(stream);
    TransformFields {
        orientation,
        translation,
        scale,
    }
}

/// NiPSysVolumeEmitter's LoadBinary has no fields of its own: the
/// particle-emitter base call, then the stream-level epilogue call.
pub fn load_psys_volume_emitter(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) {
    base_load(stream);
    stream_epilogue(stream);
}

/// NiPSysCylinderEmitter's own fields, read after the whole
/// volume-emitter chain: the cylinder radius, then its height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PSysCylinderEmitterFields {
    pub cylinder_radius: f32,
    pub cylinder_height: f32,
}

pub fn load_psys_cylinder_emitter(
    stream: &mut BinaryStream,
    emitter_base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) -> PSysCylinderEmitterFields {
    load_psys_volume_emitter(stream, emitter_base_load, stream_epilogue);
    let cylinder_radius = read_float(stream);
    let cylinder_height = read_float(stream);
    PSysCylinderEmitterFields {
        cylinder_radius,
        cylinder_height,
    }
}

/// NiPSysBoxEmitter's own fields, read after the whole volume-emitter
/// chain: the box width, height and depth, in that order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PSysBoxEmitterFields {
    pub width: f32,
    pub height: f32,
    pub depth: f32,
}

pub fn load_psys_box_emitter(
    stream: &mut BinaryStream,
    emitter_base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) -> PSysBoxEmitterFields {
    load_psys_volume_emitter(stream, emitter_base_load, stream_epilogue);
    let width = read_float(stream);
    let height = read_float(stream);
    let depth = read_float(stream);
    PSysBoxEmitterFields {
        width,
        height,
        depth,
    }
}

/// NiPSysPlanarCollider's own fields: after the collider base call and
/// the stream-level epilogue call, the plane origin's x and z
/// coordinates, then the two plane vectors (three floats each).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PSysPlanarColliderFields {
    pub origin_x: f32,
    pub origin_z: f32,
    pub first_vector: [f32; 3],
    pub second_plane_vector: [f32; 3],
}

pub fn load_psys_planar_collider(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) -> PSysPlanarColliderFields {
    base_load(stream);
    stream_epilogue(stream);
    let origin_x = read_float(stream);
    let origin_z = read_float(stream);
    let first_vector = read_float_array(stream);
    let second_plane_vector = read_float_array(stream);
    PSysPlanarColliderFields {
        origin_x,
        origin_z,
        first_vector,
        second_plane_vector,
    }
}

/// NiPSysDragModifier's own fields: after the modifier base call and
/// the stream-level epilogue call, the drag direction vector (three
/// floats), then the drag strength and the two light parameters.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PSysDragModifierFields {
    pub drag_direction: [f32; 3],
    pub drag_strength: f32,
    pub first_light_parameter: f32,
    pub second_light_parameter: f32,
}

pub fn load_psys_drag_modifier(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) -> PSysDragModifierFields {
    base_load(stream);
    stream_epilogue(stream);
    let drag_direction = read_float_array(stream);
    let drag_strength = read_float(stream);
    let first_light_parameter = read_float(stream);
    let second_light_parameter = read_float(stream);
    PSysDragModifierFields {
        drag_direction,
        drag_strength,
        first_light_parameter,
        second_light_parameter,
    }
}

/// NiPSysEmitterCtlr's LoadBinary has no fields of its own: the
/// modifier-controller base call, then the stream-level epilogue call.
pub fn load_psys_emitter_ctlr(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) {
    base_load(stream);
    stream_epilogue(stream);
}

/// One item of NiBlendInterpolator's interpolator array, as written by
/// its SaveBinary: the stream records the controller interpolator's
/// link ID first (supplied by the caller), then the item's weight,
/// normalized weight, single priority byte and ease spinner, in that
/// order. The item is not a streamed object, so there is no base call.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendInterpItemFields {
    pub weight: f32,
    pub normalized_weight: f32,
    pub priority: u8,
    pub ease_spinner: f32,
}

pub fn save_blend_interp_item(
    stream: &mut BinaryStream,
    save_link: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendInterpItemFields,
) {
    save_link(stream);
    write_float(stream, fields.weight);
    write_float(stream, fields.normalized_weight);
    stream.write_u8(fields.priority);
    write_float(stream, fields.ease_spinner);
}

/// NiColorInterpolator's own fields: the four-component colour value,
/// then the colour data object. On load the data object is resolved
/// from the stream (supplied by the caller) and stored as its resolved
/// object index; on save the stream records its link ID at the same
/// position (also supplied by the caller).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorInterpolatorFields {
    pub color_value: [f32; 4],
    pub color_data: u32,
}

pub fn load_color_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
) -> ColorInterpolatorFields {
    base_load(stream);
    let color_value = read_float_array(stream);
    let color_data = resolve_object(stream);
    ColorInterpolatorFields {
        color_value,
        color_data,
    }
}

pub fn save_color_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    save_link: &mut dyn FnMut(&mut BinaryStream),
    fields: &ColorInterpolatorFields,
) {
    base_save(stream);
    write_float_array(stream, &fields.color_value);
    save_link(stream);
}

/// NiBlendFloatInterpolator's SaveBinary: the blend-interpolator base
/// portion, then the float value (the mirror of its LoadBinary).
pub fn save_blend_float_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendFloatFields,
) {
    base_save(stream);
    write_float(stream, fields.float_value);
}

/// NiBSplineFloatInterpolator's SaveBinary: the spline-interpolator
/// base portion, then the float value and its control-point handle
/// (the mirror of its LoadBinary). Chaining helper for the comp-float
/// save below; it carries no spec entry of its own.
pub fn save_bspline_float_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineFloatFields,
) {
    base_save(stream);
    write_float(stream, fields.float_value);
    stream.write_u32(fields.float_control_point_handle);
}

/// NiBSplineCompTransformInterpolator's SaveBinary: the whole
/// transform-interpolator chain, then the six-float offset/half-range
/// block (the mirror of its LoadBinary).
pub fn save_bspline_comp_transform_interpolator(
    stream: &mut BinaryStream,
    spline_base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineCompTransformFields,
) {
    save_bspline_transform_interpolator(stream, spline_base_save, &fields.base);
    write_float_array(stream, &fields.offset_and_half_range);
}

/// NiBSplineCompFloatInterpolator's SaveBinary: the whole
/// float-interpolator chain, then the two-float offset/half-range pair
/// (the mirror of its LoadBinary).
pub fn save_bspline_comp_float_interpolator(
    stream: &mut BinaryStream,
    spline_base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineCompFloatFields,
) {
    save_bspline_float_interpolator(stream, spline_base_save, &fields.base);
    write_float_array(stream, &fields.offset_and_half_range);
}

/// NiBSplineCompColorInterpolator's LoadBinary: the whole
/// colour-interpolator base chain (supplied by the caller), then the
/// two-float offset/half-range pair (the mirror of its SaveBinary).
pub fn load_bspline_comp_color_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplineCompColorFields {
    base_load(stream);
    BSplineCompColorFields {
        offset_and_half_range: read_float_array(stream),
    }
}

/// NiBSplineColorInterpolator's own fields: the four-component colour
/// value, then the segment key index (signed; -1 marks no segment).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineColorFields {
    pub color_value: [f32; 4],
    pub key_index: i32,
}

pub fn save_bspline_color_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineColorFields,
) {
    base_save(stream);
    write_float_array(stream, &fields.color_value);
    stream.write_u32(fields.key_index as u32);
}


/// NiBSplineColorInterpolator's LoadBinary: the spline-interpolator
/// base portion (supplied by the caller), then the colour value's own
/// sub-load (four floats), then the segment key index (the mirror of
/// its SaveBinary).
pub fn load_bspline_color_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BSplineColorFields {
    base_load(stream);
    let color_value = read_float_array(stream);
    let key_index = stream.read_i32();
    BSplineColorFields {
        color_value,
        key_index,
    }
}

/// NiBlendBoolInterpolator's SaveBinary: the blend-interpolator base
/// portion, then the single bool byte (the mirror of its LoadBinary).
pub fn save_blend_bool_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendBoolFields,
) {
    base_save(stream);
    stream.write_u8(fields.bool_value as u8);
}

/// NiBSplineInterpolator's own fields: the start and end times, then
/// the transform data and spline basis data objects. On load each
/// object is resolved from the stream (supplied by the caller) and
/// stored as its resolved object index; on save the stream records
/// each object's link ID at the same positions (also supplied by the
/// caller).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BSplineInterpolatorFields {
    pub start_time: f32,
    pub end_time: f32,
    pub transform_data: u32,
    pub spline_basis_data: u32,
}

pub fn load_bspline_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
) -> BSplineInterpolatorFields {
    base_load(stream);
    let start_time = read_float(stream);
    let end_time = read_float(stream);
    let transform_data = resolve_object(stream);
    let spline_basis_data = resolve_object(stream);
    BSplineInterpolatorFields {
        start_time,
        end_time,
        transform_data,
        spline_basis_data,
    }
}

pub fn save_bspline_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    save_link: &mut dyn FnMut(&mut BinaryStream),
    fields: &BSplineInterpolatorFields,
) {
    base_save(stream);
    write_float(stream, fields.start_time);
    write_float(stream, fields.end_time);
    save_link(stream);
    save_link(stream);
}

/// NiCamera's own fields, written after the AV-object base portion:
/// a zero flags half-word (a constant in the original), the six view
/// frustum bounds, the orthographic byte, the four view port bounds,
/// and the trailing float; the stream then records the (null) scene
/// link ID, and two zero item-update counts close the body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraFields {
    pub frustum_left: f32,
    pub frustum_right: f32,
    pub frustum_top: f32,
    pub frustum_bottom: f32,
    pub frustum_near: f32,
    pub frustum_far: f32,
    pub orthographic: bool,
    pub port_minimum_u: f32,
    pub port_maximum_u: f32,
    pub port_minimum_v: f32,
    pub port_maximum_v: f32,
    pub trailing_value: f32,
}

pub fn save_camera(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    save_scene_link: &mut dyn FnMut(&mut BinaryStream),
    fields: &CameraFields,
) {
    base_save(stream);
    stream.write_u16(0);
    write_float(stream, fields.frustum_left);
    write_float(stream, fields.frustum_right);
    write_float(stream, fields.frustum_top);
    write_float(stream, fields.frustum_bottom);
    write_float(stream, fields.frustum_near);
    write_float(stream, fields.frustum_far);
    stream.write_u8(fields.orthographic as u8);
    write_float(stream, fields.port_minimum_u);
    write_float(stream, fields.port_maximum_u);
    write_float(stream, fields.port_minimum_v);
    write_float(stream, fields.port_maximum_v);
    write_float(stream, fields.trailing_value);
    save_scene_link(stream);
    stream.write_u32(0);
    stream.write_u32(0);
}

/// BSPackedAdditionalGeometryData's SaveBinary: the
/// additional-geometry-data base portion, then the two floats (the
/// mirror of its LoadBinary).
pub fn save_bs_packed_additional_geometry_data(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &PackedAdditionalGeometryDataFields,
) {
    base_save(stream);
    write_float(stream, fields.first_value);
    write_float(stream, fields.second_value);
}

/// BSResizableTriShape's own field: the extra word stored after the
/// whole tri-shape portion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResizableTriShapeFields {
    pub extra_value: u32,
}

pub fn load_resizable_tri_shape(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> ResizableTriShapeFields {
    base_load(stream);
    ResizableTriShapeFields {
        extra_value: stream.read_u32(),
    }
}

pub fn save_resizable_tri_shape(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &ResizableTriShapeFields,
) {
    base_save(stream);
    stream.write_u32(fields.extra_value);
}

/// NiPSysCollider's own fields, read after the object base portion:
/// the bounce factor, then the spawn-on-collision and die-on-collision
/// bytes (each stored as a bool), then three stream-level epilogue
/// calls close the body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PSysColliderFields {
    pub bounce_factor: f32,
    pub spawn_on_collision: bool,
    pub die_on_collision: bool,
}

pub fn load_psys_collider(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) -> PSysColliderFields {
    base_load(stream);
    let bounce_factor = read_float(stream);
    let spawn_on_collision = stream.read_u8() != 0;
    let die_on_collision = stream.read_u8() != 0;
    let fields = PSysColliderFields {
        bounce_factor,
        spawn_on_collision,
        die_on_collision,
    };
    stream_epilogue(stream);
    stream_epilogue(stream);
    stream_epilogue(stream);
    fields
}

/// NiPSysSphereEmitter's own field, read after the whole
/// volume-emitter chain: the emitter volume's bound radius.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PSysSphereEmitterFields {
    pub bound_radius: f32,
}

pub fn load_psys_sphere_emitter(
    stream: &mut BinaryStream,
    emitter_base_load: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) -> PSysSphereEmitterFields {
    load_psys_volume_emitter(stream, emitter_base_load, stream_epilogue);
    PSysSphereEmitterFields {
        bound_radius: read_float(stream),
    }
}

/// A boolean animation key: a standalone value with no base call,
/// holding the key time, then a single byte stored as a bool.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BooleanKeyFields {
    pub time: f32,
    pub value: bool,
}

pub fn load_boolean_key(stream: &mut BinaryStream) -> BooleanKeyFields {
    let time = read_float(stream);
    let value = stream.read_u8() != 0;
    BooleanKeyFields { time, value }
}

/// The sentinel component value marking an unset blend or transform
/// value: the most negative finite float. A loaded blend value counts
/// as valid when any of its components differs from this sentinel
/// (an unordered comparison also counts as differing).
const UNSET_COMPONENT_VALUE: f32 = f32::from_bits(0xff7f_ffff);

/// NiBlendPoint3Interpolator's own fields, read after the
/// blend-interpolator base portion: the point-3 value (three floats),
/// then the value-valid flag, set when any component of the loaded
/// value differs from the unset sentinel value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendPoint3LoadFields {
    pub point3_value: [f32; 3],
    pub value_valid: bool,
}

pub fn load_blend_point3_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BlendPoint3LoadFields {
    base_load(stream);
    let point3_value = read_float_array(stream);
    let value_valid = point3_value.iter().any(|v| *v != UNSET_COMPONENT_VALUE);
    BlendPoint3LoadFields {
        point3_value,
        value_valid,
    }
}

/// NiBlendColorInterpolator's own field: the colour value (four
/// floats) stored after the blend-interpolator base portion. On load
/// the value-valid flag is set when any component of the loaded value
/// differs from the unset sentinel value; the save body writes the
/// colour value only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendColorFields {
    pub color_value: [f32; 4],
    pub value_valid: bool,
}

impl Default for BlendColorFields {
    fn default() -> Self {
        BlendColorFields {
            color_value: [UNSET_COMPONENT_VALUE; 4],
            value_valid: false,
        }
    }
}

pub fn load_blend_color_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
) -> BlendColorFields {
    base_load(stream);
    let color_value = read_float_array(stream);
    let value_valid = color_value.iter().any(|v| *v != UNSET_COMPONENT_VALUE);
    BlendColorFields {
        color_value,
        value_valid,
    }
}

pub fn save_blend_color_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendColorFields,
) {
    base_save(stream);
    write_float_array(stream, &fields.color_value);
}

/// NiInterpController's LoadBinary: after the time-controller base
/// portion, only stream versions in [0x0a010068, 0x0a01006d) carry an
/// extra byte; a nonzero byte sets the manager-controlled flag bit
/// (0x20) in the controller flags, a zero byte clears it. Versions
/// outside the range read nothing and leave the flags unchanged.
/// Returns the updated flags.
pub fn load_interp_controller(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    flags: u16,
) -> u16 {
    base_load(stream);
    let mut flags = flags;
    if (0x0a01_0068..0x0a01_006d).contains(&stream_version) {
        if stream.read_u8() != 0 {
            flags |= 0x20;
        } else {
            flags &= !0x20;
        }
    }
    flags
}

/// NiSingleInterpController's own field, read after the
/// interpolator-controller portion: from stream version 0x0a010068
/// on, the controller interpolator object is resolved from the stream
/// and replaces the current one; older versions resolve nothing and
/// keep the current object.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SingleInterpControllerFields {
    pub flags: u16,
    pub controller_interpolator: u32,
}

pub fn load_single_interp_controller(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    flags: u16,
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
    current_interpolator: u32,
) -> SingleInterpControllerFields {
    let flags = load_interp_controller(stream, stream_version, base_load, flags);
    let mut controller_interpolator = current_interpolator;
    if stream_version >= 0x0a01_0068 {
        controller_interpolator = resolve_object(stream);
    }
    SingleInterpControllerFields {
        flags,
        controller_interpolator,
    }
}

/// NiFloatInterpolator's own fields, read after the key-based
/// interpolator base portion: the float value, then the float data
/// object resolved from the stream.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatInterpolatorFields {
    pub float_value: f32,
    pub float_data: u32,
}

pub fn load_float_interpolator(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
) -> FloatInterpolatorFields {
    base_load(stream);
    let float_value = read_float(stream);
    let float_data = resolve_object(stream);
    FloatInterpolatorFields {
        float_value,
        float_data,
    }
}

/// NiPSysModifierCtlr's LoadBinary: the single-interpolator-controller
/// portion first, then the target modifier name, read with the
/// fixed-string reader on stream versions below 0x14010001 and with
/// the string-table reader from that version on. The two readers are
/// supplied by the caller, one per kind.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PSysModifierCtlrFields {
    pub single_interp_controller: SingleInterpControllerFields,
}

pub fn load_psys_modifier_ctlr(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    flags: u16,
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
    current_interpolator: u32,
    read_fixed_string: &mut dyn FnMut(&mut BinaryStream),
    read_string_table_entry: &mut dyn FnMut(&mut BinaryStream),
) -> PSysModifierCtlrFields {
    let single_interp_controller = load_single_interp_controller(
        stream,
        stream_version,
        base_load,
        flags,
        resolve_object,
        current_interpolator,
    );
    if stream_version < 0x1401_0001 {
        read_fixed_string(stream);
    } else {
        read_string_table_entry(stream);
    }
    PSysModifierCtlrFields {
        single_interp_controller,
    }
}

/// The version-check wrapper around a modifier controller's
/// LoadBinary: the object's own LoadBinary runs first (supplied by the
/// caller), and on stream versions below 0x0a010068 the stream-level
/// epilogue call follows; from that version on nothing else runs.
pub fn load_binary_with_version_check(
    stream: &mut BinaryStream,
    stream_version: u32,
    load_binary: &mut dyn FnMut(&mut BinaryStream),
    stream_epilogue: &mut dyn FnMut(&mut BinaryStream),
) {
    load_binary(stream);
    if stream_version < 0x0a01_0068 {
        stream_epilogue(stream);
    }
}

/// NiQuatTransform's LoadBinary: the translation (three floats), the
/// rotation quaternion (four floats) and the uniform scale, then —
/// only on stream versions below 0x0a01006e — three validity bytes,
/// read in translation, rotation, scale order; a zero byte replaces
/// the corresponding component (translation x, rotation y, the scale)
/// with the unset sentinel value.
pub fn load_quat_transform_binary(
    stream: &mut BinaryStream,
    stream_version: u32,
) -> QuatTransformValue {
    let mut value = load_quat_transform(stream);
    if stream_version < 0x0a01_006e {
        if stream.read_u8() == 0 {
            value.translation[0] = UNSET_COMPONENT_VALUE;
        }
        if stream.read_u8() == 0 {
            value.rotation[1] = UNSET_COMPONENT_VALUE;
        }
        if stream.read_u8() == 0 {
            value.scale = UNSET_COMPONENT_VALUE;
        }
    }
    value
}

/// A timed text entry: a standalone value with no base call, holding
/// the entry time, then its text, read with the fixed-string reader
/// on stream versions below 0x14010001 and with the string-table
/// reader from that version on. The two readers are supplied by the
/// caller, one per kind.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimedTextEntryFields {
    pub time: f32,
}

pub fn load_timed_text_entry(
    stream: &mut BinaryStream,
    stream_version: u32,
    read_fixed_string: &mut dyn FnMut(&mut BinaryStream),
    read_string_table_entry: &mut dyn FnMut(&mut BinaryStream),
) -> TimedTextEntryFields {
    let time = read_float(stream);
    if stream_version < 0x1401_0001 {
        read_fixed_string(stream);
    } else {
        read_string_table_entry(stream);
    }
    TimedTextEntryFields { time }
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
    fn spec_table_covers_fifty_nine_rows_with_unique_entries() {
        assert_eq!(LOAD_SAVE_SPECS.len(), 59);
        let mut keys: Vec<(&str, bool)> = LOAD_SAVE_SPECS
            .iter()
            .map(|s| (s.class_name, s.is_load))
            .collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 59);
        assert!(LOAD_SAVE_SPECS.iter().all(|s| !s.ops.is_empty()));
        // Every row except NiColor SaveBinary, NiPoint2 LoadBinary,
        // NiTransform LoadBinary, BooleanKey LoadBinary, the blend
        // interpolator's array item SaveBinary, NiQuatTransform
        // LoadBinary and TimedTextEntry LoadBinary (none of which have
        // a base call) starts with the base call.
        assert!(LOAD_SAVE_SPECS
            .iter()
            .filter(|s| {
                s.class_name != "NiColor"
                    && s.class_name != "NiPoint2"
                    && s.class_name != "NiTransform"
                    && s.class_name != "BooleanKey"
                    && s.class_name != "NiBlendInterpolator::InterpArrayItem"
                    && s.class_name != "NiQuatTransform"
                    && s.class_name != "TimedTextEntry"
            })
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
    fn transform_load_reads_matrix_then_translation_then_scale_without_base() {
        let mut data = floats_bytes(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        data.extend(floats_bytes(&[10.0, 11.0, 12.0]));
        data.extend(floats_bytes(&[2.5]));
        let mut stream = BinaryStream::from_buffer(data);
        let fields = load_transform(&mut stream);
        assert_eq!(
            fields.orientation,
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]
        );
        assert_eq!(fields.translation, [10.0, 11.0, 12.0]);
        assert_eq!(fields.scale, 2.5);
        assert_eq!(stream.position(), 52);
    }

    #[test]
    fn volume_emitter_load_is_base_then_epilogue() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xEE]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        load_psys_volume_emitter(&mut stream, &mut base, &mut epilogue);
        assert_eq!(stream.position(), 2);
    }

    #[test]
    fn cylinder_emitter_load_reads_radius_then_height_after_volume_chain() {
        let mut data = vec![0xAAu8, 0xEE];
        data.extend(floats_bytes(&[3.5, 7.25]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        let fields = load_psys_cylinder_emitter(&mut stream, &mut base, &mut epilogue);
        assert_eq!(fields.cylinder_radius, 3.5);
        assert_eq!(fields.cylinder_height, 7.25);
        assert_eq!(stream.position(), 10);
    }

    #[test]
    fn box_emitter_load_reads_width_height_depth_after_volume_chain() {
        let mut data = vec![0xAAu8, 0xEE];
        data.extend(floats_bytes(&[1.5, 2.5, 3.5]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        let fields = load_psys_box_emitter(&mut stream, &mut base, &mut epilogue);
        assert_eq!(fields.width, 1.5);
        assert_eq!(fields.height, 2.5);
        assert_eq!(fields.depth, 3.5);
        assert_eq!(stream.position(), 14);
    }

    #[test]
    fn planar_collider_load_reads_fields_after_base_and_epilogue() {
        let mut data = vec![0xAAu8, 0xEE];
        data.extend(floats_bytes(&[4.0, 5.0]));
        data.extend(floats_bytes(&[1.0, 0.0, 0.0]));
        data.extend(floats_bytes(&[0.0, 1.0, 0.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        let fields = load_psys_planar_collider(&mut stream, &mut base, &mut epilogue);
        assert_eq!(fields.origin_x, 4.0);
        assert_eq!(fields.origin_z, 5.0);
        assert_eq!(fields.first_vector, [1.0, 0.0, 0.0]);
        assert_eq!(fields.second_plane_vector, [0.0, 1.0, 0.0]);
        assert_eq!(stream.position(), 34);
    }

    #[test]
    fn drag_modifier_load_reads_direction_then_three_floats_after_epilogue() {
        let mut data = vec![0xAAu8, 0xEE];
        data.extend(floats_bytes(&[0.0, -1.0, 0.0]));
        data.extend(floats_bytes(&[0.5, 10.0, 20.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        let fields = load_psys_drag_modifier(&mut stream, &mut base, &mut epilogue);
        assert_eq!(fields.drag_direction, [0.0, -1.0, 0.0]);
        assert_eq!(fields.drag_strength, 0.5);
        assert_eq!(fields.first_light_parameter, 10.0);
        assert_eq!(fields.second_light_parameter, 20.0);
        assert_eq!(stream.position(), 26);
    }

    #[test]
    fn psys_emitter_ctlr_load_is_base_then_epilogue() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xEE]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        load_psys_emitter_ctlr(&mut stream, &mut base, &mut epilogue);
        assert_eq!(stream.position(), 2);
    }

    #[test]
    fn blend_interp_item_save_writes_link_then_weight_normalized_priority_ease() {
        let mut stream = BinaryStream::new_empty();
        let mut link = |s: &mut BinaryStream| {
            s.write_u32(0x1234_5678);
        };
        let fields = BlendInterpItemFields {
            weight: 0.25,
            normalized_weight: 0.5,
            priority: 3,
            ease_spinner: 1.5,
        };
        save_blend_interp_item(&mut stream, &mut link, &fields);
        let mut expected = 0x1234_5678u32.to_le_bytes().to_vec();
        expected.extend(floats_bytes(&[0.25, 0.5]));
        expected.push(3u8);
        expected.extend(floats_bytes(&[1.5]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn color_interpolator_load_reads_base_color_then_resolved_object() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[0.1, 0.2, 0.3, 1.0]));
        data.extend(42u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32() + 1000;
        let fields = load_color_interpolator(&mut stream, &mut base, &mut resolve);
        assert_eq!(fields.color_value, [0.1, 0.2, 0.3, 1.0]);
        assert_eq!(fields.color_data, 1042);
        assert_eq!(stream.position(), 21);
    }

    #[test]
    fn color_interpolator_save_writes_base_color_then_link() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let mut link = |s: &mut BinaryStream| {
            s.write_u32(0x1234_5678);
        };
        let fields = ColorInterpolatorFields {
            color_value: [0.1, 0.2, 0.3, 1.0],
            color_data: 7,
        };
        save_color_interpolator(&mut stream, &mut base, &mut link, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[0.1, 0.2, 0.3, 1.0]));
        expected.extend(0x1234_5678u32.to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn blend_float_save_writes_base_then_float() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let fields = BlendFloatFields { float_value: 2.5 };
        save_blend_float_interpolator(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[2.5]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn bspline_comp_transform_save_writes_chain_then_six_floats() {
        let fields = BSplineCompTransformFields {
            base: BSplineTransformFields {
                transform: QuatTransformValue {
                    translation: [1.0, 2.0, 3.0],
                    rotation: [0.0, 0.0, 0.0, 1.0],
                    scale: 2.5,
                },
                translation_handle: 11,
                rotation_handle: 22,
                scale_handle: 33,
            },
            offset_and_half_range: [10.0, 11.0, 12.0, 13.0, 14.0, 15.0],
        };
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u32(0xDEAD_BEEF);
        };
        save_bspline_comp_transform_interpolator(&mut stream, &mut base, &fields);
        let mut expected = 0xDEAD_BEEFu32.to_le_bytes().to_vec();
        expected.extend(floats_bytes(&[1.0, 2.0, 3.0]));
        expected.extend(floats_bytes(&[0.0, 0.0, 0.0, 1.0]));
        expected.extend(floats_bytes(&[2.5]));
        expected.extend(11u32.to_le_bytes());
        expected.extend(22u32.to_le_bytes());
        expected.extend(33u32.to_le_bytes());
        expected.extend(floats_bytes(&[10.0, 11.0, 12.0, 13.0, 14.0, 15.0]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn bspline_comp_float_save_writes_chain_then_pair() {
        let fields = BSplineCompFloatFields {
            base: BSplineFloatFields {
                float_value: 4.5,
                float_control_point_handle: 3,
            },
            offset_and_half_range: [30.0, 31.0],
        };
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        save_bspline_comp_float_interpolator(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[4.5]));
        expected.extend(3u32.to_le_bytes());
        expected.extend(floats_bytes(&[30.0, 31.0]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn bspline_comp_color_load_reads_pair_after_base() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[40.0, 41.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_bspline_comp_color_interpolator(&mut stream, &mut base);
        assert_eq!(fields.offset_and_half_range, [40.0, 41.0]);
        assert_eq!(stream.position(), 9);
    }

    #[test]
    fn bspline_color_save_writes_base_color_then_key_index() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let fields = BSplineColorFields {
            color_value: [0.25, 0.5, 0.75, 1.0],
            key_index: -1,
        };
        save_bspline_color_interpolator(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[0.25, 0.5, 0.75, 1.0]));
        expected.extend((-1i32).to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());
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

    #[test]
    fn bspline_color_load_reads_base_color_then_key_index() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[0.25, 0.5, 0.75, 1.0]));
        data.extend(3i32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_bspline_color_interpolator(&mut stream, &mut base);
        assert_eq!(fields.color_value, [0.25, 0.5, 0.75, 1.0]);
        assert_eq!(fields.key_index, 3);
        assert_eq!(stream.position(), 21);
    }

    #[test]
    fn blend_bool_save_writes_base_then_one_byte() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        save_blend_bool_interpolator(&mut stream, &mut base, &BlendBoolFields { bool_value: true });
        assert_eq!(stream.buffer(), [0xAAu8, 1].as_slice());
    }

    #[test]
    fn bspline_interpolator_load_reads_times_then_resolves_two_objects() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[1.5, 9.5]));
        data.extend(111u32.to_le_bytes());
        data.extend(222u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let fields = load_bspline_interpolator(&mut stream, &mut base, &mut resolve);
        assert_eq!(fields.start_time, 1.5);
        assert_eq!(fields.end_time, 9.5);
        assert_eq!(fields.transform_data, 111);
        assert_eq!(fields.spline_basis_data, 222);
    }

    #[test]
    fn bspline_interpolator_save_writes_times_then_two_links() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let mut link = |s: &mut BinaryStream| {
            s.write_u32(0x1234_5678);
        };
        let fields = BSplineInterpolatorFields {
            start_time: 1.5,
            end_time: 9.5,
            transform_data: 111,
            spline_basis_data: 222,
        };
        save_bspline_interpolator(&mut stream, &mut base, &mut link, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[1.5, 9.5]));
        expected.extend(0x1234_5678u32.to_le_bytes());
        expected.extend(0x1234_5678u32.to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn camera_save_writes_flags_frustum_port_trailing_link_and_zero_counts() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let mut link = |s: &mut BinaryStream| {
            s.write_u32(0x0BAD_F00D);
        };
        let fields = CameraFields {
            frustum_left: -1.0,
            frustum_right: 1.0,
            frustum_top: 0.75,
            frustum_bottom: -0.75,
            frustum_near: 0.5,
            frustum_far: 100.0,
            orthographic: true,
            port_minimum_u: 0.0,
            port_maximum_u: 1.0,
            port_minimum_v: 0.0,
            port_maximum_v: 1.0,
            trailing_value: 42.0,
        };
        save_camera(&mut stream, &mut base, &mut link, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(0u16.to_le_bytes());
        expected.extend(floats_bytes(&[-1.0, 1.0, 0.75, -0.75, 0.5, 100.0]));
        expected.push(1u8);
        expected.extend(floats_bytes(&[0.0, 1.0, 0.0, 1.0]));
        expected.extend(floats_bytes(&[42.0]));
        expected.extend(0x0BAD_F00Du32.to_le_bytes());
        expected.extend(0u32.to_le_bytes());
        expected.extend(0u32.to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn packed_additional_geometry_data_save_writes_two_floats() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let fields = PackedAdditionalGeometryDataFields {
            first_value: 7.0,
            second_value: 8.0,
        };
        save_bs_packed_additional_geometry_data(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[7.0, 8.0]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn resizable_tri_shape_save_writes_base_then_extra_word() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let fields = ResizableTriShapeFields { extra_value: 77 };
        save_resizable_tri_shape(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(77u32.to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn resizable_tri_shape_load_reads_base_then_extra_word() {
        let mut data = vec![0xAAu8];
        data.extend(77u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_resizable_tri_shape(&mut stream, &mut base);
        assert_eq!(fields.extra_value, 77);
        assert_eq!(stream.position(), 5);
    }

    #[test]
    fn psys_collider_load_reads_fields_then_three_epilogues() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[0.75]));
        data.push(1u8);
        data.push(0u8);
        data.extend([0xE1u8, 0xE2, 0xE3]);
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue_calls = 0u32;
        let mut epilogue = |s: &mut BinaryStream| {
            epilogue_calls += 1;
            assert_eq!(s.read_u8(), 0xE0 + epilogue_calls as u8);
        };
        let fields = load_psys_collider(&mut stream, &mut base, &mut epilogue);
        assert_eq!(fields.bounce_factor, 0.75);
        assert!(fields.spawn_on_collision);
        assert!(!fields.die_on_collision);
        assert_eq!(epilogue_calls, 3);
        assert_eq!(stream.position(), 10);
    }

    #[test]
    fn psys_sphere_emitter_load_reads_bound_radius_after_volume_chain() {
        let mut data = vec![0xAAu8, 0xEE];
        data.extend(floats_bytes(&[12.5]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        let fields = load_psys_sphere_emitter(&mut stream, &mut base, &mut epilogue);
        assert_eq!(fields.bound_radius, 12.5);
        assert_eq!(stream.position(), 6);
    }

    #[test]
    fn boolean_key_load_reads_time_then_value_byte() {
        let mut data = floats_bytes(&[2.5]);
        data.push(7u8);
        let mut stream = BinaryStream::from_buffer(data);
        let fields = load_boolean_key(&mut stream);
        assert_eq!(fields.time, 2.5);
        assert!(fields.value);
        assert_eq!(stream.position(), 5);

        let mut data = floats_bytes(&[0.0]);
        data.push(0u8);
        let mut stream = BinaryStream::from_buffer(data);
        let fields = load_boolean_key(&mut stream);
        assert_eq!(fields.time, 0.0);
        assert!(!fields.value);
    }

    #[test]
    fn blend_point3_load_sets_value_valid_only_off_sentinel() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[1.0, 2.0, 3.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_point3_interpolator(&mut stream, &mut base);
        assert_eq!(fields.point3_value, [1.0, 2.0, 3.0]);
        assert!(fields.value_valid);
        assert_eq!(stream.position(), 13);

        let sentinel = f32::from_bits(0xff7f_ffff);
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[sentinel, sentinel, sentinel]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_point3_interpolator(&mut stream, &mut base);
        assert!(!fields.value_valid);

        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[sentinel, 0.5, sentinel]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_point3_interpolator(&mut stream, &mut base);
        assert!(fields.value_valid);
    }

    #[test]
    fn blend_color_load_sets_value_valid_only_off_sentinel() {
        let sentinel = f32::from_bits(0xff7f_ffff);
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[sentinel, sentinel, sentinel, sentinel]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_color_interpolator(&mut stream, &mut base);
        assert_eq!(fields.color_value, [sentinel; 4]);
        assert!(!fields.value_valid);
        assert_eq!(stream.position(), 17);

        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[sentinel, sentinel, sentinel, 1.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let fields = load_blend_color_interpolator(&mut stream, &mut base);
        assert!(fields.value_valid);
    }

    #[test]
    fn blend_color_save_writes_base_then_four_floats() {
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let fields = BlendColorFields {
            color_value: [0.25, 0.5, 0.75, 1.0],
            value_valid: true,
        };
        save_blend_color_interpolator(&mut stream, &mut base, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend(floats_bytes(&[0.25, 0.5, 0.75, 1.0]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn interp_controller_load_gates_flag_byte_by_version() {
        // Inside [0x0a010068, 0x0a01006d): a nonzero byte sets the bit.
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 3]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let flags = load_interp_controller(&mut stream, 0x0a01_0068, &mut base, 0x0004);
        assert_eq!(flags, 0x0024);
        assert_eq!(stream.position(), 2);

        // A zero byte clears the bit.
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let flags = load_interp_controller(&mut stream, 0x0a01_006c, &mut base, 0x0024);
        assert_eq!(flags, 0x0004);

        // Outside the range nothing is read and flags pass through.
        let mut stream = BinaryStream::from_buffer(vec![0xAA]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let flags = load_interp_controller(&mut stream, 0x0a01_006d, &mut base, 0x0024);
        assert_eq!(flags, 0x0024);
        assert_eq!(stream.position(), 1);
    }

    #[test]
    fn single_interp_controller_load_gates_resolution_by_version() {
        // Version inside both gates: flag byte, then resolution.
        let mut data = vec![0xAAu8, 1];
        data.extend(77u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let fields = load_single_interp_controller(
            &mut stream,
            0x0a01_006a,
            &mut base,
            0,
            &mut resolve,
            5,
        );
        assert_eq!(fields.flags, 0x20);
        assert_eq!(fields.controller_interpolator, 77);
        assert_eq!(stream.position(), 6);

        // Older version: no flag byte, no resolution, current kept.
        let mut stream = BinaryStream::from_buffer(vec![0xAA]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |_: &mut BinaryStream| -> u32 {
            panic!("resolution must not run below the version gate")
        };
        let fields = load_single_interp_controller(
            &mut stream,
            0x0a01_0067,
            &mut base,
            0x10,
            &mut resolve,
            5,
        );
        assert_eq!(fields.flags, 0x10);
        assert_eq!(fields.controller_interpolator, 5);
        assert_eq!(stream.position(), 1);
    }

    #[test]
    fn float_interpolator_load_reads_value_then_resolves_data() {
        let mut data = vec![0xAAu8];
        data.extend(floats_bytes(&[2.25]));
        data.extend(42u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let fields = load_float_interpolator(&mut stream, &mut base, &mut resolve);
        assert_eq!(fields.float_value, 2.25);
        assert_eq!(fields.float_data, 42);
        assert_eq!(stream.position(), 9);
    }

    #[test]
    fn psys_modifier_ctlr_load_chains_and_selects_string_reader() {
        // Below 0x14010001: fixed-string reader after the chained
        // controller portion (flag byte + resolution at this version).
        let mut data = vec![0xAAu8, 1];
        data.extend(9u32.to_le_bytes());
        data.push(0xF1);
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let mut fixed = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xF1);
        };
        let mut table = |_: &mut BinaryStream| {
            panic!("string-table reader must not run below the version gate")
        };
        let fields = load_psys_modifier_ctlr(
            &mut stream,
            0x0a01_006a,
            &mut base,
            0,
            &mut resolve,
            3,
            &mut fixed,
            &mut table,
        );
        assert_eq!(fields.single_interp_controller.flags, 0x20);
        assert_eq!(fields.single_interp_controller.controller_interpolator, 9);
        assert_eq!(stream.position(), 7);

        // From 0x14010001: string-table reader; no flag byte at this
        // version, but resolution still runs.
        let mut data = vec![0xAAu8];
        data.extend(11u32.to_le_bytes());
        data.push(0x7A);
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let mut fixed = |_: &mut BinaryStream| {
            panic!("fixed-string reader must not run at the version gate")
        };
        let mut table = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0x7A);
        };
        let fields = load_psys_modifier_ctlr(
            &mut stream,
            0x1401_0001,
            &mut base,
            0,
            &mut resolve,
            3,
            &mut fixed,
            &mut table,
        );
        assert_eq!(fields.single_interp_controller.controller_interpolator, 11);
        assert_eq!(stream.position(), 6);
    }

    #[test]
    fn version_check_wrapper_runs_epilogue_only_below_gate() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xEE]);
        let mut load = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xEE);
        };
        load_binary_with_version_check(&mut stream, 0x0a01_0067, &mut load, &mut epilogue);
        assert_eq!(stream.position(), 2);

        let mut stream = BinaryStream::from_buffer(vec![0xAA]);
        let mut load = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut epilogue = |_: &mut BinaryStream| {
            panic!("epilogue must not run at the version gate")
        };
        load_binary_with_version_check(&mut stream, 0x0a01_0068, &mut load, &mut epilogue);
        assert_eq!(stream.position(), 1);
    }

    #[test]
    fn quat_transform_load_applies_validity_bytes_only_below_gate() {
        // Modern version: eight floats and nothing else.
        let mut data = floats_bytes(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0]);
        data.extend(floats_bytes(&[2.5]));
        let mut stream = BinaryStream::from_buffer(data);
        let value = load_quat_transform_binary(&mut stream, 0x0a01_006e);
        assert_eq!(value.translation, [1.0, 2.0, 3.0]);
        assert_eq!(value.rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(value.scale, 2.5);
        assert_eq!(stream.position(), 32);

        // Legacy version: validity bytes 0, 1, 0 unset the translation
        // x and the scale but keep the rotation.
        let sentinel = f32::from_bits(0xff7f_ffff);
        let mut data = floats_bytes(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0]);
        data.extend(floats_bytes(&[2.5]));
        data.extend([0u8, 1, 0]);
        let mut stream = BinaryStream::from_buffer(data);
        let value = load_quat_transform_binary(&mut stream, 0x0a01_006d);
        assert_eq!(value.translation, [sentinel, 2.0, 3.0]);
        assert_eq!(value.rotation, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(value.scale, sentinel);
        assert_eq!(stream.position(), 35);
    }

    #[test]
    fn timed_text_entry_load_reads_time_then_selects_string_reader() {
        let mut data = floats_bytes(&[4.5]);
        data.push(0xF1);
        let mut stream = BinaryStream::from_buffer(data);
        let mut fixed = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xF1);
        };
        let mut table = |_: &mut BinaryStream| {
            panic!("string-table reader must not run below the version gate")
        };
        let fields = load_timed_text_entry(&mut stream, 0x1401_0000, &mut fixed, &mut table);
        assert_eq!(fields.time, 4.5);
        assert_eq!(stream.position(), 5);

        let mut data = floats_bytes(&[4.5]);
        data.push(0x7A);
        let mut stream = BinaryStream::from_buffer(data);
        let mut fixed = |_: &mut BinaryStream| {
            panic!("fixed-string reader must not run at the version gate")
        };
        let mut table = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0x7A);
        };
        let fields = load_timed_text_entry(&mut stream, 0x1401_0001, &mut fixed, &mut table);
        assert_eq!(fields.time, 4.5);
        assert_eq!(stream.position(), 5);
    }
}
