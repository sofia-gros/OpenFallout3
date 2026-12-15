//! ワールド・セル遷移ドア (XTEL) によるシーン切り替えモジュール。
//!
//! 参照元: Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`

use fo3_esm::TeleportDoor;

use fo3_engine::anim::AnimState;
use crate::app::GameSession;
use fo3_engine::loader::load_scene;
use crate::types::update_window_title;
use fo3_engine::types::GameTarget;

/// テレポートドアを通過し、接続先のセルまたはワールドスペースをロードしてシーンを置換する。
pub fn handle_door_transition(app: &mut GameSession, tp: &TeleportDoor) {
    println!(
        "  - テレポートドア起動: 遷移先ドア FormID 0x{:08X}, 出現座標: {:?}, 出現回転: {:?}",
        tp.dest_door.0, tp.dest_pos, tp.dest_rot
    );

    // Fallout3.esm から dest_door の親セルおよび所属ワールドを逆引き検索
    let esm_path = std::path::Path::new(&app.game.data_dir).join("Fallout3.esm");
    let dest_cell_info = if let Ok(mut reader) = fo3_esm::EsmReader::open(&esm_path) {
        match reader.find_cell_containing_refr(tp.dest_door) {
            Ok(Some((cell, _, _, parent_world))) => Some((cell, parent_world)),
            _ => None,
        }
    } else {
        None
    };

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
    let feet_pos = spawn_pos - glam::Vec3::new(0.0, 0.0, 64.0);
    let rebuilt = fo3_engine::player_build::build_player_actor(
        &app.device,
        &app.queue,
        &app.context,
        &mut app.game.vfs,
        &mut app.nif_cache,
        &mut app.texture_cache,
        &mut app.scene,
        feet_pos,
        dest_yaw,
    );
    match rebuilt {
        Some(mut p) => {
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

    println!("  - セル遷移完了。新しいシーンを描画開始します。");
    update_window_title(&app.window, &next_target);
}
