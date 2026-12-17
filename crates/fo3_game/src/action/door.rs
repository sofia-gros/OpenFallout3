//! ワールド・セル遷移ドア (XTEL) によるシーン切り替えモジュール。
//!
//! 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`

use fo3_esm::TeleportDoor;

use fo3_engine::anim::AnimState;
use crate::app::GameSession;
use fo3_engine::loader::load_scene;
use crate::types::update_window_title;
use fo3_engine::types::GameTarget;

/// 遷移先ドア REFR (全体空間 FormID) を含むセルと、その所属
/// ワールドスペースを所有プラグインのファイルから逆引きする。
///
/// 全体空間 ID の出自プラグイン (`LoadOrder::origin_of`) が検索先
/// ファイルであり、ファイル内検索にはローカル空間へ戻した ID を
/// 使う。返るセル／ワールドの FormID は表示と後段の解決のため
/// 全体空間へ戻してある (EDID・グリッド・室内判定は空間に依らない)。
fn resolve_dest_cell(
    data_dir: &str,
    dest_door: fo3_esm::FormId,
) -> Option<(fo3_esm::CellRecord, Option<fo3_esm::WorldRecord>)> {
    let order = fo3_esm::LoadOrder::discover(std::path::Path::new(data_dir)).ok()?;
    let origin = order.origin_of(dest_door)?;
    let info = order.plugins().get(origin)?;
    let local = fo3_engine::loader::localize_id(&order, origin, dest_door)?;
    let mut reader = fo3_esm::EsmReader::open(&info.path).ok()?;
    let (mut cell, _, _, mut parent_world) = match reader.find_cell_containing_refr(local) {
        Ok(Some(found)) => found,
        _ => return None,
    };
    let g = |id: fo3_esm::FormId| order.globalize(origin, id).unwrap_or(id);
    cell.form_id = g(cell.form_id);
    if let Some(world) = &mut parent_world {
        world.form_id = g(world.form_id);
        world.parent_world = world.parent_world.map(g);
        world.climate = world.climate.map(g);
        world.water = world.water.map(g);
    }
    Some((cell, parent_world))
}

/// テレポートドアを通過し、接続先のセルまたはワールドスペースをロードしてシーンを置換する。
pub fn handle_door_transition(app: &mut GameSession, tp: &TeleportDoor) {
    println!(
        "  - テレポートドア起動: 遷移先ドア FormID 0x{:08X}, 出現座標: {:?}, 出現回転: {:?}",
        tp.dest_door.0, tp.dest_pos, tp.dest_rot
    );

    // dest_door の親セルおよび所属ワールドを逆引き検索する。
    // 遷移先ドアの所有プラグインは全体空間 FormID の出自から特定し、
    // そのファイル内で検索する (Step 19 第 3 スライスで S19-1 解消。
    // 従来は Fallout3.esm 固定開封のため DLC 側のドアへ到達でき
    // なかった)。
    let dest_cell_info = resolve_dest_cell(&app.game.data_dir, tp.dest_door);

    let next_target = if let Some((ref c, ref parent_world)) = dest_cell_info {
        println!(
            "  - テレポート先セルを解決: \"{}\" (FormID: 0x{:08X})",
            c.edid, c.form_id.0
        );
        if c.is_interior() || parent_world.is_none() {
            GameTarget::Cell(c.edid.clone())
        } else {
            let world = parent_world.as_ref().unwrap();
            println!(
                "  - 所属ワールドスペースを解決: \"{}\" (FormID: 0x{:08X}, 親: {:?})",
                world.edid, world.form_id.0, world.parent_world
            );
            GameTarget::World(world.edid.clone(), c.grid)
        }
    } else {
        // 遷移先はリンク先ドアの親セルのみで決まる (原典のテレポート
        // 情報構築)。ワールドスペースへのフォールバックは存在しない
        // ため、親セルを特定できない場合は遷移自体を行わない。
        println!(
            "  - 遷移先ドア (FormID: 0x{:08X}) の親セルを特定できないため、遷移を中止します",
            tp.dest_door.0
        );
        return;
    };

    // 遷移先が確定したので、ロード画面を 1 フレーム提示してから
    // 同期ロードに入る (提示フレームが処理中画面に残る)。
    // 場所固有画面の照合には遷移先セルの FormID を渡す。
    app.render_loading_frame(dest_cell_info.as_ref().map(|(c, _)| c.form_id.0));

    // 離脱側の後始末 (S19-6): 置換前に現セルのスクリプトを停止し、
    // シーンアクターの AI 登録を解除する。停止はインスタンス状態を
    // 保持し、再入場時の attach で解除される (ストリーミングの
    // アンロードと同じ意味論)。旧シーンアクターの ID は置換前に拾う。
    let old_scene_actor_ids: Vec<u32> =
        app.scene.actors.iter().map(|a| a.form_id).collect();
    app.game.suspend_departed_cell_scripts(&old_scene_actor_ids);

    println!("  - 次のセルをロード中: {:?}...", next_target);
    let loaded = load_scene(
        &app.device,
        &app.queue,
        &app.context,
        &app.game.data_dir,
        &next_target,
        &mut app.game.vfs,
        &app.game.master_context,
        &mut app.nif_cache,
        &mut app.texture_cache,
        None,
    );

    // シーンおよびワールド状態の置換
    app.scene = loaded.scene;
    app.cell_lighting = loaded.cell_lighting;
    app.game.current_cell = loaded.primary_cell;
    app.placed_lights = loaded.placed_lights;
    app.clear_color = loaded.clear_color;
    app.game.interactables = loaded.interactables;
    app.game.refr_bindings = loaded.refr_bindings;
    app.game.animators.clear();
    app.game.focused_interactable = None;
    // マーカーは前セルのものが残らないよう丸ごと置換する
    app.game.markers = loaded.markers;
    app.game.markers_by_cell = loaded.markers_by_cell;
    app.game.refrs_by_cell = loaded.refrs_by_cell;
    // 実体化の保持・非実体化状態も前セルのものが残らないよう
    // 丸ごと置換する (S19-9、世界の置換と同じ面)。
    app.materialization.replace_builds(&loaded.disabled_builds);
    // AI の目標解決表 (配置の静的位置) も同じ面で置換する
    app.game.ai.replace_refr_positions(&loaded.refr_positions);
    app.game.ai.replace_refr_details(&loaded.refr_placements);
    app.game.anim = AnimState::new(&next_target, &mut app.game.vfs);

    // プレイヤーの出現位置および姿勢角の設定
    let marker_pos = glam::Vec3::new(tp.dest_pos[0], tp.dest_pos[1], tp.dest_pos[2]);
    let ray_origin = marker_pos + glam::Vec3::new(0.0, 0.0, 100.0);
    let ray_dir = glam::Vec3::new(0.0, 0.0, -1.0);
    // character_controller.position はカプセルの中心 (半高 44 + 半径 20 = 64)。
    // 床面の高さをそのまま中心にすると足元が 64 ユニット床下に埋まり、
    // 薄い室内床では下へ抜けて沈む。中心 = 床 + 64 に置く。
    let spawn_pos = if let Some(hit) =
        loaded.physics_world.cast_ray(ray_origin, ray_dir, 200.0)
    {
        println!(
            "  - レイキャスト接地成功: {:.1} -> {:.1}",
            marker_pos.z, hit.point.z
        );
        hit.point + glam::Vec3::new(0.0, 0.0, 65.0)
    } else {
        marker_pos + glam::Vec3::new(0.0, 0.0, 64.0)
    };

    app.game.player.character_controller.position = spawn_pos;
    app.game.player.initial_spawn_point = spawn_pos;
    app.game.player.player_camera.current_eye =
        spawn_pos + glam::Vec3::new(0.0, 0.0, 60.0);
    // The original sets the heading directly from the destination
    // marker Rot.z; the port camera yaw is psi = PI/2 - theta.
    let dest_yaw = std::f32::consts::FRAC_PI_2 - tp.dest_rot[2];
    app.game.player.player_camera.yaw = dest_yaw;
    app.game.player.player_camera.pitch = 0.0;
    app.camera.yaw = dest_yaw;
    app.camera.pitch = 0.0;

    // シーンを丸ごと置換したため、旧シーンの生インデックスを持つプレイヤー
    // アクターは無効 (別アクターを指す) になる。新シーンへ組み立て直す。
    // 年齢・人種・スケールは旧アクターから引き継ぐ (S19-7): 組立は
    // 旧アクターのモデルパーツ (年齢状態で再構築されたものを含む)
    // を使い、状態値は inherit_age_state_from で移す。原典では
    // プレイヤーアクター自体が遷移を跨いで存続する。
    let feet_pos = spawn_pos - glam::Vec3::new(0.0, 0.0, 64.0);
    let old_actor = app.game.player.player_actor.take();
    let rebuilt = match old_actor
        .as_ref()
        .filter(|a| !a.model_part_paths.is_empty())
    {
        Some(old) => fo3_engine::player_build::build_player_actor_with_form_parts(
            &app.device,
            &app.queue,
            &app.context,
            &mut app.game.vfs,
            &mut app.nif_cache,
            &mut app.texture_cache,
            &mut app.scene,
            feet_pos,
            dest_yaw,
            &old.model_part_paths,
            &old.model_first_person_part_paths,
        ),
        None => fo3_engine::player_build::build_player_actor(
            &app.device,
            &app.queue,
            &app.context,
            &mut app.game.vfs,
            &mut app.nif_cache,
            &mut app.texture_cache,
            &mut app.scene,
            feet_pos,
            dest_yaw,
        ),
    };
    match rebuilt {
        Some(mut p) => {
            if let Some(old) = old_actor.as_ref() {
                p.inherit_age_state_from(old);
            }
            p.set_view_mode(app.game.player.player_camera.mode, &mut app.scene.meshes);
            app.game.player.player_actor = Some(p);
        }
        None => {
            app.game.player.player_actor = None;
        }
    }

    // 物理ワールドの再初期化
    app.game.player.physics_world = loaded.physics_world;

    // バックグラウンドロードの保留状態は遷移前のワールドのものなので破棄する
    // (在飛行の結果は wanted 照合で捨てられる。Phase 12-H)。
    if let Some(loader) = &mut app.game.stream_loader {
        loader.reset();
    }

    // ストリーマー状態の再構築: ワールドへ出た場合はロード済みセルを登録し直し、
    // インテリアへ入った場合は無効化する (室内ではグリッド判定を行わない)。
    match &next_target {
        GameTarget::World(world_edid, _) => {
            let mut streamer = fo3_engine::streamer::WorldStreamer::new(
                world_edid.clone(),
                fo3_engine::streamer::EXTERIOR_LOAD_RADIUS,
            );
            for (grid, cells) in &loaded.cells_by_grid {
                streamer.register_grid_cells(*grid, cells);
            }
            app.game.streamer = Some(streamer);
        }
        _ => {
            app.game.streamer = None;
        }
    }

    // 遷移先セルのスクリプト登録 (S19-6): 初期ロードと同じ経路で
    // 遷移先セルのスクリプトを接続し、アクターを AI へ登録する。
    // これが無いとドアで入ったセルのクエスト・NPC スクリプトは
    // 一切走らなかった。登録対象セルの決め方は初期ロードと同一
    // (セル遷移はその EDID、ワールド遷移は空文字)。
    let dest_cell_edid = match &next_target {
        GameTarget::Cell(edid) => edid.clone(),
        _ => String::new(),
    };
    app.game
        .setup_scripts_for_cell(&dest_cell_edid, &app.scene.actors);
    app.game.register_interactable_actors_ai();

    println!("  - セル遷移完了。新しいシーンを描画開始します。");
    update_window_title(&app.window, &next_target);
}
