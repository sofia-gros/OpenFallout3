//! ゲームの初期化処理 (`GameSession::new`)。
//!
//! 参照元: Gamebryo 2.6 レンダリングパイプライン & winit イベントループ

use fo3_render::{LightingUniform, RenderContext};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use wgpu::util::DeviceExt;
use winit::window::Window;

use fo3_engine::anim::AnimState;
use crate::hud::HudRenderer;
use fo3_engine::inventory::PlayerInventory;
use fo3_engine::loader::load_scene;
use crate::types::{print_controls_guide, update_window_title};
use fo3_engine::types::GameTarget;
use crate::ui::PlayMode;
use super::{PreloadedGameData, GameSession};

impl GameSession {
    /// 同期起動用に、起動データを読み込んでから状態を構築する。
    pub async fn new(window: Arc<Window>, data_dir: &str, target: &GameTarget) -> Self {
        let preloaded = PreloadedGameData {
            vfs: fo3_engine::init::initialize_vfs(data_dir),
            master_context: Arc::new(fo3_engine::init::initialize_master_context(data_dir)),
            load_screens: crate::load_screen_data::collect_load_screens(data_dir),
        };
        Self::new_with_preloaded(window, data_dir, target, preloaded).await
    }

    /// バックグラウンドで解析済みのゲームデータを使って GPU と初期シーンを構築する。
    pub async fn new_with_preloaded(
        window: Arc<Window>,
        data_dir: &str,
        target: &GameTarget,
        preloaded: PreloadedGameData,
    ) -> Self {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        // Backend selection (see CRASHFIX-STATUS.md): Vulkan is the
        // default on every platform -- the port is multi-platform and
        // Android requires Vulkan via wgpu. The NVIDIA Vulkan
        // first-frame crash was root-caused to the PostChain blur
        // shader and fixed in fo3_render::post; it was not a Vulkan
        // defect, so Vulkan stays the primary path.
        // The WGPU_BACKEND env var wins via with_env() (e.g. "dx12").
        // Known limitation: the DX12 backend currently fails to load
        // large scenes (wgpu DX12 descriptor-heap exhaustion in
        // create_bind_group), so DX12 is opt-in only for now.
        // If the preferred backend finds no adapter, fall back to all.
        let backend_candidates: &[wgpu::Backends] = &[
            wgpu::Backends::VULKAN,
            wgpu::Backends::all(),
        ];
        let mut chosen = None;
        for &backends in backend_candidates {
            let desc = wgpu::InstanceDescriptor {
                backends,
                ..Default::default()
            }
            .with_env();
            let inst = wgpu::Instance::new(&desc);
            let surf = inst
                .create_surface(window.clone())
                .expect("Failed to create surface");
            if let Some(ad) = inst
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: Some(&surf),
                    force_fallback_adapter: false,
                })
                .await
            {
                chosen = Some((inst, surf, ad));
                break;
            }
        }
        let (instance, surface, adapter) =
            chosen.expect("Failed to find suitable GPU adapter");
        let adapter_info = adapter.get_info();
        println!(
            "[GPU] adapter: {} (backend: {:?}, type: {:?})",
            adapter_info.name, adapter_info.backend, adapter_info.device_type
        );

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Device"),
                    required_features: wgpu::Features::TEXTURE_COMPRESSION_BC,
                    required_limits: wgpu::Limits::default(),
                    memory_hints: Default::default(),
                },
                None,
            )
            .await
            .expect("Failed to create device");

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        // VSync (PresentMode::Fifo) を優先選択し、フレームレート暴走とGPU/CPU過負荷によるPCクラッシュを防止
        let present_mode = surface_caps
            .present_modes
            .iter()
            .copied()
            .find(|&m| m == wgpu::PresentMode::Fifo)
            .unwrap_or(surface_caps.present_modes[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        // The main render pass targets the PostChain HDR texture
        // (Rgba16Float), not the surface directly (see app/render.rs),
        // so all scene pipelines must be created for Rgba16Float.
        // Creating them for the surface format made the first frame
        // fail wgpu validation on every backend. See CRASHFIX-STATUS.md.
        // Arc: the context is shared with the background stream loader (Phase 12-H).
        let context = Arc::new(RenderContext::new(&device, wgpu::TextureFormat::Rgba16Float));
        let depth_view = RenderContext::create_depth_texture(&device, width, height);

        // BSA 索引と ESM 解析は GameApp のバックグラウンド読込で完了済みである。
        let mut vfs = preloaded.vfs;
        let master_context = preloaded.master_context;
        let preloaded_load_screens = preloaded.load_screens;

        // NIF AST および GPU テクスチャの永続キャッシュ
        let mut nif_cache = fo3_render::NifCache::new();
        let mut texture_cache = HashMap::new();

        // シーン・物理・ライティングのロード
        let mut loaded = load_scene(
            &device,
            &queue,
            &context,
            data_dir,
            target,
            &mut vfs,
            &master_context,
            &mut nif_cache,
            &mut texture_cache,
            None,
        );

        // アニメーション再生状態の初期化
        let anim = AnimState::new(target, &mut vfs);

        update_window_title(&window, target);

        // カメラ・物理コントローラーの初期化
        let aspect = width as f32 / height as f32;

        let (spawn_pos, initial_yaw) = if matches!(target, GameTarget::NewGame { .. }) {
            // 実機 CG00PlayerStartMarker (0x00039562): Pos=[-5275.8867, -7148.175, 7542.536], Rot=[0.0, 0.0, PI]
            // マーカー座標は足元 (床面) の位置。スポーンはカプセル中心で渡すため +64。
            let marker_pos = glam::Vec3::new(-5275.8867, -7148.175, 7542.536);
            println!(
                "★ ニューゲーム開始: CG00PlayerStartMarker へ配置 {:?}",
                marker_pos
            );
            (
                marker_pos + glam::Vec3::new(0.0, 0.0, 64.0),
                // Marker Rot.z is the original heading angle; the port
                // camera yaw is psi = PI/2 - theta.
                std::f32::consts::FRAC_PI_2 - std::f32::consts::PI,
            )
        } else if let Some((door_pos, _)) = loaded.door_spawn_point {
            let to_center = loaded.scene.bounds_center - door_pos;
            let into_room = if to_center.x.hypot(to_center.y) > 1.0 {
                glam::Vec3::new(to_center.x, to_center.y, 0.0).normalize()
            } else {
                glam::Vec3::X
            };
            let pos = door_pos + into_room * 80.0 + glam::Vec3::new(0.0, 0.0, 65.0);
            println!(
                "出入口ドアから室内方向への初期スポーン地点を設定: {:?}",
                pos
            );
            (pos, into_room.y.atan2(into_room.x))
        } else {
            let ray_origin = loaded.scene.bounds_center
                + glam::Vec3::new(0.0, 0.0, loaded.scene.bounds_radius * 0.5);
            let ray_dir = glam::Vec3::new(0.0, 0.0, -1.0);
            let pos = if let Some(hit) =
                loaded
                    .physics_world
                    .cast_ray(ray_origin, ray_dir, loaded.scene.bounds_radius * 2.0)
            {
                println!(
                    "レイキャストによる安全な床面検出に成功: Z = {:.1}",
                    hit.point.z
                );
                hit.point + glam::Vec3::new(0.0, 0.0, 65.0)
            } else {
                loaded.scene.bounds_center + glam::Vec3::new(0.0, 0.0, 64.0)
            };
            (pos, 0.0)
        };

        // オービットカメラ (提示側) の初期化: シーン全体へフォーカスする
        // (旧 Controller::new の提示側処理。S8-4 で分離)。
        let mut camera = fo3_render::OrbitCamera::new(aspect);
        camera.focus(loaded.scene.bounds_center, loaded.scene.bounds_radius);
        println!(
            "カメラ自動フォーカス: 注視点 {:?}, 距離 {:.1}",
            camera.target, camera.distance
        );

        // プレイヤーの移動シミュレーション (中核) の初期化
        let mut player = fo3_engine::player::PlayerController::new(
            aspect,
            spawn_pos,
            loaded.physics_world,
        );

        camera.yaw = initial_yaw;
        camera.pitch = 0.0;
        player.player_camera.yaw = initial_yaw;
        player.player_camera.pitch = 0.0;

        // プレイヤーアクター (三人称全身モデル + 一人称腕モデル) の生成・配置
        let player_actor = fo3_engine::player_build::build_player_actor(
            &device,
            &queue,
            &context,
            &mut vfs,
            &mut nif_cache,
            &mut texture_cache,
            &mut loaded.scene,
            spawn_pos,
            player.player_camera.yaw,
        );
        player.player_actor = player_actor;

        let enable_fog = if let Some(ref cl) = loaded.cell_lighting {
            !(cl.fog_far > 0.0 && camera.distance > cl.fog_far)
        } else {
            false
        };

        let camera_uniform = camera.build_uniform();
        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let mut initial_cell_lighting = loaded.cell_lighting.clone();
        if !enable_fog {
            if let Some(ref mut cl) = initial_cell_lighting {
                cl.fog_far = 0.0;
            }
        }
        let initial_lighting = LightingUniform::from_cell_lighting_with_focus(
            initial_cell_lighting.as_ref(),
            &loaded.placed_lights,
            camera.eye_position(),
            Some(camera.target),
        );
        let lighting_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Lighting Buffer"),
            contents: bytemuck::cast_slice(&[initial_lighting]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Camera & Lighting Bind Group"),
            layout: &context.camera_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: lighting_buffer.as_entire_binding(),
                },
                // Phase 10c FINISHER: シャドウマップ (group 0 へ畳み込み)
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&context.shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&context.shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: context.shadow_light_buffer.as_entire_binding(),
                },
            ],
        });

        // The HUD is drawn inside the main (HDR) pass, so its pipelines
        // also target Rgba16Float (same reason as RenderContext above).
        let hud = HudRenderer::new(&device, &queue, wgpu::TextureFormat::Rgba16Float, &mut vfs);
        let ui_renderer = fo3_render::UiRenderer::new(&device, &queue, surface_format);
        let mut vm = fo3_script::ScriptVm::new();
        vm.initialize_from_master(&master_context);
        let mut dispatcher = fo3_script::EventDispatcher::new();
        dispatcher.register_all_scripts(&master_context.script_map);

        print_controls_guide();

        let ui_rtt = fo3_render::GpuTexture::create_render_target(
            &device,
            1024,
            1024,
            surface_format,
            Some("UI RTT"),
        );

        let initial_imgs = loaded
            .image_space
            .and_then(|fid| master_context.imgs_map.get(&fid).cloned());
        let radio_manager = fo3_engine::radio::RadioManager::new(&master_context);
        let combat = fo3_engine::combat::CombatResolver::from_master(&master_context);
        let mut state = Self {
            window,
            surface,
            device,
            queue,
            config,
            size,
            context,
            camera_buffer,
            mode: PlayMode::Exploring,
            camera_bind_group,
            lighting_buffer,
            cell_lighting: loaded.cell_lighting,
            placed_lights: loaded.placed_lights,
            clear_color: loaded.clear_color,
            depth_view,
            scene: loaded.scene,
            game: fo3_engine::GameState {
                vm,
                dispatcher,
                master_context,
                vfs,
                data_dir: data_dir.to_string(),
                nav_graph: fo3_navigation::NavGraph::new(),
                markers: loaded.markers,
                markers_by_cell: loaded.markers_by_cell,
                refrs_by_cell: loaded.refrs_by_cell,
                screen_fade_color: [0.0, 0.0, 0.0, 1.0],
                screen_fade_alpha: if matches!(target, GameTarget::NewGame { .. }) {
                    1.0
                } else {
                    0.0
                },
                frame_count: 0,
                ai: fo3_engine::ai::AiManager::new(),
                combat,
                inventory: PlayerInventory::new(),
                interactables: loaded.interactables,
                focused_interactable: None,
                refr_bindings: loaded.refr_bindings,
                animators: HashMap::new(),
                player,
                anim,
                streamer: None,
                stream_loader: None,
                sound_engine: fo3_engine::sound::SoundEngine::new(),
                music_manager: fo3_engine::music::MusicManager::new(),
                radio_manager,
                chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
                current_cell: loaded.primary_cell,
            },
            materialization: fo3_engine::materialize::MaterializationState::default(),
            message_timer: fo3_engine::message_timer::MessageTimer::default(),
            hud_notifications: fo3_engine::hud_state::HudNotificationQueue::default(),
            vats: fo3_engine::vats::VatsState::new(),
            pipboy: crate::pipboy::PipBoyState::new(),
            show_collision: false,
            enable_fog,
            headlight: false,
            camera_mode: crate::types::CameraMode::Standard,
            camera,
            input: crate::input_state::InputState::new(),
            hud,
            start_time: Instant::now(),
            ui_rtt,
            active_rtt_bindings: Vec::new(),
            nif_cache,
            texture_cache,
            ui_renderer,
            textedit_presenter: None,
            message_presenter: None,
            hud_presenter: None,
            chargen_presenter: None,
            book_presenter: None,
            face_presenter: None,
            projector_presenter: None,
            racesex_presenter: None,
            pipboy_presenter: None,
            dialog_presenter: None,
            vats_presenter: None,
            loading_presenter: None,
            load_screens: preloaded_load_screens,
            container_presenter: None,
            terminal_presenter: None,
            lockpick_presenter: None,
            pause_menu: crate::pause_menu::PauseMenuState::new(),
            pause_presenter: None,
            container_stash: std::collections::HashMap::new(),
            input_manager: crate::input::InputManager::new(),
            post_chain: None,
            image_space: {
                let mut s = fo3_render::ImageSpaceState::new();
                s.base = initial_imgs;
                s
            },
            dir_light_dir: glam::Vec3::new(0.5, 0.5, 0.8).normalize(),
            last_frame: Instant::now(),
            audio_output: crate::audio::AudioOutput::new(),
            bink_player: None,
            bink_video_bind_group: None,
        };

        // 実体化の保持データ (初期無効配置の構築データ) を
        // 初期ロード分として取り込む (S19-9)。
        state.materialization.absorb_builds(&loaded.disabled_builds);
        // 配置の静的位置を AI の目標解決表へ取り込む (パッケージの
        // 移動目標であるマーカー等の位置解決に使う)。
        state.game.ai.absorb_refr_positions(&loaded.refr_positions);
        state.game.ai.absorb_refr_details(&loaded.refr_placements);

        if let GameTarget::World(world_edid, _) = target {
            // 初期ロード済みセルをストリーマーへ登録する。登録しないと
            // 最初のグリッド判定で全セルが二重ロードされてしまう。
            let mut streamer = fo3_engine::streamer::WorldStreamer::new(
                world_edid.clone(),
                fo3_engine::streamer::EXTERIOR_LOAD_RADIUS,
            );
            for (grid, cells) in &loaded.cells_by_grid {
                streamer.register_grid_cells(*grid, cells);
            }
            state.game.streamer = Some(streamer);
            // バックグラウンドストリーミングローダーを起動 (Phase 12-H)。
            // VFS 初期化はワーカー側で行うため、ここでは止まらない。
            state.game.stream_loader = Some(fo3_engine::stream_loader::StreamLoader::spawn(
                state.device.clone(),
                state.queue.clone(),
                state.context.clone(),
                data_dir.to_string(),
                state.game.master_context.clone(),
            ));
        }

        // NavGraphの構築
        for record in state.game.master_context.navm_map.values() {
            state.game.nav_graph.add_navmesh(record);
        }

        // セル EDID の解決: ターゲット種別に応じてスクリプト登録対象のセルを決定
        let cell_edid = match target {
            GameTarget::NewGame { .. } => "Vault101d",
            GameTarget::Cell(edid) => edid.as_str(),
            _ => "",
        };
        state
            .game
            .setup_scripts_for_cell(cell_edid, &state.scene.actors);

        // アクター種別のインタラクト対象を AI へ登録する
        // (登録規則は中核側の共用メソッド。ドア遷移・世界再構築も同じ)。
        state.game.register_interactable_actors_ai();

        if let GameTarget::NewGame {
            intro_movie,
            start_quest,
            start_stage,
        } = &target
        {
            println!("============================================================");
            println!(
                "⚙ ニューゲーム初期化: Quest (FormID: 0x{:08X}), Stage: {}",
                start_quest, start_stage
            );
            println!("============================================================");

            if let Some(intro) = intro_movie {
                let intro_bik = Path::new(data_dir).join(intro);
                if intro_bik.exists() {
                    state
                        .game.vm
                        .play_bink_queue
                        .push(intro_bik.to_string_lossy().to_string());
                }
            }

            let quest_id = fo3_esm::types::FormId(*start_quest);
            state.game.vm.set_stage(quest_id, *start_stage);
        }

        state
    }
}
