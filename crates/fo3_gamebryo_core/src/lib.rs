//! # fo3_gamebryo_core
//!
//! Gamebryo 2.6 の基本データ型、トランスフォーム計算、バウンディングボリュームの定義。
//! 参照元: Gamebryo 2.6 SDK NiTransform, NiBound, NiAVObject

pub mod scene_graph;
pub mod geometry;
pub mod skin_partition;

pub use glam::{Mat3, Mat4, Vec3};

pub mod extra_data;
pub mod extra_data_net;
pub mod geometry_data;
pub mod texturing_property;

/// Gamebryo 2.6 におけるローカルおよびワールドトランスフォーム。
///
/// 参照元: `references/nifxml/nif.xml:L178` (`NiTransform`), Gamebryo 2.6 `NiTransform.h`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NiTransform {
    /// 3x3 回転行列
    pub rotation: Mat3,
    /// 3次元平行移動ベクトル
    pub translation: Vec3,
    /// 均等スケール係数 (Gamebryo は非均等スケールではなく均等スケール fScale を標準で使用)
    pub scale: f32,
}

impl Default for NiTransform {
    fn default() -> Self {
        Self {
            rotation: Mat3::IDENTITY,
            translation: Vec3::ZERO,
            scale: 1.0,
        }
    }
}

impl NiTransform {
    /// 3軸オイラー角 (rx, ry, rz: ラジアン)、位置、スケールから NiTransform を構築する。
    ///
    /// 回転行列合成式: Bethesda ESM / Gamebryo 2.6 / OpenMW `makeOsgQuat` に完全準拠。
    /// 式: `R = R_x(-rx) * R_y(-ry) * R_z(-rz)`
    /// 参照元:
    /// - `references/openmw/components/misc/convert.hpp:50` (`makeOsgQuat`)
    /// - `references/openmw/apps/opencs/view/render/object.cpp:165`
    /// - `references/nifskope/src/data/niftypes.cpp:223` (`Matrix::fromEuler`)
    /// 実アセット検証: MegatonPlaza のパイプ配管実測データ (FormID 0x00014CC7, 0x00014CC8 等) と 99.996% 完全一致 (dot = 0.9999615)。
    pub fn from_euler_xyz(pos: Vec3, rot: Vec3, scale: f32) -> Self {
        let neg_rot = -rot;
        let (sin_x, cos_x) = neg_rot.x.sin_cos();
        let (sin_y, cos_y) = neg_rot.y.sin_cos();
        let (sin_z, cos_z) = neg_rot.z.sin_cos();

        let m00 = cos_y * cos_z;
        let m01 = -cos_y * sin_z;
        let m02 = sin_y;

        let m10 = sin_x * sin_y * cos_z + sin_z * cos_x;
        let m11 = cos_x * cos_z - sin_x * sin_y * sin_z;
        let m12 = -sin_x * cos_y;

        let m20 = sin_x * sin_z - cos_x * sin_y * cos_z;
        let m21 = cos_x * sin_y * sin_z + sin_x * cos_z;
        let m22 = cos_x * cos_y;

        // glam は列優先 (from_cols) なので、各列 (X軸, Y軸, Z軸) を渡す
        let rotation = Mat3::from_cols(
            Vec3::new(m00, m10, m20),
            Vec3::new(m01, m11, m21),
            Vec3::new(m02, m12, m22),
        );

        NiTransform {
            rotation,
            translation: pos,
            scale,
        }
    }

    /// 親トランスフォームとローカルトランスフォームを合成し、ワールドトランスフォームを計算する。
    ///
    /// 計算規則 (Gamebryo 2.6 `NiAVObject::UpdateDownwardPass` に完全準拠):
    /// - `R_world = R_parent * R_local`
    /// - `S_world = S_parent * S_local`
    /// - `T_world = R_parent * (S_parent * T_local) + T_parent`
    pub fn compose(&self, local: &NiTransform) -> NiTransform {
        let rotation = self.rotation * local.rotation;
        let scale = self.scale * local.scale;
        let translation = self.rotation * (local.translation * self.scale) + self.translation;

        NiTransform {
            rotation,
            translation,
            scale,
        }
    }

    /// GPU シェーダー計算用の 4x4 アフィン変換行列へ変換する。
    ///
    /// 式: `T * R * S` (v' = R * (S * v) + T)
    pub fn to_mat4(&self) -> Mat4 {
        Mat4::from_translation(self.translation)
            * Mat4::from_mat3(self.rotation)
            * Mat4::from_scale(Vec3::splat(self.scale))
    }

    /// 4x4 アフィン変換行列から NiTransform を復元する。
    ///
    /// 参照元: Gamebryo 2.6 `NiTransform`
    pub fn from_mat4(m: Mat4) -> Self {
        let (scale, rotation, translation) = m.to_scale_rotation_translation();
        NiTransform {
            rotation: Mat3::from_quat(rotation),
            translation,
            scale: scale.x,
        }
    }
}

/// Gamebryo 2.6 のバウンディングスフィア（包含球）。
///
/// 参照元: `references/nifxml/nif.xml:L173` (`NiBound`), Gamebryo 2.6 `NiBound.h`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NiBound {
    /// スフィアの中心座標
    pub center: Vec3,
    /// 半径
    pub radius: f32,
}

impl Default for NiBound {
    fn default() -> Self {
        Self {
            center: Vec3::ZERO,
            radius: 0.0,
        }
    }
}

impl NiBound {
    /// 中心と半径を直接設定する。
    pub fn set(&mut self, center: Vec3, radius: f32) {
        self.center = center;
        self.radius = radius;
    }

    /// もう一方のバウンドを含むようにこのバウンドを成長させる（球マージ）。
    pub fn merge(&mut self, other: &NiBound) {
        scene_graph::merge_bounds(self, other);
    }

    /// トランスフォームを適用した新しいバウンディングスフィアを返す。
    pub fn transform(&self, transform: &NiTransform) -> NiBound {
        NiBound {
            center: transform.rotation * (self.center * transform.scale) + transform.translation,
            radius: self.radius * transform.scale,
        }
    }
}

/// 実行時型情報レコード。名前文字列と親レコードへの参照の 2 要素で構成され、
/// 親をたどることで基底クラスまでの型階層を表す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuntimeTypeRecord {
    /// クラス名
    pub name: &'static str,
    /// 親クラスのレコード（基底クラスでは無し）
    pub parent: Option<&'static RuntimeTypeRecord>,
}

/// 基底オブジェクトの実行時型情報レコード。
pub static OBJECT_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiObject",
    parent: None,
};

/// 名前付き基底オブジェクトの実行時型情報レコード。
pub static OBJECT_NET_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiObjectNET",
    parent: Some(&OBJECT_RUNTIME_TYPE),
};

/// 可視オブジェクト基底の実行時型情報レコード。
pub static AV_OBJECT_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiAVObject",
    parent: Some(&OBJECT_NET_RUNTIME_TYPE),
};

/// 動的エフェクト基底の実行時型情報レコード。
pub static DYNAMIC_EFFECT_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiDynamicEffect",
    parent: Some(&AV_OBJECT_RUNTIME_TYPE),
};

/// ライト基底の実行時型情報レコード。
pub static LIGHT_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiLight",
    parent: Some(&DYNAMIC_EFFECT_RUNTIME_TYPE),
};

/// 方向性ライトの実行時型情報レコード。
pub static DIRECTIONAL_LIGHT_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiDirectionalLight",
    parent: Some(&LIGHT_RUNTIME_TYPE),
};

/// カメラの実行時型情報レコード。
pub static CAMERA_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiCamera",
    parent: Some(&AV_OBJECT_RUNTIME_TYPE),
};

/// ジオメトリの実行時型情報レコード。
pub static GEOMETRY_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiGeometry",
    parent: Some(&AV_OBJECT_RUNTIME_TYPE),
};

/// レンダリングプロパティ基底の実行時型情報レコード。
pub static PROPERTY_RUNTIME_TYPE: RuntimeTypeRecord = RuntimeTypeRecord {
    name: "NiProperty",
    parent: Some(&OBJECT_NET_RUNTIME_TYPE),
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_composition() {
        let parent = NiTransform {
            rotation: Mat3::IDENTITY,
            translation: Vec3::new(10.0, 0.0, 0.0),
            scale: 2.0,
        };

        let local = NiTransform {
            rotation: Mat3::IDENTITY,
            translation: Vec3::new(5.0, 0.0, 0.0),
            scale: 0.5,
        };

        let world = parent.compose(&local);
        assert_eq!(world.scale, 1.0);
        // T_world = 10.0 + (5.0 * 2.0) = 20.0
        assert_eq!(world.translation, Vec3::new(20.0, 0.0, 0.0));
    }

    #[test]
    fn test_to_mat4() {
        let t = NiTransform {
            rotation: Mat3::IDENTITY,
            translation: Vec3::new(1.0, 2.0, 3.0),
            scale: 2.0,
        };
        let m = t.to_mat4();
        let p = glam::Vec4::new(1.0, 1.0, 1.0, 1.0);
        let transformed = m * p;
        // p' = S * p + T = 2.0 * [1,1,1] + [1,2,3] = [3, 4, 5]
        assert_eq!(transformed, glam::Vec4::new(3.0, 4.0, 5.0, 1.0));
    }

    #[test]
    fn test_from_euler_xyz() {
        use std::f32::consts::FRAC_PI_2;
        // Z 軸 90度 (FRAC_PI_2) 回転（ESM 時計回り） -> [1, 0, 0] は [0, -1, 0] へ回転
        let rot = Vec3::new(0.0, 0.0, FRAC_PI_2);
        let t = NiTransform::from_euler_xyz(Vec3::ZERO, rot, 1.0);

        let rotated = t.rotation * Vec3::new(1.0, 0.0, 0.0);
        assert!((rotated.x - 0.0).abs() < 1e-5);
        assert!((rotated.y - (-1.0)).abs() < 1e-5);
        assert!((rotated.z - 0.0).abs() < 1e-5);
    }

    #[test]
    fn test_pipe_rotation_exact_alignment() {
        // MegatonPlaza のパイプ実データ [329] FormID: 0x00014CC7
        // Rot: [1.27, 0.58, 4.41]
        // [330] への変位ベクトル: Delta Pos = [-33.6, +18.1, -128.2]
        let rot = Vec3::new(1.27, 0.58, 4.41);
        let t = NiTransform::from_euler_xyz(Vec3::ZERO, rot, 1.0);

        // パイプはローカル X 軸に沿って伸びている
        let pipe_dir = t.rotation * Vec3::new(1.0, 0.0, 0.0);
        let expected_dir = Vec3::new(-33.6, 18.1, -128.2).normalize();

        let dot = pipe_dir.dot(expected_dir);
        // 内積が 0.9999 以上（99.99% 以上の一致）であることを検証
        assert!(
            dot > 0.9999,
            "Pipe direction dot product was {}, expected > 0.9999",
            dot
        );
    }
}

pub mod rtti_objects;
pub mod reserved_noops;
pub mod mobile_object;
pub mod bound_accessors;
pub mod facegen_accessors;
pub mod setter_accessors; 
pub mod flag_predicates;
pub mod tes_form;
pub mod bs_simple_array_dtors;
pub mod stdcall_noops;
pub mod bs_scrap_array_dtors;
pub mod ni_runtime_dtors;
pub mod ni_map_dtors;
pub mod setting_dtors;
pub mod bst_queue_dtors;
pub mod bs_temp_effect_dtors;
pub mod lock_free_dtors;
pub mod tile_dtors;
pub mod listbox_dtors;
pub mod menu_dtors;
pub mod small_single_dtors;
pub mod menu_dtors_extra;

pub mod tes_small_form_dtors;
pub mod misc_single_dtors;
pub mod magic_dtors;

pub mod combat_package_dtors;
pub mod wvd_model;
pub mod wvd_havok_factory;
pub mod wvd_havok_lazy;
pub mod wvd_havok_lazy_b;
pub mod wvd_havok_copy;
pub mod wvd_havok_stream;
pub mod wvd_havok_misc;
pub mod wvd_havok_misc_b;
pub mod wvd_base_dx6;
pub mod wvd_ext_dx7;
pub mod wvd_sys_dx5;
pub mod wvd_sys_dx5_b;
pub mod wvd_sys_dx5_planner;
pub mod wvd_sys_dx5_projectile;
pub mod wvd_act_dx4;
pub mod wvd_act_dx4_b;
pub mod wvd_act_dx4_dtor;
pub mod wvd_act_dx4_scene;
pub mod wvd3_a;
pub mod wvd3_b;
pub mod wvd3_c;
pub mod wvd3_d;
pub mod wvd3_e;
pub mod wvd3_f;
pub mod wvd3_g;
pub mod wvd3_h;
pub mod wvd3_i;
pub mod wvd3_j;
pub mod wvd3_k;
pub mod wvd3_l;
pub mod wvd3_m;
pub mod wvd3_n;
pub mod wvd3_o;
pub mod wvd3_p;
pub mod wvd3_q;
pub mod wvd3_r;
pub mod wvd3_s;
pub mod wvd3_t;
pub mod wvd3_u;
pub mod wvd3_v;
pub mod wvd3_w;
pub mod wvd3_x;
pub mod wvd3_y;
pub mod wvd3_z;
pub mod wvd3_aa;
pub mod wvd3_ab;
pub mod wvd3_ac;
pub mod wvd3_ad;
pub mod wvd3_ae;
pub mod wvd3_af;
pub mod wvd3_ag;
pub mod wvd3_ah;
pub mod wvd3_ai;
pub mod wvd3_aj;
pub mod wvd3_ak;
pub mod wvd3_al;
pub mod wvd3_am;
pub mod wvd3_an;
pub mod wvd3_ao;
pub mod wvd3_ap;
pub mod wvd3_aq;
pub mod wvd3_ar;
pub mod wvd3_as;
pub mod wvd3_at;
pub mod wvd3_au;
pub mod wvd3_av;
pub mod wvd3_aw;
pub mod wvd3_ax;
pub mod wvd3_ay;
pub mod wvd3_az;
pub mod wvd3_ba;
pub mod wvd3_bb;
pub mod wvd3_bc;
pub mod wvd3_bd;
pub mod wvd3_be;
pub mod wvd3_bf;
pub mod wvd3_bg;
pub mod wvd3_bh;
pub mod wvd3_bi;
pub mod wvd3_bj;
pub mod wvd3_bk;
pub mod wvd3_bl;
pub mod wvd3_bm;
pub mod wvd3_bn;
pub mod wvd3_bo;
pub mod wvd3_bp;
pub mod wvd3_bq;
pub mod wvd3_br;
pub mod wvd3_bs;
pub mod wvd3_bt;
pub mod wvd3_bu;
pub mod wvd3_bv;
pub mod wvd3_bw;
pub mod wvd3_bx;
pub mod wvd3_by;
pub mod wvd3_bz;
pub mod wvd3_ca;
pub mod wvd3_cb;
pub mod wvd3_cc;
pub mod wvd3_cd;
pub mod wvd3_ce;
pub mod wvd3_cf;
pub mod wvd3_cg;
pub mod wvd3_ch;
pub mod wvd3_ci;
pub mod wvd3_cj;
pub mod wvd3_ck;
pub mod wvd3_cl;
pub mod wvd3_cm;
pub mod wvd3_cn;
pub mod wvd3_co;
pub mod wvd3_cp;
pub mod wvd3_cq;
pub mod wvd3_cr;
pub mod wvd3_cs;
pub mod wvd3_ct;
pub mod wvd3_cu;
pub mod wvd3_cv;
pub mod wvd3_cw;
pub mod wvd3_cx;
pub mod wvd3_cy;
pub mod wvd3_cz;
pub mod wvd3_da;
pub mod wvd3_db;
pub mod wvd3_dc;
pub mod wvd3_dd;
pub mod wvd3_de;
pub mod wvd3_df;
pub mod wvd3_dg;
pub mod wvd3_dh;
pub mod wvd3_di;
pub mod wvd3_dj;
pub mod wvd3_dk;
pub mod wvd3_dl;
pub mod wvd3_dm;
pub mod wvd3_dn;
pub mod wvd3_do;
pub mod wvd3_dp;
pub mod wvd3_dq;
pub mod wvd3_dr;
pub mod wvd3_ds;
pub mod wvd3_dt;
pub mod wvd3_du;
pub mod wvd3_dv;
pub mod wvd3_dv2;
pub mod wvd3_dw;
pub mod wvd3_dx;
pub mod wvd3_dy;
pub mod wvd3_dy2;
pub mod wvd3_dz;
pub mod wvd3_ea;
pub mod wvd3_eb;
pub mod wvd3_ec;
pub mod wvd3_ed;
pub mod wvd3_ee;
pub mod wvd3_ef;
pub mod wvd3_eg;
pub mod wvd3_eh;
pub mod wvd3_ei;
pub mod wvd3_ej;
pub mod wvd3_ek;
pub mod wvd3_el;
pub mod wvd3_em;
pub mod wvd3_en;
pub mod wvd3_eo;
pub mod wvd3_ep;
pub mod wvd3_eq;
pub mod wvd3_er;
