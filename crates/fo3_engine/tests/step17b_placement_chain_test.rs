//! Step 17 スライス2 の実 ESM 証拠テスト: スクリプト MoveTo による
//! プレイヤー配置チェーン (クエスト Result Script → テレポート要求 →
//! エンジン解決 → コントローラ適用) が、実データの
//! CG00PlayerStartMarker までプレイヤーを物理的に運ぶことを固定する。
//!
//! 正典:
//! - 原典 MoveTo ワーカー FUN_00528730 (f3_decomp
//!   `f3blk_00520000_o2.cpp`): 移動先は対象 Ref の位置と回転。主体が
//!   プレイヤーの場合は Player()->FUN_007882f0 の専用配置経路を通る。
//! - CG00 (QUST 0x0001F388) ステージ 0 の Result Script は
//!   `player.moveto CG00PlayerStartMarker` を実行する (step17 の
//!   証拠テストで固定済み)。マーカー 0x00039562 の実測:
//!   pos (-5275.8867, -7148.175, 7542.536)、rot (0, 0, π)。
//! - SCDA 経路 (scda.rs idx 158) は移動先を FormID の "{:08X}" 文字列
//!   で渡すため、ローダーは EDID キーと FormID 16進キーの両方で
//!   マーカーを登録する (loader::register_marker)。
//!
//! 実 ESM が無い環境ではスキップする (step14 と同じ方式)。

use std::collections::HashMap;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use fo3_engine::action::{process_teleport_requests, resolve_teleport_destination, PlayerTeleport};
use fo3_engine::loader::register_marker;
use fo3_engine::renderer_backend::RendererBackend;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;
use fo3_esm::reader::EsmEntry;
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::animation::AnimationClip;
use fo3_render::{
    GeometryMorph, GpuTexture, RenderActorInstance, RenderContext, RenderMesh, RenderScene,
};
use fo3_vfs::VfsManager;
use glam::{Mat4, Vec3};

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
/// CG00 クエストの FormID。
const CG00: u32 = 0x0001F388;
/// CG00PlayerStartMarker の FormID。
const PLAYER_START_MARKER: u32 = 0x00039562;
/// PlayerRef の FormID。
const PLAYER_REF: u32 = 0x0000_0014;
/// Vault 101 セルの FormID (マーカー登録のセル帰属用)。
const VAULT101D: u32 = 0x00028138;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn vec_close(a: Vec3, b: Vec3) -> bool {
    close(a.x, b.x) && close(a.y, b.y) && close(a.z, b.z)
}

/// 空のスタブシーン。テレポート消化はアクター探索で `actors_mut` を
/// 触るだけなので、GPU 資源を要するメソッドは呼ばれない。
struct StubScene {
    actors: Vec<RenderActorInstance>,
    meshes: Vec<RenderMesh>,
    ranges: Vec<Range<usize>>,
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

/// 実 ESM から EDID 付き REFR をすべて読み、本番ローダーと同じ
/// `register_marker` で登録する (対象セルの帰属はテスト用に固定)。
fn load_markers(
    path: &Path,
) -> (
    HashMap<String, (Vec3, Vec3)>,
    HashMap<u32, Vec<String>>,
) {
    let mut markers = HashMap::new();
    let mut markers_by_cell = HashMap::new();
    let mut reader = EsmReader::open(path).expect("open esm");
    while let Some(entry) = reader.read_next_entry().expect("read entry") {
        if let EsmEntry::Record(record, subs) = entry {
            if record.type_id == fo3_esm::types::REC_REFR {
                let r = fo3_esm::records::refr::RefrRecord::from_record(&record, &subs)
                    .expect("parse refr");
                if !r.edid.is_empty() {
                    register_marker(
                        &mut markers,
                        &mut markers_by_cell,
                        VAULT101D,
                        record.form_id.0,
                        &r.edid,
                        Vec3::from_array(r.position),
                        Vec3::from_array(r.rotation),
                    );
                }
            }
        }
    }
    (markers, markers_by_cell)
}

/// ヘッドレスに GameState を構築する。プレイヤーのスポーン位置は
/// わざと原点 (誤った位置) に置き、スクリプト配置がそれを上書き
/// することを検証する。
fn build_game(
    master: EsmMasterContext,
    markers: HashMap<String, (Vec3, Vec3)>,
    markers_by_cell: HashMap<u32, Vec<String>>,
) -> GameState {
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::ZERO,
        fo3_physics::RapierPhysicsWorld::new(),
    );
    GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: String::new(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers,
        markers_by_cell,
        refrs_by_cell: HashMap::new(),
        screen_fade_color: [0.0, 0.0, 0.0, 1.0],
        screen_fade_alpha: 0.0,
        frame_count: 0,
        ai: fo3_engine::ai::AiManager::new(),
        combat,
        inventory: fo3_engine::inventory::PlayerInventory::new(),
        interactables: Vec::new(),
        focused_interactable: None,
        refr_bindings: HashMap::new(),
        animators: HashMap::new(),
        player,
        anim,
        streamer: None,
        stream_loader: None,
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    }
}

#[test]
fn cg00_stage0_moveto_places_player_at_start_marker() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let (markers, markers_by_cell) = load_markers(path);
    let mut game = build_game(master, markers, markers_by_cell);
    let mut scene = StubScene {
        actors: Vec::new(),
        meshes: Vec::new(),
        ranges: Vec::new(),
    };

    // 前提: スポーンは原点 (マーカーから遠く離れた誤位置)。
    // コントローラの position はカプセル中心なので足元は -64。
    assert!(vec_close(
        game.player.character_controller.feet_position(),
        Vec3::new(0.0, 0.0, -64.0)
    ));

    // CG00 ステージ 0 の Result Script を実経路で実行する
    // (player.moveto CG00PlayerStartMarker を含む)。
    game.vm.set_stage(FormId(CG00), 0);
    assert!(
        !game.vm.teleport_requests.is_empty(),
        "ステージ 0 の Result Script がテレポート要求を積むこと"
    );

    let mut teleports: Vec<PlayerTeleport> = Vec::new();
    process_teleport_requests(&mut game, &mut scene, &mut teleports);

    // プレイヤー配置はちょうど1件、マーカーの実測位置・回転どおり。
    let marker_pos = Vec3::new(-5275.8867, -7148.175, 7542.536);
    assert_eq!(teleports.len(), 1, "プレイヤー配置要求は1件のみ");
    let tp = &teleports[0];
    assert!(vec_close(tp.position, marker_pos), "配置先: {:?}", tp.position);
    assert!(close(tp.rotation.z, std::f32::consts::PI));

    // 適用: コントローラの足元がマーカー位置に一致する。
    let dest_yaw = game.apply_player_teleport(tp);
    let expected_yaw = std::f32::consts::FRAC_PI_2 - std::f32::consts::PI;
    assert!(close(dest_yaw, expected_yaw));
    assert!(close(game.player.player_camera.yaw, expected_yaw));
    assert!(vec_close(
        game.player.character_controller.feet_position(),
        marker_pos
    ));
    assert!(vec_close(
        game.player.character_controller.position,
        marker_pos + Vec3::new(0.0, 0.0, 64.0)
    ));
    assert!(vec_close(
        game.player.initial_spawn_point,
        marker_pos + Vec3::new(0.0, 0.0, 64.0)
    ));
    assert!(vec_close(
        game.player.player_camera.current_eye,
        marker_pos + Vec3::new(0.0, 0.0, 60.0)
    ));

    // SCDA 形式 (移動先 FormID の16進文字列) でも同じマーカーへ
    // プレイヤーが配置されること。
    game.vm.teleport_requests.push((
        Some(FormId(PLAYER_REF)),
        format!("{:08X}", PLAYER_START_MARKER),
    ));
    let mut teleports2: Vec<PlayerTeleport> = Vec::new();
    process_teleport_requests(&mut game, &mut scene, &mut teleports2);
    assert_eq!(teleports2.len(), 1, "SCDA 形式でもプレイヤー配置が1件");
    assert!(vec_close(teleports2[0].position, marker_pos));
}

#[test]
fn teleport_destination_resolution_covers_edid_hex_and_player_ref() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let (markers, markers_by_cell) = load_markers(path);
    let game = build_game(master, markers, markers_by_cell);

    // EDID キー (テキスト経路)。
    let (pos, _) = resolve_teleport_destination(&game, "CG00DadStartMarker")
        .expect("EDID で解決できること");
    assert!(
        close(pos.x, -5360.3623) && close(pos.y, -7332.082),
        "Dad マーカー: {:?}",
        pos
    );
    let dad_pos = pos;

    // FormID 16進キー (SCDA 経路)。大文字小文字を問わない。
    let (pos2, _) = resolve_teleport_destination(&game, "0003A17B")
        .expect("16進キーで解決できること");
    assert!(vec_close(pos2, dad_pos));
    let (pos3, _) = resolve_teleport_destination(&game, "0003a17b")
        .expect("小文字16進キーで解決できること");
    assert!(vec_close(pos3, dad_pos));

    // 移動先 = プレイヤー参照: プレイヤーの現在位置 (原点スポーンの
    // 足元) へ解決される。原典では対象 Ref の位置を読むため。
    let (ppos, _) = resolve_teleport_destination(&game, "00000014")
        .expect("プレイヤー参照が移動先として解決できること");
    assert!(
        vec_close(ppos, Vec3::new(0.0, 0.0, -64.0)),
        "プレイヤー位置: {:?}",
        ppos
    );

    // 存在しない移動先は None。
    assert!(resolve_teleport_destination(&game, "NoSuchMarkerXYZ").is_none());
}
