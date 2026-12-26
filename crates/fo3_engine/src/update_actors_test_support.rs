//! Step 17 スライス3 回帰テストの支援コード: GPU デバイス取得、
//! スタブシーン/音声/動画、合成スケルトンと合成 KF のフィクスチャ。
//! 本体は `update_actors_tests.rs`。

use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::header::{BSStreamHeader, ExportString, NifHeader};
use fo3_nif::{
    Key, KeyGroup, Matrix33, NiAVObject, NiNode, NiObjectNET, NifBlock, NifFile, Vector3,
};
use fo3_render::animation::{AnimationClip, SkeletonPose};
use fo3_render::{
    GeometryMorph, GpuTexture, ImageSpaceState, NifCache, OrbitCamera, PlacedPointLight,
    RenderActorInstance, RenderContext, RenderMesh, RenderScene,
};
use fo3_vfs::VfsManager;
use glam::{Mat4, Vec3};

use crate::frame::{FrameInput, FrameSeams, MovieOutput};
use crate::player::{PlayerActor, PlayerController, PlayerInput};
use crate::renderer_backend::RendererBackend;
use crate::sound::{SharedPlayback, SoundOutput};
use crate::types::GameTarget;
use crate::GameState;

pub const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
/// CG00PlayerStartMarker 0x00039562 の実測位置。
pub const MARKER: Vec3 = Vec3::new(-5275.8867, -7148.175, 7542.536);
pub const DT: f32 = 0.14;
/// 合成 KF の周期 (秒) と上下動の振幅・最大傾斜 (10 units/s)。
pub const BOB_PERIOD: f32 = 1.0;
pub const BOB_MAX_PER_FRAME: f32 = 10.0 * DT;

/// wgpu の Future を単純な park/unpark で駆動する (テスト専用)。
pub fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Wake};
    struct Parker(std::thread::Thread);
    impl Wake for Parker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
        fn wake_by_ref(self: &Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = std::task::Waker::from(Arc::new(Parker(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}

pub fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("step17c-test"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

/// GPU 資源を要しないスタブシーン (step17b の StubScene と同型)。
pub struct StubScene {
    pub actors: Vec<RenderActorInstance>,
    pub meshes: Vec<RenderMesh>,
    pub ranges: Vec<Range<usize>>,
}

impl RendererBackend for StubScene {
    fn actors(&self) -> &[RenderActorInstance] {
        &self.actors
    }
    fn actors_mut(&mut self) -> &mut Vec<RenderActorInstance> {
        &mut self.actors
    }
    fn meshes(&self) -> &[RenderMesh] {
        &self.meshes
    }
    fn meshes_mut(&mut self) -> &mut Vec<RenderMesh> {
        &mut self.meshes
    }
    fn actors_and_meshes_mut(
        &mut self,
    ) -> (&mut Vec<RenderActorInstance>, &mut Vec<RenderMesh>) {
        (&mut self.actors, &mut self.meshes)
    }
    fn refr_mesh_ranges(&self) -> &[Range<usize>] {
        &self.ranges
    }
    #[allow(clippy::too_many_arguments)]
    fn add_actor(
        &mut self,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _context: &RenderContext,
        _vfs: &mut VfsManager,
        _form_id: u32,
        _base_id: u32,
        _name: &str,
        _world_transform: &NiTransform,
        _skeleton_nif: Arc<NifFile>,
        _parts: Vec<Arc<NifFile>>,
        _kf_nif: Option<Arc<NifFile>>,
        _anim_clip: Option<Arc<AnimationClip>>,
        _texture_cache: &mut HashMap<String, GpuTexture>,
        _hair_color: Option<[u8; 3]>,
        _has_hat: bool,
        _head_texture_override: Option<&GpuTexture>,
        _eye_texture_override: Option<&GpuTexture>,
        _head_geometry_morph: Option<&GeometryMorph>,
        _head_fg_sym: Option<&[f32]>,
        _head_fg_asym: Option<&[f32]>,
        _part_tris: &[Option<Arc<fo3_render::TriModel>>],
        _cell_id: Option<u32>,
    ) -> usize {
        unimplemented!("スタブシーンでは呼ばれない")
    }
    fn add_animated_static(
        &mut self,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _context: &RenderContext,
        _vfs: &mut VfsManager,
        _form_id: u32,
        _base_id: u32,
        _name: &str,
        _world_transform: &NiTransform,
        _nif: Arc<NifFile>,
        _anim_clip: Option<Arc<AnimationClip>>,
        _texture_cache: &mut HashMap<String, GpuTexture>,
        _cell_id: Option<u32>,
    ) -> usize {
        unimplemented!("スタブシーンでは呼ばれない")
    }
    fn append(&mut self, _other: RenderScene) {
        unimplemented!("スタブシーンでは呼ばれない")
    }
    fn unload_cell(&mut self, _cell_id: u32) -> Vec<usize> {
        unimplemented!("スタブシーンでは呼ばれない")
    }
    fn update_animated_skins_multi_parts(
        &mut self,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _parts: &[&NifFile],
        _bone_name_world_map: &HashMap<String, Mat4>,
    ) {
        unimplemented!("スタブシーンでは呼ばれない")
    }
    fn update_animated_rigid_meshes(
        &mut self,
        _queue: &wgpu::Queue,
        _bone_name_world_map: &HashMap<String, Mat4>,
    ) {
        unimplemented!("スタブシーンでは呼ばれない")
    }
}

pub struct StubSound;
impl SoundOutput for StubSound {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        _is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        None
    }
}

pub struct StubMovie;
impl MovieOutput for StubMovie {
    fn start_movie(&mut self, _path: &str) {}
    fn advance_movie(&mut self) {}
    fn movie_playing(&self) -> bool {
        false
    }
}

fn nif_header(num_blocks: u32, strings: Vec<String>) -> NifHeader {
    NifHeader {
        header_string: String::new(),
        version: 0x1402_0007,
        endian_type: 0,
        user_version: 11,
        num_blocks,
        bs_header: BSStreamHeader {
            bs_version: 34,
            author: ExportString { value: String::new() },
            process_script: None,
            export_script: ExportString { value: String::new() },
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

/// Bip01 -> Camera3rd (バインド Z 118.4) の合成スケルトン。
/// 実 _male スケルトンと同じく Camera3rd のみを持ち Camera1st は無い
/// (実測センサス、STEP17F)。
pub fn synthetic_skeleton() -> Arc<NifFile> {
    Arc::new(NifFile {
        header: nif_header(2, vec!["Bip01".to_string(), "Camera3rd".to_string()]),
        blocks: vec![
            NifBlock::NiNode(NiNode {
                av: av(0, 0.0),
                children: vec![1],
                effects: Vec::new(),
            }),
            NifBlock::NiNode(NiNode {
                av: av(1, 118.4),
                children: Vec::new(),
                effects: Vec::new(),
            }),
        ],
    })
}

/// Bip01 -> Camera1st (バインド Z 118.0) の合成一人称スケルトン。
/// 実 _1stperson スケルトンと同じく Camera1st のみを持ち Camera3rd
/// は無い (実測センサス、STEP17F: バインド Z は 118.000 ちょうど)。
pub fn synthetic_first_person_skeleton() -> Arc<NifFile> {
    Arc::new(NifFile {
        header: nif_header(2, vec!["Bip01".to_string(), "Camera1st".to_string()]),
        blocks: vec![
            NifBlock::NiNode(NiNode {
                av: av(0, 0.0),
                children: vec![1],
                effects: Vec::new(),
            }),
            NifBlock::NiNode(NiNode {
                av: av(1, 118.0),
                children: Vec::new(),
                effects: Vec::new(),
            }),
        ],
    })
}

/// Bip01 の Z が 0 -> 5 -> 0 と往復するループ KF (周期 1.0s)。
pub fn synthetic_bob_kf() -> (Arc<NifFile>, Arc<AnimationClip>) {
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
        header: nif_header(3, vec!["SectionBob".to_string(), "Bip01".to_string()]),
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
                stop_time: BOB_PERIOD,
                manager: -1,
                accum_root_name_index: -1,
                anim_note_arrays: Vec::new(),
            }),
            NifBlock::NiTransformInterpolator(NiTransformInterpolator {
                transform: NiQuatTransform {
                    translation: Vector3 { x: 0.0, y: 0.0, z: 0.0 },
                    rotation: Quaternion::default(),
                    scale: 1.0,
                },
                data: 2,
            }),
            NifBlock::NiTransformData(NiTransformData {
                rotation_type: KeyType::Linear,
                quaternion_keys: Vec::new(),
                xyz_rotations: [
                    KeyGroup::default(),
                    KeyGroup::default(),
                    KeyGroup::default(),
                ],
                translations: KeyGroup {
                    interpolation: KeyType::Linear,
                    keys: vec![key(0.0, 0.0), key(0.5, 5.0), key(1.0, 0.0)],
                },
                scales: KeyGroup::default(),
            }),
        ],
    };
    let clip = AnimationClip::from_kf(&kf).expect("合成 KF からクリップが作れること");
    (Arc::new(kf), Arc::new(clip))
}

pub fn make_actor(form_id: u32, skeleton: &Arc<NifFile>) -> RenderActorInstance {
    RenderActorInstance {
        form_id,
        base_id: form_id,
        cell_id: None,
        name: String::new(),
        world_transform: NiTransform::default(),
        skeleton_nif: Arc::clone(skeleton),
        parts: Vec::new(),
        anim_player: None,
        kf_nif: None,
        sequence_manager: None,
        blend_from: None,
        blend_total: 0.3,
        anim_pose: SkeletonPose::default(),
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        face_weights: fo3_render::FaceMorphWeights::default(),
        post_head_override: None,
    }
}

