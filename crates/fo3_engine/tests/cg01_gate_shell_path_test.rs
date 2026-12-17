//! CG01 プレイペンゲートの「殻経路」リグレッション
//! (2026-12-17 実機ブロッカーの恒久固定)。
//!
//! 実機セッション (build-0274f6a-wip、
//! evidence/2026-12-17/fo3_game-wip-2203.log) で、CG01 の
//! プレイペンゲートに [インタラクト検知] が何度も出るのに
//! [インタラクト実行] が 0 件で、ゲートが開かず進行停止した。
//! 原因は殻 (fo3_game) の E 入力ゲートが発明条件
//! `!in_chargen` で作動を落としていたこと。本テストは殻が
//! 最終的に呼ぶ本番経路そのもの
//! (`loader::load_scene` の本番ローダー →
//! `GameState::setup_scripts_for_cell` の本番登録 →
//! `action::perform_interact` の本番作動) を、実機セッションと
//! 同じ VM 状態 (SetInCharGen 1 のまま、移動のみ有効) で駆動し、
//! 以下を固定する:
//!
//! - ゲートの表示名がベース DOOR の FULL ("Gate Door") で、
//!   プロンプトに編集用 ID (CG01PlaypenGateREF) が出ないこと。
//! - ステージ 10 で E 作動するとゲートが開くこと
//!   (CG01PlaypenGateSCRIPT の末尾 `Activate` が既定処理を
//!   実行する原典仕様)。
//! - ステージ 20 で作動するとステージ 30 へ進むこと
//!   (同スクリプトの OnActivate 本体)。
//! - お父さん (CG01DadREF) への作動では会話もステージ進行も
//!   起きないこと (CG01DadSCRIPT の OnActivate は原典でも
//!   空: 「can't talk to Dad in CG01」)。
//!
//! 原典 (実 ESM の SCTX / レコード実測):
//! - CG01PlaypenGateSCRIPT (0x0002EA3C、ベース DOOR
//!   0x000479D3 の SCRI): `begin OnActivate / if IsActionRef
//!   player == 1 && getStage CG01 == 20 / setstage CG01 30 /
//!   endif / Activate / end`。ゲート REFR 0x00047803 に錠
//!   (XLOC) は無く、ベース FNAM = 0。
//! - SetInCharGen は CG00 ステージ 0 と CG01 ステージ 5 で
//!   1 にされるだけで、0 に戻すのは CG04 (0x00014E86) の
//!   Result Script の 1 箇所のみ (実 ESM 全文実測)。つまり
//!   CG01 全体は chargen 状態のまま進み、その間の作動は
//!   原典の設計どおり成立しなければならない。
//!
//! 実データ / GPU (swiftshader 含む) が無い環境ではスキップする。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::{NifCache, RenderContext};
use fo3_vfs::VfsManager;
use glam::Vec3;

use fo3_engine::action::perform_interact;
use fo3_engine::interact::InteractableKind;
use fo3_engine::loader::load_scene;
use fo3_engine::types::GameTarget;
use fo3_engine::GameState;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const GAME_DATA: &str = "/home/hatch/workspace/openfallout3/game-data";

const CG01: FormId = FormId(0x0001_4E83);
const GATE_REF: FormId = FormId(0x0004_7803);
const DAD_REF: FormId = FormId(0x0002_EA4D);
const PLAYER: FormId = FormId(0x0000_0014);

/// 最小ブロッカー (step19_cg01_dad_anim_test と同じ実証済みパターン)。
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

/// ソフトウェア Vulkan を含むヘッドレスデバイス。
fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    let features = adapter.features();
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("cg01-gate-shell-path-test"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

fn build_game(master: EsmMasterContext, vfs: VfsManager) -> GameState {
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut anim_vfs = VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(
        &GameTarget::Cell("Vault101d".into()),
        &mut anim_vfs,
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
        sound_engine: fo3_engine::sound::SoundEngine::new(),
        music_manager: fo3_engine::music::MusicManager::new(),
        radio_manager,
        chargen_menu: fo3_engine::chargen_menu::ChargenMenu::new(),
        current_cell: None,
    }
}

#[test]
fn cg01_playpen_gate_shell_path() {
    if !Path::new(ESM_PATH).exists() || !Path::new(GAME_DATA).exists() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    // 本番と同じ描画デバイス (ヘッドレスでは swiftshader)。
    let Some((device, queue)) = headless_device() else {
        eprintln!("GPU デバイスが作れないためスキップ");
        return;
    };
    let context = RenderContext::new(&device, wgpu::TextureFormat::Bgra8UnormSrgb);

    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");

    // 本番 VFS (game-data の BSA 群) と本番ローダーでセルを構築する。
    let mut vfs = VfsManager::new();
    for name in ["Fallout - Meshes.bsa", "Fallout - Textures.bsa"] {
        let path = Path::new(GAME_DATA).join(name);
        let archive = fo3_bsa::BsaArchive::open(&path).expect("open bsa");
        vfs.add_bsa(archive);
    }
    let mut nif_cache = NifCache::new();
    let mut texture_cache = HashMap::new();
    let mut loaded = load_scene(
        &device,
        &queue,
        &context,
        ESM_DIR,
        &GameTarget::Cell("Vault101d".to_string()),
        &mut vfs,
        &master,
        &mut nif_cache,
        &mut texture_cache,
        None,
    );

    // ゲートが本番ローダーの構築物として存在し、表示名が FULL
    // 由来であること。
    let gate = loaded
        .interactables
        .iter()
        .find(|o| o.form_id == GATE_REF.0)
        .cloned()
        .expect("プレイペンゲートがローダーで構築されること");
    assert_eq!(
        gate.name, "Gate Door",
        "表示名はベース DOOR の FULL でなければならない (EDID の漏出は実機バグ)"
    );
    let prompt = gate.prompt_text();
    assert!(
        prompt.contains("Gate Door") && !prompt.contains("CG01PlaypenGateREF"),
        "プロンプト表示が原典どおりでない: {prompt}"
    );
    assert!(
        matches!(gate.kind, InteractableKind::Door { is_open: false, .. }),
        "ゲートは初期状態で閉じていること"
    );
    let gate_pos = gate.position;

    let mut game = build_game(master, vfs);
    game.interactables = loaded.interactables;
    game.refr_bindings = std::mem::take(&mut loaded.refr_bindings);
    // 本番の登録経路 (ゲート / お父さんのスクリプト実体化)。
    game.setup_scripts_for_cell("Vault101d", &[]);
    assert!(
        game.dispatcher.instances.contains_key(&GATE_REF),
        "ゲートのスクリプトインスタンスが登録されること"
    );
    assert!(
        game.dispatcher.instances.contains_key(&DAD_REF),
        "お父さんのスクリプトインスタンスが登録されること"
    );

    // 実機セッションと同じ VM 状態を本番スクリプト実行で再現する:
    // ステージ 0 → 5 の結果で SetInCharGen 1、ステージ 10 の
    // 結果で移動のみ有効。
    game.vm.set_stage(CG01, 0);
    for _ in 0..4 {
        game.update_scripts(0.1);
    }
    assert_eq!(game.vm.get_stage(CG01), 5, "ステージ 0 の結果で 5 へ進むこと");
    assert!(
        game.vm.in_chargen,
        "CG01 ステージ 5 の結果で SetInCharGen 1 が立つこと (実機状態の再現)"
    );
    game.vm.set_stage(CG01, 10);
    for _ in 0..4 {
        game.update_scripts(0.1);
    }
    assert!(
        game.vm.player_controls.movement,
        "ステージ 10 の結果で移動が有効になること"
    );
    assert!(
        game.vm.in_chargen,
        "ステージ 10 でも chargen は立ったまま (原典: 解除は CG04 のみ)"
    );

    // 殻が E で呼ぶ本番作動: ゲートが開くこと。
    game.focused_interactable = Some(gate.clone());
    let mut scene = loaded.scene;
    let _ = perform_interact(&mut game, &mut scene, None, gate_pos);
    let gate_after = game
        .interactables
        .iter()
        .find(|o| o.form_id == GATE_REF.0)
        .expect("ゲートが残っていること");
    assert!(
        matches!(gate_after.kind, InteractableKind::Door { is_open: true, .. }),
        "ステージ 10 の E 作動でゲートが開くこと (スクリプト末尾 Activate の既定処理)"
    );
    assert_eq!(
        game.vm.get_stage(CG01),
        10,
        "ステージ 10 の作動ではステージは進まないこと"
    );

    // ステージ 20 では作動でステージ 30 へ進むこと
    // (OnActivate 本体)。フォーカスは最新の状態で張り直す。
    game.vm.set_stage(CG01, 20);
    for _ in 0..4 {
        game.update_scripts(0.1);
    }
    let gate_now = game
        .interactables
        .iter()
        .find(|o| o.form_id == GATE_REF.0)
        .cloned()
        .expect("ゲートが残っていること");
    game.focused_interactable = Some(gate_now);
    let _ = perform_interact(&mut game, &mut scene, None, gate_pos);
    assert_eq!(
        game.vm.get_stage(CG01),
        30,
        "ステージ 20 の作動でステージ 30 へ進むこと"
    );

    // お父さんへの作動は原典でも無反応 (OnActivate が空)。
    // 会話が開かず、ステージも進まないことを固定する。
    let stage_before = game.vm.get_stage(CG01);
    let suppressed = game
        .dispatcher
        .dispatch_activate(DAD_REF, PLAYER, &mut game.vm)
        .expect("dispatch_activate dad");
    assert!(
        suppressed,
        "お父さんの OnActivate ブロックが存在し、既定処理は走らないこと"
    );
    assert_eq!(
        game.vm.get_stage(CG01),
        stage_before,
        "お父さんへの作動でステージが進まないこと"
    );
}
