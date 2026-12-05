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
//!
//! A third group is the blend-interpolator family and the key-data
//! classes. The blend interpolator's LoadBinary has three stream
//! version regimes with different field encodings (byte, u16 and i32
//! forms of the same fields, with a sentinel conversion on the i32
//! forms); its accumulated-transform subclass loops over a second,
//! wider item array. The key-data classes dispatch through per-type
//! create/fill function tables and a per-type key-size table, all of
//! which the caller supplies as a single key-group loader callback;
//! the stream-visible sequence (key count, the version-gated key type,
//! then the key bytes the callback consumes) is in the port body.
//!
//! A fourth group is the bone LOD controller pair and the transform
//! blend interpolator's load. The LOD bodies loop over link groups:
//! on save each group writes its element count (zero for a null
//! group) followed by one link step per element (two per skin pair),
//! and on load each group is allocated before its child count is
//! read, each child taking one link-resolution step (two for a skin
//! pair: geometry, then instance). The transform blend load adds,
//! only on stream versions below 0x0a01006e, one full
//! quaternion-transform load whose value this build discards.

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
    LoadSaveSpec {
        class_name: "BSOrderedNode",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::SubObject("bound"),
            StreamOp::ConditionalField("static_bound"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConditionalField("flags"),
            StreamOp::ConditionalField("array_size"),
            StreamOp::ConditionalField("weight_threshold"),
            StreamOp::ConditionalField("interp_count"),
            StreamOp::ConditionalField("single_index"),
            StreamOp::ConditionalField("high_priority"),
            StreamOp::ConditionalField("next_high_priority"),
            StreamOp::ConditionalField("single_time"),
            StreamOp::ConditionalField("high_sum_of_weights"),
            StreamOp::ConditionalField("next_high_sum_of_weights"),
            StreamOp::ConditionalField("high_ease_spinner"),
            StreamOp::ConditionalField("items"),
            StreamOp::ConditionalLink("single_interpolator"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendInterpolator",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("flags"),
            StreamOp::Field("entry_count"),
            StreamOp::Field("weight_threshold"),
            StreamOp::ConditionalField("interp_count"),
            StreamOp::ConditionalField("single_index"),
            StreamOp::ConditionalField("high_priority"),
            StreamOp::ConditionalField("next_high_priority"),
            StreamOp::ConditionalField("single_time"),
            StreamOp::ConditionalField("high_sum_of_weights"),
            StreamOp::ConditionalField("next_high_sum_of_weights"),
            StreamOp::ConditionalField("high_ease_spinner"),
            StreamOp::ConditionalField("items"),
            StreamOp::ConditionalLink("single_interpolator"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendAccumTransformInterpolator",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConditionalField("transform_items"),
            StreamOp::SubObject("accumulated_transform"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendAccumTransformInterpolator",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::ConditionalField("transform_items"),
            StreamOp::SubObject("accumulated_transform"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiColorData",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("num_keys"),
            StreamOp::ConditionalField("key_type"),
            StreamOp::ConditionalField("keys"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBoolData",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("num_keys"),
            StreamOp::ConditionalField("key_type"),
            StreamOp::ConditionalField("keys"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiPosData",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("num_keys"),
            StreamOp::ConditionalField("key_type"),
            StreamOp::ConditionalField("keys"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBlendTransformInterpolator",
        is_load: true,
        ops: &[StreamOp::BaseCall, StreamOp::ConditionalField("legacy_value")],
    },
    LoadSaveSpec {
        class_name: "NiBoneLODController",
        is_load: true,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("current_lod"),
            StreamOp::Field("lod_count"),
            StreamOp::Field("node_group_count"),
            StreamOp::ConditionalField("node_groups"),
            StreamOp::Field("skin_group_count"),
            StreamOp::ConditionalField("skin_groups"),
            StreamOp::Field("extra_link_count"),
            StreamOp::ConditionalField("extra_links"),
        ],
    },
    LoadSaveSpec {
        class_name: "NiBoneLODController",
        is_load: false,
        ops: &[
            StreamOp::BaseCall,
            StreamOp::Field("lod"),
            StreamOp::Field("lod_count"),
            StreamOp::Field("node_group_count"),
            StreamOp::ConditionalField("node_groups"),
            StreamOp::Field("skin_group_count"),
            StreamOp::ConditionalField("skin_groups"),
            StreamOp::Field("default_node_count"),
            StreamOp::ConditionalField("default_nodes"),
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


/// BSOrderedNode's own fields: the bound sub-object (supplied by the
/// caller as its own load callback), then the static-bound byte. The
/// byte is read from the stream only when the stream version is above
/// 23; on older streams it is set to 1 without reading.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrderedNodeFields {
    pub static_bound: u8,
}

pub fn load_bs_ordered_node(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    bound_load: &mut dyn FnMut(&mut BinaryStream),
) -> OrderedNodeFields {
    base_load(stream);
    bound_load(stream);
    let static_bound = if stream_version > 23 {
        stream.read_u8()
    } else {
        1
    };
    OrderedNodeFields { static_bound }
}

/// One loaded item of the blend interpolator's array: the controller
/// interpolator resolved from the stream, then the weight, the
/// normalized weight, the priority and the ease spinner. On load the
/// priority encoding depends on the stream version: below the
/// version gate it is a 32-bit value converted with the sentinel rule
/// below, and at or above the gate it is a single byte, which is also
/// the form SaveBinary writes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlendInterpItemLoadFields {
    pub controller_interpolator: u32,
    pub weight: f32,
    pub normalized_weight: f32,
    pub priority: u8,
    pub ease_spinner: f32,
}

/// The sentinel conversion the original applies to the 32-bit forms
/// of the priority fields: the most negative 32-bit value becomes
/// -128 (byte 0x80); any other value is truncated to its low byte.
fn priority_from_u32(raw: u32) -> u8 {
    if raw == 0x8000_0000 {
        0x80
    } else {
        raw as u8
    }
}

fn priority_from_i32(raw: i32) -> i8 {
    if raw == i32::MIN {
        -128
    } else {
        raw as i8
    }
}

fn load_blend_interp_item(
    stream: &mut BinaryStream,
    stream_version: u32,
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
) -> BlendInterpItemLoadFields {
    let controller_interpolator = resolve_object(stream);
    let weight = read_float(stream);
    let normalized_weight = read_float(stream);
    let priority = if stream_version >= 0x0a01_006e {
        stream.read_u8()
    } else {
        priority_from_u32(stream.read_u32())
    };
    let ease_spinner = read_float(stream);
    BlendInterpItemLoadFields {
        controller_interpolator,
        weight,
        normalized_weight,
        priority,
        ease_spinner,
    }
}

/// NiBlendInterpolator's own fields. Its LoadBinary has three stream
/// version regimes, so the loader takes the object's current field
/// state and returns the updated state: fields a regime does not read
/// keep their current values, exactly as the original leaves the
/// corresponding members untouched.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendInterpolatorFields {
    pub flags: u8,
    pub array_size: u8,
    pub interp_count: u8,
    pub single_index: u8,
    pub high_priority: i8,
    pub next_high_priority: i8,
    pub weight_threshold: f32,
    pub single_time: f32,
    pub high_sum_of_weights: f32,
    pub next_high_sum_of_weights: f32,
    pub high_ease_spinner: f32,
    pub items: Vec<BlendInterpItemLoadFields>,
    pub single_interpolator: u32,
}

pub fn load_blend_interpolator(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
    mut fields: BlendInterpolatorFields,
) -> BlendInterpolatorFields {
    base_load(stream);
    if stream_version >= 0x0a01_0070 {
        fields.flags = stream.read_u8() & !4;
        fields.array_size = stream.read_u8();
        fields.weight_threshold = read_float(stream);
        if fields.flags & 1 == 0 {
            fields.interp_count = stream.read_u8();
            fields.single_index = stream.read_u8();
            fields.high_priority = stream.read_u8() as i8;
            fields.next_high_priority = stream.read_u8() as i8;
            fields.single_time = read_float(stream);
            fields.high_sum_of_weights = read_float(stream);
            fields.next_high_sum_of_weights = read_float(stream);
            fields.high_ease_spinner = read_float(stream);
            fields.items = (0..fields.array_size)
                .map(|_| load_blend_interp_item(stream, stream_version, resolve_object))
                .collect();
            fields.single_interpolator = resolve_object(stream);
        } else {
            // The array is allocated but not read in this branch; the
            // port default-fills it to the allocated size.
            fields.items = vec![BlendInterpItemLoadFields::default(); fields.array_size as usize];
        }
        return fields;
    }
    if stream_version < 0x0a01_006e {
        fields.array_size = stream.read_u16() as u8;
        // The legacy count stored beside the size is read and
        // discarded; the live count is read again further down.
        let _discarded_count = stream.read_u16();
    } else {
        fields.array_size = stream.read_u8();
    }
    fields.items = (0..fields.array_size)
        .map(|_| load_blend_interp_item(stream, stream_version, resolve_object))
        .collect();
    if stream.read_u8() != 0 {
        fields.flags |= 1;
    } else {
        fields.flags &= !1;
    }
    fields.weight_threshold = read_float(stream);
    if stream.read_u8() != 0 {
        fields.flags |= 2;
    } else {
        fields.flags &= !2;
    }
    if stream_version < 0x0a01_006e {
        fields.interp_count = stream.read_u16() as u8;
        fields.single_index = stream.read_u16() as u8;
    } else {
        fields.interp_count = stream.read_u8();
        fields.single_index = stream.read_u8();
    }
    if stream_version >= 0x0a01_006c {
        fields.single_interpolator = resolve_object(stream);
        fields.single_time = read_float(stream);
    }
    if stream_version < 0x0a01_006e {
        fields.high_priority = priority_from_i32(stream.read_i32());
        fields.next_high_priority = priority_from_i32(stream.read_i32());
    } else {
        fields.high_priority = stream.read_u8() as i8;
        fields.next_high_priority = stream.read_u8() as i8;
    }
    fields
}

/// NiBlendInterpolator's fields as written by its SaveBinary: the
/// flags byte, the entry-count byte and the weight threshold first;
/// when the single-interpolator flag (bit 0) is set the body ends
/// there, otherwise the four priority bytes, the four floats, every
/// array item (through the item SaveBinary already in this module)
/// and finally the single interpolator's link ID follow.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendInterpolatorSaveFields {
    pub flags: u8,
    pub entry_count: u8,
    pub weight_threshold: f32,
    pub interp_count: u8,
    pub single_index: u8,
    pub high_priority: i8,
    pub next_high_priority: i8,
    pub single_time: f32,
    pub high_sum_of_weights: f32,
    pub next_high_sum_of_weights: f32,
    pub high_ease_spinner: f32,
    pub items: Vec<BlendInterpItemFields>,
}

pub fn save_blend_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    save_item_link: &mut dyn FnMut(&mut BinaryStream),
    save_single_link: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendInterpolatorSaveFields,
) {
    base_save(stream);
    stream.write_u8(fields.flags);
    stream.write_u8(fields.entry_count);
    write_float(stream, fields.weight_threshold);
    if fields.flags & 1 != 0 {
        return;
    }
    stream.write_u8(fields.interp_count);
    stream.write_u8(fields.single_index);
    stream.write_u8(fields.high_priority as u8);
    stream.write_u8(fields.next_high_priority as u8);
    write_float(stream, fields.single_time);
    write_float(stream, fields.high_sum_of_weights);
    write_float(stream, fields.next_high_sum_of_weights);
    write_float(stream, fields.high_ease_spinner);
    for item in &fields.items {
        save_blend_interp_item(stream, save_item_link, item);
    }
    save_single_link(stream);
}

/// One item of the accumulated-transform interpolator's second array:
/// two quaternion transforms, then the 3x3 matrix (nine floats, row
/// by row), at a stride of 0x68 bytes in the original.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AccumTransformItemFields {
    pub first_transform: QuatTransformValue,
    pub second_transform: QuatTransformValue,
    pub matrix: [f32; 9],
}

/// NiBlendAccumTransformInterpolator's own fields, read after the
/// blend-interpolator portion: one transform item per array entry
/// (the entry count is the blend portion's array size), then the
/// accumulated transform itself.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendAccumTransformFields {
    pub blend: BlendInterpolatorFields,
    pub items: Vec<AccumTransformItemFields>,
    pub accumulated_transform: QuatTransformValue,
}

pub fn load_blend_accum_transform_interpolator(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
    current_blend: BlendInterpolatorFields,
) -> BlendAccumTransformFields {
    let blend = load_blend_interpolator(
        stream,
        stream_version,
        base_load,
        resolve_object,
        current_blend,
    );
    let items = (0..blend.array_size)
        .map(|_| AccumTransformItemFields {
            first_transform: load_quat_transform_binary(stream, stream_version),
            second_transform: load_quat_transform_binary(stream, stream_version),
            matrix: read_float_array(stream),
        })
        .collect();
    let accumulated_transform = load_quat_transform_binary(stream, stream_version);
    BlendAccumTransformFields {
        blend,
        items,
        accumulated_transform,
    }
}

/// NiBlendAccumTransformInterpolator's SaveBinary: the
/// blend-interpolator SaveBinary first, then each transform item,
/// then the accumulated transform.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendAccumTransformSaveFields {
    pub blend: BlendInterpolatorSaveFields,
    pub items: Vec<AccumTransformItemFields>,
    pub accumulated_transform: QuatTransformValue,
}

pub fn save_blend_accum_transform_interpolator(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    save_item_link: &mut dyn FnMut(&mut BinaryStream),
    save_single_link: &mut dyn FnMut(&mut BinaryStream),
    fields: &BlendAccumTransformSaveFields,
) {
    save_blend_interpolator(
        stream,
        base_save,
        save_item_link,
        save_single_link,
        &fields.blend,
    );
    for item in &fields.items {
        save_quat_transform(stream, &item.first_transform);
        save_quat_transform(stream, &item.second_transform);
        write_float_array(stream, &item.matrix);
    }
    save_quat_transform(stream, &fields.accumulated_transform);
}

/// The loaded state of one key-data class (NiColorData, NiBoolData,
/// NiPosData): the key count, the key type, the per-type key data
/// size and the raw key bytes. The original dispatches through
/// per-type create/fill function tables (and, for the colour class,
/// a setter-internal size table); the caller supplies that whole
/// dispatch as one key-group loader callback, which consumes the key
/// bytes from the stream and returns them with the key data size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyDataFields {
    pub num_keys: u32,
    pub key_type: u32,
    pub key_data_size: u8,
    pub keys: Vec<u8>,
}

/// NiColorData's LoadBinary: the object base call, the key count,
/// and — only when the count is positive — the key type (read
/// unconditionally) and the key group itself.
pub fn load_color_data(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    load_key_group: &mut dyn FnMut(&mut BinaryStream, u32, u32) -> (Vec<u8>, u8),
) -> KeyDataFields {
    base_load(stream);
    let num_keys = stream.read_u32();
    let mut fields = KeyDataFields {
        num_keys,
        ..Default::default()
    };
    if num_keys > 0 {
        fields.key_type = stream.read_u32();
        let (keys, key_data_size) = load_key_group(stream, fields.key_type, num_keys);
        fields.keys = keys;
        fields.key_data_size = key_data_size;
    }
    fields
}

/// NiBoolData's LoadBinary: the object base call, the key count, and
/// — only when the count is positive — the key type and the key
/// group. The key type defaults to the step-key type (5) and is read
/// from the stream only on versions from 0x0a010068 on.
pub fn load_bool_data(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    load_key_group: &mut dyn FnMut(&mut BinaryStream, u32, u32) -> (Vec<u8>, u8),
) -> KeyDataFields {
    base_load(stream);
    let num_keys = stream.read_u32();
    let mut fields = KeyDataFields {
        num_keys,
        key_type: 5,
        ..Default::default()
    };
    if num_keys > 0 {
        if stream_version >= 0x0a01_0068 {
            fields.key_type = stream.read_u32();
        }
        let (keys, key_data_size) = load_key_group(stream, fields.key_type, num_keys);
        fields.keys = keys;
        fields.key_data_size = key_data_size;
    }
    fields
}

/// NiPosData's LoadBinary: the object base call, the key count, and
/// — only when the count is positive — the key type (read
/// unconditionally, with no version gate) and the key group itself.
pub fn load_pos_data(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    load_key_group: &mut dyn FnMut(&mut BinaryStream, u32, u32) -> (Vec<u8>, u8),
) -> KeyDataFields {
    base_load(stream);
    let num_keys = stream.read_u32();
    let mut fields = KeyDataFields {
        num_keys,
        ..Default::default()
    };
    if num_keys > 0 {
        fields.key_type = stream.read_u32();
        let (keys, key_data_size) = load_key_group(stream, fields.key_type, num_keys);
        fields.keys = keys;
        fields.key_data_size = key_data_size;
    }
    fields
}

/// NiBlendTransformInterpolator's LoadBinary: the blend-interpolator
/// portion first (the base call here is the blend interpolator's own
/// LoadBinary, which the loader above performs). On stream versions
/// below 0x0a01006e the stream then carries one more
/// quaternion transform, which this build reads — with the
/// quaternion-transform LoadBinary, validity bytes included — into
/// a scratch value and discards; no member is written. The port
/// performs the same read and drops the result, so only the blend
/// portion is returned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlendTransformInterpolatorFields {
    pub blend: BlendInterpolatorFields,
}

pub fn load_blend_transform_interpolator(
    stream: &mut BinaryStream,
    stream_version: u32,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
    current_blend: BlendInterpolatorFields,
) -> BlendTransformInterpolatorFields {
    let blend = load_blend_interpolator(
        stream,
        stream_version,
        base_load,
        resolve_object,
        current_blend,
    );
    if stream_version < 0x0a01_006e {
        let _legacy_value = load_quat_transform_binary(stream, stream_version);
    }
    BlendTransformInterpolatorFields { blend }
}

/// NiBoneLODController's loaded state: the current LOD level and
/// the LOD count, then the node link groups, the skin link groups
/// (each child a geometry/instance pair of resolved object
/// indices) and the extra links. On load the original allocates
/// each group before reading its child count and adds a
/// placeholder child that the following link-resolution step then
/// fixes up; the port stores the resolved index directly, in the
/// same order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneLODControllerLoadFields {
    pub current_lod: i32,
    pub lod_count: u32,
    pub node_groups: Vec<Vec<u32>>,
    pub skin_groups: Vec<Vec<(u32, u32)>>,
    pub extra_links: Vec<u32>,
}

/// NiBoneLODController's LoadBinary: the time-controller base call,
/// the current LOD and LOD count, then the node groups, the skin
/// groups and the extra links, each group headed by its count.
pub fn load_bone_lod_controller(
    stream: &mut BinaryStream,
    base_load: &mut dyn FnMut(&mut BinaryStream),
    resolve_object: &mut dyn FnMut(&mut BinaryStream) -> u32,
) -> BoneLODControllerLoadFields {
    base_load(stream);
    let current_lod = stream.read_i32();
    let lod_count = stream.read_u32();
    let node_group_count = stream.read_u32();
    let mut node_groups = Vec::new();
    for _ in 0..node_group_count {
        let child_count = stream.read_u32();
        let mut group = Vec::new();
        for _ in 0..child_count {
            group.push(resolve_object(stream));
        }
        node_groups.push(group);
    }
    let skin_group_count = stream.read_u32();
    let mut skin_groups = Vec::new();
    for _ in 0..skin_group_count {
        let child_count = stream.read_u32();
        let mut group = Vec::new();
        for _ in 0..child_count {
            let geometry = resolve_object(stream);
            let instance = resolve_object(stream);
            group.push((geometry, instance));
        }
        skin_groups.push(group);
    }
    let extra_link_count = stream.read_u32();
    let mut extra_links = Vec::new();
    for _ in 0..extra_link_count {
        extra_links.push(resolve_object(stream));
    }
    BoneLODControllerLoadFields {
        current_lod,
        lod_count,
        node_groups,
        skin_groups,
        extra_links,
    }
}

/// NiBoneLODController's fields as written by its SaveBinary: the
/// LOD level and LOD count, the node groups, the skin groups and
/// the default nodes. A null group is written as a zero element
/// count with no link steps; a present group writes its element
/// count followed by one link step per element (two per skin pair:
/// the node, then its reference). Element values are the link
/// targets' object indices; the stream records each target's link
/// ID through the caller-supplied link step, invoked once per
/// element in the order written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneLODControllerSaveFields {
    pub lod: i32,
    pub lod_count: u32,
    pub node_groups: Vec<Option<Vec<u32>>>,
    pub skin_groups: Vec<Option<Vec<(u32, u32)>>>,
    pub default_nodes: Vec<u32>,
}

/// NiBoneLODController's SaveBinary: the time-controller base call,
/// then the LOD level, the LOD count and the three link groups.
pub fn save_bone_lod_controller(
    stream: &mut BinaryStream,
    base_save: &mut dyn FnMut(&mut BinaryStream),
    save_link: &mut dyn FnMut(&mut BinaryStream),
    fields: &BoneLODControllerSaveFields,
) {
    base_save(stream);
    stream.write_u32(fields.lod as u32);
    stream.write_u32(fields.lod_count);
    stream.write_u32(fields.node_groups.len() as u32);
    for group in &fields.node_groups {
        match group {
            Some(elements) => {
                stream.write_u32(elements.len() as u32);
                for _ in elements {
                    save_link(stream);
                }
            }
            None => {
                stream.write_u32(0);
            }
        }
    }
    stream.write_u32(fields.skin_groups.len() as u32);
    for group in &fields.skin_groups {
        match group {
            Some(pairs) => {
                stream.write_u32(pairs.len() as u32);
                for _ in pairs {
                    save_link(stream);
                    save_link(stream);
                }
            }
            None => {
                stream.write_u32(0);
            }
        }
    }
    stream.write_u32(fields.default_nodes.len() as u32);
    for _ in &fields.default_nodes {
        save_link(stream);
    }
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
    fn spec_table_covers_seventy_rows_with_unique_entries() {
        assert_eq!(LOAD_SAVE_SPECS.len(), 70);
        let mut keys: Vec<(&str, bool)> = LOAD_SAVE_SPECS
            .iter()
            .map(|s| (s.class_name, s.is_load))
            .collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 70);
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

    #[test]
    fn bs_ordered_node_load_reads_static_bound_only_above_version_23() {
        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xBB, 0x7F]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut bound = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xBB);
        };
        let fields = load_bs_ordered_node(&mut stream, 24, &mut base, &mut bound);
        assert_eq!(fields.static_bound, 0x7F);
        assert_eq!(stream.position(), 3);

        let mut stream = BinaryStream::from_buffer(vec![0xAA, 0xBB, 0x7F]);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut bound = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xBB);
        };
        let fields = load_bs_ordered_node(&mut stream, 23, &mut base, &mut bound);
        assert_eq!(fields.static_bound, 1);
        assert_eq!(stream.position(), 2);
    }

    #[test]
    fn blend_interpolator_load_modern_regime_reads_full_sequence() {
        let mut data = vec![0xAAu8, 0x06, 1];
        data.extend(floats_bytes(&[0.5]));
        data.extend([3u8, 1, 0xFE, 5]);
        data.extend(floats_bytes(&[1.5, 2.5, 3.5, 4.5]));
        data.extend(10u32.to_le_bytes());
        data.extend(floats_bytes(&[0.25, 0.75]));
        data.push(0x80u8);
        data.extend(floats_bytes(&[9.0]));
        data.extend(20u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32() + 1000;
        let fields = load_blend_interpolator(
            &mut stream,
            0x0a01_0070,
            &mut base,
            &mut resolve,
            BlendInterpolatorFields::default(),
        );
        assert_eq!(fields.flags, 0x02);
        assert_eq!(fields.array_size, 1);
        assert_eq!(fields.weight_threshold, 0.5);
        assert_eq!(fields.interp_count, 3);
        assert_eq!(fields.single_index, 1);
        assert_eq!(fields.high_priority, -2);
        assert_eq!(fields.next_high_priority, 5);
        assert_eq!(fields.single_time, 1.5);
        assert_eq!(fields.high_sum_of_weights, 2.5);
        assert_eq!(fields.next_high_sum_of_weights, 3.5);
        assert_eq!(fields.high_ease_spinner, 4.5);
        assert_eq!(fields.items.len(), 1);
        assert_eq!(fields.items[0].controller_interpolator, 1010);
        assert_eq!(fields.items[0].weight, 0.25);
        assert_eq!(fields.items[0].normalized_weight, 0.75);
        assert_eq!(fields.items[0].priority, 0x80);
        assert_eq!(fields.items[0].ease_spinner, 9.0);
        assert_eq!(fields.single_interpolator, 1020);
        assert_eq!(stream.position(), 48);
    }

    #[test]
    fn blend_interpolator_load_modern_single_flag_stops_after_threshold() {
        let mut data = vec![0xAAu8, 0x01, 2];
        data.extend(floats_bytes(&[0.5]));
        data.extend([0xEEu8; 8]);
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |_: &mut BinaryStream| -> u32 {
            panic!("no resolution runs when the single flag is set")
        };
        let current = BlendInterpolatorFields {
            single_interpolator: 77,
            single_time: 6.25,
            ..Default::default()
        };
        let fields = load_blend_interpolator(&mut stream, 0x0a01_0070, &mut base, &mut resolve, current);
        assert_eq!(fields.flags, 1);
        assert_eq!(fields.array_size, 2);
        assert_eq!(fields.weight_threshold, 0.5);
        assert_eq!(fields.items.len(), 2);
        assert_eq!(fields.items[0], BlendInterpItemLoadFields::default());
        assert_eq!(fields.single_interpolator, 77);
        assert_eq!(fields.single_time, 6.25);
        assert_eq!(stream.position(), 7);
    }

    #[test]
    fn blend_interpolator_load_legacy_regime_uses_wide_encodings() {
        // Version 0x0a01006d: below 0x0a01006e and 0x0a010070, at or
        // above 0x0a01006c.
        let mut data = vec![0xAAu8];
        data.extend(0x0201u16.to_le_bytes());
        data.extend(0xBEEFu16.to_le_bytes());
        data.extend(7u32.to_le_bytes());
        data.extend(floats_bytes(&[1.0, 2.0]));
        data.extend(0x1234_5678u32.to_le_bytes());
        data.extend(floats_bytes(&[3.0]));
        data.push(1u8);
        data.extend(floats_bytes(&[0.25]));
        data.push(0u8);
        data.extend(0x0309u16.to_le_bytes());
        data.extend(0x0402u16.to_le_bytes());
        data.extend(8u32.to_le_bytes());
        data.extend(floats_bytes(&[7.5]));
        data.extend(i32::MIN.to_le_bytes());
        data.extend(300i32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32() + 1000;
        let current = BlendInterpolatorFields {
            flags: 0x04,
            ..Default::default()
        };
        let fields = load_blend_interpolator(&mut stream, 0x0a01_006d, &mut base, &mut resolve, current);
        assert_eq!(fields.flags, 0x05);
        assert_eq!(fields.array_size, 1);
        assert_eq!(fields.items.len(), 1);
        assert_eq!(fields.items[0].controller_interpolator, 1007);
        assert_eq!(fields.items[0].priority, 0x78);
        assert_eq!(fields.weight_threshold, 0.25);
        assert_eq!(fields.interp_count, 9);
        assert_eq!(fields.single_index, 2);
        assert_eq!(fields.single_interpolator, 1008);
        assert_eq!(fields.single_time, 7.5);
        assert_eq!(fields.high_priority, -128);
        assert_eq!(fields.next_high_priority, 44);
        assert_eq!(stream.position(), 51);
    }

    #[test]
    fn blend_interpolator_load_mid_regime_uses_byte_encodings() {
        // Version 0x0a01006f: at or above 0x0a01006e, below 0x0a010070.
        // One item is loaded so the item priority's single-byte form
        // in this regime is exercised.
        let mut data = vec![0xAAu8, 1];
        data.extend(7u32.to_le_bytes());
        data.extend(floats_bytes(&[1.0, 2.0]));
        data.push(0x80u8);
        data.extend(floats_bytes(&[3.0]));
        data.push(0u8);
        data.extend(floats_bytes(&[1.25]));
        data.push(1u8);
        data.extend([4u8, 2]);
        data.extend(3u32.to_le_bytes());
        data.extend(floats_bytes(&[8.5]));
        data.extend([0xFBu8, 6]);
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32() + 1000;
        let fields = load_blend_interpolator(
            &mut stream,
            0x0a01_006f,
            &mut base,
            &mut resolve,
            BlendInterpolatorFields::default(),
        );
        assert_eq!(fields.flags, 2);
        assert_eq!(fields.array_size, 1);
        assert_eq!(fields.items.len(), 1);
        assert_eq!(fields.items[0].controller_interpolator, 1007);
        assert_eq!(fields.items[0].weight, 1.0);
        assert_eq!(fields.items[0].normalized_weight, 2.0);
        assert_eq!(fields.items[0].priority, 0x80);
        assert_eq!(fields.items[0].ease_spinner, 3.0);
        assert_eq!(fields.weight_threshold, 1.25);
        assert_eq!(fields.interp_count, 4);
        assert_eq!(fields.single_index, 2);
        assert_eq!(fields.high_priority, -5);
        assert_eq!(fields.next_high_priority, 6);
        assert_eq!(fields.single_interpolator, 1003);
        assert_eq!(fields.single_time, 8.5);
        assert_eq!(stream.position(), 37);
    }

    #[test]
    fn blend_interpolator_save_writes_full_sequence_and_single_short_form() {
        let fields = BlendInterpolatorSaveFields {
            flags: 0,
            entry_count: 1,
            weight_threshold: 0.5,
            interp_count: 3,
            single_index: 1,
            high_priority: -2,
            next_high_priority: 5,
            single_time: 1.5,
            high_sum_of_weights: 2.5,
            next_high_sum_of_weights: 3.5,
            high_ease_spinner: 4.5,
            items: vec![BlendInterpItemFields {
                weight: 0.25,
                normalized_weight: 0.75,
                priority: 3,
                ease_spinner: 1.5,
            }],
        };
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let mut item_link = |s: &mut BinaryStream| {
            s.write_u32(0x1111_1111);
        };
        let mut single_link = |s: &mut BinaryStream| {
            s.write_u32(0x2222_2222);
        };
        save_blend_interpolator(&mut stream, &mut base, &mut item_link, &mut single_link, &fields);
        let mut expected = vec![0xAAu8, 0, 1];
        expected.extend(floats_bytes(&[0.5]));
        expected.extend([3u8, 1, 0xFE, 5]);
        expected.extend(floats_bytes(&[1.5, 2.5, 3.5, 4.5]));
        expected.extend(0x1111_1111u32.to_le_bytes());
        expected.extend(floats_bytes(&[0.25, 0.75]));
        expected.push(3u8);
        expected.extend(floats_bytes(&[1.5]));
        expected.extend(0x2222_2222u32.to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());

        let single = BlendInterpolatorSaveFields {
            flags: 1,
            entry_count: 2,
            weight_threshold: 0.5,
            ..Default::default()
        };
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let mut item_link = |_: &mut BinaryStream| {
            panic!("no item link is written when the single flag is set")
        };
        let mut single_link = |_: &mut BinaryStream| {
            panic!("no single link is written when the single flag is set")
        };
        save_blend_interpolator(&mut stream, &mut base, &mut item_link, &mut single_link, &single);
        let mut expected = vec![0xAAu8, 1, 2];
        expected.extend(floats_bytes(&[0.5]));
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn blend_accum_transform_load_reads_items_then_accumulated() {
        let mut data = vec![0xAAu8, 0x00, 1];
        data.extend(floats_bytes(&[0.5]));
        data.extend([0u8, 0, 0, 0]);
        data.extend(floats_bytes(&[0.0, 0.0, 0.0, 0.0]));
        data.extend(5u32.to_le_bytes());
        data.extend(floats_bytes(&[0.0, 0.0]));
        data.push(0x80u8);
        data.extend(floats_bytes(&[0.0]));
        data.extend(6u32.to_le_bytes());
        // Transform item: first transform, second transform, matrix.
        data.extend(floats_bytes(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0, 2.0]));
        data.extend(floats_bytes(&[4.0, 5.0, 6.0, 0.0, 0.0, 1.0, 0.0, 3.0]));
        data.extend(floats_bytes(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]));
        // Accumulated transform.
        data.extend(floats_bytes(&[7.0, 8.0, 9.0, 0.0, 1.0, 0.0, 0.0, 4.0]));
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let fields = load_blend_accum_transform_interpolator(
            &mut stream,
            0x0a01_0070,
            &mut base,
            &mut resolve,
            BlendInterpolatorFields::default(),
        );
        assert_eq!(fields.items.len(), 1);
        assert_eq!(fields.items[0].first_transform.translation, [1.0, 2.0, 3.0]);
        assert_eq!(fields.items[0].first_transform.scale, 2.0);
        assert_eq!(fields.items[0].second_transform.translation, [4.0, 5.0, 6.0]);
        assert_eq!(fields.items[0].second_transform.scale, 3.0);
        assert_eq!(
            fields.items[0].matrix,
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(fields.accumulated_transform.translation, [7.0, 8.0, 9.0]);
        assert_eq!(fields.accumulated_transform.scale, 4.0);
        assert_eq!(stream.position(), 180);
    }

    #[test]
    fn blend_accum_transform_save_round_trips_through_load() {
        let fields = BlendAccumTransformSaveFields {
            blend: BlendInterpolatorSaveFields {
                flags: 1,
                entry_count: 1,
                weight_threshold: 0.5,
                ..Default::default()
            },
            items: vec![AccumTransformItemFields {
                first_transform: QuatTransformValue {
                    translation: [1.0, 2.0, 3.0],
                    rotation: [0.0, 0.0, 0.0, 1.0],
                    scale: 2.0,
                },
                second_transform: QuatTransformValue {
                    translation: [4.0, 5.0, 6.0],
                    rotation: [0.0, 0.0, 1.0, 0.0],
                    scale: 3.0,
                },
                matrix: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            }],
            accumulated_transform: QuatTransformValue {
                translation: [7.0, 8.0, 9.0],
                rotation: [0.0, 1.0, 0.0, 0.0],
                scale: 4.0,
            },
        };
        let mut stream = BinaryStream::new_empty();
        let mut base = |_: &mut BinaryStream| {};
        let mut item_link = |_: &mut BinaryStream| {};
        let mut single_link = |_: &mut BinaryStream| {};
        save_blend_accum_transform_interpolator(
            &mut stream,
            &mut base,
            &mut item_link,
            &mut single_link,
            &fields,
        );
        // Blend short form (6 bytes) + one item (32 + 32 + 36) +
        // accumulated transform (32).
        assert_eq!(stream.buffer().len(), 6 + 100 + 32);

        let mut read_stream = BinaryStream::from_buffer(stream.into_buffer());
        let mut base = |_: &mut BinaryStream| {};
        let mut resolve = |_: &mut BinaryStream| 0;
        let loaded = load_blend_accum_transform_interpolator(
            &mut read_stream,
            0x0a01_0070,
            &mut base,
            &mut resolve,
            BlendInterpolatorFields::default(),
        );
        assert_eq!(loaded.items, fields.items);
        assert_eq!(loaded.accumulated_transform, fields.accumulated_transform);
    }

    #[test]
    fn color_data_load_reads_type_and_group_only_when_keys_exist() {
        let mut data = vec![0xAAu8];
        data.extend(3u32.to_le_bytes());
        data.extend(2u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut group = |_: &mut BinaryStream, key_type: u32, count: u32| {
            assert_eq!(key_type, 2);
            assert_eq!(count, 3);
            (vec![9u8; 6], 20u8)
        };
        let fields = load_color_data(&mut stream, &mut base, &mut group);
        assert_eq!(fields.num_keys, 3);
        assert_eq!(fields.key_type, 2);
        assert_eq!(fields.key_data_size, 20);
        assert_eq!(fields.keys, vec![9u8; 6]);
        assert_eq!(stream.position(), 9);

        let mut data = vec![0xAAu8];
        data.extend(0u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut group = |_: &mut BinaryStream, _: u32, _: u32| -> (Vec<u8>, u8) {
            panic!("no key group is loaded when the count is zero")
        };
        let fields = load_color_data(&mut stream, &mut base, &mut group);
        assert_eq!(fields.num_keys, 0);
        assert!(fields.keys.is_empty());
        assert_eq!(stream.position(), 5);
    }

    #[test]
    fn bool_data_load_gates_type_read_and_defaults_to_step_keys() {
        // Below the gate the type is not read and stays at the
        // step-key default (5).
        let mut data = vec![0xAAu8];
        data.extend(2u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut group = |_: &mut BinaryStream, key_type: u32, count: u32| {
            assert_eq!(key_type, 5);
            assert_eq!(count, 2);
            (vec![1u8; 4], 8u8)
        };
        let fields = load_bool_data(&mut stream, 0x0a01_0067, &mut base, &mut group);
        assert_eq!(fields.key_type, 5);
        assert_eq!(fields.key_data_size, 8);
        assert_eq!(stream.position(), 5);

        // At the gate the type comes from the stream.
        let mut data = vec![0xAAu8];
        data.extend(2u32.to_le_bytes());
        data.extend(1u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut group = |_: &mut BinaryStream, key_type: u32, _: u32| {
            assert_eq!(key_type, 1);
            (vec![2u8; 4], 8u8)
        };
        let fields = load_bool_data(&mut stream, 0x0a01_0068, &mut base, &mut group);
        assert_eq!(fields.key_type, 1);
        assert_eq!(stream.position(), 9);
    }

    #[test]
    fn pos_data_load_reads_type_without_a_version_gate() {
        let mut data = vec![0xAAu8];
        data.extend(4u32.to_le_bytes());
        data.extend(3u32.to_le_bytes());
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut group = |_: &mut BinaryStream, key_type: u32, count: u32| {
            assert_eq!(key_type, 3);
            assert_eq!(count, 4);
            (vec![5u8; 8], 28u8)
        };
        let fields = load_pos_data(&mut stream, &mut base, &mut group);
        assert_eq!(fields.num_keys, 4);
        assert_eq!(fields.key_type, 3);
        assert_eq!(fields.key_data_size, 28);
        assert_eq!(fields.keys, vec![5u8; 8]);
        assert_eq!(stream.position(), 9);
    }

    #[test]
    fn blend_transform_load_modern_version_reads_only_blend_portion() {
        // Version 0x0a01006e: at the gate, so no legacy transform
        // follows the blend portion (mid regime, zero items).
        let mut data = vec![0xAAu8, 0];
        data.push(0u8);
        data.extend(floats_bytes(&[1.25]));
        data.push(1u8);
        data.extend([4u8, 2]);
        data.extend(3u32.to_le_bytes());
        data.extend(floats_bytes(&[8.5]));
        data.extend([0xFBu8, 6]);
        let len = data.len();
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32() + 1000;
        let fields = load_blend_transform_interpolator(
            &mut stream,
            0x0a01_006e,
            &mut base,
            &mut resolve,
            BlendInterpolatorFields::default(),
        );
        assert_eq!(fields.blend.array_size, 0);
        assert_eq!(fields.blend.single_interpolator, 1003);
        assert_eq!(stream.position() as usize, len);
    }

    #[test]
    fn blend_transform_load_legacy_version_consumes_quat_transform() {
        // Version 0x0a01006d: the blend portion in its legacy regime
        // (zero items), then one full quaternion transform (eight
        // floats plus the three validity bytes) is read and
        // discarded; the validity bytes do not surface anywhere.
        let mut data = vec![0xAAu8];
        data.extend(0u16.to_le_bytes());
        data.extend(0u16.to_le_bytes());
        data.push(1u8);
        data.extend(floats_bytes(&[0.25]));
        data.push(0u8);
        data.extend(3u16.to_le_bytes());
        data.extend(2u16.to_le_bytes());
        data.extend(8u32.to_le_bytes());
        data.extend(floats_bytes(&[7.5]));
        data.extend(i32::MIN.to_le_bytes());
        data.extend(300i32.to_le_bytes());
        data.extend(floats_bytes(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0, 2.0]));
        data.extend([0u8, 1, 0]);
        let len = data.len();
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32() + 1000;
        let fields = load_blend_transform_interpolator(
            &mut stream,
            0x0a01_006d,
            &mut base,
            &mut resolve,
            BlendInterpolatorFields::default(),
        );
        assert_eq!(fields.blend.array_size, 0);
        assert_eq!(fields.blend.single_interpolator, 1008);
        assert_eq!(stream.position() as usize, len);
    }

    #[test]
    fn bone_lod_load_reads_groups_pairs_and_extra_links() {
        let mut data = vec![0xAAu8];
        data.extend((-2i32).to_le_bytes());
        data.extend(3u32.to_le_bytes());
        // Two node groups: [10, 20], [] (allocated, child count 0).
        data.extend(2u32.to_le_bytes());
        data.extend(2u32.to_le_bytes());
        data.extend(10u32.to_le_bytes());
        data.extend(20u32.to_le_bytes());
        data.extend(0u32.to_le_bytes());
        // One skin group with one (geometry, instance) pair.
        data.extend(1u32.to_le_bytes());
        data.extend(1u32.to_le_bytes());
        data.extend(30u32.to_le_bytes());
        data.extend(40u32.to_le_bytes());
        // Two extra links.
        data.extend(2u32.to_le_bytes());
        data.extend(50u32.to_le_bytes());
        data.extend(60u32.to_le_bytes());
        let len = data.len();
        let mut stream = BinaryStream::from_buffer(data);
        let mut base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let fields = load_bone_lod_controller(&mut stream, &mut base, &mut resolve);
        assert_eq!(fields.current_lod, -2);
        assert_eq!(fields.lod_count, 3);
        assert_eq!(fields.node_groups, vec![vec![10, 20], vec![]]);
        assert_eq!(fields.skin_groups, vec![vec![(30, 40)]]);
        assert_eq!(fields.extra_links, vec![50, 60]);
        assert_eq!(stream.position() as usize, len);
    }

    #[test]
    fn bone_lod_save_writes_counts_and_links_in_order() {
        let fields = BoneLODControllerSaveFields {
            lod: -2,
            lod_count: 3,
            node_groups: vec![Some(vec![10, 20]), None, Some(vec![])],
            skin_groups: vec![Some(vec![(30, 40)]), None],
            default_nodes: vec![50],
        };
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        let mut next_link = 0u32;
        let mut save_link = |s: &mut BinaryStream| {
            next_link += 1;
            s.write_u32(1000 + next_link);
        };
        save_bone_lod_controller(&mut stream, &mut base, &mut save_link, &fields);
        let mut expected = vec![0xAAu8];
        expected.extend((-2i32).to_le_bytes());
        expected.extend(3u32.to_le_bytes());
        expected.extend(3u32.to_le_bytes());
        expected.extend(2u32.to_le_bytes());
        expected.extend(1001u32.to_le_bytes());
        expected.extend(1002u32.to_le_bytes());
        expected.extend(0u32.to_le_bytes());
        expected.extend(0u32.to_le_bytes());
        expected.extend(2u32.to_le_bytes());
        expected.extend(1u32.to_le_bytes());
        expected.extend(1003u32.to_le_bytes());
        expected.extend(1004u32.to_le_bytes());
        expected.extend(0u32.to_le_bytes());
        expected.extend(1u32.to_le_bytes());
        expected.extend(1005u32.to_le_bytes());
        assert_eq!(stream.buffer(), expected.as_slice());
    }

    #[test]
    fn bone_lod_round_trip_preserves_structure() {
        let saved = BoneLODControllerSaveFields {
            lod: 1,
            lod_count: 2,
            node_groups: vec![Some(vec![10, 20]), Some(vec![])],
            skin_groups: vec![Some(vec![(30, 40), (50, 60)])],
            default_nodes: vec![70, 80],
        };
        let mut stream = BinaryStream::new_empty();
        let mut base = |s: &mut BinaryStream| {
            s.write_u8(0xAA);
        };
        // The link step writes the targets in stream order; the
        // queue mirrors the order SaveBinary visits them.
        let mut queue = vec![10u32, 20, 30, 40, 50, 60, 70, 80].into_iter();
        let mut save_link = |s: &mut BinaryStream| {
            let value = queue.next().unwrap();
            s.write_u32(value);
        };
        save_bone_lod_controller(&mut stream, &mut base, &mut save_link, &saved);

        let mut read_stream = BinaryStream::from_buffer(stream.into_buffer());
        let mut load_base = |s: &mut BinaryStream| {
            assert_eq!(s.read_u8(), 0xAA);
        };
        let mut resolve = |s: &mut BinaryStream| s.read_u32();
        let loaded = load_bone_lod_controller(&mut read_stream, &mut load_base, &mut resolve);
        assert_eq!(loaded.current_lod, 1);
        assert_eq!(loaded.lod_count, 2);
        assert_eq!(loaded.node_groups, vec![vec![10, 20], vec![]]);
        assert_eq!(loaded.skin_groups, vec![vec![(30, 40), (50, 60)]]);
        // SaveBinary's third group is the default nodes; LoadBinary
        // reads its third group as the extra links.
        assert_eq!(loaded.extra_links, vec![70, 80]);
    }
}
