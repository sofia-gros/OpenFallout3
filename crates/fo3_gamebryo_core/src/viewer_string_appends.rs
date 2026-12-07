//! クラス名ビューア文字列の追加 (基底クラスの版を先に呼んでから自クラス名を
//! 文字列配列の末尾へ追加する関数群) と、その土台。
//!
//! 原典の各関数は同一の骨格を持つ: (1) 同じ配列引数で基底クラスの版を呼ぶ、
//! (2) 自クラスの RTTI 名記述子の +0x00 (名前文字列) を文字列コピー関数へ
//! 渡して所有コピーを作る、(3) 配列の要素数が容量以上なら
//! 要素数 + 増加分 で容量変更する、(4) 旧要素数の位置へコピーを格納する。
//! 配列ヘッダのレイアウトは +0x00 ヘッダワード、+0x04 要素バッファ、
//! +0x08 容量 (u16)、+0x0a 要素数 (u16)、+0x0c 非 null 要素数 (u16)、
//! +0x0e 増加分 (u16)。
//!
//! 名記述子は `rtti_objects` の RTTI オブジェクトそのものである
//! (+0x00 名前 / +0x04 基底)。本モジュールが追加する
//! `NI_RENDER_TARGET_GROUP_RTTI` は、既存表に無かった 1 件を実バイナリの
//! 初期化関数 (名前 "NiRenderTargetGroup"、基底は NiObject の記述子) で
//! 確認して補ったものである。
//!
//! 基底クラスの版は呼び出し側が `lead` として渡す (基底の実装が本関数群の
//! 外にある行と、本関数群の中にある行の双方を同じ形で扱うため)。

use crate::rtti_objects::{RttiObject, NI_OBJECT_RTTI};

use crate::rtti_objects::{
    BHK_CACHING_SHAPE_PHANTOM_RTTI,
    BHK_CONVEX_VERTICES_SHAPE_RTTI,
    BHK_EXTENDED_MESH_SHAPE_RTTI,
    BHK_SERIALIZABLE_RTTI,
    BHK_TRIANGLE_SHAPE_RTTI,
    BS_BLAST_NODE_RTTI,
    BS_DAMAGE_STAGE_RTTI,
    BS_DEBRIS_NODE_RTTI,
    BS_MULTI_BOUND_ROOM_RTTI,
    BS_STRIP_PARTICLE_SYSTEM_RTTI,
    NI_AV_OBJECT_PALETTE_RTTI,
    NI_BOOL_INTERP_CONTROLLER_RTTI,
    NI_BOOL_TIMELINE_INTERPOLATOR_RTTI,
    NI_B_SPLINE_COMP_COLOR_INTERPOLATOR_RTTI,
    NI_B_SPLINE_COMP_FLOAT_INTERPOLATOR_RTTI,
    NI_B_SPLINE_COMP_POINT3_INTERPOLATOR_RTTI,
    NI_B_SPLINE_COMP_TRANSFORM_INTERPOLATOR_RTTI,
    NI_COLOR_EXTRA_DATA_CONTROLLER_RTTI,
    NI_DIRECTIONAL_LIGHT_RTTI,
    NI_FLOAT_EXTRA_DATA_CONTROLLER_RTTI,
    NI_LIGHT_COLOR_CONTROLLER_RTTI,
    NI_LIGHT_DIMMER_CONTROLLER_RTTI,
    NI_MESH_PARTICLE_SYSTEM_RTTI,
    NI_MESH_P_SYS_DATA_RTTI,
    NI_NODE_RTTI,
    NI_PARTICLES_RTTI,
    NI_POINT3_INTERP_CONTROLLER_RTTI,
    NI_PROPERTY_RTTI,
    NI_P_SYS_AIR_FIELD_AIR_FRICTION_CTLR_RTTI,
    NI_P_SYS_AIR_FIELD_INHERIT_VELOCITY_CTLR_RTTI,
    NI_P_SYS_AIR_FIELD_SPREAD_CTLR_RTTI,
    NI_P_SYS_EMITTER_DECLINATION_CTLR_RTTI,
    NI_P_SYS_EMITTER_DECLINATION_VAR_CTLR_RTTI,
    NI_P_SYS_EMITTER_INITIAL_RADIUS_CTLR_RTTI,
    NI_P_SYS_EMITTER_LIFE_SPAN_CTLR_RTTI,
    NI_P_SYS_EMITTER_PLANAR_ANGLE_CTLR_RTTI,
    NI_P_SYS_EMITTER_PLANAR_ANGLE_VAR_CTLR_RTTI,
    NI_P_SYS_EMITTER_SPEED_CTLR_RTTI,
    NI_P_SYS_FIELD_ATTENUATION_CTLR_RTTI,
    NI_P_SYS_FIELD_MAGNITUDE_CTLR_RTTI,
    NI_P_SYS_FIELD_MAX_DISTANCE_CTLR_RTTI,
    NI_P_SYS_INITIAL_ROT_ANGLE_VAR_CTLR_RTTI,
    NI_P_SYS_INITIAL_ROT_SPEED_CTLR_RTTI,
    NI_P_SYS_INITIAL_ROT_SPEED_VAR_CTLR_RTTI,
    NI_P_SYS_MESH_UPDATE_MODIFIER_RTTI,
    NI_P_SYS_MODIFIER_ACTIVE_CTLR_RTTI,
    NI_P_SYS_MODIFIER_BOOL_CTLR_RTTI,
    NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI,
    NI_P_SYS_POSITION_MODIFIER_RTTI,
    NI_P_SYS_RESET_ON_LOOP_CTLR_RTTI,
    NI_P_SYS_UPDATE_CTLR_RTTI,
    NI_RENDERER_RTTI,
    NI_ROLL_CONTROLLER_RTTI,
    NI_SCREEN_ELEMENTS_RTTI,
    NI_SOURCE_CUBE_MAP_RTTI,
    NI_TEXTURE_TRANSFORM_CONTROLLER_RTTI,
    NI_VERT_WEIGHTS_EXTRA_DATA_RTTI,
};

/// NiRenderTargetGroup の RTTI 名記述子 (既存表に無い 1 件)。
pub static NI_RENDER_TARGET_GROUP_RTTI: RttiObject =
    RttiObject::new("NiRenderTargetGroup", Some(&NI_OBJECT_RTTI));

// ---------------------------------------------------------------------------
// 土台: RTTI 名記述子の構築
// ---------------------------------------------------------------------------

/// 名記述子を構築する: 名前を +0x00、基底記述子を +0x04 にそのまま格納する。
pub fn construct_name_descriptor(
    name: &'static str,
    base: Option<&'static RttiObject>,
) -> RttiObject {
    RttiObject::new(name, base)
}

// ---------------------------------------------------------------------------
// 土台: 文字列コピー
// ---------------------------------------------------------------------------

/// 文字列コピーの結果: 確保された所有ブロック。
/// 確保サイズは文字列長 + 9 バイト (末尾の終端と予約領域を含む)。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopiedViewerString {
    allocation_size: usize,
    text: String,
}

impl CopiedViewerString {
    /// 確保サイズ (バイト数) = 文字列長 + 9。
    pub fn allocation_size(&self) -> usize {
        self.allocation_size
    }

    /// コピーされた文字列そのもの。
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// 文字列を所有ブロックへコピーする: 長さを求め、長さ + 9 バイトを確保し、
/// 文字列を終端付きでそのブロックへ写す。
pub fn copy_viewer_string(source: &str) -> CopiedViewerString {
    CopiedViewerString {
        allocation_size: source.len() + 9,
        text: source.to_string(),
    }
}

// ---------------------------------------------------------------------------
// 土台: 文字列配列 (容量管理付き)
// ---------------------------------------------------------------------------

/// ビューア文字列の配列。要素は文字列コピーへの所有ポインタで、
/// null 要素は `None` で表す。
#[derive(Clone, Debug, PartialEq)]
pub struct ViewerStringArray {
    header_word: u32,
    elements: Vec<Option<CopiedViewerString>>,
    capacity: u16,
    size: u16,
    non_null_count: u16,
    grow_by: u16,
}

impl ViewerStringArray {
    /// 容量と増加分を指定して空の配列を作る (バッファは容量分ゼロ埋め)。
    pub fn with_capacity(capacity: u16, grow_by: u16) -> Self {
        ViewerStringArray {
            header_word: 0,
            elements: vec![None; capacity as usize],
            capacity,
            size: 0,
            non_null_count: 0,
            grow_by,
        }
    }

    /// +0x00 のヘッダワード。
    pub fn header_word(&self) -> u32 {
        self.header_word
    }

    /// +0x08 の容量。
    pub fn capacity(&self) -> u16 {
        self.capacity
    }

    /// +0x0a の要素数。
    pub fn size(&self) -> u16 {
        self.size
    }

    /// +0x0c の非 null 要素数。
    pub fn non_null_count(&self) -> u16 {
        self.non_null_count
    }

    /// +0x0e の増加分。
    pub fn grow_by(&self) -> u16 {
        self.grow_by
    }

    /// 要素バッファ全体 (容量分。要素数以降はゼロ埋め領域)。
    pub fn buffer(&self) -> &[Option<CopiedViewerString>] {
        &self.elements
    }

    /// 有効要素 (先頭から要素数分)。
    pub fn elements(&self) -> &[Option<CopiedViewerString>] {
        &self.elements[..self.size as usize]
    }

    /// 容量を変更する。同値なら何もしない。新しい容量が要素数より小さい
    /// 場合、範囲外の要素を null に戻し (非 null 要素数をその分減らし)、
    /// 要素数を新しい容量に切り詰める。その後、新しい容量分のバッファを
    /// 確保し、有効要素を写し、残りをゼロ埋めして旧バッファと差し替える。
    /// 新しい容量が 0 の場合はバッファを持たない。
    pub fn set_size(&mut self, new_capacity: u32) {
        if new_capacity == self.capacity as u32 {
            return;
        }
        if new_capacity < self.size as u32 {
            for index in new_capacity as usize..self.size as usize {
                if self.elements[index].is_some() {
                    self.elements[index] = None;
                    self.non_null_count = self.non_null_count.wrapping_sub(1);
                }
            }
            self.size = new_capacity as u16;
        }
        self.capacity = new_capacity as u16;
        if new_capacity == 0 {
            self.elements = Vec::new();
            return;
        }
        let effective = (new_capacity & 0xffff) as usize;
        let mut fresh = vec![None; effective];
        let keep = (self.size as usize).min(effective);
        fresh[..keep].clone_from_slice(&self.elements[..keep]);
        self.elements = fresh;
    }

    /// 位置へ値を格納する。位置が要素数以上なら要素数を位置 + 1 に伸ばす。
    /// 非 null 要素数の増減は、旧値と新しい値の null 性が変わる場合のみ。
    pub fn set_at(&mut self, index: u32, value: &Option<CopiedViewerString>) {
        let slot = index as usize;
        if index >= self.size as u32 {
            self.size = (index.wrapping_add(1)) as u16;
            if value.is_some() {
                self.non_null_count = self.non_null_count.wrapping_add(1);
            }
            self.elements[slot] = value.clone();
            return;
        }
        match (&self.elements[slot], value) {
            (None, Some(_)) => {
                self.non_null_count = self.non_null_count.wrapping_add(1);
            }
            (Some(_), None) => {
                self.non_null_count = self.non_null_count.wrapping_sub(1);
            }
            _ => {}
        }
        self.elements[slot] = value.clone();
    }
}

/// 追加の本体 (基底呼び出しを除く共通部): 名前文字列のコピーを作り、
/// 要素数が容量以上なら要素数 + 増加分で容量変更し、旧要素数の位置へ
/// コピーを格納する。
pub fn append_viewer_string(strings: &mut ViewerStringArray, class_name: &str) {
    let copied = copy_viewer_string(class_name);
    let index = strings.size();
    if index >= strings.capacity() {
        let grown = index as u32 + strings.grow_by() as u32;
        strings.set_size(grown);
    }
    strings.set_at(index as u32, &Some(copied));
}

/// ストリームオブジェクト。文字列配列ヘッダはストリームの +0x00 にある。
#[derive(Clone, Debug, PartialEq)]
pub struct NiStreamLocal {
    /// +0x00 に置かれた文字列配列。
    pub viewer_strings: ViewerStringArray,
}

impl NiStreamLocal {
    /// 配列ヘッダを指定してストリームを作る。
    pub fn new(viewer_strings: ViewerStringArray) -> Self {
        NiStreamLocal { viewer_strings }
    }
}


// ---------------------------------------------------------------------------
// 名前付きファイルの文字列配列への追加
// ---------------------------------------------------------------------------


/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/bsfrustumfovcontroller.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiProperty の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_property_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_PROPERTY_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/niboolinterpcontroller.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiRenderer の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_renderer_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_RENDERER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/niproperty.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiSourceCubeMap の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_source_cube_map_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_SOURCE_CUBE_MAP_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nitransformcontroller_o2_variant.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiDirectionalLight の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_directional_light_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_DIRECTIONAL_LIGHT_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nikeybasedinterpolator_o2_variant.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiScreenElements の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_screen_elements_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_SCREEN_ELEMENTS_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nipathinterpolator.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiParticles の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_particles_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_PARTICLES_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/niblendtransforminterpolator.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiVertWeightsExtraData の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_vert_weights_extra_data_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_VERT_WEIGHTS_EXTRA_DATA_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nifloatextradatacontroller.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiAVObjectPalette の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_av_object_palette_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_AV_OBJECT_PALETTE_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nimaterialcolorcontroller.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiParticles の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_particles_viewer_string_in_material_color_controller(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_PARTICLES_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nibsplinebasisdata.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiFloatExtraDataController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_float_extra_data_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_FLOAT_EXTRA_DATA_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nifloatinterpcontroller.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiTextureTransformController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_texture_transform_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_TEXTURE_TRANSFORM_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nianimation/nifloatcontroller.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiRollController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_roll_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_ROLL_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/nitrishape.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiLightDimmerController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_light_dimmer_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_LIGHT_DIMMER_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/nilines.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiLightColorController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_light_color_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_LIGHT_COLOR_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/nidirectionallight.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiColorExtraDataController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_color_extra_data_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_COLOR_EXTRA_DATA_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/niscreenelements_o2_variant.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiBSplineCompTransformInterpolator の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_b_spline_comp_transform_interpolator_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_B_SPLINE_COMP_TRANSFORM_INTERPOLATOR_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/niavobjectpalette.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiBSplineCompPoint3Interpolator の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_b_spline_comp_point3_interpolator_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_B_SPLINE_COMP_POINT3_INTERPOLATOR_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/nitribasedgeom_iso_variant.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiBSplineCompFloatInterpolator の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_b_spline_comp_float_interpolator_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_B_SPLINE_COMP_FLOAT_INTERPOLATOR_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/nivertweightsextradata.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiBSplineCompColorInterpolator の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_b_spline_comp_color_interpolator_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_B_SPLINE_COMP_COLOR_INTERPOLATOR_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/ni2dbuffer.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiBoolTimelineInterpolator の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_bool_timeline_interpolator_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_BOOL_TIMELINE_INTERPOLATOR_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/niparticlemeshes.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiBoolInterpController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_bool_interp_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_BOOL_INTERP_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/nimain/niambientlight.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPoint3InterpController の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_point3_interp_controller_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_POINT3_INTERP_CONTROLLER_RTTI.name());
}

/// 正典ファイル `src/staging/blk_00b60000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 bhkSerializable の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bhk_serializable_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BHK_SERIALIZABLE_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/niparticle/nipsysinitialrotanglevarctlr.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 bhkExtendedMeshShape の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bhk_extended_mesh_shape_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BHK_EXTENDED_MESH_SHAPE_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/niparticle/nipsysairfieldspreadctlr.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysResetOnLoopCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_reset_on_loop_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_RESET_ON_LOOP_CTLR_RTTI.name());
}

/// 正典ファイル `src/gamebryo2.2/corelibs/niparticle/nipsysmodifierboolctlr_o2_variant.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysInitialRotSpeedCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_initial_rot_speed_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_INITIAL_ROT_SPEED_CTLR_RTTI.name());
}

/// 正典ファイル `src/fallout_shared/globalfunc_o2_variant.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysInitialRotAngleVarCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_initial_rot_angle_var_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_INITIAL_ROT_ANGLE_VAR_CTLR_RTTI.name());
}

// ---------------------------------------------------------------------------
// ステージング側の文字列配列への追加
// ---------------------------------------------------------------------------


/// 正典ファイル `src/f3staging/f3blk_00940000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 bhkCachingShapePhantom の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bhk_caching_shape_phantom_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BHK_CACHING_SHAPE_PHANTOM_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00940000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 bhkTriangleShape の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bhk_triangle_shape_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BHK_TRIANGLE_SHAPE_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00940000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 bhkConvexVerticesShape の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bhk_convex_vertices_shape_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BHK_CONVEX_VERTICES_SHAPE_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00aa0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 BSMultiBoundRoom の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bs_multi_bound_room_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BS_MULTI_BOUND_ROOM_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00aa0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 BSBlastNode の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bs_blast_node_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BS_BLAST_NODE_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00aa0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 BSDebrisNode の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bs_debris_node_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BS_DEBRIS_NODE_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00aa0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 BSDamageStage の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bs_damage_stage_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, BS_DAMAGE_STAGE_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00aa0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiNode の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_node_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_NODE_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysUpdateCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_update_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_UPDATE_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysPositionModifier の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_position_modifier_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_POSITION_MODIFIER_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysModifierActiveCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_modifier_active_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_MODIFIER_ACTIVE_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysInitialRotSpeedVarCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_INITIAL_ROT_SPEED_VAR_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysFieldMaxDistanceCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_field_max_distance_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_FIELD_MAX_DISTANCE_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysFieldMagnitudeCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_field_magnitude_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_FIELD_MAGNITUDE_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysFieldAttenuationCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_field_attenuation_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_FIELD_ATTENUATION_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysEmitterSpeedCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_emitter_speed_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_EMITTER_SPEED_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysEmitterPlanarAngleVarCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_emitter_planar_angle_var_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_EMITTER_PLANAR_ANGLE_VAR_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysEmitterPlanarAngleCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_emitter_planar_angle_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_EMITTER_PLANAR_ANGLE_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysEmitterLifeSpanCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_emitter_life_span_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_EMITTER_LIFE_SPAN_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysEmitterInitialRadiusCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_emitter_initial_radius_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_EMITTER_INITIAL_RADIUS_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysEmitterDeclinationVarCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_emitter_declination_var_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_EMITTER_DECLINATION_VAR_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysEmitterDeclinationCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_emitter_declination_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_EMITTER_DECLINATION_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysAirFieldSpreadCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_air_field_spread_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_AIR_FIELD_SPREAD_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysAirFieldInheritVelocityCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_air_field_inherit_velocity_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_AIR_FIELD_INHERIT_VELOCITY_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysAirFieldAirFrictionCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_air_field_air_friction_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_AIR_FIELD_AIR_FRICTION_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiMeshPSysData の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_mesh_p_sys_data_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_MESH_P_SYS_DATA_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysModifierBoolCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_modifier_bool_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_MODIFIER_BOOL_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysModifierFloatCtlr の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_modifier_float_ctlr_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00c20000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiRenderTargetGroup の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_render_target_group_viewer_string(
    strings: &mut ViewerStringArray,
    lead: &mut dyn FnMut(&mut ViewerStringArray),
) {
    lead(strings);
    append_viewer_string(strings, NI_RENDER_TARGET_GROUP_RTTI.name());
}

// ---------------------------------------------------------------------------
// ストリームへの保存時追加 (配列ヘッダはストリーム +0x00)
// ---------------------------------------------------------------------------


/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiPSysMeshUpdateModifier の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_p_sys_mesh_update_modifier_viewer_string(
    stream: &mut NiStreamLocal,
    lead: &mut dyn FnMut(&mut NiStreamLocal),
) {
    lead(stream);
    append_viewer_string(&mut stream.viewer_strings, NI_P_SYS_MESH_UPDATE_MODIFIER_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 NiMeshParticleSystem の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_ni_mesh_particle_system_viewer_string(
    stream: &mut NiStreamLocal,
    lead: &mut dyn FnMut(&mut NiStreamLocal),
) {
    lead(stream);
    append_viewer_string(&mut stream.viewer_strings, NI_MESH_PARTICLE_SYSTEM_RTTI.name());
}

/// 正典ファイル `src/f3staging/f3blk_00ac0000_o2.cpp`。
/// 基底の版 (lead) を同じ引数で先に呼び、その後 BSStripParticleSystem の
/// 名記述子 (+0x00 の名前) のコピーを末尾へ追加する。
pub fn append_bs_strip_particle_system_viewer_string(
    stream: &mut NiStreamLocal,
    lead: &mut dyn FnMut(&mut NiStreamLocal),
) {
    lead(stream);
    append_viewer_string(&mut stream.viewer_strings, BS_STRIP_PARTICLE_SYSTEM_RTTI.name());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn array_with(capacity: u16, grow_by: u16, preload: &[&str]) -> ViewerStringArray {
        let mut array = ViewerStringArray::with_capacity(capacity, grow_by);
        for (i, text) in preload.iter().enumerate() {
            array.set_at(i as u32, &Some(copy_viewer_string(text)));
        }
        array
    }

    fn texts(array: &ViewerStringArray) -> Vec<Option<&str>> {
        array
            .elements()
            .iter()
            .map(|e| e.as_ref().map(|c| c.text()))
            .collect()
    }

    fn noop_lead(_: &mut ViewerStringArray) {}

    // -- 土台: 文字列コピー --

    #[test]
    fn copy_empty_string_allocates_nine_bytes() {
        let copied = copy_viewer_string("");
        assert_eq!(copied.text(), "");
        assert_eq!(copied.text().as_bytes(), b"");
        assert_eq!(copied.allocation_size(), 9);
    }

    #[test]
    fn copy_one_char_string() {
        let copied = copy_viewer_string("N");
        assert_eq!(copied.text().as_bytes(), b"N");
        assert_eq!(copied.allocation_size(), 10);
    }

    #[test]
    fn copy_typical_class_name_bytes_and_size() {
        let copied = copy_viewer_string("NiPSysEmitterLifeSpanCtlr");
        assert_eq!(copied.text().as_bytes(), b"NiPSysEmitterLifeSpanCtlr");
        assert_eq!(copied.allocation_size(), 25 + 9);
    }

    #[test]
    fn copy_produces_independent_block() {
        let mut source = String::from("NiNode");
        let copied = copy_viewer_string(&source);
        source.push_str("Changed");
        assert_eq!(copied.text(), "NiNode");
    }

    // -- 土台: 名記述子 --

    #[test]
    fn descriptor_ctor_stores_name_then_base() {
        let descriptor = construct_name_descriptor("ChildClass", Some(&NI_OBJECT_RTTI));
        assert_eq!(descriptor.name(), "ChildClass");
        assert_eq!(descriptor.base(), Some(&NI_OBJECT_RTTI));
    }

    #[test]
    fn descriptor_ctor_without_base() {
        let descriptor = construct_name_descriptor("RootClass", None);
        assert_eq!(descriptor.name(), "RootClass");
        assert_eq!(descriptor.base(), None);
    }

    #[test]
    fn render_target_group_descriptor_matches_binary_thunk() {
        assert_eq!(NI_RENDER_TARGET_GROUP_RTTI.name(), "NiRenderTargetGroup");
        assert_eq!(NI_RENDER_TARGET_GROUP_RTTI.base(), Some(&NI_OBJECT_RTTI));
        assert_eq!(NI_OBJECT_RTTI.name(), "NiObject");
    }

    #[test]
    fn modifier_float_descriptor_name_and_base() {
        assert_eq!(NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI.name(), "NiPSysModifierFloatCtlr");
        let base = NI_P_SYS_MODIFIER_FLOAT_CTLR_RTTI.base().expect("base");
        assert_eq!(base.name(), "NiPSysModifierCtlr");
    }

    // -- 土台: 容量変更 --

    #[test]
    fn set_size_same_capacity_is_noop() {
        let mut array = array_with(3, 2, &["A", "B"]);
        let ptr_before = array.elements.as_ptr();
        array.set_size(3);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 3);
        assert_eq!(texts(&array), vec![Some("A"), Some("B")]);
    }

    #[test]
    fn set_size_grow_copies_and_zero_fills() {
        let mut array = array_with(2, 2, &["A", "B"]);
        array.set_size(5);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 2);
        assert_eq!(array.buffer().len(), 5);
        assert_eq!(texts(&array), vec![Some("A"), Some("B")]);
        assert_eq!(array.buffer()[2], None);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn set_size_shrink_nulls_and_decrements_count() {
        let mut array = array_with(4, 2, &["A", "B", "C"]);
        array.set_at(3, &None);
        assert_eq!(array.non_null_count(), 3);
        array.set_size(1);
        assert_eq!(array.size(), 1);
        assert_eq!(array.capacity(), 1);
        assert_eq!(array.non_null_count(), 1);
        assert_eq!(texts(&array), vec![Some("A")]);
    }

    #[test]
    fn set_size_shrink_counts_only_non_null_removed() {
        let mut array = array_with(4, 2, &["A"]);
        array.set_at(1, &None);
        array.set_at(2, &Some(copy_viewer_string("C")));
        assert_eq!(array.non_null_count(), 2);
        array.set_size(1);
        assert_eq!(array.size(), 1);
        assert_eq!(array.non_null_count(), 1);
        assert_eq!(texts(&array), vec![Some("A")]);
    }

    #[test]
    fn set_size_to_zero_drops_buffer() {
        let mut array = array_with(2, 2, &["A", "B"]);
        array.set_size(0);
        assert_eq!(array.capacity(), 0);
        assert_eq!(array.size(), 0);
        assert_eq!(array.non_null_count(), 0);
        assert!(array.buffer().is_empty());
    }

    #[test]
    fn set_size_from_zero_allocates() {
        let mut array = ViewerStringArray::with_capacity(0, 4);
        array.set_size(4);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.buffer().len(), 4);
        assert_eq!(array.size(), 0);
    }

    // -- 土台: 位置格納 --

    #[test]
    fn set_at_append_position_with_value() {
        let mut array = array_with(3, 2, &["A"]);
        array.set_at(1, &Some(copy_viewer_string("B")));
        assert_eq!(array.size(), 2);
        assert_eq!(array.non_null_count(), 2);
        assert_eq!(texts(&array), vec![Some("A"), Some("B")]);
    }

    #[test]
    fn set_at_append_position_with_null() {
        let mut array = array_with(3, 2, &["A"]);
        array.set_at(1, &None);
        assert_eq!(array.size(), 2);
        assert_eq!(array.non_null_count(), 1);
        assert_eq!(texts(&array), vec![Some("A"), None]);
    }

    #[test]
    fn set_at_replace_null_with_value_increments() {
        let mut array = array_with(3, 2, &["A"]);
        array.set_at(1, &None);
        array.set_at(1, &Some(copy_viewer_string("B")));
        assert_eq!(array.size(), 2);
        assert_eq!(array.non_null_count(), 2);
        assert_eq!(texts(&array), vec![Some("A"), Some("B")]);
    }

    #[test]
    fn set_at_replace_value_with_null_decrements() {
        let mut array = array_with(3, 2, &["A", "B"]);
        array.set_at(0, &None);
        assert_eq!(array.size(), 2);
        assert_eq!(array.non_null_count(), 1);
        assert_eq!(texts(&array), vec![None, Some("B")]);
    }

    #[test]
    fn set_at_replace_value_with_value_keeps_count() {
        let mut array = array_with(3, 2, &["A", "B"]);
        array.set_at(1, &Some(copy_viewer_string("Z")));
        assert_eq!(array.non_null_count(), 2);
        assert_eq!(texts(&array), vec![Some("A"), Some("Z")]);
    }

    #[test]
    fn set_at_replace_null_with_null_keeps_count() {
        let mut array = array_with(3, 2, &["A"]);
        array.set_at(1, &None);
        array.set_at(1, &None);
        assert_eq!(array.non_null_count(), 1);
        assert_eq!(texts(&array), vec![Some("A"), None]);
    }

    #[test]
    fn set_at_beyond_size_extends_size_to_index_plus_one() {
        let mut array = array_with(6, 2, &["A"]);
        array.set_at(3, &Some(copy_viewer_string("D")));
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 2);
    }


    #[test]
    fn append_ni_property_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_property_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiProperty")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x72,0x6f,0x70,0x65,0x72,0x74,0x79]);
        assert_eq!(appended.allocation_size(), 10 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_property_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_property_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiProperty")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_property_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_property_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiProperty")]);
    }


    #[test]
    fn append_ni_renderer_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_renderer_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiRenderer")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x52,0x65,0x6e,0x64,0x65,0x72,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 10 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_renderer_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_renderer_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiRenderer")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_renderer_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_renderer_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiRenderer")]);
    }


    #[test]
    fn append_ni_source_cube_map_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_source_cube_map_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiSourceCubeMap")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x53,0x6f,0x75,0x72,0x63,0x65,0x43,0x75,0x62,0x65,0x4d,0x61,0x70]);
        assert_eq!(appended.allocation_size(), 15 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_source_cube_map_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_source_cube_map_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiSourceCubeMap")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_source_cube_map_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_source_cube_map_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiSourceCubeMap")]);
    }


    #[test]
    fn append_ni_directional_light_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_directional_light_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiDirectionalLight")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x44,0x69,0x72,0x65,0x63,0x74,0x69,0x6f,0x6e,0x61,0x6c,0x4c,0x69,0x67,0x68,0x74]);
        assert_eq!(appended.allocation_size(), 18 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_directional_light_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_directional_light_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiDirectionalLight")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_directional_light_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_directional_light_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiDirectionalLight")]);
    }


    #[test]
    fn append_ni_screen_elements_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_screen_elements_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiScreenElements")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x53,0x63,0x72,0x65,0x65,0x6e,0x45,0x6c,0x65,0x6d,0x65,0x6e,0x74,0x73]);
        assert_eq!(appended.allocation_size(), 16 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_screen_elements_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_screen_elements_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiScreenElements")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_screen_elements_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_screen_elements_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiScreenElements")]);
    }


    #[test]
    fn append_ni_particles_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_particles_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiParticles")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x61,0x72,0x74,0x69,0x63,0x6c,0x65,0x73]);
        assert_eq!(appended.allocation_size(), 11 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_particles_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_particles_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiParticles")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_particles_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_particles_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiParticles")]);
    }


    #[test]
    fn append_ni_vert_weights_extra_data_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_vert_weights_extra_data_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiVertWeightsExtraData")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x56,0x65,0x72,0x74,0x57,0x65,0x69,0x67,0x68,0x74,0x73,0x45,0x78,0x74,0x72,0x61,0x44,0x61,0x74,0x61]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_vert_weights_extra_data_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_vert_weights_extra_data_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiVertWeightsExtraData")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_vert_weights_extra_data_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_vert_weights_extra_data_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiVertWeightsExtraData")]);
    }


    #[test]
    fn append_ni_av_object_palette_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_av_object_palette_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiAVObjectPalette")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x41,0x56,0x4f,0x62,0x6a,0x65,0x63,0x74,0x50,0x61,0x6c,0x65,0x74,0x74,0x65]);
        assert_eq!(appended.allocation_size(), 17 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_av_object_palette_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_av_object_palette_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiAVObjectPalette")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_av_object_palette_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_av_object_palette_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiAVObjectPalette")]);
    }


    #[test]
    fn append_ni_particles_viewer_string_in_material_color_controller_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_particles_viewer_string_in_material_color_controller(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiParticles")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x61,0x72,0x74,0x69,0x63,0x6c,0x65,0x73]);
        assert_eq!(appended.allocation_size(), 11 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_particles_viewer_string_in_material_color_controller_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_particles_viewer_string_in_material_color_controller(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiParticles")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_particles_viewer_string_in_material_color_controller_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_particles_viewer_string_in_material_color_controller(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiParticles")]);
    }


    #[test]
    fn append_ni_float_extra_data_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_float_extra_data_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiFloatExtraDataController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x46,0x6c,0x6f,0x61,0x74,0x45,0x78,0x74,0x72,0x61,0x44,0x61,0x74,0x61,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 26 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_float_extra_data_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_float_extra_data_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiFloatExtraDataController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_float_extra_data_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_float_extra_data_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiFloatExtraDataController")]);
    }


    #[test]
    fn append_ni_texture_transform_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_texture_transform_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiTextureTransformController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x54,0x65,0x78,0x74,0x75,0x72,0x65,0x54,0x72,0x61,0x6e,0x73,0x66,0x6f,0x72,0x6d,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 28 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_texture_transform_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_texture_transform_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiTextureTransformController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_texture_transform_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_texture_transform_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiTextureTransformController")]);
    }


    #[test]
    fn append_ni_roll_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_roll_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiRollController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x52,0x6f,0x6c,0x6c,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 16 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_roll_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_roll_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiRollController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_roll_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_roll_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiRollController")]);
    }


    #[test]
    fn append_ni_light_dimmer_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_light_dimmer_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiLightDimmerController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x4c,0x69,0x67,0x68,0x74,0x44,0x69,0x6d,0x6d,0x65,0x72,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 23 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_light_dimmer_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_light_dimmer_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiLightDimmerController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_light_dimmer_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_light_dimmer_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiLightDimmerController")]);
    }


    #[test]
    fn append_ni_light_color_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_light_color_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiLightColorController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x4c,0x69,0x67,0x68,0x74,0x43,0x6f,0x6c,0x6f,0x72,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_light_color_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_light_color_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiLightColorController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_light_color_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_light_color_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiLightColorController")]);
    }


    #[test]
    fn append_ni_color_extra_data_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_color_extra_data_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiColorExtraDataController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x43,0x6f,0x6c,0x6f,0x72,0x45,0x78,0x74,0x72,0x61,0x44,0x61,0x74,0x61,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 26 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_color_extra_data_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_color_extra_data_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiColorExtraDataController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_color_extra_data_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_color_extra_data_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiColorExtraDataController")]);
    }


    #[test]
    fn append_ni_b_spline_comp_transform_interpolator_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_transform_interpolator_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiBSplineCompTransformInterpolator")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x42,0x53,0x70,0x6c,0x69,0x6e,0x65,0x43,0x6f,0x6d,0x70,0x54,0x72,0x61,0x6e,0x73,0x66,0x6f,0x72,0x6d,0x49,0x6e,0x74,0x65,0x72,0x70,0x6f,0x6c,0x61,0x74,0x6f,0x72]);
        assert_eq!(appended.allocation_size(), 34 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_b_spline_comp_transform_interpolator_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_transform_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompTransformInterpolator")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_b_spline_comp_transform_interpolator_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_b_spline_comp_transform_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompTransformInterpolator")]);
    }


    #[test]
    fn append_ni_b_spline_comp_point3_interpolator_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_point3_interpolator_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiBSplineCompPoint3Interpolator")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x42,0x53,0x70,0x6c,0x69,0x6e,0x65,0x43,0x6f,0x6d,0x70,0x50,0x6f,0x69,0x6e,0x74,0x33,0x49,0x6e,0x74,0x65,0x72,0x70,0x6f,0x6c,0x61,0x74,0x6f,0x72]);
        assert_eq!(appended.allocation_size(), 31 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_b_spline_comp_point3_interpolator_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_point3_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompPoint3Interpolator")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_b_spline_comp_point3_interpolator_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_b_spline_comp_point3_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompPoint3Interpolator")]);
    }


    #[test]
    fn append_ni_b_spline_comp_float_interpolator_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_float_interpolator_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiBSplineCompFloatInterpolator")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x42,0x53,0x70,0x6c,0x69,0x6e,0x65,0x43,0x6f,0x6d,0x70,0x46,0x6c,0x6f,0x61,0x74,0x49,0x6e,0x74,0x65,0x72,0x70,0x6f,0x6c,0x61,0x74,0x6f,0x72]);
        assert_eq!(appended.allocation_size(), 30 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_b_spline_comp_float_interpolator_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_float_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompFloatInterpolator")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_b_spline_comp_float_interpolator_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_b_spline_comp_float_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompFloatInterpolator")]);
    }


    #[test]
    fn append_ni_b_spline_comp_color_interpolator_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_color_interpolator_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiBSplineCompColorInterpolator")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x42,0x53,0x70,0x6c,0x69,0x6e,0x65,0x43,0x6f,0x6d,0x70,0x43,0x6f,0x6c,0x6f,0x72,0x49,0x6e,0x74,0x65,0x72,0x70,0x6f,0x6c,0x61,0x74,0x6f,0x72]);
        assert_eq!(appended.allocation_size(), 30 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_b_spline_comp_color_interpolator_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_b_spline_comp_color_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompColorInterpolator")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_b_spline_comp_color_interpolator_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_b_spline_comp_color_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBSplineCompColorInterpolator")]);
    }


    #[test]
    fn append_ni_bool_timeline_interpolator_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_bool_timeline_interpolator_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiBoolTimelineInterpolator")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x42,0x6f,0x6f,0x6c,0x54,0x69,0x6d,0x65,0x6c,0x69,0x6e,0x65,0x49,0x6e,0x74,0x65,0x72,0x70,0x6f,0x6c,0x61,0x74,0x6f,0x72]);
        assert_eq!(appended.allocation_size(), 26 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_bool_timeline_interpolator_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_bool_timeline_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBoolTimelineInterpolator")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_bool_timeline_interpolator_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_bool_timeline_interpolator_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBoolTimelineInterpolator")]);
    }


    #[test]
    fn append_ni_bool_interp_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_bool_interp_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiBoolInterpController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x42,0x6f,0x6f,0x6c,0x49,0x6e,0x74,0x65,0x72,0x70,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_bool_interp_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_bool_interp_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBoolInterpController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_bool_interp_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_bool_interp_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiBoolInterpController")]);
    }


    #[test]
    fn append_ni_point3_interp_controller_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_point3_interp_controller_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPoint3InterpController")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x6f,0x69,0x6e,0x74,0x33,0x49,0x6e,0x74,0x65,0x72,0x70,0x43,0x6f,0x6e,0x74,0x72,0x6f,0x6c,0x6c,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 24 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_point3_interp_controller_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_point3_interp_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPoint3InterpController")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_point3_interp_controller_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_point3_interp_controller_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPoint3InterpController")]);
    }


    #[test]
    fn append_bhk_serializable_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_serializable_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("bhkSerializable")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x62,0x68,0x6b,0x53,0x65,0x72,0x69,0x61,0x6c,0x69,0x7a,0x61,0x62,0x6c,0x65]);
        assert_eq!(appended.allocation_size(), 15 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bhk_serializable_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_serializable_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkSerializable")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bhk_serializable_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bhk_serializable_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkSerializable")]);
    }


    #[test]
    fn append_bhk_caching_shape_phantom_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_caching_shape_phantom_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("bhkCachingShapePhantom")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x62,0x68,0x6b,0x43,0x61,0x63,0x68,0x69,0x6e,0x67,0x53,0x68,0x61,0x70,0x65,0x50,0x68,0x61,0x6e,0x74,0x6f,0x6d]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bhk_caching_shape_phantom_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_caching_shape_phantom_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkCachingShapePhantom")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bhk_caching_shape_phantom_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bhk_caching_shape_phantom_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkCachingShapePhantom")]);
    }


    #[test]
    fn append_bhk_triangle_shape_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_triangle_shape_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("bhkTriangleShape")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x62,0x68,0x6b,0x54,0x72,0x69,0x61,0x6e,0x67,0x6c,0x65,0x53,0x68,0x61,0x70,0x65]);
        assert_eq!(appended.allocation_size(), 16 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bhk_triangle_shape_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_triangle_shape_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkTriangleShape")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bhk_triangle_shape_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bhk_triangle_shape_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkTriangleShape")]);
    }


    #[test]
    fn append_bhk_extended_mesh_shape_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_extended_mesh_shape_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("bhkExtendedMeshShape")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x62,0x68,0x6b,0x45,0x78,0x74,0x65,0x6e,0x64,0x65,0x64,0x4d,0x65,0x73,0x68,0x53,0x68,0x61,0x70,0x65]);
        assert_eq!(appended.allocation_size(), 20 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bhk_extended_mesh_shape_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_extended_mesh_shape_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkExtendedMeshShape")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bhk_extended_mesh_shape_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bhk_extended_mesh_shape_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkExtendedMeshShape")]);
    }


    #[test]
    fn append_bhk_convex_vertices_shape_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_convex_vertices_shape_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("bhkConvexVerticesShape")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x62,0x68,0x6b,0x43,0x6f,0x6e,0x76,0x65,0x78,0x56,0x65,0x72,0x74,0x69,0x63,0x65,0x73,0x53,0x68,0x61,0x70,0x65]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bhk_convex_vertices_shape_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bhk_convex_vertices_shape_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkConvexVerticesShape")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bhk_convex_vertices_shape_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bhk_convex_vertices_shape_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("bhkConvexVerticesShape")]);
    }


    #[test]
    fn append_bs_multi_bound_room_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_multi_bound_room_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("BSMultiBoundRoom")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x42,0x53,0x4d,0x75,0x6c,0x74,0x69,0x42,0x6f,0x75,0x6e,0x64,0x52,0x6f,0x6f,0x6d]);
        assert_eq!(appended.allocation_size(), 16 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bs_multi_bound_room_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_multi_bound_room_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSMultiBoundRoom")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bs_multi_bound_room_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bs_multi_bound_room_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSMultiBoundRoom")]);
    }


    #[test]
    fn append_bs_blast_node_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_blast_node_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("BSBlastNode")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x42,0x53,0x42,0x6c,0x61,0x73,0x74,0x4e,0x6f,0x64,0x65]);
        assert_eq!(appended.allocation_size(), 11 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bs_blast_node_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_blast_node_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSBlastNode")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bs_blast_node_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bs_blast_node_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSBlastNode")]);
    }


    #[test]
    fn append_bs_debris_node_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_debris_node_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("BSDebrisNode")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x42,0x53,0x44,0x65,0x62,0x72,0x69,0x73,0x4e,0x6f,0x64,0x65]);
        assert_eq!(appended.allocation_size(), 12 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bs_debris_node_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_debris_node_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSDebrisNode")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bs_debris_node_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bs_debris_node_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSDebrisNode")]);
    }


    #[test]
    fn append_bs_damage_stage_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_damage_stage_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("BSDamageStage")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x42,0x53,0x44,0x61,0x6d,0x61,0x67,0x65,0x53,0x74,0x61,0x67,0x65]);
        assert_eq!(appended.allocation_size(), 13 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bs_damage_stage_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_bs_damage_stage_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSDamageStage")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_bs_damage_stage_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_bs_damage_stage_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSDamageStage")]);
    }


    #[test]
    fn append_ni_node_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_node_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiNode")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x4e,0x6f,0x64,0x65]);
        assert_eq!(appended.allocation_size(), 6 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_node_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_node_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiNode")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_node_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_node_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiNode")]);
    }


    #[test]
    fn append_ni_p_sys_mesh_update_modifier_viewer_string_content() {
        let mut stream = NiStreamLocal::new(array_with(6, 3, &["ExistingOne", "ExistingTwo"]));
        append_ni_p_sys_mesh_update_modifier_viewer_string(&mut stream, &mut |s: &mut NiStreamLocal| {
            append_viewer_string(&mut s.viewer_strings, "BaseLeadName");
        });
        let array = &stream.viewer_strings;
        assert_eq!(
            texts(array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysMeshUpdateModifier")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x4d,0x65,0x73,0x68,0x55,0x70,0x64,0x61,0x74,0x65,0x4d,0x6f,0x64,0x69,0x66,0x69,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 24 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_mesh_update_modifier_viewer_string_grow_boundary() {
        let mut stream = NiStreamLocal::new(array_with(2, 3, &["ExistingOne", "ExistingTwo"]));
        append_ni_p_sys_mesh_update_modifier_viewer_string(&mut stream, &mut |_: &mut NiStreamLocal| {});
        let array = &stream.viewer_strings;
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysMeshUpdateModifier")]);
    }

    #[test]
    fn append_ni_p_sys_mesh_update_modifier_viewer_string_no_grow_keeps_buffer() {
        let mut stream = NiStreamLocal::new(array_with(4, 3, &["ExistingOne", "ExistingTwo"]));
        let ptr_before = stream.viewer_strings.elements.as_ptr();
        append_ni_p_sys_mesh_update_modifier_viewer_string(&mut stream, &mut |_: &mut NiStreamLocal| {});
        let array = &stream.viewer_strings;
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysMeshUpdateModifier")]);
    }


    #[test]
    fn append_ni_mesh_particle_system_viewer_string_content() {
        let mut stream = NiStreamLocal::new(array_with(6, 3, &["ExistingOne", "ExistingTwo"]));
        append_ni_mesh_particle_system_viewer_string(&mut stream, &mut |s: &mut NiStreamLocal| {
            append_viewer_string(&mut s.viewer_strings, "BaseLeadName");
        });
        let array = &stream.viewer_strings;
        assert_eq!(
            texts(array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiMeshParticleSystem")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x4d,0x65,0x73,0x68,0x50,0x61,0x72,0x74,0x69,0x63,0x6c,0x65,0x53,0x79,0x73,0x74,0x65,0x6d]);
        assert_eq!(appended.allocation_size(), 20 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_mesh_particle_system_viewer_string_grow_boundary() {
        let mut stream = NiStreamLocal::new(array_with(2, 3, &["ExistingOne", "ExistingTwo"]));
        append_ni_mesh_particle_system_viewer_string(&mut stream, &mut |_: &mut NiStreamLocal| {});
        let array = &stream.viewer_strings;
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiMeshParticleSystem")]);
    }

    #[test]
    fn append_ni_mesh_particle_system_viewer_string_no_grow_keeps_buffer() {
        let mut stream = NiStreamLocal::new(array_with(4, 3, &["ExistingOne", "ExistingTwo"]));
        let ptr_before = stream.viewer_strings.elements.as_ptr();
        append_ni_mesh_particle_system_viewer_string(&mut stream, &mut |_: &mut NiStreamLocal| {});
        let array = &stream.viewer_strings;
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiMeshParticleSystem")]);
    }


    #[test]
    fn append_bs_strip_particle_system_viewer_string_content() {
        let mut stream = NiStreamLocal::new(array_with(6, 3, &["ExistingOne", "ExistingTwo"]));
        append_bs_strip_particle_system_viewer_string(&mut stream, &mut |s: &mut NiStreamLocal| {
            append_viewer_string(&mut s.viewer_strings, "BaseLeadName");
        });
        let array = &stream.viewer_strings;
        assert_eq!(
            texts(array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("BSStripParticleSystem")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x42,0x53,0x53,0x74,0x72,0x69,0x70,0x50,0x61,0x72,0x74,0x69,0x63,0x6c,0x65,0x53,0x79,0x73,0x74,0x65,0x6d]);
        assert_eq!(appended.allocation_size(), 21 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_bs_strip_particle_system_viewer_string_grow_boundary() {
        let mut stream = NiStreamLocal::new(array_with(2, 3, &["ExistingOne", "ExistingTwo"]));
        append_bs_strip_particle_system_viewer_string(&mut stream, &mut |_: &mut NiStreamLocal| {});
        let array = &stream.viewer_strings;
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSStripParticleSystem")]);
    }

    #[test]
    fn append_bs_strip_particle_system_viewer_string_no_grow_keeps_buffer() {
        let mut stream = NiStreamLocal::new(array_with(4, 3, &["ExistingOne", "ExistingTwo"]));
        let ptr_before = stream.viewer_strings.elements.as_ptr();
        append_bs_strip_particle_system_viewer_string(&mut stream, &mut |_: &mut NiStreamLocal| {});
        let array = &stream.viewer_strings;
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BSStripParticleSystem")]);
    }


    #[test]
    fn append_ni_p_sys_update_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_update_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysUpdateCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x55,0x70,0x64,0x61,0x74,0x65,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 16 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_update_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_update_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysUpdateCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_update_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_update_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysUpdateCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_reset_on_loop_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_reset_on_loop_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysResetOnLoopCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x52,0x65,0x73,0x65,0x74,0x4f,0x6e,0x4c,0x6f,0x6f,0x70,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 21 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_reset_on_loop_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_reset_on_loop_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysResetOnLoopCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_reset_on_loop_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_reset_on_loop_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysResetOnLoopCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_position_modifier_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_position_modifier_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysPositionModifier")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x50,0x6f,0x73,0x69,0x74,0x69,0x6f,0x6e,0x4d,0x6f,0x64,0x69,0x66,0x69,0x65,0x72]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_position_modifier_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_position_modifier_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysPositionModifier")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_position_modifier_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_position_modifier_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysPositionModifier")]);
    }


    #[test]
    fn append_ni_p_sys_modifier_active_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_modifier_active_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysModifierActiveCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x4d,0x6f,0x64,0x69,0x66,0x69,0x65,0x72,0x41,0x63,0x74,0x69,0x76,0x65,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 24 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_modifier_active_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_modifier_active_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysModifierActiveCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_modifier_active_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_modifier_active_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysModifierActiveCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysInitialRotSpeedVarCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x49,0x6e,0x69,0x74,0x69,0x61,0x6c,0x52,0x6f,0x74,0x53,0x70,0x65,0x65,0x64,0x56,0x61,0x72,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 28 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysInitialRotSpeedVarCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysInitialRotSpeedVarCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_initial_rot_speed_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_initial_rot_speed_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysInitialRotSpeedCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x49,0x6e,0x69,0x74,0x69,0x61,0x6c,0x52,0x6f,0x74,0x53,0x70,0x65,0x65,0x64,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 25 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_initial_rot_speed_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_initial_rot_speed_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysInitialRotSpeedCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_initial_rot_speed_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_initial_rot_speed_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysInitialRotSpeedCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_initial_rot_angle_var_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_initial_rot_angle_var_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysInitialRotAngleVarCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x49,0x6e,0x69,0x74,0x69,0x61,0x6c,0x52,0x6f,0x74,0x41,0x6e,0x67,0x6c,0x65,0x56,0x61,0x72,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 28 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_initial_rot_angle_var_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_initial_rot_angle_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysInitialRotAngleVarCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_initial_rot_angle_var_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_initial_rot_angle_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysInitialRotAngleVarCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_field_max_distance_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_field_max_distance_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysFieldMaxDistanceCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x46,0x69,0x65,0x6c,0x64,0x4d,0x61,0x78,0x44,0x69,0x73,0x74,0x61,0x6e,0x63,0x65,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 26 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_field_max_distance_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_field_max_distance_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysFieldMaxDistanceCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_field_max_distance_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_field_max_distance_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysFieldMaxDistanceCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_field_magnitude_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_field_magnitude_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysFieldMagnitudeCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x46,0x69,0x65,0x6c,0x64,0x4d,0x61,0x67,0x6e,0x69,0x74,0x75,0x64,0x65,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 24 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_field_magnitude_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_field_magnitude_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysFieldMagnitudeCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_field_magnitude_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_field_magnitude_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysFieldMagnitudeCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_field_attenuation_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_field_attenuation_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysFieldAttenuationCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x46,0x69,0x65,0x6c,0x64,0x41,0x74,0x74,0x65,0x6e,0x75,0x61,0x74,0x69,0x6f,0x6e,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 26 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_field_attenuation_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_field_attenuation_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysFieldAttenuationCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_field_attenuation_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_field_attenuation_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysFieldAttenuationCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_emitter_speed_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_speed_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysEmitterSpeedCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x45,0x6d,0x69,0x74,0x74,0x65,0x72,0x53,0x70,0x65,0x65,0x64,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_emitter_speed_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_speed_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterSpeedCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_emitter_speed_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_emitter_speed_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterSpeedCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_emitter_planar_angle_var_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_planar_angle_var_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysEmitterPlanarAngleVarCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x45,0x6d,0x69,0x74,0x74,0x65,0x72,0x50,0x6c,0x61,0x6e,0x61,0x72,0x41,0x6e,0x67,0x6c,0x65,0x56,0x61,0x72,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 31 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_emitter_planar_angle_var_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_planar_angle_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterPlanarAngleVarCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_emitter_planar_angle_var_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_emitter_planar_angle_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterPlanarAngleVarCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_emitter_planar_angle_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_planar_angle_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysEmitterPlanarAngleCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x45,0x6d,0x69,0x74,0x74,0x65,0x72,0x50,0x6c,0x61,0x6e,0x61,0x72,0x41,0x6e,0x67,0x6c,0x65,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 28 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_emitter_planar_angle_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_planar_angle_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterPlanarAngleCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_emitter_planar_angle_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_emitter_planar_angle_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterPlanarAngleCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_emitter_life_span_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_life_span_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysEmitterLifeSpanCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x45,0x6d,0x69,0x74,0x74,0x65,0x72,0x4c,0x69,0x66,0x65,0x53,0x70,0x61,0x6e,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 25 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_emitter_life_span_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_life_span_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterLifeSpanCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_emitter_life_span_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_emitter_life_span_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterLifeSpanCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_emitter_initial_radius_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_initial_radius_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysEmitterInitialRadiusCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x45,0x6d,0x69,0x74,0x74,0x65,0x72,0x49,0x6e,0x69,0x74,0x69,0x61,0x6c,0x52,0x61,0x64,0x69,0x75,0x73,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 30 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_emitter_initial_radius_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_initial_radius_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterInitialRadiusCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_emitter_initial_radius_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_emitter_initial_radius_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterInitialRadiusCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_emitter_declination_var_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_declination_var_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysEmitterDeclinationVarCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x45,0x6d,0x69,0x74,0x74,0x65,0x72,0x44,0x65,0x63,0x6c,0x69,0x6e,0x61,0x74,0x69,0x6f,0x6e,0x56,0x61,0x72,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 31 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_emitter_declination_var_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_declination_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterDeclinationVarCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_emitter_declination_var_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_emitter_declination_var_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterDeclinationVarCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_emitter_declination_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_declination_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysEmitterDeclinationCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x45,0x6d,0x69,0x74,0x74,0x65,0x72,0x44,0x65,0x63,0x6c,0x69,0x6e,0x61,0x74,0x69,0x6f,0x6e,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 28 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_emitter_declination_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_emitter_declination_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterDeclinationCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_emitter_declination_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_emitter_declination_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysEmitterDeclinationCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_air_field_spread_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_air_field_spread_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysAirFieldSpreadCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x41,0x69,0x72,0x46,0x69,0x65,0x6c,0x64,0x53,0x70,0x72,0x65,0x61,0x64,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 24 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_air_field_spread_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_air_field_spread_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysAirFieldSpreadCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_air_field_spread_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_air_field_spread_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysAirFieldSpreadCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_air_field_inherit_velocity_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_air_field_inherit_velocity_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysAirFieldInheritVelocityCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x41,0x69,0x72,0x46,0x69,0x65,0x6c,0x64,0x49,0x6e,0x68,0x65,0x72,0x69,0x74,0x56,0x65,0x6c,0x6f,0x63,0x69,0x74,0x79,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 33 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_air_field_inherit_velocity_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_air_field_inherit_velocity_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysAirFieldInheritVelocityCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_air_field_inherit_velocity_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_air_field_inherit_velocity_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysAirFieldInheritVelocityCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_air_field_air_friction_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_air_field_air_friction_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysAirFieldAirFrictionCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x41,0x69,0x72,0x46,0x69,0x65,0x6c,0x64,0x41,0x69,0x72,0x46,0x72,0x69,0x63,0x74,0x69,0x6f,0x6e,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 29 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_air_field_air_friction_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_air_field_air_friction_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysAirFieldAirFrictionCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_air_field_air_friction_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_air_field_air_friction_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysAirFieldAirFrictionCtlr")]);
    }


    #[test]
    fn append_ni_mesh_p_sys_data_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_mesh_p_sys_data_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiMeshPSysData")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x4d,0x65,0x73,0x68,0x50,0x53,0x79,0x73,0x44,0x61,0x74,0x61]);
        assert_eq!(appended.allocation_size(), 14 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_mesh_p_sys_data_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_mesh_p_sys_data_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiMeshPSysData")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_mesh_p_sys_data_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_mesh_p_sys_data_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiMeshPSysData")]);
    }


    #[test]
    fn append_ni_p_sys_modifier_bool_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_modifier_bool_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysModifierBoolCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x4d,0x6f,0x64,0x69,0x66,0x69,0x65,0x72,0x42,0x6f,0x6f,0x6c,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 22 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_modifier_bool_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_modifier_bool_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysModifierBoolCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_modifier_bool_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_modifier_bool_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysModifierBoolCtlr")]);
    }


    #[test]
    fn append_ni_p_sys_modifier_float_ctlr_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_modifier_float_ctlr_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiPSysModifierFloatCtlr")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x50,0x53,0x79,0x73,0x4d,0x6f,0x64,0x69,0x66,0x69,0x65,0x72,0x46,0x6c,0x6f,0x61,0x74,0x43,0x74,0x6c,0x72]);
        assert_eq!(appended.allocation_size(), 23 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_p_sys_modifier_float_ctlr_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_p_sys_modifier_float_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysModifierFloatCtlr")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_p_sys_modifier_float_ctlr_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_p_sys_modifier_float_ctlr_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiPSysModifierFloatCtlr")]);
    }


    #[test]
    fn append_ni_render_target_group_viewer_string_content() {
        let mut array = array_with(6, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_render_target_group_viewer_string(&mut array, &mut |strings: &mut ViewerStringArray| {
            append_viewer_string(strings, "BaseLeadName");
        });
        assert_eq!(
            texts(&array),
            vec![Some("ExistingOne"), Some("ExistingTwo"), Some("BaseLeadName"), Some("NiRenderTargetGroup")]
        );
        let appended = array.elements()[3].as_ref().expect("appended element");
        assert_eq!(appended.text().as_bytes(), &[0x4e,0x69,0x52,0x65,0x6e,0x64,0x65,0x72,0x54,0x61,0x72,0x67,0x65,0x74,0x47,0x72,0x6f,0x75,0x70]);
        assert_eq!(appended.allocation_size(), 19 + 9);
        assert_eq!(array.size(), 4);
        assert_eq!(array.non_null_count(), 4);
    }

    #[test]
    fn append_ni_render_target_group_viewer_string_grow_boundary() {
        let mut array = array_with(2, 3, &["ExistingOne", "ExistingTwo"]);
        append_ni_render_target_group_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.capacity(), 5);
        assert_eq!(array.size(), 3);
        assert_eq!(array.non_null_count(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiRenderTargetGroup")]);
        assert_eq!(array.buffer()[3], None);
        assert_eq!(array.buffer()[4], None);
    }

    #[test]
    fn append_ni_render_target_group_viewer_string_no_grow_keeps_buffer() {
        let mut array = array_with(4, 3, &["ExistingOne", "ExistingTwo"]);
        let ptr_before = array.elements.as_ptr();
        append_ni_render_target_group_viewer_string(&mut array, &mut noop_lead);
        assert_eq!(array.elements.as_ptr(), ptr_before);
        assert_eq!(array.capacity(), 4);
        assert_eq!(array.size(), 3);
        assert_eq!(texts(&array), vec![Some("ExistingOne"), Some("ExistingTwo"), Some("NiRenderTargetGroup")]);
    }


    // -- 基底チェーン (同一関数群の中の基底) --

    #[test]
    fn chain_modifier_float_then_derived_controllers() {
        let mut array = ViewerStringArray::with_capacity(8, 4);
        append_ni_p_sys_initial_rot_speed_var_ctlr_viewer_string(
            &mut array,
            &mut |strings: &mut ViewerStringArray| {
                append_ni_p_sys_modifier_float_ctlr_viewer_string(
                    strings,
                    &mut |inner: &mut ViewerStringArray| {
                        append_viewer_string(inner, "ChainRootBase");
                    },
                );
            },
        );
        assert_eq!(
            texts(&array),
            vec![
                Some("ChainRootBase"),
                Some("NiPSysModifierFloatCtlr"),
                Some("NiPSysInitialRotSpeedVarCtlr")
            ]
        );
    }

    #[test]
    fn chain_modifier_bool_then_active() {
        let mut array = ViewerStringArray::with_capacity(8, 4);
        append_ni_p_sys_modifier_active_ctlr_viewer_string(
            &mut array,
            &mut |strings: &mut ViewerStringArray| {
                append_ni_p_sys_modifier_bool_ctlr_viewer_string(
                    strings,
                    &mut |inner: &mut ViewerStringArray| {
                        append_viewer_string(inner, "ChainRootBase");
                    },
                );
            },
        );
        assert_eq!(
            texts(&array),
            vec![
                Some("ChainRootBase"),
                Some("NiPSysModifierBoolCtlr"),
                Some("NiPSysModifierActiveCtlr")
            ]
        );
    }

    #[test]
    fn chain_point3_then_light_color() {
        let mut array = ViewerStringArray::with_capacity(8, 4);
        append_ni_light_color_controller_viewer_string(
            &mut array,
            &mut |strings: &mut ViewerStringArray| {
                append_ni_point3_interp_controller_viewer_string(
                    strings,
                    &mut |inner: &mut ViewerStringArray| {
                        append_viewer_string(inner, "ChainRootBase");
                    },
                );
            },
        );
        assert_eq!(
            texts(&array),
            vec![
                Some("ChainRootBase"),
                Some("NiPoint3InterpController"),
                Some("NiLightColorController")
            ]
        );
    }

    #[test]
    fn chain_all_float_ctlr_dependents_share_order() {
        // 0x00ad27f0 を基底とする行群: 基底名が自クラス名より前に来る。
        let mut array = ViewerStringArray::with_capacity(8, 4);
        append_ni_p_sys_emitter_speed_ctlr_viewer_string(
            &mut array,
            &mut |strings: &mut ViewerStringArray| {
                append_ni_p_sys_modifier_float_ctlr_viewer_string(strings, &mut noop_lead);
            },
        );
        assert_eq!(
            texts(&array),
            vec![Some("NiPSysModifierFloatCtlr"), Some("NiPSysEmitterSpeedCtlr")]
        );
    }
}

