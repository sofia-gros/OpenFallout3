//! Step 19/21 ドライブテスト: CG01 ステージ 72 以降 → CG02 (10 歳の
//! 誕生日) → CG03 (GOAT) → CG04 (脱出) → Vault 101 出口ドア遷移 →
//! 屋外セル到達までを、本番フレーム節の連鎖で一気に駆動する回帰
//! テスト (早期リリース条件「Vault 101 脱出までバグなく進む」の
//! ゲームプレイ軸の背骨)。
//!
//! 駆動方式は step19_cg01_dad_anim_test と同じ手組みフレーム節
//! (`GameState::update` の丸ごと駆動は S-CG01DAD-7 の RSS 増大を
//! 回避するため使わない)。プレイヤー操作は本番 API で行う:
//! - 会話: `action::perform_interact` が返す `DialogState` を
//!   `advance_with_vm` で進める (選択は INFO FormID 指定)。
//! - 作動: `action::perform_interact` (ドア遷移は `TeleportDoor` を
//!   受けて殻側 `handle_door_transition` と同じ手順でシーンを置換)。
//! - 攻撃: `action::perform_player_attack`。
//!
//! 検出機構が存在しない箇所は「シミュレーション点」として明示し、
//! 実行自体は本番の SCDA 実行器 (`ScriptVm::execute_scpt_block`) で
//! 行う (ブロックの中身は本番コード、入口の検出だけが欠けている):
//! - トリガー体積への侵入検出 (エンジンにトリガー系が無い。
//!   S-COL-1 の体積変形バグも同根)。
//! - OnHitWith の発火 (戦闘の命中解決から一切発火されない)。
//! - フォースグリートの開始 (Dialogue パッケージ到着時に会話を
//!   開く機構が無い。開始後は本番の perform_interact 会話を使う)。
//!
//! 世界構築は GPU 不要のリグで行う: セルの配置・インタラクト
//! 対象・アクターの実体は実レコードから組み立て、描画専用の
//! メッシュ／アニメーション適用節だけを省く (ゲームプレイ軸の
//! 駆動が対象のため)。実データの無い環境ではスキップする。
//! 注: 本 VM イメージには Vulkan ICD が存在せず、実シーンを
//! 使う Dad テスト方式は本環境では起動できない (検証済み:
//! /usr/share/vulkan/icd.d 不在、apt は egress 403 で不可)。
//! そのため本リグは同じ本番フレーム節を GPU 不要の実体で回す。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fo3_esm::{EsmMasterContext, FormId, RefrRecord};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::{RenderActorInstance, RenderScene, SkeletonPose};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::action::InteractRequest;
use fo3_engine::interact::{
    find_focused_by_raycast, find_focused_interactable, InteractableKind, InteractableObject,
    F_ACTIVATE_PICK_LENGTH,
};
use fo3_engine::player::{camera_node_pose, PlayerActor};
use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::ui::dialog::{DialogChoice, DialogState};
use fo3_engine::GameState;

fn data_dir() -> String {
    std::env::var("FO3_DATA_DIR")
        .unwrap_or_else(|_| "/home/hatch/workspace/openfallout3/game-data".to_string())
}
fn esm_dir() -> String {
    std::env::var("FO3_DATA_DIR")
        .unwrap_or_else(|_| "/home/hatch/workspace/openfallout3/p12-6-scratch/esm".to_string())
}
fn esm_path() -> String {
    format!("{}/Fallout3.esm", esm_dir())
}

const PLAYER: FormId = FormId(0x0000_0014);
const CG00: FormId = FormId(0x0001_F388);
const CG01: FormId = FormId(0x0001_4E83);
const CG02: FormId = FormId(0x0001_4E84);
const CG03: FormId = FormId(0x0001_4E85);
const CG04: FormId = FormId(0x0001_4E86);

/// CG01 Dad の配置参照 (実データ実測)。
const CG01_DAD_REF: FormId = FormId(0x0002_EA4D);
/// CG01DadStartMarker の配置位置 (REFR 0x0002EA4E、実データ実測)。
const DAD_START_POS: Vec3 = Vec3::new(-2601.1814, -5426.611, 7424.0);
/// CG02PlayerStartMarker の配置位置 (REFR 0x00030768、実データ実測)。
const CG02_START_POS: Vec3 = Vec3::new(1888.6, -10361.8, 7552.0);
/// 移動層の歩行速度 (update_actors の既存定数、S14-5 台帳の対象)。
const WALK_SPEED: f32 = 60.0;
/// フレーム刻み (秒)。
const DT: f32 = 0.05;



fn build_vfs() -> VfsManager {
    // 本番の Data ディレクトリと同じく、音声・Misc を含む全 BSA
    // を載せる。Voices を欠くと台詞の長さが推定値になり、会話の
    // 時間窓 (ステージ結果が doTalk を落とすまでの間) を外して
    // 連鎖が止まる (実測: CG01 ステージ 16 の 1F3DE → 1F3DD)。
    let mut vfs = VfsManager::new();
    let dd = data_dir();
    let meshes_p = format!("{dd}/Fallout - Meshes.bsa");
    let textures_p = format!("{dd}/Fallout - Textures.bsa");
    let voices_p = format!("{dd}/Fallout - Voices.bsa");
    let misc_p = format!("{dd}/Fallout - Misc.bsa");
    let meshes = fo3_bsa::BsaArchive::open(Path::new(&meshes_p)).expect("open meshes bsa");
    vfs.add_bsa(meshes);
    let textures =
        fo3_bsa::BsaArchive::open(Path::new(&textures_p)).expect("open textures bsa");
    vfs.add_bsa(textures);
    if Path::new(&voices_p).exists() {
        let voices =
            fo3_bsa::BsaArchive::open(Path::new(&voices_p)).expect("open voices bsa");
        vfs.add_bsa(voices);
    }
    if Path::new(&misc_p).exists() {
        let misc = fo3_bsa::BsaArchive::open(Path::new(&misc_p)).expect("open misc bsa");
        vfs.add_bsa(misc);
    }
    vfs
}

/// 一定回数の is_empty 照会の後に終了する疑似ボイス Sink。
struct FakeSink {
    calls_left: Mutex<i32>,
}

impl fo3_engine::sound::PlaybackHandle for FakeSink {
    fn is_empty(&self) -> bool {
        let mut n = self.calls_left.lock().unwrap();
        *n -= 1;
        *n <= 0
    }
    fn stop(&self) {}
    fn set_volume(&self, _volume: f32) {}
}

struct VoiceOutput;

impl SoundOutput for VoiceOutput {
    fn play_sound_file(
        &mut self,
        _rel_path: &str,
        _vfs: &mut VfsManager,
        is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        if is_voice {
            Some((
                None,
                Arc::new(FakeSink {
                    calls_left: Mutex::new(40),
                }),
            ))
        } else {
            None
        }
    }
}

/// セル内の配置を EDID / ベース EDID から引くための索引
/// (実データの読み取り専用。エンジン側の解決表とは独立)。
struct RefIndex {
    /// REFR FormID → レコード。
    by_id: HashMap<FormId, RefrRecord>,
    /// ベース EDID → REFR FormID 群。
    by_base_edid: HashMap<String, Vec<FormId>>,
    /// セル EDID → (セルレコード, 配置列)。
    cells: HashMap<String, (fo3_esm::CellRecord, Vec<RefrRecord>)>,
    /// 出口ドア (0x00018612) を含む屋外セル (CG04 完了の到達点)。
    exit_cell: Option<(
        fo3_esm::CellRecord,
        Vec<RefrRecord>,
        Option<fo3_esm::WorldRecord>,
    )>,
}

impl RefIndex {
    fn build(master: &EsmMasterContext, cell_edids: &[&str]) -> Self {
        let mut by_id = HashMap::new();
        let mut by_base_edid: HashMap<String, Vec<FormId>> = HashMap::new();
        let rev: HashMap<FormId, String> = master
            .edid_map
            .iter()
            .map(|(e, id)| (*id, e.clone()))
            .collect();
        let esm_p = esm_path();
        let mut reader = fo3_esm::EsmReader::open(Path::new(&esm_p)).expect("open esm");
        let mut cells = HashMap::new();
        for edid in cell_edids {
            let (cell, refrs, _) = reader
                .find_cell_by_edid(edid)
                .expect("find cell")
                .unwrap_or_else(|| panic!("cell {edid} が見つからない"));
            for r in &refrs {
                if let Some(base_edid) = rev.get(&r.base_object) {
                    by_base_edid
                        .entry(base_edid.clone())
                        .or_default()
                        .push(r.form_id);
                }
                by_id.insert(r.form_id, r.clone());
            }
            cells.insert(edid.to_string(), (cell, refrs));
        }
        // 出口ドアを含む屋外セル (Wasteland グリッドセル)。
        let exit_cell = reader
            .find_cell_containing_refr(FormId(0x0001_8612))
            .ok()
            .flatten()
            .map(|(cell, refrs, _land, world)| {
                for r in &refrs {
                    if let Some(base_edid) = rev.get(&r.base_object) {
                        by_base_edid
                            .entry(base_edid.clone())
                            .or_default()
                            .push(r.form_id);
                    }
                    by_id.insert(r.form_id, r.clone());
                }
                (cell, refrs, world)
            });
        Self {
            by_id,
            by_base_edid,
            cells,
            exit_cell,
        }
    }

    /// 配置が初期状態で有効か (XESP 連動を辿る、本番ローダの
    /// refr_enabled と同じ規則)。
    fn refr_enabled(&self, id: FormId) -> bool {
        fn inner(
            idx: &RefIndex,
            id: FormId,
            depth: u32,
        ) -> bool {
            let Some(r) = idx.by_id.get(&id) else {
                return true;
            };
            if let Some(xesp) = r.enable_parent {
                if depth >= 16 {
                    return true;
                }
                let parent = inner(idx, xesp.parent, depth + 1);
                if xesp.flags & 0x01 != 0 {
                    !parent
                } else {
                    parent
                }
            } else {
                !r.initially_disabled()
            }
        }
        inner(self, id, 0)
    }

    /// ベース EDID から配置を 1 件引く (同名が複数ある場合は先頭)。
    fn refr_of_base(&self, base_edid: &str) -> Option<FormId> {
        self.by_base_edid.get(base_edid)?.first().copied()
    }

    /// テレポート先ドアを含む配置を引く (ドア遷移の入口特定用)。
    fn door_leading_to(&self, dest_door: FormId) -> Option<FormId> {
        self.by_id
            .values()
            .find(|r| r.teleport.as_ref().map(|t| t.dest_door) == Some(dest_door))
            .map(|r| r.form_id)
    }

    /// from セル内にある、to セルへつながるドアを返す
    /// (宛先ドアが to セルの配置一覧に含まれるもので判定)。
    fn door_between(&self, from_edid: &str, to_edid: &str) -> Option<FormId> {
        let (_, from_refrs) = self.cells.get(from_edid)?;
        let (_, to_refrs) = self.cells.get(to_edid)?;
        let to_ids: std::collections::HashSet<FormId> =
            to_refrs.iter().map(|r| r.form_id).collect();
        from_refrs
            .iter()
            .find(|r| {
                r.teleport
                    .as_ref()
                    .map(|t| to_ids.contains(&t.dest_door))
                    .unwrap_or(false)
            })
            .map(|r| r.form_id)
    }
}

struct Rig {
    game: GameState,
    scene: RenderScene,
    output: VoiceOutput,
    refs: RefIndex,
    /// ダミーアクター用の共有スケルトン (変換保持専用)。
    skeleton: Arc<NifFile>,
    /// 本番殻が毎フレーム進めるメッセージタイマー (TNAM 自動消去)。
    message_timer: fo3_engine::message_timer::MessageTimer,
    /// 現在セルの配置列 (実体化同期の対象)。
    current_refrs: Vec<RefrRecord>,
    /// 強制挨拶を生成フレーム内に挨拶のみで消費するか
    /// (本番の殻は生成と同フレームに割り込み表示する。
    /// CG02 章以降で有効化する。F-10 参照)。
    drain_greetings: bool,
}


/// InteractRequest の種別名 (Debug 未実装のため判別用)。
fn req_kind(req: &InteractRequest) -> &'static str {
    match req {
        InteractRequest::None => "None",
        InteractRequest::DoorTransition(_) => "DoorTransition",
        InteractRequest::OpenDialog(_) => "OpenDialog",
        InteractRequest::OpenTerminal { .. } => "OpenTerminal",
        InteractRequest::OpenLockpick(_) => "OpenLockpick",
        InteractRequest::OpenHacking { .. } => "OpenHacking",
        InteractRequest::OpenContainer(_) => "OpenContainer",
    }
}

fn empty_scene() -> RenderScene {
    RenderScene {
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
    }
}

/// 変換だけを持つ軽量アクター実体 (描画メッシュは持たない)。
/// 位置・回転を読む本番節 (AI 評価、実位置同期、経路追従、
/// テレポート消化) は実シーンのアクターと同一に振る舞う。
fn dummy_actor(
    skeleton: &Arc<NifFile>,
    refr: &RefrRecord,
    name: String,
    pos: Vec3,
) -> RenderActorInstance {
    let mut transform = NiTransform::from_euler_xyz(
        pos,
        Vec3::from(refr.rotation),
        refr.scale,
    );
    transform.translation = pos;
    RenderActorInstance {
        form_id: refr.form_id.0,
        base_id: refr.base_object.0,
        cell_id: None,
        name,
        world_transform: transform,
        skeleton_nif: skeleton.clone(),
        parts: Vec::new(),
        anim_player: None,
        kf_nif: None,
        sequence_manager: None,
        blend_from: None,
        blend_total: 0.3,
        anim_pose: SkeletonPose::default(),
        post_head_override: None,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        face_weights: Default::default(),
    }
}

/// 配置からインタラクト対象を組み立てる (本番ローダの
/// loader/cell.rs + loader/interactable.rs の分類規則の複製。
/// GPU 構築を伴わない部分のみ)。
fn build_interactable(
    master: &EsmMasterContext,
    refr: &RefrRecord,
    cell_id: u32,
) -> Option<InteractableObject> {
    use fo3_esm::types::{
        REC_ACTI, REC_ALCH, REC_ARMO, REC_BOOK, REC_CONT, REC_DOOR, REC_MISC, REC_TACT,
        REC_TERM, REC_WEAP,
    };
    let pos = Vec3::from(refr.position);
    let is_actor = master.npc_map.contains_key(&refr.base_object)
        || master.creature_map.contains_key(&refr.base_object);
    if is_actor {
        let name = master
            .npc_map
            .get(&refr.base_object)
            .and_then(|n| n.full_name.clone())
            .or_else(|| {
                master
                    .creature_map
                    .get(&refr.base_object)
                    .map(|c| c.name.clone())
            })
            .unwrap_or_else(|| refr.edid.clone());
        return Some(InteractableObject {
            cell_id: Some(cell_id),
            form_id: refr.form_id.0,
            base_id: refr.base_object.0,
            edid: refr.edid.clone(),
            name,
            position: pos,
            height: 125.0,
            radius: 45.0,
            kind: InteractableKind::Actor {
                form_id: refr.form_id.0,
                base_form_id: refr.base_object.0,
                is_dead: false,
            },
        });
    }
    let info = master.model_map.get(&refr.base_object)?;
    let (kind, height, radius) = if refr.teleport.is_some() || info.record_type == REC_DOOR {
        (
            InteractableKind::Door {
                teleport: refr.teleport.clone(),
                lock: refr.lock,
                is_open: false,
            },
            140.0,
            50.0,
        )
    } else if info.record_type == REC_CONT {
        (
            InteractableKind::Container {
                form_id: refr.base_object.0,
                lock: refr.lock,
                is_open: false,
            },
            60.0,
            45.0,
        )
    } else if info.record_type == REC_ALCH
        || info.record_type == REC_WEAP
        || info.record_type == REC_ARMO
        || info.record_type == REC_BOOK
        || info.record_type == REC_MISC
    {
        (
            InteractableKind::Item {
                form_id: refr.base_object.0,
            },
            20.0,
            35.0,
        )
    } else if info.record_type == REC_TERM {
        (
            InteractableKind::Terminal {
                form_id: refr.base_object.0,
                lock: refr.lock,
            },
            80.0,
            40.0,
        )
    } else if info.record_type == REC_ACTI || info.record_type == REC_TACT {
        (
            InteractableKind::Activator {
                form_id: refr.base_object.0,
            },
            100.0,
            45.0,
        )
    } else {
        return None;
    };
    let name = if !refr.edid.is_empty() {
        refr.edid.clone()
    } else {
        info.edid.clone()
    };
    Some(InteractableObject {
        cell_id: Some(cell_id),
        form_id: refr.form_id.0,
        base_id: refr.base_object.0,
        edid: refr.edid.clone(),
        name,
        position: pos,
        height,
        radius,
        kind,
    })
}

/// GPU 不要リグで Vault101d の世界を構築する。GameState の
/// 部品構成は本番初期ロードと同じ (VM 初期化、ディスパッチャ
/// 登録、AI、音声)。シーン実体は実レコードから組み立てる。
fn build_rig() -> Option<Rig> {
    let esm_p = esm_path();
    let meshes_p = format!("{}/Fallout - Meshes.bsa", data_dir());
    if !Path::new(&esm_p).exists() || !Path::new(&meshes_p).exists() {
        eprintln!("実データが無いためスキップ");
        return None;
    }
    let order = fo3_esm::LoadOrder::discover(Path::new(&esm_dir())).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");
    let refs = RefIndex::build(
        &master,
        &[
            "Vault101d",
            "Vault101b",
            "Vault101a",
            "Vault101Reactor",
            "Vault101Exterior",
        ],
    );
    let master = Arc::new(master);

    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let target = GameTarget::Cell("Vault101d".to_string());
    let anim = fo3_engine::anim::AnimState::new(&target, &mut build_vfs());
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(-2582.588, -5798.251, 7424.0 + 64.0),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    let game = GameState {
        vm,
        dispatcher,
        master_context: master,
        vfs: build_vfs(),
        data_dir: esm_dir(),
        nav_graph: fo3_navigation::NavGraph::new(),
        markers: HashMap::new(),
        markers_by_cell: HashMap::new(),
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
        sound_engine: SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    };
    let mut game = game;
    for record in game.master_context.navm_map.values() {
        game.nav_graph.add_navmesh(record);
    }

    // GPU 不要のプレイヤーアクター (Dad テストと同じ手法)。
    let skeleton = {
        let bytes = game
            .vfs
            .read("meshes\\characters\\_1stperson\\skeleton.nif")
            .expect("1stperson skeleton");
        let skel = NifFile::read(&mut Cursor::new(bytes)).expect("parse skeleton");
        let bind = camera_node_pose(
            &skel,
            &SkeletonPose::default(),
            &NiTransform::default(),
            "Camera1st",
        )
        .expect("Camera1st node")
        .world_position
        .z;
        let mut actor =
            PlayerActor::new(Vec3::ZERO, 0.0, &mut game.vfs, 0, None, Vec::new(), Vec::new());
        actor.camera_bind_height = bind;
        actor.set_scale(1.0);
        game.player.player_actor = Some(actor);
        Arc::new(skel)
    };

    let mut rig = Rig {
        game,
        scene: empty_scene(),
        output: VoiceOutput,
        refs,
        skeleton,
        message_timer: Default::default(),
        current_refrs: Vec::new(),
        drain_greetings: false,
    };
    let (cell, refrs) = rig
        .refs
        .cells
        .get("Vault101d")
        .expect("Vault101d セル")
        .clone();
    rig.install_cell(&cell, &refrs, None);
    Some(rig)
}

/// 遷移先ドアを含むセルと所属ワールドスペースを逆引きする
/// (殻側 `fo3_game::action::door::resolve_dest_cell` と同じ手順)。
fn resolve_dest_cell(
    dest_door: FormId,
) -> Option<(fo3_esm::CellRecord, Option<fo3_esm::WorldRecord>)> {
    let order = fo3_esm::LoadOrder::discover(Path::new(&esm_dir())).ok()?;
    let origin = order.origin_of(dest_door)?;
    let info = order.plugins().get(origin)?;
    let local = fo3_engine::loader::localize_id(&order, origin, dest_door)?;
    let mut reader = fo3_esm::EsmReader::open(&info.path).ok()?;
    let (mut cell, _, _, mut parent_world) = match reader.find_cell_containing_refr(local) {
        Ok(Some(found)) => found,
        _ => return None,
    };
    let g = |id: FormId| order.globalize(origin, id).unwrap_or(id);
    cell.form_id = g(cell.form_id);
    if let Some(world) = &mut parent_world {
        world.form_id = g(world.form_id);
        world.parent_world = world.parent_world.map(g);
        world.climate = world.climate.map(g);
        world.water = world.water.map(g);
    }
    Some((cell, parent_world))
}

impl Rig {
    /// 本番フレームの節を本番順序で 1 フレーム分駆動する
    /// (Dad テストの frame に、実位置同期の節を追加したもの。
    /// 同期は本番 `GameState::update` 内の呼び出し位置と同じく
    /// AI 評価の直前)。
    fn frame(&mut self) {
        let mut player_teleports = Vec::new();
        fo3_engine::action::process_teleport_requests(
            &mut self.game,
            &mut self.scene,
            &mut player_teleports,
        );
        for tp in &player_teleports {
            self.game.apply_player_teleport(tp);
        }
        fo3_engine::action::process_activation_requests(&mut self.game, &mut self.scene);
        fo3_engine::action::process_package_requests(
            &mut self.game,
            &mut self.scene,
            None,
            None,
        );
        fo3_engine::action::process_playgroup_requests(&mut self.game, &mut self.scene);

        self.game.sync_script_ref_positions(&self.scene);

        let mut actor_positions = HashMap::new();
        for actor in self.scene.actors.iter() {
            actor_positions.insert(FormId(actor.form_id), actor.world_transform.translation);
        }
        // 本番 GameState::update と同じく、プレイヤー位置を
        // AI 評価の位置表へ入れる (対象 = プレイヤーの
        // Dialogue / Follow パッケージ解決のため)。
        actor_positions.insert(
            FormId(0x14),
            self.game.player.character_controller.feet_position(),
        );
        self.game.ai.update(
            &mut self.game.vm,
            &self.game.master_context,
            &self.game.nav_graph,
            &actor_positions,
        );
        self.game.dispatch_package_completions();
        // Dialogue パッケージの会話開始 (S-NPC-12、本番
        // GameState::update が完了通知の直後に呼ぶのと同じ点)。
        self.game.dispatch_dialogue_starts(&self.scene);
        if self.drain_greetings {
            self.drain_pending_dialog_greetings();
        }
        // 描画節 (パッケージ Idle / ロコモーションのクリップ適用)
        // は GPU 不要リグでは省く。ステージ・会話・パッケージの
        // 論理状態は AI 側にあり、クリップ適用は読み手を持たない。

        self.game.sound_engine.update(
            DT,
            &mut self.game.vm,
            &self.game.master_context,
            &mut self.game.vfs,
            &mut self.output,
        );
        // 本番殻の毎フレーム節: ボタン無し+TNAM メッセージの自動
        // 消去。これを欠くと show_messages が滞留し、
        // open_menu_type が恒常的に MenuMode を返して全 GameMode
        // ブロックが止まる (実測: CG01 ステージ 12 で Dad の
        // 会話連鎖が停止した)。
        self.game.update_message_timer(&mut self.message_timer, DT);
        self.follow_paths();
        // 本番 GameState::update と同じく、アクター種別の
        // インタラクト対象位置をシーンの現在位置へ同期する
        // (射撃命中判定が読む表のため)。
        for obj in &mut self.game.interactables {
            if matches!(obj.kind, InteractableKind::Actor { .. }) {
                if let Some(actor) =
                    self.scene.actors.iter().find(|a| a.form_id == obj.form_id)
                {
                    obj.position = actor.world_transform.translation;
                }
            }
        }
        // 本番 GameState::update のフォーカス判定 (視線レイ
        // キャスト + 幾何フォールバック) と同じ手順 (F-21)。
        // これを欠くと focused_interactable が activate() の
        // 手動設定のまま陳腐化し、近接攻撃が会話相手など
        // 無関係なアクターを殴り続ける (run69 実測: CG04 の
        // ローチ戦で Butch がフォーカス残留のまま死亡)。
        {
            let eye = self.game.player.player_camera.current_eye;
            let forward = self.game.player.player_camera.forward_vector();
            let ray_hit = self.game.player.physics().cast_ray_interaction(
                eye,
                forward,
                F_ACTIVATE_PICK_LENGTH,
            );
            let mut new_focus =
                find_focused_by_raycast(ray_hit, &self.game.interactables).cloned();
            if new_focus.is_none() && ray_hit.is_none() {
                new_focus = find_focused_interactable(
                    eye,
                    forward,
                    &self.game.interactables,
                    F_ACTIVATE_PICK_LENGTH,
                )
                .cloned();
            }
            self.game.focused_interactable = new_focus;
        }
        // 本番 update と同じく chargen メニューのイベントを消化する
        // (ssbmp による SPECIAL 本の開始はここで開く)。
        self.game.chargen_menu.poll_events(&mut self.game.vm);
        self.complete_chargen_tags();
        self.game.update_scripts(DT);
        self.sync_world_objects();
    }

    /// セルを現在の世界として据える (本番ローダの出力置換に
    /// 相当する GPU 不要版)。マーカー・配置台帳・インタラクト
    /// 対象・アクター実体・AI 配置表・スクリプト接続を実
    /// レコードから組み立てる。
    fn install_cell(
        &mut self,
        cell: &fo3_esm::CellRecord,
        refrs: &[RefrRecord],
        world: Option<&fo3_esm::WorldRecord>,
    ) {
        self.scene = empty_scene();
        self.current_refrs = refrs.to_vec();
        self.game.current_cell = Some(cell.clone());
        self.game.focused_interactable = None;
        self.game.animators.clear();
        self.game.refr_bindings.clear();

        let mut markers = HashMap::new();
        let mut markers_by_cell = HashMap::new();
        let mut refr_positions: Vec<(u32, [f32; 3])> = Vec::new();
        for r in refrs {
            refr_positions.push((r.form_id.0, r.position));
            if !r.edid.is_empty() && self.refs.refr_enabled(r.form_id) {
                fo3_engine::loader::register_marker(
                    &mut markers,
                    &mut markers_by_cell,
                    cell.form_id.0,
                    r.form_id.0,
                    &r.edid,
                    Vec3::from(r.position),
                    Vec3::from(r.rotation),
                );
            }
        }
        self.game.markers = markers;
        self.game.markers_by_cell = markers_by_cell;
        self.game.refrs_by_cell = HashMap::from([(
            cell.form_id.0,
            refrs.iter().map(|r| r.form_id.0).collect::<Vec<u32>>(),
        )]);
        self.game.ai.replace_refr_positions(&refr_positions);

        self.game.interactables = refrs
            .iter()
            .filter(|r| self.refs.refr_enabled(r.form_id))
            .filter_map(|r| build_interactable(&self.game.master_context, r, cell.form_id.0))
            .collect();
        for r in refrs {
            if !self.refs.refr_enabled(r.form_id) {
                continue;
            }
            let is_actor = self.game.master_context.npc_map.contains_key(&r.base_object)
                || self.game.master_context.creature_map.contains_key(&r.base_object);
            if is_actor {
                let name = self
                    .game
                    .master_context
                    .npc_map
                    .get(&r.base_object)
                    .and_then(|n| n.full_name.clone())
                    .unwrap_or_else(|| r.edid.clone());
                self.scene.actors.push(dummy_actor(
                    &self.skeleton,
                    r,
                    name,
                    Vec3::from(r.position),
                ));
            }
        }

        let target = match world {
            Some(w) => {
                let mut streamer = fo3_engine::streamer::WorldStreamer::new(
                    w.edid.clone(),
                    fo3_engine::streamer::EXTERIOR_LOAD_RADIUS,
                );
                if let Some(grid) = cell.grid {
                    streamer.register_grid_cells(grid, &[cell.form_id.0]);
                }
                self.game.streamer = Some(streamer);
                GameTarget::World(w.edid.clone(), cell.grid)
            }
            None => {
                self.game.streamer = None;
                GameTarget::Cell(cell.edid.clone())
            }
        };
        self.game.anim = fo3_engine::anim::AnimState::new(&target, &mut self.game.vfs);
        let edid = match &target {
            GameTarget::Cell(e) => e.clone(),
            _ => String::new(),
        };
        self.game.setup_scripts_for_cell(&edid, &self.scene.actors);
        self.game.register_interactable_actors_ai();
    }

    /// 実体化同期の GPU 不要版: VM の有効／無効集合と初期
    /// 有効状態から、現在セルのアクター実体とインタラクト
    /// 対象の有無を毎フレーム合わせる (本番
    /// sync_refr_materialization のゲームプレイ相当部分)。
    fn sync_world_objects(&mut self) {
        let refrs = self.current_refrs.clone();
        for r in &refrs {
            let fid = r.form_id;
            // 実効状態は本番 VM の導出 (初期種付け + スクリプト
            // Enable/Disable + XESP 連動) を正とする。
            let desired = !self.game.vm.effective_disabled(fid)
                || self.game.vm.enabled_objects.contains(&fid);
            let is_actor = self.game.master_context.npc_map.contains_key(&r.base_object)
                || self.game.master_context.creature_map.contains_key(&r.base_object);
            let in_scene = self.scene.actors.iter().any(|a| a.form_id == fid.0);
            if is_actor {
                if desired && !in_scene {
                    let pos = self
                        .game
                        .ai
                        .pending_moveto
                        .remove(&fid)
                        .map(|(p, _, _)| p)
                        .unwrap_or_else(|| Vec3::from(r.position));
                    let name = self
                        .game
                        .master_context
                        .npc_map
                        .get(&r.base_object)
                        .and_then(|n| n.full_name.clone())
                        .unwrap_or_else(|| r.edid.clone());
                    self.scene
                        .actors
                        .push(dummy_actor(&self.skeleton, r, name, pos));
                    if !self.game.ai.actors.contains_key(&fid) {
                        self.game
                            .ai
                            .register_actor(fid, r.base_object, &self.game.master_context);
                    }
                } else if !desired && in_scene && !self.game.ai.is_dead(fid) {
                    self.scene.actors.retain(|a| a.form_id != fid.0);
                }
            }
            let in_interactables = self
                .game
                .interactables
                .iter()
                .any(|o| o.form_id == fid.0);
            if desired && !in_interactables {
                if let Some(obj) = build_interactable(
                    &self.game.master_context,
                    r,
                    self.game.current_cell.as_ref().map(|c| c.form_id.0).unwrap_or(0),
                ) {
                    self.game.interactables.push(obj);
                }
            } else if !desired && in_interactables {
                self.game.interactables.retain(|o| o.form_id != fid.0);
            }
        }

        // セル跨ぎ MoveTo の実体化 (F-25、本番
        // sync_refr_materialization の 1.5 節と同じ規則):
        // 移動先が現在セルで保留中の常駐アクターを、常駐
        // 配置の正本から現在セルへ構築する。
        let cell_id = self
            .game
            .current_cell
            .as_ref()
            .map(|c| c.form_id.0)
            .unwrap_or(0);
        let relocated: Vec<FormId> = self
            .game
            .ai
            .pending_moveto
            .iter()
            .filter(|(_, (_, _, c))| *c == cell_id)
            .map(|(fid, _)| *fid)
            .collect();
        for fid in relocated {
            if self.scene.actors.iter().any(|a| a.form_id == fid.0) {
                continue;
            }
            if self.game.vm.effective_disabled(fid) {
                continue;
            }
            let Some(rec) = self
                .game
                .master_context
                .persistent_refr_map
                .get(&fid)
                .cloned()
            else {
                continue;
            };
            let pos = self
                .game
                .ai
                .pending_moveto
                .remove(&fid)
                .map(|(p, _, _)| p)
                .unwrap_or_else(|| Vec3::from(rec.position));
            let name = self
                .game
                .master_context
                .npc_map
                .get(&rec.base_object)
                .and_then(|n| n.full_name.clone())
                .unwrap_or_else(|| rec.edid.clone());
            self.scene
                .actors
                .push(dummy_actor(&self.skeleton, &rec, name, pos));
            if !self.game.ai.actors.contains_key(&fid) {
                self.game
                    .ai
                    .register_actor(fid, rec.base_object, &self.game.master_context);
            }
            if !self.game.interactables.iter().any(|o| o.form_id == fid.0) {
                if let Some(obj) =
                    build_interactable(&self.game.master_context, &rec, cell_id)
                {
                    self.game.interactables.push(obj);
                }
            }
        }
    }

    /// 経路追従 (update_actors の移動節と同一の計算の複製、Dad
    /// テストと同じ)。
    fn follow_paths(&mut self) {
        for actor in self.scene.actors.iter_mut() {
            let fid = FormId(actor.form_id);
            if self.game.ai.is_dead(fid) {
                continue;
            }
            let Some(ai_state) = self.game.ai.actors.get_mut(&fid) else {
                continue;
            };
            let Some(path) = &ai_state.current_path else {
                continue;
            };
            if ai_state.path_target_index < path.points.len() {
                let target_pos = path.points[ai_state.path_target_index];
                let current_pos = actor.world_transform.translation;
                let dir = target_pos - current_pos;
                let dist = dir.length();
                if dist < 10.0 {
                    ai_state.path_target_index += 1;
                } else {
                    let move_dist = (WALK_SPEED * DT).min(dist);
                    let move_dir = dir / dist;
                    actor.world_transform.translation += move_dir * move_dist;
                    let yaw =
                        move_dir.y.atan2(move_dir.x) - std::f32::consts::FRAC_PI_2;
                    actor.world_transform.rotation = glam::Mat3::from_rotation_z(yaw);
                }
            } else {
                ai_state.path_exhausted = true;
                ai_state.current_path = None;
            }
        }
    }

    /// 表示中メッセージ先頭が「ボタン無し」なら、プレイヤーが
    /// 決定キーで閉じたものとして取り除く (本番殻 window_input
    /// の規則: ボタン付きは Digit キー、ボタン無し・解決不能は
    /// 決定キーで閉じ、GetButtonPressed へは通知しない)。
    /// ボタン付き (GetButtonPressed で選択を読まれるもの) は
    /// 章側が明示的に選ぶため、ここでは触らない。
    fn auto_dismiss_buttonless(&mut self) {
        let Some(front) = self.game.vm.show_messages.first().cloned() else {
            return;
        };
        let buttons = self
            .game
            .master_context
            .edid_map
            .get(&front)
            .and_then(|id| self.game.master_context.mesg_map.get(id))
            .map(|m| m.buttons.len())
            .unwrap_or(0);
        if buttons == 0 {
            println!("プレイヤーがメッセージを閉じる: {front}");
            self.dismiss_message(None);
        }
    }

    /// 条件が成立するまでフレームを回す。成立したら true。
    /// 待ちの間、ボタン無しメッセージはプレイヤーが随時閉じる。
    fn run_until(&mut self, max_frames: usize, cond: impl Fn(&Rig) -> bool) -> bool {
        for _ in 0..max_frames {
            if cond(self) {
                return true;
            }
            self.auto_dismiss_buttonless();
            self.frame();
        }
        cond(self)
    }

    /// 指定フレーム数だけ無条件に回す。
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame();
        }
    }

    /// タグページ (CharGenTags) が開いていれば、プレイヤー相当の
    /// 操作で完了させる (リグ側の入力シミュレーション点)。
    ///
    /// 原典では SetTagSkills のメニューをプレイヤーが確定する
    /// まで MenuMode (1048) で GameMode が止まるのが正規の
    /// 挙動であり、保留ステージスクリプトの消化も GameMode
    /// 節でしか進まない。run62 の実測診断: ページを開いた
    /// まま放置すると CG03 ステージ 90 の結果エントリが
    /// pending_stage_scripts に滞留し (runTimer 未設定)、
    /// 終了タイマーが永遠に発火しなかった (F-16)。
    /// 選択はスクリプトが SetPlayerTagSkill で指定済みの
    /// 既定を引き継ぎ、不足分は先頭の未選択行から埋める
    /// (進行に影響しない範囲のプレイヤー選択)。
    fn complete_chargen_tags(&mut self) {
        use fo3_engine::chargen_menu::ChargenMode;
        for _ in 0..64 {
            let snapshot = match &self.game.chargen_menu.mode {
                ChargenMode::CharGenTags(tags) => Some((
                    tags.is_complete(),
                    tags.cursor,
                    tags.skills.clone(),
                    tags.selected.clone(),
                )),
                _ => None,
            };
            let Some((complete, cursor, skills, selected)) = snapshot else {
                return;
            };
            if complete {
                if cursor >= skills.len() {
                    self.game.chargen_menu.activate(&mut self.game.vm);
                    return;
                }
                self.game.chargen_menu.cursor_down();
            } else {
                let target = skills
                    .iter()
                    .position(|av| !selected.contains(av))
                    .unwrap_or(0);
                if cursor == target {
                    self.game.chargen_menu.activate(&mut self.game.vm);
                } else {
                    self.game.chargen_menu.cursor_down();
                }
            }
        }
    }

    fn stage(&self, q: FormId) -> u32 {
        self.game.vm.get_stage(q)
    }

    /// クエストスクリプト変数を読む (検証用)。
    fn qvar(&self, q: FormId, name: &str) -> f32 {
        self.game
            .vm
            .get_quest_script_variable(q, name)
            .unwrap_or(0.0) as f32
    }

    fn actor_pos(&self, refr: FormId) -> Option<Vec3> {
        self.scene
            .actors
            .iter()
            .find(|a| a.form_id == refr.0)
            .map(|a| a.world_transform.translation)
    }

    fn player_pos(&self) -> Vec3 {
        self.game
            .player
            .player_actor
            .as_ref()
            .map(|a| a.position)
            .unwrap_or_else(|| {
                self.game.player.character_controller.position - Vec3::new(0.0, 0.0, 64.0)
            })
    }

    /// プレイヤーを指定位置 (足元) へ置き、対象の方向を向かせる。
    /// 実プレイでは歩行と視点操作に相当する入力の結果であり、
    /// 位置を読む機構 (同期・GetDistance 等) は本番経路を通る。
    fn move_player(&mut self, pos: Vec3, face: Option<Vec3>) {
        if let Some(pa) = &mut self.game.player.player_actor {
            pa.position = pos;
        }
        self.game.player.character_controller.position = pos + Vec3::new(0.0, 0.0, 64.0);
        self.game.player.player_camera.current_eye = pos + Vec3::new(0.0, 0.0, 60.0);
        if let Some(target) = face {
            let dir = target - pos;
            self.game.player.player_camera.yaw = dir.y.atan2(dir.x);
        }
    }

    /// [シミュレーション点] フォースグリートの開始: Dialogue
    /// パッケージ到着時に会話を始める機構がエンジンに無いため、
    /// スクリプト自身が使う本番の SayTo 要求キュー (vm.say_queue)
    /// へ直接積む。発話の選択・begin/end スクリプト・SayToDone は
    /// 全て本番の音声経路が処理する。
    fn sayto(&mut self, speaker: FormId, topic_edid: &str) {
        self.game
            .vm
            .push_say(Some(speaker), topic_edid.to_string(), None);
    }

    /// 聞き手を指定する SayTo (NPC 同士の会話の開始代替)。
    fn sayto_to(&mut self, speaker: FormId, topic_edid: &str, listener: FormId) {
        self.game
            .vm
            .push_say(Some(speaker), topic_edid.to_string(), Some(listener));
    }

    /// プレイヤーが表示中メッセージを閉じる (本番殻
    /// window_input.rs のキー処理と同じ規則): ボタン番号を
    /// 指定した場合は先頭を取り除いて GetButtonPressed へ
    /// 通知し、指定しない場合はボタンとして数えずに閉じる。
    fn dismiss_message(&mut self, button: Option<i32>) {
        if self.game.vm.show_messages.is_empty() {
            return;
        }
        self.game.vm.show_messages.remove(0);
        if let Some(idx) = button {
            self.game.vm.set_button_pressed(idx);
        }
    }

    /// [シミュレーション点] トリガーブロックを本番 SCDA 実行器で
    /// 発火する。体積侵入の検出機構がエンジンに無いための代替で、
    /// ブロックの実行自体は本番コード (execute_scpt_block)。
    fn fire_block(&mut self, refr: FormId, block_type: u16, action_ref: FormId) {
        let Some(scpt_id) = self.game.vm.attached_scripts.get(&refr).copied() else {
            panic!("REFR 0x{:08X} に接続スクリプトが無い", refr.0);
        };
        let record = self
            .game
            .master_context
            .script_map
            .get(&scpt_id)
            .cloned()
            .expect("SCPT レコード");
        let _ = self
            .game
            .vm
            .execute_scpt_block(&record, Some(refr), block_type, Some(action_ref));
    }

    /// 本番の作動経路 (perform_interact) で対象を作動させる。
    /// フォーカスは実プレイのクロスヘア判定に相当する部分で、
    /// リグでは対象を直接フォーカスする。
    fn activate(&mut self, refr: FormId) -> InteractRequest {
        let obj = self
            .game
            .interactables
            .iter()
            .find(|o| o.form_id == refr.0)
            .cloned();
        match obj {
            Some(o) => {
                self.game.focused_interactable = Some(o);
                let ppos = self.player_pos();
                fo3_engine::action::perform_interact(
                    &mut self.game,
                    &mut self.scene,
                    None,
                    ppos,
                )
            }
            None => InteractRequest::None,
        }
    }

    /// NPC と会話する (本番の perform_interact → DialogState 駆動)。
    /// `want_infos` に挙げた INFO を優先して選び、それ以外は
    /// Goodbye で閉じる。実際に選んだ INFO の列を返す。
    fn talk_to(&mut self, refr: FormId, want_infos: &[FormId]) -> Vec<FormId> {
        let request = self.activate(refr);
        let InteractRequest::OpenDialog(mut dialog) = request else {
            return Vec::new();
        };
        self.converse(&mut dialog, want_infos)
    }

    /// Dialogue パッケージの強制挨拶で生成された会話が
    /// 引き取り待ちなら、それを本番の会話として駆動する
    /// (S-NPC-12 の本番経路)。選んだ INFO 列を返す。
    /// 強制挨拶を「挨拶だけ受けて別れる」形で駆動する。
    /// 本番の殻は強制挨拶を生成と同フレームに割り込み表示
    /// するため、挨拶の選択 (GetIsCurrentPackage 等の条件) は
    /// 生成時点のパッケージで評価される。リグが後段まで
    /// 溜めると、生成元パッケージが完了・切替済みで条件が
    /// 落ちる (run47: Butch の FindPlayer 挨拶 0x00030A1E が
    /// 不適格化しステージ 30 が立たなかった。F-10)。
    /// トピック遷移はしない (時期尚早のトピックを貪ると
    /// ステージが先行する、run45 の CG02DadTopic の件)。
    fn drain_pending_dialog_greetings(&mut self) {
        while let Some(mut dialog) = self.game.take_pending_dialog() {
            self.converse(&mut dialog, &[]);
        }
    }

    fn drain_pending_dialog(&mut self) -> Option<Vec<FormId>> {
        let mut dialog = self.game.take_pending_dialog()?;
        Some(self.converse_inner(&mut dialog, &[], true))
    }

    /// NPC と雑談する (プレゼント受け取り等の汎用会話)。
    /// Goodbye 以外の未選択の選択肢を順に選ぶ。
    fn talk_greedy(&mut self, refr: FormId) -> Vec<FormId> {
        let request = self.activate(refr);
        let InteractRequest::OpenDialog(mut dialog) = request else {
            return Vec::new();
        };
        self.converse_inner(&mut dialog, &[], true)
    }

    /// DialogState を本番の前進 API で駆動する。
    fn converse(&mut self, dialog: &mut DialogState, want_infos: &[FormId]) -> Vec<FormId> {
        self.converse_inner(dialog, want_infos, false)
    }

    fn converse_inner(
        &mut self,
        dialog: &mut DialogState,
        want_infos: &[FormId],
        greedy: bool,
    ) -> Vec<FormId> {
        use fo3_engine::ui::dialog::DialogPhase;
        let mut chosen = Vec::new();
        for _ in 0..300 {
            if dialog.is_closed {
                break;
            }
            match dialog.phase {
                DialogPhase::ShowingSpeech => {
                    dialog.advance_with_vm(&mut self.game.vm);
                }
                DialogPhase::ShowingTopics => {
                    let want_idx = dialog.choices.iter().position(|c: &DialogChoice| {
                        c.info_form_id
                            .map(|i| want_infos.contains(&i))
                            .unwrap_or(false)
                    });
                    let greedy_idx = if greedy && want_idx.is_none() {
                        dialog.choices.iter().position(|c: &DialogChoice| {
                            !c.is_goodbye
                                && c.info_form_id
                                    .map(|i| !chosen.contains(&i))
                                    .unwrap_or(true)
                        })
                    } else {
                        None
                    };
                    let idx = want_idx.or(greedy_idx).or_else(|| {
                        dialog.choices.iter().position(|c| c.is_goodbye)
                    });
                    match idx {
                        Some(i) => {
                            dialog.selected_index = i;
                            if let Some(id) = dialog.choices[i].info_form_id {
                                if greedy || want_infos.contains(&id) {
                                    chosen.push(id);
                                }
                            }
                            dialog.advance_with_vm(&mut self.game.vm);
                        }
                        None => break,
                    }
                }
            }
        }
        chosen
    }

    /// プレイヤーの攻撃を本番経路で 1 回行い、対象が死んだか返す。
    fn attack(&mut self, target: FormId) -> bool {
        let Some(tp) = self.actor_pos(target) else {
            return false;
        };
        // 実プレイの視点操作相当: 近接攻撃は本番のフォーカス
        // 判定 (クロスヘア) が対象を決めるため、カメラの保持角
        // (yaw/pitch) を対象へ向ける。move_player は yaw しか
        // 設定せず、地面の低い対象 (ラッドローチ等) は水平
        // 視線では画角に入らない (F-21)。
        {
            let cam_eye = self.game.player.player_camera.current_eye;
            let d = (tp + Vec3::new(0.0, 0.0, 10.0)) - cam_eye;
            if d.length_squared() > 0.0 {
                self.game.player.player_camera.yaw = d.y.atan2(d.x);
                self.game.player.player_camera.pitch = (d.z / d.length()).asin();
            }
        }
        let eye = self.player_pos() + Vec3::new(0.0, 0.0, 55.0);
        let aim = (tp + Vec3::new(0.0, 0.0, 25.0) - eye).normalize();
        fo3_engine::action::perform_player_attack(&mut self.game, eye, aim, false);
        self.game.ai.is_dead(target)
    }

    /// 武器を明示した攻撃 (本番の perform_player_attack_with_weapon)。
    /// 戦闘側の装備ストア (CombatResolver) は現スライスでは
    /// API / テストからのみ供給され、スクリプト EquipItem
    /// (VM 側) では入らないため、装備済み武器での射撃は
    /// 明示形で解決するのが本番の接続点の使い方である
    /// (run51 で実測: 装備ストア未供給では銃器経路に入らず
    /// 攻撃が一切発生しなかった)。
    fn attack_with(&mut self, target: FormId, weapon: FormId) -> bool {
        let Some(tp) = self.actor_pos(target) else {
            return false;
        };
        let eye = self.player_pos() + Vec3::new(0.0, 0.0, 55.0);
        let aim = (tp + Vec3::new(0.0, 0.0, 25.0) - eye).normalize();
        fo3_engine::action::perform_player_attack_with_weapon(
            &mut self.game,
            eye,
            aim,
            false,
            Some(weapon),
        );
        self.game.ai.is_dead(target)
    }

    /// 武器を明示して対象が死ぬまで攻撃とフレームを繰り返す。
    fn kill_with_weapon(&mut self, target: FormId, weapon: FormId, max_tries: usize) -> bool {
        for _ in 0..max_tries {
            if self.game.ai.is_dead(target) {
                return true;
            }
            self.attack_with(target, weapon);
            self.frames(3);
        }
        self.game.ai.is_dead(target)
    }

    /// 対象が死ぬまで攻撃とフレームを繰り返す。
    fn kill(&mut self, target: FormId, max_tries: usize) -> bool {
        for _ in 0..max_tries {
            if self.game.ai.is_dead(target) {
                return true;
            }
            self.attack(target);
            self.frames(3);
        }
        self.game.ai.is_dead(target)
    }

    /// ドア遷移 (殻側 handle_door_transition と同じ手順で世界を
    /// 置換する GPU 不要版。離脱側スクリプト停止 → セル据え付け
    /// → プレイヤーを遷移先ドア位置へ)。
    fn transition(&mut self, tp: &fo3_esm::TeleportDoor) {
        let (cell, parent_world) =
            resolve_dest_cell(tp.dest_door).expect("遷移先セルを解決できること");
        let old_ids: Vec<u32> = self.scene.actors.iter().map(|a| a.form_id).collect();
        self.game.suspend_departed_cell_scripts(&old_ids);
        // 遷移先の配置列: 名前付きセルは索引から、屋外セルは
        // 出口セルの控えから取る。
        let refrs: Vec<RefrRecord> = if let Some((_c, rs)) =
            self.refs.cells.get(&cell.edid)
        {
            rs.clone()
        } else if let Some((c, rs, _)) = &self.refs.exit_cell {
            assert_eq!(c.form_id, cell.form_id, "屋外遷移先セルが出口セルと一致すること");
            rs.clone()
        } else {
            // 索引外のセルは ESM から直接読む。
            let mut reader =
                fo3_esm::EsmReader::open(Path::new(&esm_path())).expect("open esm");
            let (_, rs, _) = reader
                .find_cell_by_edid(&cell.edid)
                .expect("find cell")
                .unwrap_or_else(|| panic!("遷移先セル {} が引けない", cell.edid));
            rs
        };
        self.install_cell(&cell, &refrs, parent_world.as_ref());
        let dest_pos = Vec3::from(tp.dest_pos);
        self.game.player.character_controller.position =
            dest_pos + Vec3::new(0.0, 0.0, 64.0);
        self.game.player.initial_spawn_point = dest_pos + Vec3::new(0.0, 0.0, 64.0);
        self.game.player.player_camera.current_eye = dest_pos + Vec3::new(0.0, 0.0, 60.0);
        self.game.player.player_camera.yaw =
            std::f32::consts::FRAC_PI_2 - tp.dest_rot[2];
        if let Some(pa) = &mut self.game.player.player_actor {
            pa.position = dest_pos;
        }
        self.game.player.physics_world = fo3_physics::RapierPhysicsWorld::new();
    }

    /// EDID で配置参照を引く。REFR の EDID は edid_map (ベース
    /// レコード用) には載らないため、まず索引内の配置レコード
    /// の EDID から探し、無ければ edid_map へ落とす。
    fn rid(&self, edid: &str) -> FormId {
        if let Some(id) = self
            .refs
            .by_id
            .values()
            .find(|r| r.edid == edid)
            .map(|r| r.form_id)
        {
            return id;
        }
        // REFR 索引側にも大小文字を区別しないフォールバックを置く
        // (本番のスクリプト経路の解決規則に揃える。実測: CG03 章
        // 入口で実 EDID 'CG03DadREF' に対し呼び出し側の
        // 'CG03DadRef' が完全一致を通らず停止した — run59)。
        if let Some(id) = self
            .refs
            .by_id
            .values()
            .find(|r| r.edid.eq_ignore_ascii_case(edid))
            .map(|r| r.form_id)
        {
            return id;
        }
        self.game
            .master_context
            .edid_map
            .get(edid)
            .copied()
            .or_else(|| {
                // EDID 照合は本番のスクリプト経路では大文字小文字を
                // 区別しない (実測: ステージ 44 の結果スクリプトの
                // `player.equipitem CG02weapBBgun` は実 EDID
                // 'CG02WeapBBGun' (WEAP 0x000C0327) へ解決された。
                // run41 で本ヘルパーだけが大小文字の不一致で
                // 引けずに停止したため、フォールバックで揃える)。
                self.game
                    .master_context
                    .edid_map
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(edid))
                    .map(|(_, v)| *v)
            })
            .unwrap_or_else(|| panic!("EDID {edid} が引けない"))
    }
}

use fo3_script::scda::block_type;

/// 節目セーブの保存先 (オーナー指示 2026-12-18: シーンの節目で
/// セーブし、次の検証はロードから始める方式の検証用)。
const MILESTONE_SAVE_PATH: &str =
    "/home/hatch/workspace/openfallout3/drive-logs/milestone-cg04.fos";

/// 節目時点の状態ダイジェストを印字する。セーブ前とロード後で
/// 同じ面を測り、復元できた面と欠けた面を台帳化するための実測。
fn print_state_digest(rig: &Rig, label: &str) {
    let vm = &rig.game.vm;
    println!(
        "[digest {label}] stages: CG01={} CG02={} CG03={} CG04={} running(CG04)={} flags(CG04)={:?}",
        rig.stage(CG01),
        rig.stage(CG02),
        rig.stage(CG03),
        rig.stage(CG04),
        vm.quest_manager.is_quest_running(CG04),
        vm.quest_manager.quest_flags.get(&CG04),
    );
    println!(
        "[digest {label}] CG04 vars: runTimer={:?} timer={:?} RadioTimer={:?} InterrogationStage={:?} text_vars(CG04)={}",
        vm.get_quest_script_variable(CG04, "runTimer"),
        vm.get_quest_script_variable(CG04, "timer"),
        vm.get_quest_script_variable(CG04, "RadioTimer"),
        vm.get_quest_script_variable(CG04, "InterrogationStage"),
        vm.quest_manager
            .quest_variables
            .get(&CG04)
            .map(|m| m.len())
            .unwrap_or(0),
    );
    let placement = rig.game.player_placement();
    println!(
        "[digest {label}] placement: pos={:?} parent_cell=0x{:08X} worldspace=0x{:08X} current_cell={:?}",
        placement.position,
        placement.parent_cell,
        placement.worldspace,
        rig.game.current_cell.as_ref().map(|c| c.edid.clone()),
    );
    let tom = rig.rid("CG04TomHoldenREF");
    println!(
        "[digest {label}] vm: globals={} inventory_kinds={} inventory_total={} disabled={} tom_holden_disabled={} in_chargen={}",
        vm.globals_by_id.len(),
        vm.inventory.len(),
        vm.inventory.values().sum::<u32>(),
        vm.disabled_objects.len(),
        vm.effective_disabled(tom),
        vm.in_chargen,
    );
}

/// 節目セーブを読み、殻のロード再構築 (LoadRebuildRequest の
/// 適用手順) をリグで再現する: 保存セルの配置列を実体化し、
/// プレイヤー配置を適用してから数フレーム回す。
fn milestone_load(rig: &mut Rig) {
    let bytes = std::fs::read(MILESTONE_SAVE_PATH).expect("節目セーブを読むこと");
    let (meta, placement) =
        fo3_engine::save::load_game_with_placement(&bytes, &mut rig.game.vm)
            .expect("節目セーブの復元");
    let placement = placement.expect("配置つきセーブであること");
    println!(
        "[drive] 節目ロード: name={} loc={} placement pos={:?} cell=0x{:08X}",
        meta.player_name, meta.location_name, placement.position, placement.parent_cell
    );
    // 保存配置の親セルを実体化する (CG04 開始マーカーは
    // Vault101d 内にあるため、セルは配置から解決する)。
    let (cell, refrs) = rig
        .refs
        .cells
        .values()
        .find(|(c, _)| c.form_id.0 == placement.parent_cell)
        .expect("保存セルの索引")
        .clone();
    rig.install_cell(&cell, &refrs, None);
    rig.game.apply_player_placement(&placement);
    rig.drain_greetings = true;
    rig.frames(120);
    print_state_digest(rig, "post-load");
}

#[test]
fn vault_escape_drive() {
    let Some(mut rig) = build_rig() else { return };

    // 節目ロード開始 (DRIVE_FROM_MILESTONE): CG01〜CG03 と
    // CG04 序盤を走らず、節目セーブから CG04 章の続きへ合流
    // する。以後の通常ランは従来どおり全区間を走る。
    let from_milestone = std::env::var_os("DRIVE_FROM_MILESTONE").is_some();
    if from_milestone {
        milestone_load(&mut rig);
    }
    // CG04 の主要参照は節目ロード側でも使うため、ラップの外で引く。
    let amata4 = rig.rid("CG04AmataREF");
    let butch4 = rig.rid("CG04ButchREF");
    let overseer4 = rig.rid("CG04OverseerREF");
    if !from_milestone {

    // ================================================================
    // CG01 終盤: ステージ 5 → 72 は Dad テストで実証済みの連鎖を
    // 実ドライバーで通し、72 → 100 → CG02 開始を駆動する。
    // ================================================================
    rig.game.vm.set_stage(CG00, 100);
    assert_eq!(rig.stage(CG01), 5, "CG00 完了で CG01 ステージ 5");
    let placed = rig.run_until(300, |r| {
        r.actor_pos(CG01_DAD_REF)
            .map(|p| p.distance(DAD_START_POS) < 1.0)
            .unwrap_or(false)
    });
    assert!(placed, "Dad が実体化し開始マーカーへ配置されること");

    // Dad の会話: doTalk → SayTo (CG01DadSpeech) → INFO begin が
    // ステージ 10 を立てる (本番の音声経路)。
    let talked = rig.run_until(4000, |r| r.stage(CG01) >= 10);
    assert!(
        talked,
        "Dad の SayTo 連鎖でステージ 10 へ進むこと (stage={})",
        rig.stage(CG01)
    );

    // [シミュレーション点] DadTrigger への侵入検出 → ステージ 12。
    let dad_trigger = rig
        .refs
        .refr_of_base("CG01DadTrigger")
        .expect("CG01DadTrigger の配置");
    rig.move_player(DAD_START_POS + Vec3::new(0.0, 30.0, 0.0), None);
    rig.fire_block(dad_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
    assert_eq!(rig.stage(CG01), 12, "DadTrigger でステージ 12");

    // チュートリアルメッセージ (CGTutorial ステージ 2 の
    // ShowMessage) をプレイヤーが閉じる。閉じない限り MenuMode
    // が続き GameMode が止まるのが原典のモーダル規則。
    rig.frames(30);
    while !rig.game.vm.show_messages.is_empty() {
        rig.dismiss_message(None);
        rig.frames(5);
    }

    // Dad の続きの会話: INFO 0x0001F3DF の end がステージ 14。
    let s14 = rig.run_until(6000, |r| r.stage(CG01) >= 14);
    if !s14 {
        // 診断: Dad のスクリプト変数と位置、パッケージを出す。
        for name in ["doTalk", "talking", "timer", "doSay", "sayToStage"] {
            println!(
                "DIAG Dad.{name} = {:?}",
                rig.game.vm.get_attached_script_variable(CG01_DAD_REF, name)
            );
        }
        println!(
            "DIAG Dad pos = {:?}, player pos = {:?}",
            rig.actor_pos(CG01_DAD_REF),
            rig.player_pos()
        );
        println!(
            "DIAG Dad ai = {:?}",
            rig.game.ai.actors.get(&CG01_DAD_REF).map(|s| (
                s.current_package,
                s.current_path.is_some(),
                s.path_exhausted,
            ))
        );
        println!(
            "DIAG sayto queue: pending_events={}",
            rig.game.vm.pending_events.len()
        );
        println!("DIAG say_queue = {:?}", rig.game.vm.say_queue);
        println!(
            "DIAG Dad disabled={} enabled={}",
            rig.game.vm.disabled_objects.contains(&CG01_DAD_REF),
            rig.game.vm.enabled_objects.contains(&CG01_DAD_REF)
        );
        println!(
            "DIAG dispatcher: instance={} suspended={}",
            rig.game.dispatcher.instances.contains_key(&CG01_DAD_REF),
            rig.game.dispatcher.suspended.contains(&CG01_DAD_REF)
        );
        println!(
            "DIAG instance script = {:?}, attached = {:?}",
            rig.game
                .dispatcher
                .instances
                .get(&CG01_DAD_REF)
                .map(|i| i.script_form_id),
            rig.game.vm.attached_scripts.get(&CG01_DAD_REF)
        );
        // 追加で 200 フレーム回して SayTo が出るか見る
        rig.frames(200);
        println!(
            "DIAG after 200f: say_queue={:?} talking={:?}",
            rig.game.vm.say_queue,
            rig.game.vm.get_attached_script_variable(CG01_DAD_REF, "talking")
        );
    }
    assert!(
        s14,
        "会話の継続でステージ 14 へ進むこと (stage={})",
        rig.stage(CG01)
    );

    // CloseGate (16) → CloseDoor (18) → LeaveRoom (20): パッケージ
    // 完了連鎖 (Dad テストで実証済み)。
    let s20 = rig.run_until(9000, |r| r.stage(CG01) >= 20);
    assert!(
        s20,
        "パッケージ連鎖でステージ 20 へ進むこと (stage={})",
        rig.stage(CG01)
    );
    rig.frames(200); // Dad の退出を進める

    // DLC 開始メッセージ (DLC02StartMessage) が表示されたまま
    // だと MenuMode が続き、保留中のステージ Result Script が
    // 消化されない。実プレイではプレイヤーが決定キーで閉じる。
    while !rig.game.vm.show_messages.is_empty() {
        println!("プレイヤーがメッセージを閉じる: {:?}", rig.game.vm.show_messages);
        rig.dismiss_message(None);
        rig.frames(5);
    }

    println!(
        "DIAG post-20 Dad doTalk={:?} talking={:?} timer={:?} stage={}",
        rig.game.vm.get_attached_script_variable(CG01_DAD_REF, "doTalk"),
        rig.game.vm.get_attached_script_variable(CG01_DAD_REF, "talking"),
        rig.game.vm.get_attached_script_variable(CG01_DAD_REF, "timer"),
        rig.stage(CG01)
    );

    // プレイペンのゲート作動 (CG01PlaypenGateSCRIPT OnActivate) →
    // ステージ 30。本番の activate 配信経路を使う。
    const PLAYPEN_GATE: FormId = FormId(0x0004_7803);
    // dispatch_activate の戻り値は「既定の作動処理を続行するか」
    // であってブロック実行の有無ではない (ゲートの OnActivate は
    // 既定処理を持たないため false が返る)。観測点はステージ。
    let _ = rig
        .game
        .dispatcher
        .dispatch_activate(PLAYPEN_GATE, PLAYER, &mut rig.game.vm)
        .expect("dispatch_activate");
    assert_eq!(rig.stage(CG01), 30, "ゲート作動でステージ 30");

    // [シミュレーション点] ExitCribTrigger への侵入 → ステージ 40。
    let crib_trigger = rig
        .refs
        .refr_of_base("CG01ExitCribTrigger")
        .expect("CG01ExitCribTrigger の配置");
    rig.fire_block(crib_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
    assert_eq!(rig.stage(CG01), 40, "ExitCribTrigger でステージ 40");

    // SPECIAL 本の作動 → ステージ 50 + 本が開く (ssbmp)。
    const SPECIAL_BOOK: FormId = FormId(0x0002_ECC0);
    let _ = rig
        .game
        .dispatcher
        .dispatch_activate(SPECIAL_BOOK, PLAYER, &mut rig.game.vm)
        .expect("dispatch_activate book");
    assert_eq!(rig.stage(CG01), 50, "本の作動でステージ 50");
    rig.frames(10);
    // 配分: Strength へ 5 点 (本テストと同じ確定手順)。
    for _ in 0..5 {
        rig.game.chargen_menu.value_right();
    }
    rig.game.chargen_menu.activate(&mut rig.game.vm);
    assert_eq!(
        rig.game.chargen_menu.mode,
        fo3_engine::chargen_menu::ChargenMode::None,
        "本の確定でメニューが閉じること"
    );

    // CG01SCRIPT のタイマー (ステージ 50 の結果が timer=10 /
    // runTimer=1) がステージ 70 を立て、Dad の Return パッケージ
    // 完了 (OnPackageDone) がステージ 72 を立てる。
    println!(
        "DIAG timer={:?} runTimer={:?} name_timer={:?} name_runTimer={:?} show_messages={:?} pending_stage_scripts={} chargen={:?}",
        rig.game.vm.get_quest_script_variable(CG01, "timer"),
        rig.game.vm.get_quest_script_variable(CG01, "runTimer"),
        rig.game.vm.quest_manager.get_quest_variable(CG01, "timer"),
        rig.game.vm.quest_manager.get_quest_variable(CG01, "runTimer"),
        rig.game.vm.show_messages,
        rig.game.vm.pending_stage_scripts.len(),
        rig.game.chargen_menu.mode
    );
    rig.frames(400);
    println!(
        "DIAG+400f timer={:?} runTimer={:?} stage={} show_messages={:?} pending={}",
        rig.game.vm.get_quest_script_variable(CG01, "timer"),
        rig.game.vm.get_quest_script_variable(CG01, "runTimer"),
        rig.stage(CG01),
        rig.game.vm.show_messages,
        rig.game.vm.pending_stage_scripts.len()
    );
    let s72 = rig.run_until(12000, |r| r.stage(CG01) >= 72);
    assert!(
        s72,
        "タイマーと帰還連鎖でステージ 72 へ進むこと (stage={})",
        rig.stage(CG01)
    );

    // Dad の最後の会話: SayTo 連鎖 (INFO 0x0002016A end → 73、
    // 0x0001F3DA end → 75、SayToDone ハンドラ → 80)。
    let s80 = rig.run_until(12000, |r| r.stage(CG01) >= 80);
    assert!(
        s80,
        "Dad の最後の会話でステージ 80 へ進むこと (stage={})",
        rig.stage(CG01)
    );

    // [シミュレーション点] EndQuestTrigger への侵入 → ステージ 90
    // (OnTriggerEnter で playerIn を立て、OnTrigger が判定する)。
    let end_trigger = rig
        .refs
        .refr_of_base("CG01EndQuestTrigger")
        .expect("CG01EndQuestTrigger の配置");
    let trig_pos = rig
        .refs
        .by_id
        .get(&end_trigger)
        .map(|r| Vec3::from(r.position))
        .expect("トリガー位置");
    rig.move_player(trig_pos, None);
    rig.fire_block(end_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
    rig.fire_block(end_trigger, block_type::ON_TRIGGER, PLAYER);
    assert_eq!(rig.stage(CG01), 90, "EndQuestTrigger でステージ 90");

    // CG01SCRIPT のタイマー (timer=2.2) → ステージ 100 →
    // CG02 ステージ 0/5 + プレイヤーは CG02 開始マーカーへ。
    let cg02_started = rig.run_until(2000, |r| r.stage(CG02) >= 5);
    assert!(
        cg02_started,
        "CG01 完了で CG02 が始まること (cg01={}, cg02={})",
        rig.stage(CG01),
        rig.stage(CG02)
    );
    // CG02 章以降は強制挨拶を生成フレーム内に消費する
    // (本番の殻の割り込み表示と同じ。F-10)。
    rig.drain_greetings = true;
    let moved = rig.run_until(600, |r| {
        r.player_pos().distance(CG02_START_POS) < 5.0
    });
    assert!(
        moved,
        "プレイヤーが CG02 開始マーカーへ移動すること (pos={:?})",
        rig.player_pos()
    );

    // ================================================================
    // CG02: 10 歳の誕生日 (ステージ 5 → 100 → CG03 開始)。
    // ================================================================
    let dad2 = rig.rid("CG02DadREF");
    let amata2 = rig.rid("CG02AmataREF");
    let overseer2 = rig.rid("CG02OverseerREF");

    // 導入シーケンス: Dad のフォースグリート (Dialogue
    // パッケージ到着時の挨拶開始は未実装 = シミュレーション点)
    // が CG02IntroSurprise の "Surprise!" (INFO 0x00059439、
    // end が intro=2 + runTimer) を発し、以降は CG02SCRIPT の
    // タイマーが intro ラチェット (2→3→4→5→6) を本番機構で
    // 駆動する (各拍の SayTo はクエストスクリプト自身が発行)。
    rig.frames(300);
    rig.move_player(rig.actor_pos(dad2).unwrap_or(CG02_START_POS), None);
    // Dialogue パッケージの本番駆動で挨拶が生成されていれば
    // それを先に駆動する (S-NPC-12)。
    if let Some(chosen) = rig.drain_pending_dialog() {
        println!(
            "[drive] CG02 強制挨拶 (本番駆動): chosen={} stage={}",
            chosen.len(),
            rig.stage(CG02)
        );
        rig.frames(120);
    }
    rig.sayto(dad2, "CG02IntroSurprise");
    let s6 = rig.run_until(15000, |r| r.stage(CG02) >= 6);
    println!(
        "[drive] CG02 stage6 到達={} (stage={}, intro={})",
        s6,
        rig.stage(CG02),
        rig.qvar(CG02, "intro")
    );
    assert!(s6, "導入ラチェットでステージ 6 へ進むこと");

    // Dad のスピーチ: INFO 0x00031629 の begin がステージ 7。
    // (彼の doTalk 機構が使うのと同じ CG02DadSpeech を、
    // グリート開始のシミュレーションとして発行する)
    for _ in 0..6 {
        if rig.stage(CG02) >= 7 {
            break;
        }
        rig.sayto(dad2, "CG02DadSpeech");
        rig.run_until(2500, |r| r.stage(CG02) >= 7);
    }
    assert!(
        rig.stage(CG02) >= 7,
        "Dad のスピーチでステージ 7 へ進むこと (stage={})",
        rig.stage(CG02)
    );

    // Overseer のスピーチ (INFO begin → 8、INFO end → 10)。
    for _ in 0..8 {
        if rig.stage(CG02) >= 10 {
            break;
        }
        rig.sayto(overseer2, "CG02OverseerSpeech");
        rig.run_until(2500, |r| r.stage(CG02) >= 10);
    }
    assert!(
        rig.stage(CG02) >= 10,
        "Overseer のスピーチでステージ 10 へ進むこと (stage={})",
        rig.stage(CG02)
    );

    // Dad の "Enjoy your party!" (INFO 0x0001F9C2 の end) → 12。
    for _ in 0..8 {
        if rig.stage(CG02) >= 12 {
            break;
        }
        rig.sayto(dad2, "CG02DadSpeech");
        rig.run_until(2500, |r| r.stage(CG02) >= 12);
    }
    let s12 = rig.stage(CG02) >= 12;
    assert!(
        s12,
        "ステージ 12 (パーティ開始) へ進むこと (stage={})",
        rig.stage(CG02)
    );

    // [シミュレーション点] ケーキトリガーへの侵入 → ステージ 15。
    // Andy の EVP と SayTo 連鎖、AndyCutCake の Change セクション
    // (PACK 埋め込みスクリプト) がステージ 16 を立てる。
    let cake_trigger = rig
        .refs
        .refr_of_base("CG02CakeTrigger")
        .expect("CG02CakeTrigger の配置");
    let cake_pos = rig
        .refs
        .by_id
        .get(&cake_trigger)
        .map(|r| Vec3::from(r.position))
        .expect("ケーキトリガー位置");
    rig.move_player(cake_pos, None);
    rig.fire_block(cake_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
    assert_eq!(rig.stage(CG02), 15, "ケーキトリガーでステージ 15");
    rig.frames(30);
    let andy = rig.rid("CG02AndyREF");
    println!(
        "[drive] CG02 Andy 現在パッケージ: {:?} (AI 登録={}, シーン={}, 対話候補={})",
        rig.game
            .ai
            .actors
            .get(&andy)
            .and_then(|s| s.current_package),
        rig.game.ai.actors.contains_key(&andy),
        rig.scene.actors.iter().any(|a| a.form_id == andy.0),
        rig.game
            .interactables
            .iter()
            .any(|o| o.form_id == andy.0)
    );
    let s16 = rig.run_until(9000, |r| r.stage(CG02) >= 16);
    assert!(
        s16,
        "ケーキの場面でステージ 16 へ進むこと (stage={})",
        rig.stage(CG02)
    );

    // プレゼント: ゲスト全員と雑談する (INFO end がステージ
    // 20/21/22/23 を立て、Beatrice はノートを渡す)。
    for guest_edid in [
        "CG02OldLadyPalmerREF",
        "CG02BeatriceREF",
        "CG02StanleyREF",
        "CG02PaulHannonREF",
        "CG02WallyMackREF",
        "CG02ChristineKendallREF",
        "CG02SusieMackREF",
        "CG02StevieMackREF",
    ] {
        let guest = rig.rid(guest_edid);
        if let Some(gp) = rig.actor_pos(guest) {
            rig.move_player(gp + Vec3::new(30.0, 0.0, 0.0), Some(gp));
        }
        let chosen = rig.talk_greedy(guest);
        println!(
            "[drive] CG02 ゲスト {guest_edid}: chosen={} stage={}",
            chosen.len(),
            rig.stage(CG02)
        );
        rig.frames(120);
    }

    // Butch のスイートロール場面: 彼の Dialogue パッケージが
    // プレイヤーへ接近し、会話の分岐 (INFO end) がステージ 30、
    // 事後の Amata の INFO end がステージ 32 を立てる。
    let butch2 = rig.rid("CG02ButchREF");
    {
        // ステージ 30 の設定者 INFO 0x00030A1E の所属トピックと
        // 終了スクリプトを実データで確認する (診断)。
        let target = FormId(0x0003_0A1E);
        for (edid, (_dial, infos)) in &rig.game.master_context.topic_map {
            if let Some(info) = infos.iter().find(|i| i.form_id == target) {
                println!(
                    "[drive] INFO 0x00030A1E はトピック {edid} 内 (応答={:?})",
                    info.response_text
                );
                println!(
                    "[drive]   END: {:?}",
                    info.end_script.as_ref().and_then(|s| s.source.clone())
                );
            }
        }
        println!(
            "[drive] CG02 Butch 現在パッケージ: {:?} 位置: {:?}",
            rig.game
                .ai
                .actors
                .get(&butch2)
                .and_then(|s| s.current_package),
            rig.actor_pos(butch2)
        );
        // GREETING トピック内の Butch の挨拶候補を全件出す
        // (選択の原典順序と条件を確認するため)。
        if let Some((_dial, infos)) = rig.game.master_context.topic_map.get("GREETING") {
            for info in infos.iter() {
                let is_butch = info.conditions.iter().any(|c| {
                    c.function_index == 72 && c.param1 == 0x0003_00EA
                }) || info.speaker_npc == Some(FormId(0x0003_00EA));
                if is_butch {
                    println!(
                        "[drive] GREETING 候補 {} flags2=0x{:02X} conds={:?} resp={:?}",
                        info.form_id, info.data_raw[2], info.conditions, info.response_text
                    );
                }
            }
        }
    }
    // 接近の完了を待つ間、本番の強制挨拶が生成されれば駆動する。
    for _ in 0..18 {
        rig.frames(50);
        if let Some(chosen) = rig.drain_pending_dialog() {
            println!(
                "[drive] CG02 強制挨拶 (本番駆動): chosen={} stage={}",
                chosen.len(),
                rig.stage(CG02)
            );
            break;
        }
    }
    if let Some(bp) = rig.actor_pos(butch2) {
        rig.move_player(bp + Vec3::new(30.0, 0.0, 0.0), Some(bp));
    }
    let chosen = rig.talk_greedy(butch2);
    println!(
        "[drive] CG02 Butch: chosen={} stage={} butchMad={} butchFight={}",
        chosen.len(),
        rig.stage(CG02),
        rig.qvar(CG02, "ButchMad"),
        rig.qvar(CG02, "ButchFight")
    );
    rig.frames(300);
    if let Some(ap) = rig.actor_pos(amata2) {
        rig.move_player(ap + Vec3::new(30.0, 0.0, 0.0), Some(ap));
    }
    let chosen = rig.talk_greedy(amata2);
    println!(
        "[drive] CG02 Amata 事後: chosen={} stage={}",
        chosen.len(),
        rig.stage(CG02)
    );
    let s34 = rig.run_until(6000, |r| r.stage(CG02) >= 34);
    assert!(
        s34,
        "プレゼントと Butch の場面を経てステージ 34 へ (stage={}, done30={})",
        rig.stage(CG02),
        rig.qvar(CG02, "ButchHasSweetroll")
    );

    // インターコム: ステージ 34 のゲート (stageDone 30) → 35。
    // プレイヤーが食堂のインターコムを作動させると Jonas との
    // 会話 (INFO begin → 36、end → 38) が進み、Dad の INFO
    // end → 40。
    let s35 = rig.run_until(6000, |r| r.stage(CG02) >= 35);
    assert!(s35, "ステージ 35 (stage={})", rig.stage(CG02));
    {
        // Dad のインターコム場面 (ToIntercom → TalkToJonas
        // パッケージと NPC 間会話) の進行を観察する (診断)。
        if let Some(p) = rig
            .game
            .master_context
            .pack_map
            .get(&FormId(0x0007_1F90))
        {
            println!(
                "[drive] DadToIntercom: type={:?} flags=0x{:X} conds={:?} loc={:?} schedule={:?}",
                p.pack_type, p.flags, p.conditions, p.location, p.schedule
            );
        }
        if let Some(p) = rig
            .game
            .master_context
            .pack_map
            .get(&FormId(0x0003_1D49))
        {
            println!(
                "[drive] TalkToJonasOnIntercom: type={:?} conds={:?} loc={:?} tgt={:?}",
                p.pack_type, p.conditions, p.location, p.target
            );
            if let Some(sec) = &p.sections {
                println!(
                    "[drive]   begin topic={:?} script={:?}",
                    sec.begin.topic,
                    sec.begin
                        .script
                        .as_ref()
                        .and_then(|s| s.source_text.clone())
                );
            }
        }
        let mut last_pkg = None;
        for _ in 0..30 {
            rig.frames(100);
            let pkg = rig
                .game
                .ai
                .actors
                .get(&dad2)
                .and_then(|s| s.current_package);
            if pkg != last_pkg {
                println!(
                    "[drive] CG02 Dad パッケージ変化: {:?} (stage={})",
                    pkg,
                    rig.stage(CG02)
                );
                last_pkg = pkg;
            }
            if rig.stage(CG02) >= 38 {
                break;
            }
        }
        println!(
            "[drive] CG02 Dad 場面後 stage={} Dad パッケージ={:?}",
            rig.stage(CG02),
            rig.game
                .ai
                .actors
                .get(&dad2)
                .and_then(|s| s.current_package)
        );
    }
    let intercom = rig.rid("CG02DinerIntercomREF");
    {
        let base = rig
            .refs
            .by_id
            .get(&intercom)
            .map(|r| r.base_object)
            .unwrap_or(FormId(0));
        println!(
            "[drive] インターコム診断: base={} model_map={} tact_map={} talker={:?} current_refrs={} interactables={}",
            base,
            rig.game.master_context.model_map.contains_key(&base),
            rig.game.master_context.tact_map.contains_key(&base),
            rig.game.vm.talking_activator_actor,
            rig.current_refrs.iter().any(|r| r.form_id == intercom),
            rig.game
                .interactables
                .iter()
                .any(|o| o.form_id == intercom.0)
        );
    }
    if let Some(ip) = rig
        .refs
        .by_id
        .get(&intercom)
        .map(|r| Vec3::from(r.position))
    {
        rig.move_player(ip + Vec3::new(0.0, -40.0, 0.0), Some(ip));
    }
    {
        // ステージ 36 / 38 の設定者 INFO の所属トピックと条件を
        // 実データで確認する (診断)。
        for (edid, (_dial, infos)) in &rig.game.master_context.topic_map {
            for info in infos {
                let begin = info
                    .begin_script
                    .as_ref()
                    .and_then(|s| s.source.clone())
                    .unwrap_or_default();
                let end = info
                    .end_script
                    .as_ref()
                    .and_then(|s| s.source.clone())
                    .unwrap_or_default();
                if begin.contains("setstage CG02 36")
                    || begin.contains("setstage CG02 38")
                    || end.contains("setstage CG02 36")
                    || end.contains("setstage CG02 38")
                {
                    println!(
                        "[drive] INFO {} topic={} conds={:?} begin={:?} end={:?}",
                        info.form_id, edid, info.conditions, begin, end
                    );
                }
            }
        }
    }
    let intercom_req = rig.activate(intercom);
    println!(
        "[drive] CG02 インターコム作動: {}",
        req_kind(&intercom_req)
    );
    // 本筋は Dad と Jonas の NPC 間会話 (CG02IntercomConv)。
    // Dialogue 手続きの発話開始 (TACT 相手) は未実装のため、
    // Dad が TalkToJonasOnIntercom へ進んだ時点で会話の往復を
    // SayTo として発行する (選択・begin/end は本番の音声経路)。
    let jonas2 = rig.rid("CG02JonasREF");
    for _ in 0..8 {
        if rig.stage(CG02) >= 38 {
            break;
        }
        rig.sayto_to(dad2, "CG02IntercomConv", jonas2);
        rig.run_until(1500, |r| r.stage(CG02) >= 36);
        if rig.stage(CG02) >= 38 {
            break;
        }
        rig.sayto_to(jonas2, "CG02IntercomConv", dad2);
        rig.run_until(1500, |r| r.stage(CG02) >= 38);
    }
    if rig.stage(CG02) < 38 {
        // 会話の締めは GOODBYE トピックの Dad のセリフ
        // (end がステージ 38)。
        rig.sayto_to(dad2, "GOODBYE", jonas2);
        rig.run_until(2500, |r| r.stage(CG02) >= 38);
    }
    println!(
        "[drive] CG02 インターコム会話後 stage={}",
        rig.stage(CG02)
    );
    // ステージ 38 → 40 は CG02DadSpeech ではない (静的センサスで確定、
    // CG02-DRIVE-REPORT.md のセンサス節): CG02DadSpeech の全 8 INFO は
    // Say Once (DATA byte2 = 0x04) で、ステージ 35 時点では条件適格な
    // 3 件 (0x0001F954 / 0x00031629 / 0x0001F9C2) は全て発言済み、
    // 残りは GetStage >= 55 / >= 80 でゲートされる。原典でもこの
    // トピックはここでは枯渇しているのが正しい挙動。
    // 38 → 40 の実チェーンは、プレイヤーが Dad と話すこと:
    // GREETING INFO 0x000319B7 (GetIsID == Dad ベース 0x0002FDCF、
    // GetStage CG02 >= 38) の end スクリプトが setstage CG02 40。
    for _ in 0..4 {
        if rig.stage(CG02) >= 40 {
            break;
        }
        if let Some(p) = rig.actor_pos(dad2) {
            rig.move_player(p, None);
        }
        let _ = rig.talk_greedy(dad2);
        rig.frames(120);
    }
    let s40 = rig.stage(CG02) >= 40;
    assert!(
        s40,
        "インターコム連鎖でステージ 40 へ進むこと (stage={})",
        rig.stage(CG02)
    );

    // 射撃場: Dad の INFO 連鎖がステージ 42 (Dad 移動) → 44
    // (BB ガン授与) を立てる。
    let s44 = rig.run_until(12000, |r| r.stage(CG02) >= 44);
    assert!(
        s44,
        "射撃場の場面でステージ 44 へ進むこと (stage={})",
        rig.stage(CG02)
    );
    let bb_gun = rig.rid("CG02weapBBgun");
    assert!(
        rig.game.vm.inventory.get(&bb_gun).copied().unwrap_or(0) >= 1,
        "BB ガンがプレイヤーへ渡っていること"
    );

    // 射撃場のドアを開けてレンジへ移動する (ドアはステージ 44 の
    // 結果で解錠済み)。
    // 実 EDID は 'CG02TargetRangeDoorNEW' (REFR 0x000297BB、
    // REF 接尾辞なし。run42 で誤名により停止し、実 ESM
    // センサスで確定)。
    let range_door = rig.rid("CG02TargetRangeDoorNEW");
    let _ = rig.activate(range_door);
    rig.frames(60);

    // [シミュレーション点] 標的への命中 (OnHitWith 発火)。
    // CG02TargetSCRIPT の OnHitWith が targetCount を数え、
    // 3 件でステージ 55 を立てる。
    for target_base in ["CG02Target"] {
        let _ = target_base;
    }
    let mut targets: Vec<FormId> = rig
        .refs
        .by_base_edid
        .get("CG02Target")
        .cloned()
        .unwrap_or_default();
    targets.sort();
    assert_eq!(targets.len(), 3, "標的は 3 件 (実データ)");
    for t in &targets {
        if let Some(tp) = rig.refs.by_id.get(t).map(|r| Vec3::from(r.position)) {
            rig.move_player(tp + Vec3::new(0.0, -260.0, 10.0), Some(tp));
        }
        rig.fire_block(*t, block_type::ON_HIT_WITH, PLAYER);
        rig.frames(30);
    }
    let s55 = rig.run_until(3000, |r| r.stage(CG02) >= 55);
    assert!(
        s55,
        "標的 3 件でステージ 55 へ進むこと (stage={}, targetCount={})",
        rig.stage(CG02),
        rig.qvar(CG02, "targetCount")
    );

    // ラッドローチ: ステージ 55 の結果で有効化され、Dad の
    // セリフ (begin) がステージ 60、ローチの OnDeath が
    // ステージ 70 を立てる。
    // プレイヤーは射撃位置 (Dad の待機マーカー付近) へ戻る。
    // 標的の窪地は歩行メッシュが本編メッシュから孤立して
    // おり (実測: NAVM 0x00056A99 は 0x00056A9B から
    // 到達不能、run50 のプローブで確定)、窪地に居続けると
    // Dad が接近経路を算出できず挨拶が始まらない。原典の
    // 場面は射撃位置で起きる (Dad は待機マーカー
    // 0x000304DC で待ち、近づいて挨拶する)。
    let wait_marker = FormId(0x0003_04DC);
    if let Some(mp) = rig
        .refs
        .by_id
        .get(&wait_marker)
        .map(|r| Vec3::from(r.position))
    {
        rig.move_player(mp, None);
    }
    let roach = rig.rid("CG02RadroachREF");
    // ステージ 60 は Dad の強制挨拶 (Dialogue パッケージ
    // 0x000306CF → 挨拶 INFO 0x000555FF の begin) が実経路。
    // 強制挨拶の駆動 (drain_pending_dialog) はこの区間と
    // 写真区間だけに限定する: 全区間で駆動すると、パーティ
    // 区間の Dad の Dialogue パッケージ (0x000309A5、
    // GetStage >= 10) の挨拶会話で CG02DadTopic の INFO
    // (条件は GetIsID のみ) が選ばれてステージ 44 へ
    // 先行してしまう (run45 で実測。原典の会話トピック
    // 可用性はクエスト側のトピック列で絞られるが、
    // 移植の DialogState は条件のみで提示する — 観察事項
    // として CG02-DRIVE-REPORT に記録)。
    let mut s60 = false;
    for i in 0..120 {
        if rig.stage(CG02) >= 60 {
            s60 = true;
            break;
        }
        if i % 20 == 0 {
            let dad_state = rig.game.ai.actors.get(&dad2);
            println!(
                "[drive] CG02 ローチ待ち i={} Dad パッケージ={:?} 完了={} 経路={} 位置={:?} プレイヤー={:?}",
                i,
                dad_state.and_then(|s| s.current_package),
                dad_state.map(|s| s.package_completed).unwrap_or(false),
                dad_state
                    .and_then(|s| s.current_path.as_ref().map(|p| (p.points.len(), s.path_target_index)))
                    .map(|(n, idx)| format!("{idx}/{n}"))
                    .unwrap_or_else(|| "なし".to_string()),
                rig.actor_pos(dad2),
                rig.player_pos(),
            );
        }
        rig.frames(50);
        while rig.drain_pending_dialog().is_some() {}
    }
    if rig.stage(CG02) >= 60 {
        s60 = true;
    }
    assert!(
        s60,
        "Dad のセリフでステージ 60 へ進むこと (stage={})",
        rig.stage(CG02)
    );
    let roach_here = rig.run_until(2000, |r| r.actor_pos(roach).is_some());
    assert!(roach_here, "ラッドローチが実体化していること");
    if let Some(rp) = rig.actor_pos(roach) {
        rig.move_player(rp + Vec3::new(0.0, -120.0, 0.0), Some(rp));
    }
    {
        let roach_obj = rig
            .game
            .interactables
            .iter()
            .find(|o| o.form_id == roach.0);
        println!(
            "[drive] CG02 ローチ診断: シーン位置={:?} インタラクト={:?}",
            rig.actor_pos(roach),
            roach_obj.map(|o| (o.position, o.radius, o.height)),
        );
    }
    let killed = rig.kill_with_weapon(roach, bb_gun, 60);
    assert!(killed, "ラッドローチを倒せること (本番の攻撃経路)");
    let s70 = rig.run_until(3000, |r| r.stage(CG02) >= 70);
    assert!(
        s70,
        "ローチの OnDeath でステージ 70 へ進むこと (stage={})",
        rig.stage(CG02)
    );

    // 記念写真: Dad の INFO begin → 80。Dad と Jonas の
    // WaitForPicture パッケージ完了 (OnPackageDone) が
    // DadReady / JonasReady を立て、プレイヤーがトリガー内で
    // Jonas の方を向くと CG02SCRIPT がステージ 90 を立てる。
    // プレイヤーは写真の立ち位置へ戻る。ローチ区間の
    // 終端位置 (標的の窪地、NAVM 0x00056A99) は本編
    // メッシュから孤立しており、Dad (本編メッシュ側で
    // 待機) が接近経路を算出できない (run57 の診断と
    // NavGraph プローブで確定)。原典の場面は、プレイヤーが
    // アトリウムへ戻って Dad と合流することで進む。
    {
        let pic_triggers_pre = rig
            .refs
            .by_base_edid
            .get("CG02PlayerPictureTrigger")
            .cloned()
            .unwrap_or_default();
        if let Some(first) = pic_triggers_pre.first() {
            if let Some(tp) = rig.refs.by_id.get(first).map(|r| Vec3::from(r.position)) {
                rig.move_player(tp, None);
            }
        }
    }
    // ステージ 80 も Dad の強制挨拶 (GreetPlayerAboutPicture)
    // の INFO begin が実経路のため、この区間も強制挨拶を
    // 駆動しながら待つ (ラッドローチ区間と同じ限定)。
    let mut s80 = false;
    for i in 0..180 {
        if rig.stage(CG02) >= 80 {
            s80 = true;
            break;
        }
        if i % 30 == 0 {
            let dad_state = rig.game.ai.actors.get(&dad2);
            println!(
                "[drive] CG02 写真待ち i={} Dad 登録={} 死亡={} パッケージ={:?} 完了={} 経路={} 位置={:?} プレイヤー={:?}",
                i,
                dad_state.is_some(),
                rig.game.ai.is_dead(dad2),
                dad_state.and_then(|s| s.current_package),
                dad_state.map(|s| s.package_completed).unwrap_or(false),
                dad_state
                    .and_then(|s| s.current_path.as_ref().map(|p| (p.points.len(), s.path_target_index)))
                    .map(|(n, idx)| format!("{idx}/{n}"))
                    .unwrap_or_else(|| "なし".to_string()),
                rig.actor_pos(dad2),
                rig.player_pos(),
            );
        }
        rig.frames(50);
        while rig.drain_pending_dialog().is_some() {}
    }
    if rig.stage(CG02) >= 80 {
        s80 = true;
    }
    assert!(
        s80,
        "写真の場面でステージ 80 へ進むこと (stage={})",
        rig.stage(CG02)
    );
    let mut ready = false;
    for _ in 0..180 {
        if rig.qvar(CG02, "DadReady") == 1.0 && rig.qvar(CG02, "JonasReady") == 1.0 {
            ready = true;
            break;
        }
        rig.frames(50);
        while rig.drain_pending_dialog().is_some() {}
    }
    assert!(
        ready,
        "DadReady / JonasReady が立つこと (dad={}, jonas={})",
        rig.qvar(CG02, "DadReady"),
        rig.qvar(CG02, "JonasReady")
    );
    // [シミュレーション点] 写真トリガーへの侵入 (PlayerReady)。
    let jonas2 = rig.rid("CG02JonasREF");
    let pic_triggers = rig
        .refs
        .by_base_edid
        .get("CG02PlayerPictureTrigger")
        .cloned()
        .unwrap_or_default();
    assert!(!pic_triggers.is_empty(), "写真トリガーの配置があること");
    let pic_pos = rig
        .refs
        .by_id
        .get(&pic_triggers[0])
        .map(|r| Vec3::from(r.position))
        .expect("写真トリガー位置");
    let jonas_pos = rig.actor_pos(jonas2).unwrap_or(pic_pos);
    rig.move_player(pic_pos, Some(jonas_pos));
    for t in &pic_triggers {
        rig.fire_block(*t, block_type::ON_TRIGGER, PLAYER);
    }
    let s90 = rig.run_until(3000, |r| r.stage(CG02) >= 90);
    assert!(
        s90,
        "全員の Ready でステージ 90 へ進むこと (stage={}, playerReady={})",
        rig.stage(CG02),
        rig.qvar(CG02, "PlayerReady")
    );

    // Jonas の SayTo → SayToDone (ステージ 90) → 95、タイマーで
    // 98 (フラッシュ) → 100 → CG03 開始。
    let cg03_started = rig.run_until(9000, |r| r.stage(CG03) >= 5 || r.stage(CG02) >= 100);
    assert!(
        cg03_started,
        "CG02 が完了し CG03 が始まること (cg02={}, cg03={})",
        rig.stage(CG02),
        rig.stage(CG03)
    );

    // ================================================================
    // CG03: GOAT (ステージ 5 → 100 → CG04 開始)。同じ
    // Vault101d セル内の章。
    // ================================================================
    let s5 = rig.run_until(3000, |r| r.stage(CG03) >= 5);
    assert!(s5, "CG03 ステージ 5 (stage={})", rig.stage(CG03));
    let dad3 = rig.rid("CG03DadRef");
    let amata3 = rig.rid("CG03AmataREF");
    let brotch = rig.rid("CG03MrBrotchREF");

    // Dad の別れの挨拶 (SayToDone CG03DadSpeech: stage==5 →
    // setstage 10)。グリート開始はシミュレーション点。
    for _ in 0..6 {
        if rig.stage(CG03) >= 10 {
            break;
        }
        rig.sayto(dad3, "CG03DadSpeech");
        rig.run_until(2500, |r| r.stage(CG03) >= 10);
    }
    println!("[drive] CG03 stage10 後 stage={}", rig.stage(CG03));

    // [シミュレーション点] Amata 移動トリガー → 15、
    // Amata がトリガーへ入る (アクション参照 = Amata) → 20。
    let amata_move_trigger = FormId(0x0005_7AEB);
    let amata_pos0 = rig.actor_pos(amata3).unwrap_or(CG02_START_POS);
    rig.move_player(amata_pos0, None);
    rig.fire_block(amata_move_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
    let s15 = rig.run_until(3000, |r| r.stage(CG03) >= 15);
    println!("[drive] CG03 stage15 到達={} (stage={})", s15, rig.stage(CG03));
    let tease_trigger = rig
        .refs
        .refr_of_base("CG03AmataTeasingTrigger")
        .expect("CG03AmataTeasingTrigger の配置");
    rig.fire_block(tease_trigger, block_type::ON_TRIGGER_ENTER, amata3);
    let s20 = rig.run_until(3000, |r| r.stage(CG03) >= 20);
    println!("[drive] CG03 stage20 到達={} (stage={})", s20, rig.stage(CG03));

    // いじめの場面: Amata / Butch との会話と SayTo 連鎖で解決
    // する (INFO end が 25/28/30/40 を立てる)。到達ステージを
    // 実測して記録する。
    for _ in 0..3 {
        if rig.stage(CG03) >= 40 {
            break;
        }
        let _ = rig.talk_greedy(amata3);
        rig.frames(300);
        if let Some(bp) = rig.actor_pos(rig.rid("CG03ButchREF")) {
            rig.move_player(bp + Vec3::new(30.0, 0.0, 0.0), Some(bp));
        }
        let _ = rig.talk_greedy(rig.rid("CG03ButchREF"));
        rig.frames(300);
    }
    println!(
        "[drive] CG03 場面後 stage={} AmataOutcome={} HitSnake={}",
        rig.stage(CG03),
        rig.qvar(CG03, "AmataOutcome"),
        rig.qvar(CG03, "HitSnake")
    );

    // MrBrotch との会話: GOAT を受ける (→42) か飛ばす (→45)。
    if let Some(bp) = rig.actor_pos(brotch) {
        rig.move_player(bp + Vec3::new(30.0, 0.0, 0.0), Some(bp));
    }
    let brotch_chosen = rig.talk_greedy(brotch);
    println!(
        "[drive] CG03 Brotch 会話: chosen={} stage={}",
        brotch_chosen.len(),
        rig.stage(CG03)
    );
    rig.frames(300);

    if rig.game.vm.quest_manager.get_stage_done(CG03, 45) {
        // スキップ経路: Freddie のトリガーが stageDone 45 を
        // 見てステージ 90 へ直行させる (出荷スクリプトの分岐)。
        let freddie_trigger = rig
            .refs
            .refr_of_base("CG03FreddieBrotchTrigger")
            .expect("CG03FreddieBrotchTrigger の配置");
        rig.fire_block(freddie_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
        let s90 = rig.run_until(3000, |r| r.stage(CG03) >= 90);
        println!("[drive] CG03 stage90 (skip) 到達={}", s90);
    } else {
        // 受験経路: 教室トリガー (入室 → Brotch EVP、OnTrigger
        // が着席を見て 50/60)。着席機構の到達度を実測する。
        let classroom_trigger = rig
            .refs
            .refr_of_base("CG03ClassroomTrigger")
            .expect("CG03ClassroomTrigger の配置");
        rig.fire_block(classroom_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
        rig.frames(600);
        for _ in 0..10 {
            if rig.stage(CG03) >= 60 {
                break;
            }
            rig.fire_block(classroom_trigger, block_type::ON_TRIGGER, PLAYER);
            rig.frames(120);
        }
        println!(
            "[drive] CG03 教室後 stage={} (受験経路)",
            rig.stage(CG03)
        );
        // 試験提出: Brotch との会話で 70 → 80 → Freddie
        // トリガー (stage 80 でも発火) → 90。
        if rig.stage(CG03) >= 60 {
            let _ = rig.talk_greedy(brotch);
            rig.run_until(6000, |r| r.stage(CG03) >= 80);
            let freddie_trigger = rig
                .refs
                .refr_of_base("CG03FreddieBrotchTrigger")
                .expect("CG03FreddieBrotchTrigger の配置");
            rig.fire_block(freddie_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
            rig.run_until(3000, |r| r.stage(CG03) >= 90);
        }
        println!("[drive] CG03 最終 stage={}", rig.stage(CG03));
    }
    let s90 = rig.run_until(6000, |r| r.stage(CG03) >= 90);
    assert!(
        s90,
        "CG03 ステージ 90 へ進むこと (stage={})",
        rig.stage(CG03)
    );
    // ステージ 90 のタイマー (2.2 秒) → 100 → CG04 開始。
    // 診断 (run61 で 90→100 が発火しなかった件): CG03Script の
    // 終了タイマーブロック (runTimer/timer) の実測値を数回
    // サンプルする。ブロックが走れば timer が減り、変数が
    // SCDA ストアへ同期していなければ初期値のままになる。
    for sample in 0..6 {
        println!(
            "[drive] CG03 timer 診断 #{sample}: runTimer={:?} timer={:?} running={} stage={} show_messages={} menu={:?} pending_stage={}",
            rig.game.vm.get_quest_script_variable(CG03, "runTimer"),
            rig.game.vm.get_quest_script_variable(CG03, "timer"),
            rig.game.vm.quest_manager.is_quest_running(CG03),
            rig.stage(CG03),
            rig.game.vm.show_messages.len(),
            rig.game.open_menu_type(),
            rig.game.vm.pending_stage_scripts.len(),
        );
        if rig.stage(CG03) >= 100 {
            break;
        }
        rig.frames(120);
    }
    let cg04_started = rig.run_until(9000, |r| r.stage(CG04) >= 0 && r.stage(CG03) >= 100);
    assert!(
        cg04_started,
        "CG03 が完了し CG04 が始まること (cg03={}, cg04={})",
        rig.stage(CG03),
        rig.stage(CG04)
    );

    // CG04 ステージ 0 の結果スクリプトが player.moveto
    // CG04PlayerStartMarker でプレイヤーを自室 (Vault101b) へ
    // 移した。本番では MoveTo がセル遷移そのものなので、リグも
    // 目的地セルへ実遷移して追随する (run63 実測: 追随しないと
    // 章全体が Vault101d のシーンのまま空回りし、原子炉ドア等の
    // 配置が引けずに行き詰まる)。
    let start_marker = rig.rid("CG04PlayerStartMarker");
    let marker_rec = rig
        .refs
        .by_id
        .get(&start_marker)
        .expect("CG04PlayerStartMarker の配置");
    let start_tp = fo3_esm::TeleportDoor {
        dest_door: start_marker,
        dest_pos: marker_rec.position,
        dest_rot: marker_rec.rotation,
        flags: 0,
    };
    rig.transition(&start_tp);
    rig.frames(120);
    println!(
        "[drive] CG04 開始セル (Vault101b) へ遷移: stage={}",
        rig.stage(CG04)
    );

    // ================================================================
    // CG04: 脱出 (ステージ 0 → 200、洞窟ドアから外へ)。
    // (主要参照 amata4 / butch4 / overseer4 はテスト冒頭で引く)
    // ================================================================

    // 目覚め: Amata のフォースグリート。挨拶 INFO 0x0002574D の
    // begin がステージ 4 を立てる (挨拶スクリプト実行の実証)。
    // まず本番の Dialogue パッケージ駆動 (S-NPC-12) で挨拶が
    // 来るのを待ち、来なければプレイヤー作動の会話開始
    // (perform_interact、本番経路) へ落とす。
    rig.frames(300);
    if let Some(ap) = rig.actor_pos(amata4) {
        rig.move_player(ap + Vec3::new(30.0, 0.0, 0.0), Some(ap));
    }
    let mut greeted = false;
    for _ in 0..40 {
        rig.frames(50);
        if let Some(chosen) = rig.drain_pending_dialog() {
            println!(
                "[drive] CG04 Amata 強制挨拶 (本番駆動): chosen={} stage={}",
                chosen.len(),
                rig.stage(CG04)
            );
            greeted = true;
            break;
        }
        if rig.stage(CG04) >= 4 {
            greeted = true;
            break;
        }
    }
    if !greeted {
        let greet_chosen = rig.talk_greedy(amata4);
        println!(
            "[drive] CG04 Amata グリート (作動経路): chosen={} stage={}",
            greet_chosen.len(),
            rig.stage(CG04)
        );
    }
    rig.frames(300);
    // 残りの分岐 (ステージ 5/8/10/12) も同じ会話に載る。
    if rig.stage(CG04) < 12 {
        let _ = rig.talk_greedy(amata4);
        rig.frames(300);
    }
    println!("[drive] CG04 stage12 前 stage={}", rig.stage(CG04));

    // 節目セーブ (DRIVE_MILESTONE_SAVE): CG04 ステージ 10
    // (目覚め会話の完了時点) を本番のセーブ経路
    // (save_game_with_placement = quick_save の中身) で保存し、
    // ここで打ち切る。次回は DRIVE_FROM_MILESTONE で別プロセス
    // からロードして続きを駆動する。
    if std::env::var_os("DRIVE_MILESTONE_SAVE").is_some() {
        print_state_digest(&rig, "pre-save");
        let bytes = fo3_engine::save::save_game_with_placement(
            &rig.game.vm,
            rig.game.save_meta(std::time::Duration::from_secs(0)),
            Some(rig.game.player_placement()),
        );
        std::fs::write(MILESTONE_SAVE_PATH, &bytes).expect("節目セーブの書き出し");
        println!(
            "[drive] 節目セーブ保存: {MILESTONE_SAVE_PATH} ({} バイト)",
            bytes.len()
        );
        return;
    }
    } // !from_milestone

    // ステージ 12 について (台帳で確定): 設定者は
    // CG04SecurityBarks の INFO 2 件のみで、その発話経路は
    // Vault101b 側の Allen Mack の SayTo だけ。到達前に
    // Vault101b へ入ると CG04Script がステージ 33 を立てる
    // ため、通常経路では 12 は実質到達不能で、参照する
    // スクリプトも存在しない (getStageDone 12 の使用箇所なし)。
    // よって進行ゲートにはしない。Mack のトリガーは
    // Vault101b 遷移後に発火させる (下記)。

    // [シミュレーション点] Butch の壁トリガー → 18。Butch の
    // 助け要請 (INFO 0x000289B7 の end) → 20。ローチ 3 体を
    // 本番の攻撃経路で倒す → OnDeath 集計 → 30。
    let butch_wall = rig
        .refs
        .refr_of_base("CG04ButchTriggerWall")
        .expect("CG04ButchTriggerWall の配置");
    rig.fire_block(butch_wall, block_type::ON_TRIGGER_ENTER, PLAYER);
    let s18 = rig.run_until(3000, |r| r.stage(CG04) >= 18);
    assert!(s18, "CG04 ステージ 18 (stage={})", rig.stage(CG04));
    if let Some(bp) = rig.actor_pos(butch4) {
        rig.move_player(bp + Vec3::new(30.0, 0.0, 0.0), Some(bp));
    }
    let butch_chosen = rig.talk_to(butch4, &[FormId(0x0002_89B7)]);
    println!(
        "[drive] CG04 Butch 会話: chosen={butch_chosen:?} stage={}",
        rig.stage(CG04)
    );
    let s20 = rig.run_until(3000, |r| r.stage(CG04) >= 20);
    assert!(s20, "CG04 ステージ 20 (stage={})", rig.stage(CG04));
    let roaches = rig
        .refs
        .by_base_edid
        .get("CG04ButchRadroach")
        .cloned()
        .unwrap_or_default();
    println!("[drive] CG04 Butch ローチ配置: {} 体", roaches.len());
    for roach in &roaches {
        let rp = rig
            .refs
            .by_id
            .get(roach)
            .map(|r| Vec3::from(r.position))
            .unwrap_or_default();
        rig.move_player(rp + Vec3::new(0.0, -80.0, 10.0), Some(rp));
        rig.kill(*roach, 60);
    }
    let s30 = rig.run_until(6000, |r| r.stage(CG04) >= 30);
    assert!(
        s30,
        "ローチ全滅でステージ 30 へ進むこと (stage={})",
        rig.stage(CG04)
    );

    // ドア遷移: Vault101d → Vault101b (CG04AtriumToD の
    // 相手ドア 0x0005398B へ繋がるドアを有効化する)。
    let door_to_b = rig
        .refs
        .door_leading_to(FormId(0x0005_398B))
        .expect("Vault101b へ繋がるドア");
    let req = rig.activate(door_to_b);
    let InteractRequest::DoorTransition(tp) = req else {
        panic!("アトリウムのドアが遷移を返すこと: {}", req_kind(&req));
    };
    let tp = tp.clone();
    rig.transition(&tp);
    // CG04Script GameMode: player.getInCell Vault101b == 1 →
    // ステージ 33 (位置同期 + GetInCell 前缀一致の初実証)。
    let s33 = rig.run_until(6000, |r| r.stage(CG04) >= 33);
    assert!(
        s33,
        "Vault101b 入室でステージ 33 へ進むこと (stage={}, cell={:?})",
        rig.stage(CG04),
        rig.game.current_cell
    );

    // [シミュレーション点 S-DRIVE-1] Allen Mack のトリガー
    // (CG04AllenMackTrigger、Vault101b 内): 侵入で doTalk が
    // 立ち、彼の SayTo (CG04SecurityBarks) が発話される。
    // INFO 結果の setstage 12 はステージ 33 到達後のため
    // 単調性で無効 (原典でも同じ)。発話経路の実証として発火
    // する。
    let mack_trigger = rig
        .refs
        .refr_of_base("CG04AllenMackTrigger")
        .expect("CG04AllenMackTrigger の配置");
    rig.fire_block(mack_trigger, block_type::ON_TRIGGER_ENTER, PLAYER);
    rig.frames(300);

    // 尋問の場面: SayTo ループと Overseer / Amata の会話で
    // 38/40 へ。管理局オフィスのトリガー → 60。
    rig.frames(1200);
    if let Some(op) = rig.actor_pos(overseer4) {
        rig.move_player(op + Vec3::new(30.0, 0.0, 0.0), Some(op));
    }
    let _ = rig.talk_greedy(overseer4);
    rig.frames(600);
    println!("[drive] CG04 尋問後 stage={}", rig.stage(CG04));
    rig.fire_block(FormId(0x0005_7E98), block_type::ON_TRIGGER_ENTER, PLAYER);
    let s60 = rig.run_until(6000, |r| r.stage(CG04) >= 60);
    assert!(
        s60,
        "オフィス到達でステージ 60 へ進むこと (stage={})",
        rig.stage(CG04)
    );

    // [原典センサス C-7/C-8 で確定] 原子炉レベル (Vault101
    // Reactor) への寄り道は出荷データでは到達不能であり、
    // 本章には含めない。根拠: (1) Vault101Reactor セルには
    // XTEL 付きドアが 1 つも無く (セル内外とも)、封印された
    // セルである (MS16 版は Trouble on the Homefront 用)。
    // (2) CG04Script の原子炉入室チェック (ステージ 80/100)
    // は全文コメントアウトされ、ステージ 80/100 の設定者は
    // 出荷データのどこにも存在しない。(3) ステージ 110 の
    // 結果スクリプトが参照する "Vault101dDoorToE" は実在
    // しない。スイッチ (CG04ReactorSwitch) のステージ
    // 110/120 設定は残存するが、到達手段が無いため原典でも
    // 発火しない。脱出経路は監督官オフィスから入口レベル
    // (Vault101a) へ直接向かうのが原典の形。
    // 入口レベル (Vault101a) へドア遷移する。
    let door_to_a = rig
        .refs
        .door_between("Vault101b", "Vault101a")
        .expect("入口へ繋がるドア");
    let req = rig.activate(door_to_a);
    let InteractRequest::DoorTransition(tp) = req else {
        panic!("入口のドアが遷移を返すこと: {}", req_kind(&req));
    };
    let tp = tp.clone();
    rig.transition(&tp);

    // 制御ポッド: プレイヤーが直接有効化するとステージ 140、
    // タイマーで 141 → 142、ポッドの GameMode がギアドアを
    // 開け CG04Script のゲートが 144 を立てる。
    // [原典センサス C-9 で確定] ポッドスクリプトの SCTX に
    // 見える `elseif (mode == 1)` は行頭の `;` でコメント
    // アウトされており、出荷 SCDA バイトコードに ELSEIF
    // (0x18) は存在しない。実際の構造は「プレイヤー有効化
    // かつ mode == 0 → setstage 140 / mode = 2」で、
    // 非プレイヤー有効化の分岐 (mode 0→1) を先に踏むと
    // プレイヤー側が無反応になるのが原典の実挙動。
    // Amata の事前有効化は章側の誤った前提だった (run75)。
    let pod = FormId(0x0002_987D);
    let _ = rig.activate(pod);
    let s140 = rig.run_until(6000, |r| r.stage(CG04) >= 140);
    assert!(
        s140,
        "ポッド有効化でステージ 140 へ進むこと (stage={})",
        rig.stage(CG04)
    );
    let s144 = rig.run_until(9000, |r| r.stage(CG04) >= 144);
    println!("[drive] CG04 stage144 到達={} (stage={})", s144, rig.stage(CG04));
    // Amata のセリフ (INFO end) → 145 (ドア解錠)。
    // ステージ 142 の結果 (Amata の moveto) は遅延実行
    // キュー経由で数フレーム遅れて届くため、彼女が移動先
    // (入口レベル) へ実体化するのを待ってから近づく
    // (実プレイではプレイヤーが彼女の到着を待つ時間に
    // 相当。run81 では到着前に会話を試みて空振りした)。
    let amata_arrived = rig.run_until(6000, |r| r.actor_pos(amata4).is_some());
    assert!(
        amata_arrived,
        "Amata が入口レベルへ実体化すること (stage={})",
        rig.stage(CG04)
    );
    if let Some(ap) = rig.actor_pos(amata4) {
        rig.move_player(ap + Vec3::new(30.0, 0.0, 0.0), Some(ap));
    }
    let _ = rig.talk_greedy(amata4);
    let s145 = rig.run_until(6000, |r| r.stage(CG04) >= 145);
    assert!(
        s145,
        "ステージ 145 (出口ドア解錠) へ進むこと (stage={})",
        rig.stage(CG04)
    );

    // 洞窟ドア: 1 回目の有効化で Vault101ExitScript が
    // メッセージを出す (saved 1→2→3)。ボタン 4 (外へ出る)
    // を押すとステージ 150 + ドアの有効化が起きる。
    let cave_door = FormId(0x0002_4720);
    let first_req = rig.activate(cave_door);
    println!("[drive] CG04 洞窟ドア 1 回目: {}", req_kind(&first_req));
    rig.frames(300);
    let msg_count = rig.game.vm.show_messages.len();
    println!("[drive] CG04 出口メッセージ表示数: {msg_count}");
    if msg_count > 0 {
        rig.dismiss_message(Some(4));
    }
    let s150 = rig.run_until(3000, |r| r.stage(CG04) >= 150);
    println!("[drive] CG04 stage150 到達={} (stage={})", s150, rig.stage(CG04));
    // スクリプト自身の activate (ボタン 4 の処理) の代替として
    // 本番の有効化を再発行し、遷移を受け取る。
    let exit_req = rig.activate(cave_door);
    let InteractRequest::DoorTransition(tp) = exit_req else {
        panic!("洞窟ドアが遷移を返すこと: {}", req_kind(&exit_req));
    };
    let tp = tp.clone();
    rig.transition(&tp);
    assert_eq!(
        rig.game.current_cell.as_ref().map(|c| c.form_id),
        Some(FormId(0x0000_2DB4)),
        "ウェイストランドのセルへ出ること"
    );
    // ステージ 150 のタイマー (15 秒) と GetInCell Vault101==0
    // の後始末でステージ 200 (CG04 完了)。
    let s200 = rig.run_until(6000, |r| r.stage(CG04) >= 200);
    assert!(
        s200,
        "CG04 ステージ 200 (脱出完了) へ進むこと (stage={})",
        rig.stage(CG04)
    );
    println!(
        "[drive] 脱出ドライブ完了: CG01={} CG02={} CG03={} CG04={}",
        rig.stage(CG01),
        rig.stage(CG02),
        rig.stage(CG03),
        rig.stage(CG04)
    );
}
