//! Step 19 回帰テスト: セル遷移の完全性 (S19-5 / S19-6 / S19-7)。
//!
//! CG01 入場レーンの周辺監査で登録された同型欠陥 3 件の固定:
//!
//! 1. S19-6: ドア遷移 (`handle_door_transition`) が遷移先セルの
//!    スクリプト登録も遷移元の停止も行わず、ドアで入ったセルの
//!    NPC スクリプトが走らなかった。本テストは本番の登録・停止
//!    メソッド (setup_scripts_for_cell /
//!    suspend_departed_cell_scripts /
//!    register_interactable_actors_ai) をドア遷移と同じ順序で駆動し、
//!    実ドアペア (Vault101d の XTEL 解決先) を往復する:
//!    遷移先では CG01 Dad の GameMode が停止し (doTalk が消費
//!    されない)、戻ると再開して INFO が選択される。
//! 2. S19-7: プレイヤーアクター再構築時の年齢状態の引き継ぎ
//!    (`PlayerActor::inherit_age_state_from`): 幼児フラグ・人種・
//!    スケール・カメラ高 (実測バインド 118.0 × 0.4 ≒ 47.2) が
//!    再構築後も保たれる。
//! 3. S19-5: 屋外ストリーミングのマージが使う登録台帳
//!    (`ScriptRegistration` + `apply_script_registrations`) が、
//!    初期無効のスクリプト付き配置を初期ロード経路と同じ規則
//!    (アタッチ + disabled 種付け + ベース解決) で登録する。
//!    対象配置は Wasteland 実データから実行時に探索する。
//!
//! 駆動は本番フレームのうち GPU を要しない節を本番順序で回す
//! (step19_cg01_entry_test と同じハーネス)。実データの無い環境
//! ではスキップする。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::{Arc, Mutex};

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_gamebryo_core::NiTransform;
use fo3_nif::NifFile;
use fo3_render::{RenderScene, SkeletonPose};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::action::process_teleport_requests;
use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::loader::{register_marker, ScriptRegistration};
use fo3_engine::player::{camera_node_pose, PlayerActor};
use fo3_engine::script_setup::refr_enabled_static;
use fo3_engine::sound::{SharedPlayback, SoundEngine, SoundOutput};
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";

const CG00: FormId = FormId(0x0001F388);
const CG01: FormId = FormId(0x00014E83);
const CG01_DAD_REF: FormId = FormId(0x0002EA4D);
/// CG01DadSpeech (DIAL 0x0001F3D8) の INFO 群 (実データ実測、
/// step19_cg01_entry_test と同じ集合)。
const CG01_DAD_SPEECH_INFOS: &[u32] = &[
    0x0001F3E8, 0x0001F3E9, 0x0001F3E6, 0x0001F3E7, 0x0001F3E1, 0x0001F3E2, 0x0001F3E3,
    0x0001F3E4, 0x0001F3E5, 0x0001F3E0, 0x0001F3DF, 0x0001F3DE, 0x0001F3DD, 0x0001F3DC,
    0x0002016A, 0x00020169, 0x00020168, 0x00020167, 0x0001F3DB, 0x0001F3DA,
];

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

/// 本番ローダ (loader/cell.rs の refr_enabled) と同じ規則の独立実装
/// (期待値導出用): XESP 親チェーン (フラグ 0x01 で反転) を辿り、
/// 無ければレコードフラグ 0x800 (初期無効) で判定する。
fn production_enabled(
    form_id: u32,
    index: &HashMap<u32, &fo3_esm::RefrRecord>,
    cache: &mut HashMap<u32, bool>,
    depth: u32,
) -> bool {
    if let Some(&enabled) = cache.get(&form_id) {
        return enabled;
    }
    let Some(refr) = index.get(&form_id) else {
        return true;
    };
    let enabled = if let Some(xesp) = refr.enable_parent {
        if depth >= 16 {
            true
        } else {
            let parent_enabled = production_enabled(xesp.parent.0, index, cache, depth + 1);
            if xesp.flags & 0x01 != 0 {
                !parent_enabled
            } else {
                parent_enabled
            }
        }
    } else {
        !refr.initially_disabled()
    };
    cache.insert(form_id, enabled);
    enabled
}

fn data_available() -> bool {
    Path::new(ESM_PATH).exists() && Path::new(MESHES_BSA_PATH).exists()
}

/// ハーネス用の GameState を本番と同じ部品で構築する
/// (step19_cg01_entry_test と同じ構成)。
fn build_game() -> GameState {
    let order = fo3_esm::LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = EsmMasterContext::load_from_load_order(&order).expect("load master");

    let mut vfs = VfsManager::new();
    let archive = fo3_bsa::BsaArchive::open(Path::new(MESHES_BSA_PATH)).expect("open bsa");
    vfs.add_bsa(archive);

    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".to_string()),
        &mut VfsManager::new(),
    );
    let player = fo3_engine::player::PlayerController::new(
        1.0,
        Vec3::new(-5275.8867, -7148.175, 7542.536),
        fo3_physics::RapierPhysicsWorld::new(),
    );
    GameState {
        vm,
        dispatcher,
        master_context: Arc::new(master),
        vfs,
        data_dir: ESM_DIR.to_string(),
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
    }
}

/// 本番ローダの出力 (有効な配置のみ interactables 化、全配置の
/// refrs_by_cell 台帳、マーカー) を実セル走査から再現する。
/// ドア遷移の世界置換はこの集合の丸ごと差し替えに相当する。
fn loader_style_registration(
    game: &mut GameState,
    edid: &str,
) -> (Vec<InteractableObject>, HashMap<u32, Vec<u32>>) {
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let cells = reader
        .find_cell_and_neighbors(edid, 0)
        .expect("cell scan")
        .unwrap_or_else(|| panic!("{edid} exists"));
    let index: HashMap<u32, &fo3_esm::RefrRecord> = cells
        .iter()
        .flat_map(|(_, refrs, _)| refrs.iter().map(|r| (r.form_id.0, r)))
        .collect();
    let mut cache: HashMap<u32, bool> = HashMap::new();
    let mut interactables = Vec::new();
    let mut refrs_by_cell: HashMap<u32, Vec<u32>> = HashMap::new();
    for (cell, refrs, _) in &cells {
        refrs_by_cell.insert(
            cell.form_id.0,
            refrs.iter().map(|r| r.form_id.0).collect(),
        );
        for refr in refrs {
            if !production_enabled(refr.form_id.0, &index, &mut cache, 0) {
                continue;
            }
            if !refr.edid.is_empty() {
                register_marker(
                    &mut game.markers,
                    &mut game.markers_by_cell,
                    cell.form_id.0,
                    refr.form_id.0,
                    &refr.edid,
                    Vec3::from_array(refr.position),
                    Vec3::from_array(refr.rotation),
                );
            }
            let kind = if game.master_context.npc_map.contains_key(&refr.base_object) {
                InteractableKind::Actor {
                    form_id: refr.form_id.0,
                    base_form_id: refr.base_object.0,
                    is_dead: false,
                }
            } else {
                InteractableKind::Item {
                    form_id: refr.form_id.0,
                }
            };
            interactables.push(InteractableObject {
                cell_id: Some(cell.form_id.0),
                form_id: refr.form_id.0,
                base_id: refr.base_object.0,
                edid: refr.edid.clone(),
                name: String::new(),
                position: Vec3::from_array(refr.position),
                height: 0.0,
                radius: 0.0,
                kind,
            });
        }
    }
    (interactables, refrs_by_cell)
}

/// 本番フレームの GPU 不要節 (テレポート消化 → 音声更新 →
/// スクリプト駆動) を本番順序で回し、CG01 Dad の INFO が字幕に
/// 現れたら true を返す。
fn drive_frames(game: &mut GameState, frames: u32) -> bool {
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
    let mut output = VoiceOutput;
    let dt = 1.0 / 30.0;
    for _frame in 0..frames {
        let mut player_teleports = Vec::new();
        process_teleport_requests(game, &mut scene, &mut player_teleports);
        for tp in &player_teleports {
            game.apply_player_teleport(tp);
        }
        game.sound_engine.update(
            dt,
            &mut game.vm,
            &game.master_context,
            &mut game.vfs,
            &mut output,
        );
        game.update_scripts(dt);
        for (sub, _) in game.sound_engine.active_subtitles.values() {
            if CG01_DAD_SPEECH_INFOS.contains(&sub.form_id.0) {
                return true;
            }
        }
    }
    false
}

/// S19-6: ドア遷移の往復で、遷移元のスクリプトが停止し、遷移先
/// (戻り先) の NPC スクリプトが再開する。
#[test]
fn door_transition_suspends_origin_and_resumes_destination() {
    if !data_available() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    let mut game = build_game();

    // 初期ロード相当: Vault101d を登録し、CG01 ステージ 5 まで
    // 連鎖を進める (Dad は Enable され doTalk=1 が立つ)。
    let (interactables, refrs_by_cell) = loader_style_registration(&mut game, "Vault101d");
    game.interactables = interactables;
    game.refrs_by_cell = refrs_by_cell;
    game.setup_scripts_for_cell("Vault101d", &[]);
    game.register_interactable_actors_ai();
    game.vm.set_stage(CG00, 100);
    assert_eq!(game.vm.get_stage(CG01), 5, "連鎖が CG01 ステージ 5 へ到達すること");
    // 注: doTalk はステージ 5 の Result Script が立てる (実機ログで
    // 確認済み)。タイミングの詳細に依存しないよう、検証は遷移先で
    // 駆動した後に行う (クエスト側は停止対象でないため、遷移先でも
    // doTalk は立つが、Dad 本人の GameMode が停止していれば消費
    // されない、が本テストの観測点)。

    // 実ドアペアの解決: Vault101d の XTEL から遷移先セル EDID を引く
    // (本番の resolve_dest_cell と同じ逆引き)。Vault101d 内には同一
    // セル内で対になるドアもあるため、遷移先は別セルに限る。
    let dest_edid = {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
        let cells = reader
            .find_cell_and_neighbors("Vault101d", 0)
            .expect("cell scan")
            .expect("Vault101d exists");
        let origin_ids: Vec<u32> = cells.iter().map(|(c, _, _)| c.form_id.0).collect();
        let mut found = None;
        'outer: for (_, refrs, _) in &cells {
            for refr in refrs {
                if let Some(tp) = &refr.teleport {
                    if let Ok(Some((dest_cell, _, _, _))) =
                        reader.find_cell_containing_refr(tp.dest_door)
                    {
                        if dest_cell.is_interior()
                            && !dest_cell.edid.is_empty()
                            && !origin_ids.contains(&dest_cell.form_id.0)
                        {
                            found = Some(dest_cell.edid.clone());
                            break 'outer;
                        }
                    }
                }
            }
        }
        found.expect("Vault101d から到達できる別室のドアペアが存在すること")
    };

    // ドア遷移 (往路): 離脱側の停止 → 世界置換 → 遷移先の登録。
    game.suspend_departed_cell_scripts(&[]);
    let (interactables, refrs_by_cell) = loader_style_registration(&mut game, &dest_edid);
    game.interactables = interactables;
    game.refrs_by_cell = refrs_by_cell;
    game.setup_scripts_for_cell(&dest_edid, &[]);
    game.register_interactable_actors_ai();

    // 遷移先では Dad の GameMode が停止し、doTalk は消費されない。
    let saw_info_away = drive_frames(&mut game, 300);
    assert!(
        !saw_info_away,
        "遷移先セルでは CG01 Dad の INFO が選択されないこと (GameMode 停止)"
    );
    assert_eq!(
        game.vm.get_attached_script_variable(CG01_DAD_REF, "doTalk"),
        Some(1.0),
        "停止中は doTalk が消費されないこと"
    );

    // ドア遷移 (復路): 同じ手順で Vault101d へ戻る。
    game.suspend_departed_cell_scripts(&[]);
    let (interactables, refrs_by_cell) = loader_style_registration(&mut game, "Vault101d");
    game.interactables = interactables;
    game.refrs_by_cell = refrs_by_cell;
    game.setup_scripts_for_cell("Vault101d", &[]);
    game.register_interactable_actors_ai();

    // 遷移先 (Vault101d) の NPC スクリプトが再開し、INFO が選択される。
    let saw_info_back = drive_frames(&mut game, 900);
    assert!(
        saw_info_back,
        "遷移先セルでは CG01 Dad の最初の INFO が選択されること (GameMode 再開)"
    );
    assert_eq!(
        game.vm.get_attached_script_variable(CG01_DAD_REF, "talking"),
        Some(1.0),
        "Dad の GameMode が SayTo を発行し talking が立つこと"
    );
}

/// S19-7: アクター再構築で年齢・人種・スケール・カメラ高が保たれる。
#[test]
fn player_actor_rebuild_inherits_age_state() {
    if !data_available() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    let mut game = build_game();

    // カメラバインドは実スケルトンの実測 (player_age_tests と同じ)。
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
    assert!((bind - 118.0).abs() < 0.5, "Camera1st バインド実測 ≒ 118.0: {bind}");

    // 旧アクター: CG01 幼児状態 (CaucasianChild 0x000042C2、scale 0.4)。
    let child_race = FormId(0x000042C2);
    let mut old = PlayerActor::new(Vec3::ZERO, 0.0, &mut game.vfs, 0, None, Vec::new(), Vec::new());
    old.camera_bind_height = bind;
    old.young = true;
    old.toddler = true;
    old.base_race = Some(child_race);
    old.effective_race = Some(child_race);
    old.set_scale(0.4);
    old.state_machine.set_toddler(true);

    // 新アクター: 組立直後の既定状態 (成人・scale 1.0)。
    let mut new = PlayerActor::new(Vec3::ZERO, 0.0, &mut game.vfs, 0, None, Vec::new(), Vec::new());
    new.camera_bind_height = bind;
    new.set_scale(1.0);
    assert!(!new.toddler && (new.camera_height - bind).abs() < 0.01);

    new.inherit_age_state_from(&old);
    assert!(new.young, "young フラグが引き継がれること");
    assert!(new.toddler, "toddler フラグが引き継がれること");
    assert_eq!(new.base_race, Some(child_race), "base_race が引き継がれること");
    assert_eq!(
        new.effective_race, Some(child_race),
        "effective_race が引き継がれること"
    );
    assert!((new.scale - 0.4).abs() < 1e-6, "scale 0.4 が引き継がれること");
    assert!(
        (new.camera_height - bind * 0.4).abs() < 0.01,
        "カメラ高が 118.0 × 0.4 ≒ 47.2 になること: {}",
        new.camera_height
    );
    assert!(
        new.state_machine.toddler,
        "移動状態機械の幼児フラグが立つこと"
    );
}

/// S19-5: ストリーミング登録台帳が初期無効のスクリプト付き配置を
/// 初期ロードと同じ規則で登録する。
#[test]
fn streamed_registration_covers_initially_disabled_scripted_refr() {
    if !data_available() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    let mut game = build_game();

    // Wasteland 実データから「初期無効 + スクリプト付き」の配置を
    // 実行時に探索する (期待値はレコードから独立に導出する)。
    let (cell_id, cell_refrs, refr_snapshot, expected_script) = {
        let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
        let (_world, gs, ge) = reader
            .find_world_by_edid("Wasteland")
            .expect("world scan")
            .expect("Wasteland exists");
        let mut found = None;
        'search: for center in [(0, 0), (-8, -2), (-1, -6), (10, 10), (-14, 6), (4, -12)] {
            let (_cells_meta, cells) = reader
                .read_cells_in_world_region(gs, ge, Some(center), 3)
                .expect("region read");
            for (cell, refrs, _) in &cells {
                let index: HashMap<u32, &fo3_esm::RefrRecord> =
                    refrs.iter().map(|r| (r.form_id.0, r)).collect();
                let mut cache: HashMap<u32, bool> = HashMap::new();
                for refr in refrs {
                    if production_enabled(refr.form_id.0, &index, &mut cache, 0) {
                        continue;
                    }
                    let script = refr.script.or_else(|| {
                        game.master_context
                            .npc_map
                            .get(&refr.base_object)
                            .and_then(|n| n.script)
                            .or_else(|| {
                                game.master_context
                                    .model_map
                                    .get(&refr.base_object)
                                    .and_then(|m| m.script)
                            })
                    });
                    if let Some(script) = script {
                        found = Some((cell.form_id.0, refrs.clone(), refr.clone(), script));
                        break 'search;
                    }
                }
            }
        }
        found.expect("Wasteland に初期無効のスクリプト付き配置が存在すること")
    };

    // 登録台帳は本番の組み立て (ローダーと同じ from_refr +
    // refr_enabled_static) で作る。
    let refr_id = refr_snapshot.form_id;
    let base_id = refr_snapshot.base_object;
    let cell_index: HashMap<u32, &fo3_esm::RefrRecord> =
        cell_refrs.iter().map(|r| (r.form_id.0, r)).collect();
    let enabled = refr_enabled_static(refr_id.0, &cell_index, &mut HashMap::new(), 0);
    assert!(!enabled, "前提: 対象配置は初期無効であること");
    let registration = ScriptRegistration::from_refr(cell_id, &refr_snapshot, enabled);

    // 負対照: 適用前は未登録。
    assert!(
        !game.vm.attached_scripts.contains_key(&refr_id),
        "前提: 適用前はスクリプト未接続であること"
    );

    game.apply_script_registrations(&[registration]);

    assert_eq!(
        game.vm.attached_scripts.get(&refr_id),
        Some(&expected_script),
        "初期無効でもベース/SCRI スクリプトが接続されること"
    );
    assert!(
        game.vm.disabled_objects.contains(&refr_id),
        "初期無効として disabled_objects へ種付けされること"
    );
    assert_eq!(
        game.vm.refr_base_map.get(&refr_id),
        Some(&base_id),
        "ベース解決表へ登録されること"
    );
    if !refr_snapshot.edid.is_empty() {
        assert_eq!(
            game.vm
                .edid_map
                .get(&refr_snapshot.edid.to_ascii_uppercase()),
            Some(&refr_id),
            "EDID 解決表へ登録されること"
        );
    }
}
