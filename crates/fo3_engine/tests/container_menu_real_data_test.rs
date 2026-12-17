//! S-GUI-22 実データ検証: Vault101d の実配置コンテナを本番の
//! 作動経路 (`action::perform_interact`) で開き、コンテナメニュー
//! 状態 (`ui::ContainerUiState`) の受け渡し (両方向・個数指定・
//! 全取り) が所持品 (PlayerInventory + VM 所持品) と一致する
//! ことを固定する。
//!
//! 対象コンテナは実 ESM の走査で決定的に選ぶ: Vault101d の REFR
//! 順で最初に見つかる、錠なし・スクリプトなし・CNTO 展開後の中身
//! が空でない CONT 配置。個数指定の検証には個数 6 以上のスタック
//! を持つ配置を優先する (無ければ個数指定の検証だけ条件付きで
//! 省く)。実 ESM が無い環境ではスキップする。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::RenderScene;
use glam::Vec3;

use fo3_engine::action::{perform_interact, InteractRequest};
use fo3_engine::interact::{InteractableKind, InteractableObject};
use fo3_engine::types::GameTarget;
use fo3_engine::ui::container::{ContainerPane, ContainerUiState};
use fo3_engine::GameState;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn build_game(master: EsmMasterContext) -> GameState {
    let mut vm = fo3_script::ScriptVm::new();
    vm.initialize_from_master(&master);
    let mut dispatcher = fo3_script::EventDispatcher::new();
    dispatcher.register_all_scripts(&master.script_map);
    let combat = fo3_engine::combat::CombatResolver::from_master(&master);
    let radio_manager = fo3_engine::radio::RadioManager::new(&master);
    let mut vfs = fo3_vfs::VfsManager::new();
    let anim = fo3_engine::anim::AnimState::new(&GameTarget::Cell("Vault101d".into()), &mut vfs);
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

/// Vault101d の配置から検証対象コンテナを選ぶ。
/// 戻り値: (配置オブジェクト, ベース CONT の FormID)。
fn pick_container(game: &GameState) -> Option<(InteractableObject, FormId)> {
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let (_cell, refrs, _) = reader
        .find_cell_by_edid("Vault101d")
        .expect("find cell")
        .expect("Vault101d セルが存在すること");
    let ctx = &game.master_context;
    let mut fallback: Option<(InteractableObject, FormId)> = None;
    for refr in &refrs {
        let Some(info) = ctx.model_map.get(&refr.base_object) else {
            continue;
        };
        if info.record_type != fo3_esm::types::REC_CONT || refr.lock.is_some() {
            continue;
        }
        let Some(cont) = ctx.cont_map.get(&refr.base_object) else {
            continue;
        };
        if cont.script.is_some() || cont.items.is_empty() {
            continue;
        }
        let seeded = ContainerUiState::from_record(refr.form_id.0, cont, ctx);
        if seeded.items.is_empty() {
            continue;
        }
        let obj = InteractableObject {
            cell_id: Some(0),
            form_id: refr.form_id.0,
            base_id: refr.base_object.0,
            edid: refr.edid.clone(),
            name: if refr.edid.is_empty() {
                info.edid.clone()
            } else {
                refr.edid.clone()
            },
            position: Vec3::from(refr.position),
            height: 60.0,
            radius: 45.0,
            kind: InteractableKind::Container {
                form_id: refr.base_object.0,
                lock: None,
                is_open: false,
            },
        };
        let has_big_stack = seeded.items.iter().any(|s| {
            s.count > fo3_engine::ui::container::ASK_QUANTITY_AT
                && s.form_id != fo3_engine::ui::container::CAPS_FORM_ID
                && fo3_engine::ui::container::item_weight(ctx, s.form_id) > 0.0
        });
        if has_big_stack {
            return Some((obj, refr.base_object));
        }
        if fallback.is_none() {
            fallback = Some((obj, refr.base_object));
        }
    }
    fallback
}

#[test]
fn container_menu_transfer_with_real_data() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    // 新設マップの実データ固定: Vault 101 のコンテナが引けること。
    assert!(
        master.cont_map.len() > 100,
        "CONT マップが実データで埋まること ({} 件)",
        master.cont_map.len()
    );
    assert!(master.misc_map.len() > 100, "MISC マップが埋まること");
    let mut game = build_game(master);

    let (obj, base_id) = pick_container(&game).expect("検証対象コンテナが Vault101d にあること");
    println!(
        "対象コンテナ: REFR 0x{:08X} / CONT 0x{:08X} ({})",
        obj.form_id, base_id.0, obj.name
    );
    let pos = obj.position;
    game.focused_interactable = Some(obj.clone());
    game.interactables = vec![obj];

    // 本番の作動経路で開く -> OpenContainer が返ること。
    let mut scene = empty_scene();
    let request = perform_interact(&mut game, &mut scene, None, pos);
    let InteractRequest::OpenContainer(mut state) = request else {
        panic!("コンテナ作動は OpenContainer を返すこと");
    };
    assert_eq!(state.base_id, base_id);
    assert!(!state.title.is_empty(), "表示名が解決すること");
    assert!(!state.items.is_empty(), "CNTO の中身が種付けされること");
    let initial_total: u32 = state.items.iter().map(|s| s.count).sum();
    println!(
        "種付け: {} スタック / 計 {} 個 (題: {})",
        state.items.len(),
        initial_total,
        state.title
    );

    let ctx = game.master_context.clone();

    // 個数指定: 閾値超かつ重量のあるスタックがあれば、作動で
    // 個数指定が開き、2 個だけ移す (金 / 重量 0 のスタックは
    // 原典の skipQuantityCheck で全数移動になるため対象外)。
    if let Some(idx) = state.items.iter().position(|s| {
        s.count > fo3_engine::ui::container::ASK_QUANTITY_AT
            && s.form_id != fo3_engine::ui::container::CAPS_FORM_ID
            && fo3_engine::ui::container::item_weight(&ctx, s.form_id) > 0.0
    }) {
        let stack = state.items[idx].clone();
        state.container_sel = idx;
        assert!(
            !state.activate_selected(&mut game.inventory, &mut game.vm, &ctx),
            "閾値超のスタックは個数指定を開くこと"
        );
        let pending = state.pending.clone().expect("個数指定が保留中であること");
        assert_eq!(pending.form_id, stack.form_id);
        assert_eq!(pending.max, stack.count);
        state.adjust_quantity(-((stack.count - 2) as i32));
        assert_eq!(state.pending.as_ref().unwrap().amount, 2);
        assert!(state.confirm_quantity(&mut game.inventory, &mut game.vm));
        assert_eq!(game.inventory.get_count(stack.form_id), 2);
        assert_eq!(game.vm.get_item_count(stack.form_id), 2);
        let after = state
            .items
            .iter()
            .find(|s| s.form_id == stack.form_id)
            .map(|s| s.count)
            .unwrap_or(0);
        assert_eq!(after, stack.count - 2);
        println!("個数指定: {} を 2 個取得", stack.name);
    } else {
        println!("個数指定の検証は条件付きで省略 (閾値超スタックなし)");
    }

    // 単品取得: 先頭スタックを作動する。移動個数は原典の規則
    // 通り (コンテナ側の金 / 重量 0 は全数、それ以外は 1 個) を
    // 期待値として照合する。
    let first = state.items.first().cloned().expect("中身が残っていること");
    let idx = state
        .items
        .iter()
        .position(|s| s.form_id == first.form_id)
        .unwrap();
    state.container_sel = idx;
    let skip_all = first.form_id == fo3_engine::ui::container::CAPS_FORM_ID
        || fo3_engine::ui::container::item_weight(&ctx, first.form_id) <= 0.0;
    let expected = if skip_all { first.count } else { 1 };
    let before_player = game.inventory.get_count(first.form_id);
    if state.activate_selected(&mut game.inventory, &mut game.vm, &ctx) {
        // 即時移動した場合は規則通りの個数であること。
        assert_eq!(
            game.inventory.get_count(first.form_id),
            before_player + expected,
            "即時移動の個数が原典規則と一致すること"
        );
    } else {
        // 個数指定が開いた場合は 1 個に絞って確定する。
        state.adjust_quantity(-((first.count - 1) as i32));
        assert!(state.confirm_quantity(&mut game.inventory, &mut game.vm));
        assert_eq!(game.inventory.get_count(first.form_id), before_player + 1);
    }
    let gained = game.inventory.get_count(first.form_id) - before_player;
    assert_eq!(game.vm.get_item_count(first.form_id), before_player + gained);
    println!("単品取得: {} を {gained} 個取得", first.name);

    // 逆方向: プレイヤーから 1 個戻す。
    let after_gain = game.inventory.get_count(first.form_id);
    let rows = ContainerUiState::player_rows(&game.inventory);
    let pidx = rows
        .iter()
        .position(|r| r.form_id == first.form_id)
        .expect("プレイヤー側に取得アイテムがあること");
    state.pane = ContainerPane::Player;
    state.player_sel = pidx;
    let cont_before = state
        .items
        .iter()
        .find(|s| s.form_id == first.form_id)
        .map(|s| s.count)
        .unwrap_or(0);
    if state.activate_selected(&mut game.inventory, &mut game.vm, &ctx) {
        // 1 個戻った。
    } else {
        state.adjust_quantity(-((rows[pidx].count - 1) as i32));
        assert!(state.confirm_quantity(&mut game.inventory, &mut game.vm));
    }
    assert_eq!(game.inventory.get_count(first.form_id), after_gain - 1);
    assert_eq!(game.vm.get_item_count(first.form_id), after_gain - 1);
    let cont_after = state
        .items
        .iter()
        .find(|s| s.form_id == first.form_id)
        .map(|s| s.count)
        .unwrap_or(0);
    assert_eq!(cont_after, cont_before + 1);
    println!("逆方向: {} を 1 個戻した", first.name);

    // 全取り: コンテナが空になり、総数が保存されること。
    let cont_total: u32 = state.items.iter().map(|s| s.count).sum();
    let player_total: u32 = game.inventory.iter().map(|e| e.count).sum();
    let moved = state.take_all(&mut game.inventory, &mut game.vm);
    assert_eq!(moved, cont_total);
    assert!(state.items.is_empty());
    assert!(state.is_closed, "全取りでメニューが閉じること");
    let player_after: u32 = game.inventory.iter().map(|e| e.count).sum();
    assert_eq!(player_after, player_total + cont_total);
    // VM 側の総数も一致すること。
    let vm_total: u32 = game
        .inventory
        .iter()
        .map(|e| game.vm.get_item_count(e.form_id))
        .sum();
    assert_eq!(vm_total, player_after);
    println!("全取り: {moved} 個を移動して閉じた");
}
