//! # NIF 物理非依存コリジョン抽出モジュール
//!
//! NIF ファイル内の Havok コリジョンブロック群 (`bhkCollisionObject`, `bhkRigidBody`,
//! `bhkMoppBvTreeShape`, `bhkPackedNiTriStripsShape`, `bhkBoxShape`, `bhkSphereShape`,
//! `bhkCapsuleShape`, `bhkConvexVerticesShape`, `bhkConvexTransformShape`, `bhkConvexListShape`)
//! から、描画システムや特定の物理エンジン（Havok / Rapier）に依存しない純粋な
//! コリジョン幾何形状および力学パラメータを抽出・構築します。
//!
//! 参照元:
//! - `references/nifskope/src/gl/gltools.cpp:L327-366` (`hkScale660`, `bhkBodyTrans`)
//! - `references/nifskope/src/gl/glnode.cpp:L742-897` (`drawHvkShape`)
//! - `references/nifskope/src/data/niftypes.h:L1018` (`Matrix4::operator*`)
//! - `references/nifxml/nif.xml:L2765-3420, L444, L719`

use crate::blocks::{Fallout3HavokMaterial, Fallout3Layer};
use crate::{NifBlock, NifFile};

/// Havok 物理単位 (メートル) から Gamebryo ゲーム単位 (GU) への変換スケール係数。
///
/// 参照元: `references/nifskope/src/gl/gltools.cpp:L327` (`hkScale660 = 1.0 / 1.42875 * 10.0 ≈ 6.999125`)
pub const HAVOK_SCALE: f32 = 1.0 / 0.142875;

/// 物理エンジン非依存コリジョン形状。
#[derive(Clone, Debug, PartialEq)]
pub enum CollisionShape {
    /// 三角形メッシュ (`bhkPackedNiTriStripsShape` / `hkPackedNiTriStripsData`)
    TriMesh {
        /// 頂点座標リスト (Gamebryo ゲーム単位)
        vertices: Vec<[f32; 3]>,
        /// 三角形インデックスリスト (頂点番号の3つ組)
        indices: Vec<[u32; 3]>,
        /// 材質
        material: Fallout3HavokMaterial,
    },
    /// 直方体 (`bhkBoxShape`)
    Box {
        /// 半分の幅・高さ・奥行き (Half Extents, Gamebryo ゲーム単位)
        half_extents: [f32; 3],
        /// ローカル中心座標 (Gamebryo ゲーム単位)
        center: [f32; 3],
        /// 材質
        material: Fallout3HavokMaterial,
    },
    /// 球体 (`bhkSphereShape`)
    Sphere {
        /// 中心座標 (Gamebryo ゲーム単位)
        center: [f32; 3],
        /// 半径 (Gamebryo ゲーム単位)
        radius: f32,
        /// 材質
        material: Fallout3HavokMaterial,
    },
    /// カプセル (`bhkCapsuleShape`)
    Capsule {
        /// 第1の端点 (Gamebryo ゲーム単位)
        p1: [f32; 3],
        /// 第2の端点 (Gamebryo ゲーム単位)
        p2: [f32; 3],
        /// カプセル半径 (Gamebryo ゲーム単位)
        radius: f32,
        /// 材質
        material: Fallout3HavokMaterial,
    },
    /// 凸包ポリゴン (`bhkConvexVerticesShape`)
    ConvexHull {
        /// 凸頂点リスト (Gamebryo ゲーム単位)
        vertices: Vec<[f32; 3]>,
        /// 材質
        material: Fallout3HavokMaterial,
    },
    /// 複合形状 (`bhkListShape`, `bhkConvexListShape`, 局所変換適用済み形状など)
    Compound(Vec<CollisionShape>),
}

impl CollisionShape {
    /// この形状に含まれる総ポリゴン（三角形）数概算を取得する。
    pub fn triangle_count(&self) -> usize {
        match self {
            Self::TriMesh { indices, .. } => indices.len(),
            Self::Box { .. } => 12,
            Self::Sphere { .. } => 0,
            Self::Capsule { .. } => 0,
            Self::ConvexHull { vertices, .. } => vertices.len().saturating_sub(2),
            Self::Compound(children) => children.iter().map(|c| c.triangle_count()).sum(),
        }
    }

    /// 配置スケール (`REFR.XSCL` / `TESObjectREFR` ワールド変換スケール) を全形状寸法・中心へ適用した複製を返す。
    ///
    /// 参照元: Fallout 3 `TESObjectREFR` (`XSCL`) — 非等倍以外の統一スケールは
    /// ローカル頂点・半径・半寸法・オフセットへ一様に掛かる。
    pub fn scaled(&self, scale: f32) -> Self {
        let s = scale.abs();
        if (s - 1.0).abs() <= 1e-4 {
            return self.clone();
        }
        match self {
            Self::TriMesh {
                vertices,
                indices,
                material,
            } => Self::TriMesh {
                vertices: vertices
                    .iter()
                    .map(|v| [v[0] * s, v[1] * s, v[2] * s])
                    .collect(),
                indices: indices.clone(),
                material: *material,
            },
            Self::Box {
                half_extents,
                center,
                material,
            } => Self::Box {
                half_extents: [
                    half_extents[0] * s,
                    half_extents[1] * s,
                    half_extents[2] * s,
                ],
                center: [center[0] * s, center[1] * s, center[2] * s],
                material: *material,
            },
            Self::Sphere {
                center,
                radius,
                material,
            } => Self::Sphere {
                center: [center[0] * s, center[1] * s, center[2] * s],
                radius: radius * s,
                material: *material,
            },
            Self::Capsule {
                p1,
                p2,
                radius,
                material,
            } => Self::Capsule {
                p1: [p1[0] * s, p1[1] * s, p1[2] * s],
                p2: [p2[0] * s, p2[1] * s, p2[2] * s],
                radius: radius * s,
                material: *material,
            },
            Self::ConvexHull { vertices, material } => Self::ConvexHull {
                vertices: vertices
                    .iter()
                    .map(|v| [v[0] * s, v[1] * s, v[2] * s])
                    .collect(),
                material: *material,
            },
            Self::Compound(children) => {
                Self::Compound(children.iter().map(|c| c.scaled(s)).collect())
            }
        }
    }
}

/// 剛体物理パラメータおよび形状データ。
#[derive(Clone, Debug, PartialEq)]
pub struct RigidBodyData {
    /// コリジョン形状
    pub shape: CollisionShape,
    /// 質量 (kg)。0.0 は不動の静的オブジェクト (Static)
    pub mass: f32,
    /// 摩擦係数 (デフォルト 0.5)
    pub friction: f32,
    /// 反発係数 (デフォルト 0.4)
    pub restitution: f32,
    /// 線形減衰率
    pub linear_damping: f32,
    /// 角減衰率
    pub angular_damping: f32,
    /// コリジョン接触レイヤー
    pub layer: Fallout3Layer,
    /// 平行移動オフセット (Gamebryo ゲーム単位)
    pub translation: [f32; 3],
    /// 回転クォータニオン (X, Y, Z, W)
    pub rotation: [f32; 4],
}

/// 単一の NIF ファイルから抽出された全剛体・コリジョンデータ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NifCollisionData {
    /// 剛体リスト
    pub bodies: Vec<RigidBodyData>,
}

impl NifCollisionData {
    /// コリジョンが一切存在しないか判定する。
    pub fn is_empty(&self) -> bool {
        self.bodies.is_empty()
    }

    /// 配置スケール (`REFR.XSCL` / `TESObjectREFR` ワールド変換スケール) を
    /// 全剛体の形状とローカル平行移動へ適用した複製を返す。
    pub fn scaled(&self, scale: f32) -> Self {
        let s = scale.abs();
        if (s - 1.0).abs() <= 1e-4 {
            return self.clone();
        }
        let bodies = self
            .bodies
            .iter()
            .map(|rb| RigidBodyData {
                shape: rb.shape.scaled(s),
                translation: [
                    rb.translation[0] * s,
                    rb.translation[1] * s,
                    rb.translation[2] * s,
                ],
                ..rb.clone()
            })
            .collect();
        Self { bodies }
    }
}

/// ルート `BSFadeNode` (block 0) のローカル変換を恒等扱い (`TESObjectREFR::Load3D` 準拠) とし、
/// 各 `NiNode` / `BSFadeNode` の累積変換を `block_index -> NiTransform` として収集する。
fn collect_collision_node_transforms(
    block_idx: i32,
    parent: &fo3_gamebryo_core::NiTransform,
    nif: &NifFile,
    out: &mut std::collections::HashMap<usize, fo3_gamebryo_core::NiTransform>,
) {
    if block_idx < 0 || block_idx as usize >= nif.blocks.len() {
        return;
    }
    let idx = block_idx as usize;
    let av_to_transform = |av: &crate::blocks::node::NiAVObject| fo3_gamebryo_core::NiTransform {
        rotation: glam::Mat3::from_cols_array_2d(&av.rotation.m).transpose(),
        translation: glam::Vec3::new(av.translation.x, av.translation.y, av.translation.z),
        scale: av.scale,
    };
    match &nif.blocks[idx] {
        NifBlock::BSFadeNode(fade) => {
            let world = if idx == 0 {
                parent.clone()
            } else {
                parent.compose(&av_to_transform(&fade.node.av))
            };
            out.insert(idx, world.clone());
            for &child in &fade.node.children {
                collect_collision_node_transforms(child, &world, nif, out);
            }
        }
        NifBlock::NiNode(node) => {
            let world = parent.compose(&av_to_transform(&node.av));
            out.insert(idx, world.clone());
            for &child in &node.children {
                collect_collision_node_transforms(child, &world, nif, out);
            }
        }
        _ => {}
    }
}

/// 親ノード変換を剛体データ (`translation` / `rotation` / `shape` スケール) へ合成する。
fn apply_node_transform_to_body(
    body: &mut RigidBodyData,
    node_xform: &fo3_gamebryo_core::NiTransform,
) {
    let s = node_xform.scale.abs();
    if (s - 1.0).abs() > 1e-4 {
        body.shape = body.shape.scaled(s);
    }
    let local_t = glam::Vec3::from_array(body.translation) * s;
    let world_t = node_xform.translation + node_xform.rotation * local_t;
    body.translation = world_t.to_array();

    let node_q = glam::Quat::from_mat3(&node_xform.rotation).normalize();
    let local_q = glam::Quat::from_array(body.rotation);
    let q = if local_q.length_squared() > 1e-6 {
        (node_q * local_q.normalize()).normalize()
    } else {
        node_q
    };
    body.rotation = q.to_array();
}

/// NIF ファイルから物理コリジョンデータを抽出する。
///
/// 原典 `TESObjectREFR::Load3D` / `bhkCollisionObject::target` に準拠し、
/// ルート `BSFadeNode` (block 0) を除いた祖先 `NiNode` 変換を各剛体へ合成する
/// (例: `VRmWallScreen01.NIF` の `baseVRmWallScreen01` `rot_x=-PI` が欠落すると
/// コリジョンだけが床下へ反転し壁を抜けて奈落へ落下する)。
///
/// 参照元: `references/nifskope/src/gl/glnode.cpp:L742-897`
pub fn extract_collision_data(nif: &NifFile) -> NifCollisionData {
    let mut node_transforms = std::collections::HashMap::new();
    if !nif.blocks.is_empty() {
        collect_collision_node_transforms(
            0,
            &fo3_gamebryo_core::NiTransform::default(),
            nif,
            &mut node_transforms,
        );
    }

    let mut bodies = Vec::new();
    let mut push_body = |target_idx: i32, body_idx: i32| {
        if body_idx < 0 || (body_idx as usize) >= nif.blocks.len() {
            return;
        }
        if let Some(mut body_data) = extract_rigid_body(body_idx as usize, nif) {
            if target_idx >= 0 {
                if let Some(xform) = node_transforms.get(&(target_idx as usize)) {
                    apply_node_transform_to_body(&mut body_data, xform);
                }
            }
            bodies.push(body_data);
        }
    };

    for block in &nif.blocks {
        match block {
            NifBlock::BhkCollisionObject(co) | NifBlock::BhkSPCollisionObject(co) => {
                push_body(co.target, co.body);
            }
            NifBlock::BhkBlendCollisionObject(bco) => {
                push_body(bco.col.target, bco.col.body);
            }
            _ => {}
        }
    }

    NifCollisionData { bodies }
}

/// 剛体ブロックまたはファントムから物理剛体データを抽出する。
fn extract_rigid_body(body_idx: usize, nif: &NifFile) -> Option<RigidBodyData> {
    let block = &nif.blocks[body_idx];

    match block {
        NifBlock::BhkRigidBody(rb) => {
            let shape_idx = rb.world_obj.shape;
            if shape_idx < 0 || (shape_idx as usize) >= nif.blocks.len() {
                return None;
            }
            let shape = extract_shape(shape_idx as usize, nif)?;
            Some(RigidBodyData {
                translation: [0.0; 3],
                rotation: [0.0, 0.0, 0.0, 1.0],
                shape,
                layer: Fallout3Layer::from(rb.world_obj.havok_filter_layer),
                mass: rb.mass,
                linear_damping: rb.linear_damping,
                angular_damping: rb.angular_damping,
                friction: rb.friction,
                restitution: rb.restitution,
            })
        }
        NifBlock::BhkRigidBodyT(rbt) => {
            let shape_idx = rbt.world_obj.shape;
            if shape_idx < 0 || (shape_idx as usize) >= nif.blocks.len() {
                return None;
            }
            let shape = extract_shape(shape_idx as usize, nif)?;
            let t = [
                rbt.translation[0] * HAVOK_SCALE,
                rbt.translation[1] * HAVOK_SCALE,
                rbt.translation[2] * HAVOK_SCALE,
            ];
            Some(RigidBodyData {
                translation: t,
                rotation: rbt.rotation,
                shape,
                layer: Fallout3Layer::from(rbt.world_obj.havok_filter_layer),
                mass: rbt.mass,
                linear_damping: rbt.linear_damping,
                angular_damping: rbt.angular_damping,
                friction: rbt.friction,
                restitution: rbt.restitution,
            })
        }
        NifBlock::BhkSimpleShapePhantom(p) => {
            let shape_idx = p.common.shape;
            if shape_idx < 0 || (shape_idx as usize) >= nif.blocks.len() {
                return None;
            }
            let inner_shape = extract_shape(shape_idx as usize, nif)?;
            let shape = apply_transform_to_shape(inner_shape, &p.transform);
            Some(RigidBodyData {
                translation: [0.0; 3],
                rotation: [0.0, 0.0, 0.0, 1.0],
                shape,
                layer: Fallout3Layer::from(p.common.havok_filter_layer),
                mass: 0.0,
                linear_damping: 0.0,
                angular_damping: 0.0,
                friction: 0.0,
                restitution: 0.0,
            })
        }
        _ => None,
    }
}

/// 形状ブロックからコリジョン形状を再帰的に抽出する。
fn extract_shape(shape_idx: usize, nif: &NifFile) -> Option<CollisionShape> {
    let block = &nif.blocks[shape_idx];

    match block {
        NifBlock::BhkMoppBvTreeShape(mopp) => {
            if mopp.shape >= 0 && (mopp.shape as usize) < nif.blocks.len() {
                extract_shape(mopp.shape as usize, nif)
            } else {
                None
            }
        }
        NifBlock::BhkPackedNiTriStripsShape(packed) => {
            if packed.data >= 0 && (packed.data as usize) < nif.blocks.len() {
                if let NifBlock::HkPackedNiTriStripsData(ref data) =
                    nif.blocks[packed.data as usize]
                {
                    // hkPackedNiTriStripsData の頂点は Havok 物理単位 (メートル) で格納されているため、
                    // HAVOK_SCALE (1.0 / 0.142875 ≈ 6.999125) を乗算して Gamebryo ゲーム単位に変換する。
                    // 参照元: references/nifskope/src/gl/gltools.cpp:L327 (hkScale660), references/nifskope/src/gl/glnode.cpp:L883
                    let vertices: Vec<[f32; 3]> = data
                        .vertices
                        .iter()
                        .map(|v| [v[0] * HAVOK_SCALE, v[1] * HAVOK_SCALE, v[2] * HAVOK_SCALE])
                        .collect();
                    let indices: Vec<[u32; 3]> = data
                        .triangles
                        .iter()
                        .map(|t| {
                            [
                                t.triangle[0] as u32,
                                t.triangle[1] as u32,
                                t.triangle[2] as u32,
                            ]
                        })
                        .collect();

                    let material = data
                        .sub_shapes
                        .first()
                        .map(|s| Fallout3HavokMaterial::from(s.material))
                        .unwrap_or(Fallout3HavokMaterial::Stone);

                    Some(CollisionShape::TriMesh {
                        vertices,
                        indices,
                        material,
                    })
                } else {
                    None
                }
            } else {
                None
            }
        }
        NifBlock::BhkBoxShape(box_shape) => {
            // 直方体: ハーフエクステントに HAVOK_SCALE を乗算
            let half_extents = [
                box_shape.dimensions.x * HAVOK_SCALE,
                box_shape.dimensions.y * HAVOK_SCALE,
                box_shape.dimensions.z * HAVOK_SCALE,
            ];
            Some(CollisionShape::Box {
                half_extents,
                center: [0.0, 0.0, 0.0],
                material: Fallout3HavokMaterial::from(box_shape.material),
            })
        }
        NifBlock::BhkSphereShape(sphere) => Some(CollisionShape::Sphere {
            center: [0.0, 0.0, 0.0],
            radius: sphere.radius * HAVOK_SCALE,
            material: Fallout3HavokMaterial::from(sphere.material),
        }),
        NifBlock::BhkCapsuleShape(capsule) => {
            let p1 = [
                capsule.first_point.x * HAVOK_SCALE,
                capsule.first_point.y * HAVOK_SCALE,
                capsule.first_point.z * HAVOK_SCALE,
            ];
            let p2 = [
                capsule.second_point.x * HAVOK_SCALE,
                capsule.second_point.y * HAVOK_SCALE,
                capsule.second_point.z * HAVOK_SCALE,
            ];
            let radius = capsule.radius1 * HAVOK_SCALE;

            Some(CollisionShape::Capsule {
                p1,
                p2,
                radius,
                material: Fallout3HavokMaterial::from(capsule.material),
            })
        }
        NifBlock::BhkConvexVerticesShape(convex) => {
            let vertices: Vec<[f32; 3]> = convex
                .vertices
                .iter()
                .map(|v| [v[0] * HAVOK_SCALE, v[1] * HAVOK_SCALE, v[2] * HAVOK_SCALE])
                .collect();

            Some(CollisionShape::ConvexHull {
                vertices,
                material: Fallout3HavokMaterial::from(convex.material),
            })
        }
        NifBlock::BhkConvexTransformShape(ct) => {
            if ct.shape >= 0 && (ct.shape as usize) < nif.blocks.len() {
                let inner = extract_shape(ct.shape as usize, nif)?;
                // 4x4 行列を内包形状に適用
                Some(apply_transform_to_shape(inner, &ct.transform))
            } else {
                None
            }
        }
        NifBlock::BhkTransformShape(ts) => {
            if ts.shape >= 0 && (ts.shape as usize) < nif.blocks.len() {
                let inner = extract_shape(ts.shape as usize, nif)?;
                Some(apply_transform_to_shape(inner, &ts.transform))
            } else {
                None
            }
        }
        NifBlock::BhkNiTriStripsShape(ss) => {
            let mut all_verts = Vec::new();
            let mut all_tris = Vec::new();
            for &data_idx in &ss.strips_data {
                if data_idx >= 0 && (data_idx as usize) < nif.blocks.len() {
                    if let NifBlock::NiTriStripsData(ref strips_data) =
                        nif.blocks[data_idx as usize]
                    {
                        let base_v = all_verts.len() as u32;
                        for v in &strips_data.common.vertices {
                            // NiTriStripsData はレンダリングジオメトリと共有される
                            // Gamebryo ネイティブデータであり、頂点は既にゲーム単位。
                            // Havok ネイティブデータ (hkPackedNiTriStripsData) と違い
                            // HAVOK_SCALE は適用しない。実測証拠 (2026-12-04):
                            // MegatonRampTurn90Reg.NIF のストリップ実寸 424.9 に対し
                            // 旧実装は 2973.7 (= x6.999) を抽出し、メガトン全域に
                            // 斜めに伸びるゴーストコリジョンを生成していた。
                            all_verts.push([v.x, v.y, v.z]);
                        }
                        for strip in &strips_data.strips {
                            for j in 0..strip.len().saturating_sub(2) {
                                let i0 = strip[j];
                                let i1 = strip[j + 1];
                                let i2 = strip[j + 2];
                                if i0 != i1 && i1 != i2 && i0 != i2 {
                                    if j % 2 == 0 {
                                        all_tris.push([
                                            base_v + i0 as u32,
                                            base_v + i1 as u32,
                                            base_v + i2 as u32,
                                        ]);
                                    } else {
                                        all_tris.push([
                                            base_v + i1 as u32,
                                            base_v + i0 as u32,
                                            base_v + i2 as u32,
                                        ]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if all_verts.is_empty() {
                None
            } else {
                Some(CollisionShape::TriMesh {
                    vertices: all_verts,
                    indices: all_tris,
                    material: ss.material,
                })
            }
        }
        NifBlock::BhkListShape(list) => {
            let mut children = Vec::new();
            for &sub_idx in &list.sub_shapes {
                if sub_idx >= 0 && (sub_idx as usize) < nif.blocks.len() {
                    if let Some(child) = extract_shape(sub_idx as usize, nif) {
                        children.push(child);
                    }
                }
            }
            Some(CollisionShape::Compound(children))
        }
        NifBlock::BhkConvexListShape(list) => {
            let mut children = Vec::new();
            for &sub_idx in &list.sub_shapes {
                if sub_idx >= 0 && (sub_idx as usize) < nif.blocks.len() {
                    if let Some(child) = extract_shape(sub_idx as usize, nif) {
                        children.push(child);
                    }
                }
            }
            Some(CollisionShape::Compound(children))
        }
        _ => None,
    }
}

/// 4x4 行列による 3次元座標点の変換。
///
/// 参照元: `references/nifskope/src/data/niftypes.h:L1018`
fn transform_point(m: &[f32; 16], p: [f32; 3]) -> [f32; 3] {
    [
        m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3] * HAVOK_SCALE,
        m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7] * HAVOK_SCALE,
        m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11] * HAVOK_SCALE,
    ]
}

/// 局所変換行列をコリジョン形状に適用する。
fn apply_transform_to_shape(shape: CollisionShape, m: &[f32; 16]) -> CollisionShape {
    match shape {
        CollisionShape::TriMesh {
            mut vertices,
            indices,
            material,
        } => {
            for v in &mut vertices {
                *v = transform_point(m, *v);
            }
            CollisionShape::TriMesh {
                vertices,
                indices,
                material,
            }
        }
        CollisionShape::ConvexHull {
            mut vertices,
            material,
        } => {
            for v in &mut vertices {
                *v = transform_point(m, *v);
            }
            CollisionShape::ConvexHull { vertices, material }
        }
        CollisionShape::Box {
            half_extents,
            center,
            material,
        } => {
            let new_center = transform_point(m, center);
            CollisionShape::Box {
                half_extents,
                center: new_center,
                material,
            }
        }
        CollisionShape::Sphere {
            center,
            radius,
            material,
        } => {
            let new_center = transform_point(m, center);
            CollisionShape::Sphere {
                center: new_center,
                radius,
                material,
            }
        }
        CollisionShape::Capsule {
            p1,
            p2,
            radius,
            material,
        } => {
            let new_p1 = transform_point(m, p1);
            let new_p2 = transform_point(m, p2);
            CollisionShape::Capsule {
                p1: new_p1,
                p2: new_p2,
                radius,
                material,
            }
        }
        CollisionShape::Compound(children) => {
            let transformed = children
                .into_iter()
                .map(|c| apply_transform_to_shape(c, m))
                .collect();
            CollisionShape::Compound(transformed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_applies_refr_scale_to_all_shapes_and_translations() {
        let mat = Fallout3HavokMaterial::Stone;
        let data = NifCollisionData {
            bodies: vec![RigidBodyData {
                shape: CollisionShape::Compound(vec![
                    CollisionShape::TriMesh {
                        vertices: vec![[2.0, -4.0, 6.0]],
                        indices: vec![[0, 0, 0]],
                        material: mat,
                    },
                    CollisionShape::Box {
                        half_extents: [10.0, 20.0, 30.0],
                        center: [2.0, 4.0, 6.0],
                        material: mat,
                    },
                    CollisionShape::Sphere {
                        center: [4.0, 6.0, 8.0],
                        radius: 12.0,
                        material: mat,
                    },
                    CollisionShape::Capsule {
                        p1: [0.0, 0.0, 2.0],
                        p2: [0.0, 0.0, 10.0],
                        radius: 4.0,
                        material: mat,
                    },
                    CollisionShape::ConvexHull {
                        vertices: vec![[-8.0, 4.0, 16.0]],
                        material: mat,
                    },
                ]),
                mass: 0.0,
                friction: 0.5,
                restitution: 0.4,
                linear_damping: 0.0,
                angular_damping: 0.0,
                layer: Fallout3Layer::Static,
                translation: [10.0, -20.0, 30.0],
                rotation: [0.0, 0.0, 0.0, 1.0],
            }],
        };

        let half = data.scaled(0.5);
        let rb = &half.bodies[0];
        assert_eq!(rb.translation, [5.0, -10.0, 15.0]);
        let CollisionShape::Compound(children) = &rb.shape else {
            panic!("expected compound");
        };
        assert!(matches!(&children[0], CollisionShape::TriMesh { vertices, .. } if vertices[0] == [1.0, -2.0, 3.0]));
        assert!(matches!(&children[1], CollisionShape::Box { half_extents, center, .. } if *half_extents == [5.0, 10.0, 15.0] && *center == [1.0, 2.0, 3.0]));
        assert!(matches!(&children[2], CollisionShape::Sphere { center, radius, .. } if *center == [2.0, 3.0, 4.0] && *radius == 6.0));
        assert!(matches!(&children[3], CollisionShape::Capsule { p1, p2, radius, .. } if *p1 == [0.0, 0.0, 1.0] && *p2 == [0.0, 0.0, 5.0] && *radius == 2.0));
        assert!(matches!(&children[4], CollisionShape::ConvexHull { vertices, .. } if vertices[0] == [-4.0, 2.0, 8.0]));
        assert_eq!(data.scaled(1.0), data);
    }
}
