//! Step 18 ラグドールのエンジン接続検証 (ヘッドレス)。
//!
//! 合成スケルトン (Bip01 -> Spine -> Head) とスキン付きパーツを
//! 持つアクターで、`crate::ragdoll` の起動と姿勢書き戻しを駆動する:
//! - 起動でアニメーションプレイヤーが切り離される (以後は物理
//!   だけが姿勢を駆動する)
//! - 骨が重力で落下し、地形 (LAND コライダー) の上で静定する
//! - 起動していない (生きている) アクターには一切触れない
//!
//! 本番の起動ゲート (死亡済み + 死亡アニメーション完了) は
//! `GameState::update_actors` 側にあり、本テストはその内側の
//! 機構を検証する。実スケルトン (skeleton.nif) は Meshes BSA が
//! VM に無いため合成フィクスチャで代用する (Step 17C と同じ事情)。

use std::collections::HashMap;
use std::sync::Arc;

use fo3_engine::physics_backend::PhysicsBackend;
use fo3_engine::ragdoll::{activate, collect_bone_layout, drive_pose};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::header::{BSStreamHeader, ExportString, NifHeader};
use fo3_nif::{
    Key, KeyGroup, Matrix33, NiAVObject, NiNode, NiObjectNET, NifBlock, NifFile, Vector3,
};
use fo3_physics::RapierPhysicsWorld;
use fo3_render::{recompute_bone_world_maps_with_pose, RenderActorInstance};
use glam::{Mat3, Mat4, Vec3};

const BONE_NAMES: [&str; 3] = ["Bip01", "Bip01 Spine", "Bip01 Head"];

fn nif_header(num_blocks: u32, strings: Vec<String>) -> NifHeader {
    NifHeader {
        header_string: String::new(),
        version: 0x1402_0007,
        endian_type: 0,
        user_version: 11,
        num_blocks,
        bs_header: BSStreamHeader {
            bs_version: 34,
            author: ExportString {
                value: String::new(),
            },
            process_script: None,
            export_script: ExportString {
                value: String::new(),
            },
        },
        block_types: Vec::new(),
        block_type_indices: Vec::new(),
        block_sizes: Vec::new(),
        strings,
        groups: Vec::new(),
    }
}

fn av(name_index: u32, z: f32) -> NiAVObject {
    NiAVObject {
        net: NiObjectNET {
            name_index,
            extra_data_list: Vec::new(),
            controller: -1,
        },
        flags: 0,
        translation: Vector3 { x: 0.0, y: 0.0, z },
        rotation: Matrix33 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        scale: 1.0,
        properties: Vec::new(),
        collision_object: -1,
    }
}

fn node(name_index: u32, z: f32, children: Vec<i32>) -> NifBlock {
    NifBlock::NiNode(NiNode {
        av: av(name_index, z),
        children,
        effects: Vec::new(),
    })
}

/// Bip01 (z=0) -> Spine (z=+30) -> Head (z=+30) の合成スケルトン。
fn synthetic_skeleton() -> Arc<NifFile> {
    Arc::new(NifFile {
        header: nif_header(3, BONE_NAMES.iter().map(|s| s.to_string()).collect()),
        blocks: vec![node(0, 0.0, vec![1]), node(1, 30.0, vec![2]), node(2, 30.0, vec![])],
    })
}

/// 全 3 ボーンを参照する NiSkinInstance を持つ合成パーツ。
fn synthetic_part() -> Arc<NifFile> {
    use fo3_nif::NiSkinInstance;
    Arc::new(NifFile {
        header: nif_header(4, BONE_NAMES.iter().map(|s| s.to_string()).collect()),
        blocks: vec![
            node(0, 0.0, vec![1]),
            node(1, 30.0, vec![2]),
            node(2, 30.0, vec![]),
            NifBlock::NiSkinInstance(NiSkinInstance {
                data: -1,
                skin_partition: -1,
                skeleton_root: 0,
                bones: vec![0, 1, 2],
            }),
        ],
    })
}

/// Bip01 の Z が往復するループ KF (上下動クリップ)。
fn synthetic_bob_kf() -> (Arc<NifFile>, Arc<fo3_render::AnimationClip>) {
    use fo3_nif::blocks::{NiTransformData, NiTransformInterpolator};
    use fo3_nif::types::{KeyType, NiQuatTransform, Quaternion};
    use fo3_nif::{ControlledBlock, NiControllerSequence};
    let key = |time: f32, z: f32| Key {
        time,
        value: Vector3 { x: 0.0, y: 0.0, z },
        forward: None,
        backward: None,
        tbc: None,
    };
    let kf = NifFile {
        header: nif_header(
            3,
            vec!["SectionBob".to_string(), "Bip01".to_string()],
        ),
        blocks: vec![
            NifBlock::NiControllerSequence(NiControllerSequence {
                name_index: 0,
                array_grow_by: 1,
                controlled_blocks: vec![ControlledBlock {
                    interpolator: 1,
                    controller: -1,
                    priority: 0,
                    node_name_index: 1,
                    property_type_index: -1,
                    controller_type_index: -1,
                    controller_id_index: -1,
                    interpolator_id_index: -1,
                }],
                weight: 1.0,
                text_keys: -1,
                cycle_type: 0,
                frequency: 1.0,
                start_time: 0.0,
                stop_time: 1.0,
                manager: -1,
                accum_root_name_index: -1,
                anim_note_arrays: Vec::new(),
            }),
            NifBlock::NiTransformInterpolator(NiTransformInterpolator {
                transform: NiQuatTransform {
                    translation: Vector3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    rotation: Quaternion::default(),
                    scale: 1.0,
                },
                data: 2,
            }),
            NifBlock::NiTransformData(NiTransformData {
                rotation_type: KeyType::Linear,
                quaternion_keys: Vec::new(),
                xyz_rotations: [KeyGroup::default(), KeyGroup::default(), KeyGroup::default()],
                translations: KeyGroup {
                    interpolation: KeyType::Linear,
                    keys: vec![key(0.0, 0.0), key(0.5, 5.0), key(1.0, 0.0)],
                },
                scales: KeyGroup::default(),
            }),
        ],
    };
    let clip = fo3_render::AnimationClip::from_kf(&kf).expect("合成 KF からクリップが作れること");
    (Arc::new(kf), Arc::new(clip))
}

/// 地形セルの中央 (2048, 2048) に z=100 で少し傾けて置いたアクター。
fn make_actor(form_id: u32, skeleton: &Arc<NifFile>, part: &Arc<NifFile>) -> RenderActorInstance {
    RenderActorInstance {
        form_id,
        base_id: form_id,
        cell_id: None,
        name: String::new(),
        world_transform: NiTransform {
            rotation: Mat3::from_axis_angle(Vec3::X, 0.12),
            translation: Vec3::new(2048.0, 2048.0, 100.0),
            scale: 1.0,
        },
        skeleton_nif: Arc::clone(skeleton),
        parts: vec![Arc::clone(part)],
        anim_player: None,
        kf_nif: None,
        sequence_manager: None,
        blend_from: None,
        blend_total: 0.3,
        anim_pose: fo3_render::SkeletonPose::default(),
        post_head_override: None,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        face_weights: Default::default(),
    }
}

/// 姿勢適用後のボーンワールド位置 (ゲーム空間) を名前順に返す。
fn bone_game_positions(actor: &RenderActorInstance) -> Vec<Vec3> {
    let mut idx_map = HashMap::new();
    let mut name_map = HashMap::new();
    recompute_bone_world_maps_with_pose(
        &actor.skeleton_nif,
        &actor.anim_pose,
        &mut idx_map,
        &mut name_map,
    );
    let world = actor.world_transform.to_mat4();
    BONE_NAMES
        .iter()
        .map(|name| {
            let m = name_map.get(*name).copied().unwrap_or(Mat4::IDENTITY);
            (world * m).transform_point3(Vec3::ZERO)
        })
        .collect()
}

#[test]
fn death_activation_hands_pose_to_physics_and_corpse_settles() {
    // ワールド + 平坦な地形 (z=0) を本番と同じ接続で用意する。
    let mut world = RapierPhysicsWorld::new();
    {
        let physics: &mut dyn PhysicsBackend = &mut world;
        let heights = vec![0.0f32; 33 * 33];
        assert!(physics.add_land_collision(&heights, 0, 0).is_some());
    }
    let bodies_before = world.rigid_body_set.len();

    let skeleton = synthetic_skeleton();
    let part = synthetic_part();
    let (kf, clip) = synthetic_bob_kf();
    let mut actor = make_actor(0x000290A7, &skeleton, &part);
    actor.set_animation(Arc::clone(&kf), Arc::clone(&clip));
    assert!(actor.anim_player.is_some(), "前提: アニメーション駆動中");

    // レイアウト導出: スキン対象 3 ボーンが親子つきで採れる。
    let layout = collect_bone_layout(&actor);
    assert_eq!(layout.len(), 3);
    assert_eq!(layout[0].parent, None);
    assert_eq!(layout[1].parent, Some(0));
    assert_eq!(layout[2].parent, Some(1));

    // 起動: アニメーション駆動が切り離され、剛体が 3 つ増える。
    let active = {
        let physics: &mut dyn PhysicsBackend = &mut world;
        activate(&mut actor, physics).expect("スキン付きアクターは起動できること")
    };
    assert!(actor.anim_player.is_none(), "プレイヤーは切り離される");
    assert!(actor.sequence_manager.is_none());
    assert_eq!(world.rigid_body_set.len(), bodies_before + 3);

    let spawn_pos = bone_game_positions(&actor);
    assert!(spawn_pos[2].z > 150.0, "前提: 頭は高い位置から始まる");

    // 8 秒分: 物理ステップ -> 姿勢書き戻し、を本番と同じ順序で。
    let dt = 1.0 / 60.0;
    let mut prev = spawn_pos.clone();
    let mut late_travel = 0.0f32;
    for step in 0..480 {
        world.step(dt);
        {
            let physics: &dyn PhysicsBackend = &world;
            drive_pose(&mut actor, &active, physics);
        }
        let now = bone_game_positions(&actor);
        if step >= 450 {
            for i in 0..3 {
                late_travel += (now[i] - prev[i]).length();
            }
        }
        prev = now;
    }
    let end_pos = prev;

    // 落下して地形の上に静定する。
    assert!(end_pos[2].z < 40.0, "頭が落下していること: z={}", end_pos[2].z);
    assert!(
        end_pos[0].z > -2.0 && end_pos[0].z < 40.0,
        "ルートが地形上に留まること: z={}",
        end_pos[0].z
    );
    // 全ボーンが地形上に平たく静止する (z は静止高さ付近)。
    for (i, pos) in end_pos.iter().enumerate() {
        assert!(
            pos.z > 4.0 && pos.z < 10.0,
            "ボーン {} が地形上に静止: z={}",
            i,
            pos.z
        );
    }
    // 終盤の総移動量は bounded であること。平坦なトライメッシュ
    // 上では Rapier の接触クリープで ~0.4 単位/s の緩慢な横滑りが
    // 残る (実測。垂直方向は完全に静定する)。暴走でなければ合格
    // とし、閾値はその実測に置く (報告書に明記)。
    assert!(late_travel < 2.0, "終盤の総移動量が bounded: {}", late_travel);
    // 書き戻しは全ボーン分のオーバーライドとして保持される。
    assert_eq!(actor.anim_pose.overrides.len(), 3);
}

#[test]
fn living_actor_is_never_activated_by_layout_alone() {
    // 生きているアクター: レイアウト導出は可能でも、起動を
    // 呼ばなければ物理にも姿勢にも一切の変化がないこと。
    // (起動ゲート = 死亡判定は update_actors 側の責務。)
    let world = RapierPhysicsWorld::new();
    let skeleton = synthetic_skeleton();
    let part = synthetic_part();
    let (kf, clip) = synthetic_bob_kf();
    let mut actor = make_actor(0x000290A8, &skeleton, &part);
    actor.set_animation(kf, clip);

    let layout = collect_bone_layout(&actor);
    assert_eq!(layout.len(), 3, "導出自体は生死によらず可能");

    assert!(actor.anim_player.is_some(), "アニメーション駆動は温存される");
    assert!(actor.anim_pose.overrides.is_empty(), "姿勢は書き換わらない");
    assert_eq!(world.rigid_body_set.len(), 0, "剛体は生成されない");
}
