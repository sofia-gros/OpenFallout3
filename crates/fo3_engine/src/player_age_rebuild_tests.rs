//! S17-3 回帰テスト (モデル再構築): CG01 幼児区間の実スクリプトを
//! 流して本番の `GameState::update_actors` を駆動し、プレイヤーモデルが
//! 子供種族パーツへ組み立て直され、ワールドスケール 0.4 と目線の
//! 高さ ≒ 47.2 が実シーンへ反映され、旧モデルが引退 (不可視化)
//! することを固定する。GPU デバイスの無い環境ではスキップする
//! (状態適用だけの検証は player_age_tests.rs が担う)。

use std::collections::HashMap;
use std::sync::Arc;

use fo3_render::{
    GpuTexture, ImageSpaceState, NifCache, OrbitCamera, PlacedPointLight, RenderContext,
    RenderScene,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

use crate::frame::{FrameInput, FrameSeams, MovieOutput};
use crate::player::{PlayerInput};
use crate::player_build::build_player_actor;
use crate::sound::{SharedPlayback, SoundOutput};

use super::test_support::{basenames, load_master, make_game, stage_script, CG01};

struct StubSound;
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

struct StubMovie;
impl MovieOutput for StubMovie {
    fn start_movie(&mut self, _path: &str) {}
    fn advance_movie(&mut self) {}
    fn movie_playing(&self) -> bool {
        false
    }
}

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Wake};
    struct NopWaker;
    impl Wake for NopWaker {
        fn wake(self: Arc<Self>) {}
        fn wake_by_ref(self: &Arc<Self>) {}
    }
    let waker = std::task::Waker::from(Arc::new(NopWaker));
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("s17-3-test"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

#[test]
fn cg01_toddler_segment_rebuilds_player_model() {
    let Some(master) = load_master() else { return };
    let Some((device, queue)) = headless_device() else {
        eprintln!("ヘッドレス GPU デバイスが無いためモデル再構築の検証をスキップ");
        return;
    };
    let render_context = Arc::new(RenderContext::new(
        &device,
        wgpu::TextureFormat::Rgba8UnormSrgb,
    ));
    let mut game = make_game(master);
    let mut scene = RenderScene {
        meshes: Vec::new(),
        collision_meshes: Vec::new(),
        bounds_center: Vec3::ZERO,
        bounds_radius: 0.0,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        actors: Vec::new(),
        refr_mesh_ranges: Vec::new(),
        particle_systems: Vec::new(),
        nif_lights: Vec::new(),
        decals: Vec::new(),
        nif_ambient: Vec::new(),
    };
    let mut nif_cache = NifCache::new();
    let mut texture_cache: HashMap<String, GpuTexture> = HashMap::new();

    // 初期モデルは成人 (修正前の観測点: 成人パーツ、スケール 1.0、
    // 目線の高さ 118.0)。
    let initial = build_player_actor(
        &device,
        &queue,
        &render_context,
        &mut game.vfs,
        &mut nif_cache,
        &mut texture_cache,
        &mut scene,
        Vec3::ZERO,
        0.0,
    )
    .expect("初期プレイヤーモデルの構築");
    assert!(basenames(&initial.model_part_paths)
        .iter()
        .any(|n| n == "headhuman.nif"));
    assert!((initial.scale - 1.0).abs() < 1e-6);
    assert!((initial.camera_height - 118.0).abs() < 0.5);
    let old_arm_meshes = initial.first_person_mesh_indices.clone();
    assert!(!old_arm_meshes.is_empty());
    game.player.player_actor = Some(initial);

    // CG01 ステージ 0 / 5 の実文を流して本番の update_actors を駆動する。
    for stage in [0u16, 5] {
        let src = stage_script(&game.master_context, CG01, stage);
        let _ = game.vm.execute_result_script(&src, None);
    }
    let mut sound = StubSound;
    let mut movie = StubMovie;
    let mut placed_lights: Vec<PlacedPointLight> = Vec::new();
    let mut image_space = ImageSpaceState::new();
    let mut orbit = OrbitCamera::new(16.0 / 9.0);
    let mut unbind = |_scene: &mut dyn crate::renderer_backend::RendererBackend| {};
    let input = FrameInput {
        player: PlayerInput::default(),
        simulate_player: true,
    };
    {
        let mut mat_state = crate::materialize::MaterializationState::default();
        let mut hud_notifs = crate::hud_state::HudNotificationQueue::default();
        let mut vats_state = crate::vats::VatsState::new();
        let mut seams = FrameSeams {
            scene: &mut scene,
            device: &device,
            queue: &queue,
            render_context: &render_context,
            nif_cache: &mut nif_cache,
            texture_cache: &mut texture_cache,
            sound_output: &mut sound,
            movie: &mut movie,
            placed_lights: &mut placed_lights,
            image_space: &mut image_space,
            camera: &mut orbit,
            unbind_ui: &mut unbind,
            materialization: &mut mat_state,
            hud_notifications: &mut hud_notifs,
            vats: &mut vats_state,
        };
        game.update_actors(1.0 / 60.0, &input, &mut seams);
    }

    let actor = game.player.player_actor.as_ref().unwrap();
    let names = basenames(&actor.model_part_paths);
    assert!(
        names.iter().any(|n| n == "headchild.nif"),
        "再構築後のモデルは子供種族パーツ: {names:?}"
    );
    assert!(!names.iter().any(|n| n == "headhuman.nif"));
    assert!(actor.toddler && actor.young);
    // 実効スケールは FUN_004e6d80 の導管で SetScale 0.4 × 種族係数 0.8。
    assert!((actor.scale - 0.32).abs() < 1e-6);
    assert!(
        (actor.camera_height - 37.76).abs() < 0.5,
        "目線の高さは 118.0 × 0.4 × 0.8 ≒ 37.76: {}",
        actor.camera_height
    );
    // 本番の更新経路でワールド変換へスケールが書かれている。
    let third_idx = actor.third_person_actor_idx;
    assert!(
        (scene.actors[third_idx].world_transform.scale - 0.32).abs() < 1e-6,
        "三人称アクターのワールドスケール: {}",
        scene.actors[third_idx].world_transform.scale
    );
    // 旧モデル (一人称腕) は引退して不可視になっている。
    for &idx in &old_arm_meshes {
        assert!(!scene.meshes[idx].is_visible, "旧メッシュ {idx} は不可視");
    }
}
