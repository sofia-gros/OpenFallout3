//! 毎フレームの更新本体 (`GameState::update`) (Phase 3 Step 8 S8-8 で
//! 旧ビューアーの `app/update.rs` から移送)。
//!
//! 処理順序は移送前と同一に保つ: プレイヤーシミュレーション→
//! ムービー要求の消化→テレポート／パッケージ要求の消化→
//! ストリーミング差分→AI→音声→アクター更新→スクリプト GameMode→
//! イメージスペース→インタラクト判定。
//!
//! 提示側の仕事 (入力取得・ゲームパッドポーリング・GPU Uniform 書き込み・
//! 描画) はゲーム exe 側に残り、本メソッドへは [`FrameInput`] と
//! [`FrameSeams`] で渡る。
//!
//! 参照元: Gamebryo 2.6 `NiAVObject::Update` / レンダリングパイプライン & スクリプト駆動

use fo3_esm::FormId;

use crate::frame::{sync_orbit_camera_from_player, FrameInput, FrameSeams};
use crate::interact::{
    find_focused_actor_within, find_focused_by_raycast, find_focused_interactable,
    F_ACTIVATE_PICK_LENGTH,
};
use crate::types::GameTarget;
use crate::GameState;

impl GameState {
    /// プレイヤーへのテレポート配置をコントローラとカメラへ適用する。
    ///
    /// 参照元: 原典 MoveTo のプレイヤー分岐 (FUN_00528730 が
    /// Player()->FUN_007882f0 へ配置ノードを渡す)。マーカー座標は
    /// 足元 (床面) の位置であり、カプセル中心は +64 (カプセル
    /// feet_offset と一致)、初期スポーン点も同じ配置へ付け替える。
    /// カメラ yaw はマーカー Rot.z (heading θ) から ψ = π/2 − θ で
    /// 変換する。戻り値は適用したカメラ yaw (継ぎ目側の同期用)。
    pub fn apply_player_teleport(&mut self, tp: &crate::action::PlayerTeleport) -> f32 {
        let pos = tp.position;
        // マーカー座標は足元 (床面) の位置。カプセル中心は足元 +
        // feet_offset (形態スケールで変わるため固定値にしない)。
        let capsule_offset = self.player.character_controller.feet_offset();
        self.player.character_controller.position =
            pos + glam::Vec3::new(0.0, 0.0, capsule_offset);
        self.player.initial_spawn_point = pos + glam::Vec3::new(0.0, 0.0, 64.0);
        self.player.player_camera.current_eye = pos + glam::Vec3::new(0.0, 0.0, 60.0);
        // The original sets the heading directly from the marker
        // Rot.z; the port camera yaw is psi = PI/2 - theta.
        let dest_yaw = std::f32::consts::FRAC_PI_2 - tp.rotation.z;
        self.player.player_camera.yaw = dest_yaw;
        if let Some(ref mut player) = self.player.player_actor {
            player.position = pos;
        }
        dest_yaw
    }

    /// パッケージ手続きの完了を所有者スクリプトへ通知する
    /// (OnPackageDone)。原典では Travel/Escort の目標到着で手続きが
    /// 完了し、`Begin OnPackageDone <PACK>` ブロック (SCDA ブロック
    /// 種別 16) が発火する。実測: CG01DadSCRIPT の同ブロックが
    /// setstage CG01 18 (CloseDoor 完了) と 72 (Return 完了) を担い、
    /// この通知が無いと CG01 の進行が止まる。出荷 SCPT 全数調査では
    /// 種別 16 は 48 件使われている。Begin 引数の PACK 参照は参照
    /// リストの 1 始まりインデックス (SCDA の `resolve_ref` と同じ
    /// 規約) で照合する。
    pub fn dispatch_package_completions(&mut self) {
        let completed: Vec<(FormId, FormId)> = self.ai.completed_events.drain(..).collect();
        for (actor, pack) in completed {
            let Some(script_id) = self
                .dispatcher
                .instances
                .get(&actor)
                .map(|i| i.script_form_id)
            else {
                continue;
            };
            let Some(record) = self.dispatcher.scripts.get(&script_id).cloned() else {
                continue;
            };
            let gate = |block: &fo3_script::scda::Block,
                        ctx: &fo3_script::scda::ScriptContext|
             -> bool {
                match block.params.first() {
                    None => true,
                    Some(fo3_script::scda::Operand::Ref(i))
                    | Some(fo3_script::scda::Operand::RefVar(i, _)) => {
                        ctx.refs.get((*i as usize).saturating_sub(1))
                            == Some(&fo3_script::scda::RefEntry::Form(pack))
                    }
                    Some(_) => true,
                }
            };
            println!(
                "[AI] アクター 0x{:08X} のパッケージ 0x{:08X} が完了 (OnPackageDone)",
                actor.0, pack.0
            );
            let _ = self.vm.execute_scpt_block_where(
                &record,
                Some(actor),
                fo3_script::scda::block_type::ON_PACKAGE_END,
                None,
                &gate,
            );
        }
    }

    /// 毎フレームのワールド状態、物理、スクリプト、アニメーション、カメラの更新を行う。
    ///
    /// 署名に winit／wgpu 型は含めない (GPU 資源は [`FrameSeams`] の
    /// 列挙された継ぎ目として `fo3_render` 経由で渡る)。
    pub fn update(&mut self, input: &FrameInput, seams: &mut FrameSeams<'_>) {
        // 入力スナップショットで移動シミュレーションを進める。
        // 実機標準モードでは描画用オービットカメラへ視点を同期し、
        // フリーオービット中はシミュレーションを止めてフレーム時刻だけ進める。
        // V.A.T.S. 選択中は原典どおりプレイヤーも静止し、視点は
        // V.A.T.S. カメラ (モード 4) が持つため同期も行わない。
        let dt = if seams.vats.is_selecting() {
            self.player.advance_clock()
        } else if input.simulate_player {
            // スクリプト経由の所持品・装備変更を先に同期し、
            // 抜刀状態 (`IsWeaponOut`) と DNAM アニメーション種別を
            // 一人称腕ロコモーション・構え可否へ同期する (S-PLR-2 / 4A)。
            self.sync_player_inventory_and_equipment_from_vm();
            let drawn = self.player.attack.is_drawn();
            self.vm.world_state.player_weapon_out = drawn;
            let weapon_rec = self
                .combat
                .equipped_player_weapon()
                .and_then(|fid| self.master_context.weapon_map.get(&fid));
            let dnam_type = weapon_rec.map(|weapon| {
                weapon
                    .dnam
                    .as_ref()
                    .map(|d| d.animation_type)
                    .unwrap_or(weapon.weapon_type)
            });
            let sight_fov = weapon_rec
                .and_then(|w| w.dnam.as_ref())
                .map(|d| d.sight_fov())
                .filter(|f| f.is_finite() && *f > 10.0 && *f < 75.0)
                .unwrap_or(50.0);
            self.player.player_camera.aim_target_fov_deg = sight_fov;
            self.player.attack.can_iron_sights =
                dnam_type.is_some_and(|t| (3..=9).contains(&t));
            let anim_type = if drawn { dnam_type.unwrap_or(0) } else { 0 };
            if let Some(actor) = self.player.player_actor.as_mut() {
                actor.set_weapon_anim_type(anim_type, &mut self.vfs);
            }
            let dt = self.player.update(&input.player);
            sync_orbit_camera_from_player(self, seams.camera);
            dt
        } else {
            seams.camera.override_eye = None;
            self.player.advance_clock()
        };

        self.frame_count += 1;
        if self.frame_count <= 5 || self.frame_count % 30 == 0 {
            println!(
                "[ENGINE:HEARTBEAT] Frame {} (dt: {:.3}s, bink: {})",
                self.frame_count,
                dt,
                seams.movie.movie_playing()
            );
        }

        // 0. スクリプトからの動画再生要求の消化
        // playBink コマンドはファイル名のみを渡すため、data_dir/Video/ パスに解決する。
        // 参照元: Fallout 3 実機 `playBink "1 year later.bik"` — Data/Video/ フォルダ基準
        // 別ウィンドウは生成せず、ゲームウィンドウ内テクスチャとして描画する。
        // 再生資源の所有は提示側 (`MovieOutput`) にある。
        while !self.vm.play_bink_queue.is_empty() {
            let bink_name = self.vm.play_bink_queue.remove(0);
            let bink_path = if std::path::Path::new(&bink_name).is_absolute() {
                bink_name.clone()
            } else {
                std::path::Path::new(&self.data_dir)
                    .join("Video")
                    .join(&bink_name)
                    .to_string_lossy()
                    .to_string()
            };
            seams.movie.start_movie(&bink_path);
        }

        // 再生中の Bink ムービーの次フレームを取得 (終了したら提示側で破棄)
        seams.movie.advance_movie();

        // ムービー再生中はゲームワールドのシミュレーションを進めない。
        // 旧 play_bink_video (ffplay 外部ウィンドウ・ブロッキング) と同等の
        // 「動画再生中はゲーム進行を停止」する動作を維持する。
        if seams.movie.movie_playing() {
            return;
        }

        // V.A.T.S. のフレーム駆動: 選択中はワールドを静止させる
        // (ムービー再生中と同じ扱い)。再生中は予約動作を原典の
        // 間隔で発火し、以降の世界側更新 (AI・スクリプト・音声・
        // アクター) の dt をプレイヤー時間倍率で割る
        // (fVATSPlayerTimeUpdateMult、crate::vats 参照)。
        let vats_directive = self.vats_frame(seams.vats, dt);
        if vats_directive == crate::vats_control::VatsFrameDirective::Freeze {
            // V.A.T.S. 選択中はワールド更新を凍結しつつ MenuMode 1056 を
            // ディスパッチする (`CGTutorialSCRIPT` の `begin menumode 1056`)。
            self.dispatch_menu_mode_only(dt, crate::update_scripts::VATS_MENU_TYPE);
            return;
        }
        let dt = if vats_directive == crate::vats_control::VatsFrameDirective::SlowWorld {
            dt * self.vats_world_time_scale(seams.vats)
        } else {
            dt
        };

        // 0.1 スクリプトからのテレポート移動要求 (MoveTo) の消化
        // プレイヤー分は配置要求として戻り、PlayerController への適用は
        // ここで行う (S8-3 の継ぎ目、適用先は S8-4 で移設)。
        {
            let mut player_teleports = Vec::new();
            crate::action::process_teleport_requests(
                self,
                seams.scene,
                &mut player_teleports,
            );
            for tp in player_teleports {
                let dest_yaw = self.apply_player_teleport(&tp);
                seams.camera.yaw = dest_yaw;
                println!(
                    "[MoveTo] プレイヤーをマーカー \"{}\" (pos={:?}) へテレポート完了",
                    tp.marker, tp.position
                );
            }
        }

        // 0.15 スクリプトからの有効化要求 (Activate) の消化
        // (F-23)。対象の OnActivate と既定動作を発火者付きの
        // 本番有効化経路で実行する (例: 制御ポッドの GameMode
        // からのギアドア有効化)。
        crate::action::process_activation_requests(self, seams.scene);

        // 0.2 スクリプトからの AI パッケージ操作要求 (AddScriptPackage / evp) を処理
        // シーンとプレイヤーの三人称・一人称腕アクターインデックスを
        // 明示引数で渡す (S8-3 の継ぎ目)。腕側も渡すのは、出生
        // セクション KF のカメラノード Camera1st が一人称スケルトン
        // 側にしか無いため (S17-5 是正、package.rs 側の注記参照)。
        {
            let player_actor_index = self
                .player
                .player_actor
                .as_ref()
                .map(|p| p.third_person_actor_idx);
            let player_arms_actor_index = self
                .player
                .player_actor
                .as_ref()
                .and_then(|p| p.first_person_arms_actor_idx);
            crate::action::process_package_requests(
                self,
                seams.scene,
                player_actor_index,
                player_arms_actor_index,
            );
        }
        crate::action::process_playgroup_requests(self, seams.scene);

        // 0.2.5 差分ロード (WorldStreaming) の処理
        // プレイヤーの現在位置からグリッドを再計算し、ロード／アンロード対象を検出する。
        // 所有権は WorldStreamer の参照数管理に従う: 複数グリッドから参照される
        // 共有セル (グリッド座標を持たないパーシステントセル等) は、最後の参照が
        // 外れるまで破棄しない。
        let mut load_grids: Vec<(i32, i32)> = Vec::new();
        let mut unload_cells: Vec<u32> = Vec::new();
        if let Some(streamer) = &mut self.streamer {
            let player_pos = seams.camera.target;
            if let Some((to_load, to_unload)) = streamer.check_update(player_pos) {
                println!(
                    "[WorldStreamer] ストリーミング更新 (ロード: {} グリッド, アンロード: {} グリッド)",
                    to_load.len(),
                    to_unload.len()
                );
                for g in &to_unload {
                    unload_cells.extend(streamer.unregister_grid(g));
                }
                load_grids = to_load;
            }
        }

        // アンロードの実行 (手順本体は `unload_streamed_cells`)。
        if !unload_cells.is_empty() {
            // 実体化の保持・非実体化状態も同じセルの配置分を除去する
            // (世界の除去と同じ点で揃える。配置一覧はアンロードで
            // 台帳から落ちるため先に控える)。
            let unload_refrs: Vec<u32> = unload_cells
                .iter()
                .filter_map(|c| self.refrs_by_cell.get(c))
                .flatten()
                .copied()
                .collect();
            self.unload_streamed_cells(
                seams.scene,
                &unload_cells,
                seams.placed_lights,
                seams.unbind_ui,
            );
            seams.materialization.prune_refrs(&unload_refrs);
        }

        // ロードの実行: 原典 (ExteriorCellLoaderTask / 出荷 INI の
        // [BackgroundLoad] bBackgroundCellLoads=1) と同様、屋外セルの準備は
        // ワーカースレッドへ委譲し、フレームを止めない (Phase 12-H)。
        // ローダーが無い状態では従来どおり同期ロードする。
        if self.streamer.is_some() && self.stream_loader.is_none() {
            self.stream_loader = Some(crate::stream_loader::StreamLoader::spawn(
                seams.device.clone(),
                seams.queue.clone(),
                seams.render_context.clone(),
                self.data_dir.clone(),
                self.master_context.clone(),
            ));
        }
        if self.stream_loader.is_some() {
            let world_edid = self.streamer.as_ref().map(|s| s.world_edid.clone());
            if let (Some(loader), Some(world_edid)) = (&mut self.stream_loader, world_edid) {
                for grid in &load_grids {
                    loader.request(&world_edid, *grid);
                }
            }
        } else {
            for grid in load_grids {
                let world_edid = match &self.streamer {
                    Some(s) => s.world_edid.clone(),
                    None => break,
                };
                // 差分ロードは既ロードセル分も共有物理ワールドへ再登録する。
                // ロード前のレジストリ長を控え、マージ時に追加分だけを巻き戻す。
                let registry_before = self.player.physics().cell_registry_lengths();
                let loaded = crate::loader::load_scene(
                    seams.device,
                    seams.queue,
                    seams.render_context,
                    &self.data_dir,
                    &GameTarget::WorldGrids(world_edid, vec![grid]),
                    &mut self.vfs,
                    &self.master_context,
                    seams.nif_cache,
                    seams.texture_cache,
                    Some(self.player.physics_mut()),
                );
                // 実体化の保持データをマージと同じ点で取り込む
                // (S19-9: 屋外の初期無効配置も Enable で体が現れる)。
                seams.materialization.absorb_builds(&loaded.disabled_builds);
                self.merge_streamed_grid(
                    seams.scene,
                    grid,
                    loaded,
                    &registry_before,
                    seams.placed_lights,
                    seams.image_space,
                );
            }
        }

        // バックグラウンドロードの完了取り込み (非ブロッキング)。現在の
        // ワールドと一致し、今も対象範囲内にあるグリッドだけをマージする。
        // 範囲外になったグリッドの結果は破棄され、再入場時に再要求される。
        if self.stream_loader.is_some() {
            let done = self.stream_loader.as_mut().unwrap().poll();
            for item in done {
                let still_wanted = match &self.streamer {
                    Some(s) => s.world_edid == item.world_edid && s.wants_grid(item.grid),
                    None => false,
                };
                if still_wanted {
                    let registry_before = self.player.physics().cell_registry_lengths();
                    // 実体化の保持データも結果の取り込みと同じ点で吸収する。
                    seams.materialization.absorb_builds(&item.result.disabled_builds);
                    self.merge_streamed_grid(
                        seams.scene,
                        item.grid,
                        item.result,
                        &registry_before,
                        seams.placed_lights,
                        seams.image_space,
                    );
                }
            }
        }

        // スクリプト VM へ実位置・所属セルを同期する (GetDistance /
        // GetInCell が原典どおり実位置を読むため。script_pos_sync)。
        self.sync_script_ref_positions(seams.scene);

        // AI Package Evaluator を更新
        let mut actor_positions = std::collections::HashMap::new();
        for actor in seams.scene.actors() {
            actor_positions.insert(FormId(actor.form_id), actor.world_transform.translation);
        }
        // プレイヤーも AI パッケージの対象である (PTDT が
        // プレイヤー REFR 0x00000014 を指す Dialogue / Follow
        // パッケージが実在する: 実測 CG02DadGreetPlayerAboutRadroach
        // 0x000306CF は対象 = プレイヤー、会話距離 1500)。
        // 位置表にプレイヤーが無いと対象位置が引けず、強制挨拶の
        // 手続きが永遠に開始しない。足元位置で入れる
        // (dialogue_start が使う feet_position と同じ規約)。
        actor_positions.insert(
            FormId(0x14),
            self.player.character_controller.feet_position(),
        );
        // ScriptVm::world_state との双方向同期 (Phase 1 Slice 2):
        // - 全アクター座標・死亡状態を VM へ供給 (GetPos / GetDead)
        // - VM 側の Kill / Resurrect 要求を AI へ反映
        // - player_xp から Fallout 3 標準式 (iXPBase=200, iXPBumpBase=150) でレベルを算出同期
        for (&fid, &pos) in &actor_positions {
            self.vm
                .world_state
                .ref_positions
                .insert(fid, [pos.x, pos.y, pos.z]);
        }
        for &dead_fid in &self.ai.dead {
            self.vm.world_state.dead_refs.insert(dead_fid);
        }
        for kill_fid in self.vm.world_state.kill_requests.drain(..) {
            self.ai.mark_dead(kill_fid);
        }
        for res_fid in self.vm.world_state.resurrect_requests.drain(..) {
            self.ai.dead.remove(&res_fid);
        }
        for reset_fid in self.vm.world_state.reset_ai_requests.drain(..) {
            if let Some(st) = self.ai.actors.get_mut(&reset_fid) {
                st.current_path = None;
                st.current_package = None;
                st.package_completed = false;
            }
        }
        for rm_fid in self.vm.world_state.removed_script_packages.drain(..) {
            if let Some(st) = self.ai.actors.get_mut(&rm_fid) {
                st.script_packages.clear();
                st.current_package = None;
                st.current_path = None;
            }
        }
        if self.vm.world_state.game_settings.is_empty() && !self.master_context.gmst_map.is_empty()
        {
            for (k, v) in &self.master_context.gmst_map {
                let num = match v {
                    fo3_esm::GmstValue::Float(f) => Some(*f as f64),
                    fo3_esm::GmstValue::Int(i) => Some(*i as f64),
                    _ => None,
                };
                if let Some(n) = num {
                    self.vm
                        .world_state
                        .game_settings
                        .insert(k.to_ascii_lowercase(), n);
                }
            }
        }
        self.vm.world_state.player_is_sneaking = self.player.player_camera.is_sneaking;
        self.vm.world_state.player_is_in_interior = self.streamer.is_none()
            && self
                .current_cell
                .as_ref()
                .map_or(false, |c| c.is_interior());
        self.vm.world_state.actor_detected = self.ai.detected_by.iter().copied().collect();
        self.vm.world_state.actor_packages.clear();
        for (&actor_id, state) in &self.ai.actors {
            if let Some(pkg_id) = state.current_package {
                self.vm.world_state.actor_packages.insert(actor_id, pkg_id);
            }
        }
        // 着席状態 (`GetSitting`, idx 159) の同期:
        // 原典値 0=立位, 2=着席開始, 3=着席中, 4=離席中。
        // CG03 の教室着席判定 (`player.GetSitting == 3` / 学生 7 名 == 3 / 終了時 == 0) が読む。
        self.vm.world_state.actor_sitting.clear();
        self.vm.world_state.actor_sitting.insert(
            FormId(0x0000_0014),
            if self.player.sitting_chair.is_some() {
                3
            } else {
                0
            },
        );
        for (&actor_id, state) in &self.ai.actors {
            let sit_val = match state.furniture.as_ref().map(|f| f.phase) {
                Some(crate::furniture::FurniturePhase::Entering) => 2,
                Some(crate::furniture::FurniturePhase::Seated) => 3,
                Some(crate::furniture::FurniturePhase::Exiting) => 4,
                None => 0,
            };
            self.vm.world_state.actor_sitting.insert(actor_id, sit_val);
        }
        // 単発 (Clamp) アニメーション再生中参照 (`IsAnimPlaying`, idx 296) の同期。
        // `CG04Vault101ControlPodScript` 等が制御盤アニメーション終了を待つために読む。
        self.vm.world_state.anim_playing_refs.clear();
        for actor in seams.scene.actors() {
            if actor
                .anim_player
                .as_ref()
                .is_some_and(|p| p.cycle_type == fo3_render::CycleType::Clamp && !p.is_finished())
            {
                self.vm
                    .world_state
                    .anim_playing_refs
                    .insert(FormId(actor.form_id));
            }
        }
        if self.vm.world_state.player_xp > 0.0 {
            let xp = self.vm.world_state.player_xp;
            let mut lvl = 1u32;
            while lvl < 30 {
                let next = (lvl + 1) as f64;
                let threshold = (next - 1.0) * (200.0 + 75.0 * (next - 2.0));
                if xp >= threshold {
                    lvl += 1;
                } else {
                    break;
                }
            }
            let cur = self
                .vm
                .locals
                .get("00000014.level")
                .copied()
                .unwrap_or(1.0) as u32;
            if lvl > cur {
                self.vm
                    .locals
                    .insert("00000014.level".to_string(), lvl as f32);
            }
        }
        self.sync_player_weapon_from_vm();
        self.ai.player_sitting_chair = self.player.sitting_chair.map(|(cid, _)| cid);
        self.ai.speaking_actors = self
            .sound_engine
            .active_subtitles
            .keys()
            .copied()
            .collect();
        self.ai.update(
            &mut self.vm,
            &self.master_context,
            &self.nav_graph,
            &actor_positions,
        );

        // 隠密検知モデルおよび敵対 NPC の自律戦闘発火 (Phase 2: 02節 M4 / U4)
        self.update_detection_and_npc_combat(seams.scene, dt);

        // パッケージ手続きの完了を所有者スクリプトへ通知する
        // (OnPackageDone、SCDA ブロック種別 16)
        self.dispatch_package_completions();

        // トリガー体積 (XPRM) の侵入判定と OnTrigger 系ブロックの
        // 発火 (原典では物理ファントムの侵入検出が担う。triggers)。
        self.update_triggers(seams.scene);

        // Dialogue パッケージの会話開始を会話状態へ変換する
        // (S-NPC-12。相手がプレイヤーの場合は強制挨拶として
        // pending_dialog へ置き、殻が take_pending_dialog で受ける)
        self.dispatch_dialogue_starts(seams.scene);

        // アクティブパッケージの Idle をアクターへ適用する
        // (IDLT/IDLF 周期・ランダム切替タイマーを先に進める; 02節 M6 是正)
        self.ai
            .tick_package_idle_timers(&self.master_context, dt);
        crate::action::apply_active_package_idles(self, seams.scene);

        // スクリプト PlayIdle (idx 400 / FUN_00534c40) および INFO.SNAM (speaker_idle)
        // のアイドル再生要求を消化する (CG01 Dad のしゃがみ/跪き等のモーション再生)。
        if !self.vm.idle_play_requests.is_empty() {
            let reqs: Vec<(FormId, String)> = self.vm.idle_play_requests.drain(..).collect();
            for (actor_id, idle_edid) in reqs {
                let target_lower = idle_edid.to_ascii_lowercase();
                let matched_idle = self.master_context.idle_map.values().find(|idle| {
                    idle.editor_id
                        .as_deref()
                        .map(|s| s.to_ascii_lowercase() == target_lower)
                        .unwrap_or(false)
                });
                // 親グループ IDLE (model_path が None または拡張子なし) の場合は子 IDLE を辿る。
                let playable_idle = matched_idle.and_then(|idle| {
                    let has_kf = idle
                        .model_path
                        .as_deref()
                        .map(|m| m.to_ascii_lowercase().ends_with(".kf"))
                        .unwrap_or(false);
                    if has_kf {
                        Some(idle)
                    } else {
                        self.master_context.idle_map.values().find(|child| {
                            child.parent_form_id == Some(idle.form_id)
                                && child
                                    .model_path
                                    .as_deref()
                                    .map(|m| m.to_ascii_lowercase().ends_with(".kf"))
                                    .unwrap_or(false)
                        })
                    }
                });
                let matched_idle_fid = playable_idle.map(|idle| idle.form_id).or_else(|| matched_idle.map(|idle| idle.form_id));
                let kf_candidates: Vec<String> = playable_idle
                    .and_then(|idle| {
                        let m = idle.model_path.as_deref()?.trim();
                        if m.is_empty() {
                            return None;
                        }
                        let norm = m.replace('/', "\\");
                        let lower = norm.to_ascii_lowercase();
                        if lower.starts_with("meshes\\") {
                            Some(vec![norm])
                        } else if lower.starts_with("characters\\") || lower.starts_with("creatures\\") {
                            Some(vec![format!("meshes\\{}", norm)])
                        } else {
                            Some(vec![
                                format!("meshes\\{}", norm),
                                format!("meshes\\characters\\_male\\{}", norm),
                            ])
                        }
                    })
                    .unwrap_or_default();
                // actor_id がベース FormID (NPC_) の場合は配置 REFR へ解決する。
                let resolved_actor_id = if self.ai.actors.contains_key(&actor_id)
                    || seams.scene.actors().iter().any(|a| a.form_id == actor_id.0)
                {
                    actor_id
                } else {
                    self.ai
                        .refr_details
                        .iter()
                        .find(|(_, d)| d.base_object == actor_id)
                        .map(|(&refr_id, _)| refr_id)
                        .unwrap_or(actor_id)
                };
                if !kf_candidates.is_empty() {
                    if let Some((_, kf, clip)) = crate::action::load_first_clip(self, &kf_candidates) {
                        if let Some(actor) = seams
                            .scene
                            .actors_mut()
                            .iter_mut()
                            .find(|a| a.form_id == resolved_actor_id.0)
                        {
                            actor.set_animation(kf, clip);
                            if let Some(st) = self.ai.actors.get_mut(&resolved_actor_id) {
                                st.package_clip_applied = true;
                                st.active_idle_edid = Some(idle_edid.clone());
                            }
                        }
                    }
                }
                // 原典 ANIO (AnimObject): 該当 IDLE に紐づく全 AnimObject (例: CG02 監督官の
                // aoPipBoy.NIF, IDLE 0x00059444 / Jonas の aoCamera.NIF + CameraFlash.NIF,
                // IDLE 0x00059C6F) を各 NIF の Prn ボーン (無ければ AnimObjectA / 右手) へ装着する。
                if let Some(idle_fid) = matched_idle_fid {
                    if let Some(anio_list) =
                        self.master_context.anio_by_idle.get(&idle_fid).cloned()
                    {
                        {
                            let (actors, meshes) = seams.scene.actors_and_meshes_mut();
                            if let Some(actor) =
                                actors.iter_mut().find(|a| a.form_id == resolved_actor_id.0)
                            {
                                actor.anim_rigid_meshes.retain(|r| {
                                    if r.is_anim_object {
                                        if let Some(m) = meshes.get_mut(r.mesh_index) {
                                            m.is_visible = false;
                                        }
                                        false
                                    } else {
                                        true
                                    }
                                });
                            }
                        }
                        for anio_rel in anio_list {
                            let norm = anio_rel.replace('/', "\\");
                            let path = if norm.to_ascii_lowercase().starts_with("meshes\\") {
                                norm
                            } else {
                                format!("meshes\\{}", norm)
                            };
                            if let Ok(bytes) = self.vfs.read(&path) {
                                let mut cursor = std::io::Cursor::new(&bytes);
                                if let Ok(nif) = fo3_nif::NifFile::read(&mut cursor) {
                                    let obj_scene = fo3_render::RenderScene::from_nif(
                                        seams.device,
                                        seams.queue,
                                        seams.render_context,
                                        &nif,
                                        &mut self.vfs,
                                    );
                                    let prn_bone = fo3_render::find_attach_bone_name(&nif);
                                    let (actors, meshes) = seams.scene.actors_and_meshes_mut();
                                    if let Some(actor) =
                                        actors.iter_mut().find(|a| a.form_id == resolved_actor_id.0)
                                    {
                                        let find_skel_bone = |target: &str| -> Option<String> {
                                            actor.skeleton_nif.blocks.iter().find_map(|b| {
                                                if let fo3_nif::NifBlock::NiNode(n) = b {
                                                    actor
                                                        .skeleton_nif
                                                        .get_string(n.av.net.name_index as u32)
                                                        .filter(|s| s.eq_ignore_ascii_case(target))
                                                        .map(|s| s.to_string())
                                                } else {
                                                    None
                                                }
                                            })
                                        };
                                        let bone_name = prn_bone
                                            .as_deref()
                                            .and_then(find_skel_bone)
                                            .or_else(|| find_skel_bone("AnimObjectA"))
                                            .unwrap_or_else(|| "Bip01 R Hand".to_string());
                                        for m in obj_scene.meshes {
                                            let local_transform = m.base_world;
                                            let mesh_index = meshes.len();
                                            meshes.push(m);
                                            actor.anim_rigid_meshes.push(
                                                fo3_render::scene::AnimatedRigidMesh {
                                                    mesh_index,
                                                    bone_name: bone_name.clone(),
                                                    local_transform,
                                                    face: None,
                                                    vis_nodes: Vec::new(),
                                                    morph_binding: None,
                                                    is_anim_object: true,
                                                },
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // SetForceSneak (idx 211): 強制スニーク状態の NPC にしゃがみアイドルを適用する
        if !self.vm.world_state.force_sneak_actors.is_empty() {
            let sneak_ids: Vec<FormId> = self
                .vm
                .world_state
                .force_sneak_actors
                .iter()
                .copied()
                .collect();
            for actor_id in sneak_ids {
                if let Some(st) = self.ai.actors.get(&actor_id) {
                    if st.package_clip_applied {
                        continue;
                    }
                }
                let candidates = [
                    "meshes\\characters\\_male\\sneakmtidle.kf".to_string(),
                    "meshes\\characters\\_male\\sneakidle.kf".to_string(),
                ];
                if let Some((_, kf, clip)) = crate::action::load_first_clip(self, &candidates) {
                    if let Some(actor) = seams
                        .scene
                        .actors_mut()
                        .iter_mut()
                        .find(|a| a.form_id == actor_id.0)
                    {
                        actor.set_animation(kf, clip);
                        if let Some(st) = self.ai.actors.get_mut(&actor_id) {
                            st.package_clip_applied = true;
                        }
                    }
                }
            }
        }

        // パッケージ Idle を持たないアクターの体はロコモーション
        // (静止/歩行) が駆動する (IDLA を持たない Travel パッケージ
        // だけではバインドポーズのままになるため)
        crate::npc_locomotion::apply_npc_locomotion(self, seams.scene);

        // 家具着席 (S-NPC-4): 椅子等の FURN 配置へ到着したアクターの
        // 着席シーケンス (進入→着席アイドル→退出) を駆動する
        crate::furniture::apply_furniture_use(self, seams.scene, dt);

        // 0.3 サウンドエンジンを更新 (音声 DIAL/INFO/SOUN 再生)
        self.vm.chargen_menu_active = self.chargen_menu.is_active();
        self.sound_engine.update(
            dt,
            &mut self.vm,
            &self.master_context,
            &mut self.vfs,
            &mut *seams.sound_output,
        );

        // 0.3b ラジオ放送 (Phase 11b: DIAL type 7) → 音楽 (MUSC) の順で更新。
        // ラジオ再生中は原典同様 BGM を止めるため、音楽へは radio_playing を渡す。
        self.radio_manager.update(
            dt,
            &self.master_context,
            &mut self.sound_engine,
            &mut self.vm,
            &mut self.vfs,
            &mut *seams.sound_output,
        );
        let in_combat = self
            .vm
            .locals
            .iter()
            .any(|(k, v)| k.ends_with(".in_combat") && *v != 0.0);
        let music_input = crate::music::MusicInput {
            // 屋外ストリーミング中は現在セルレコードを保持しないため
            // 文脈デフォルト (Explore) に委ねる。内装では current_cell を使う。
            cell: if self.streamer.is_some() {
                None
            } else {
                self.current_cell.as_ref()
            },
            in_combat,
            radio_playing: self.radio_manager.is_playing(),
        };
        self.music_manager.update(
            dt,
            &music_input,
            &self.master_context,
            &mut *seams.sound_output,
            &mut self.vfs,
        );

        // 0.4 キャラクター作成イベント (GetPlayerName / ShowRaceMenu) のポーリング
        self.chargen_menu.poll_events(&mut self.vm);

        // アクター群の更新 (開閉アニメーション追従・プレイヤーアクター・
        // NPC アクター・キャラメイク固定カメラ)。本体は `update_actors`。
        self.update_actors(dt, input, seams);

        // 毎フレームごとのスクリプト評価 (時計・保留イベント・
        // GameMode / MenuMode ディスパッチ)。メニュー表示中は原典
        // どおり GameMode を止める契約を含むため、本体は
        // `update_scripts` に切り出してある。
        self.update_scripts(dt);

        // 実行時 Enable / Disable の実体化同期 (S19-9)。スクリプト
        // 駆動の直後に置くことで、Enable を発行した Result Script
        // と同じフレームで体が現れ、翌フレームの AI 評価から
        // パッケージ対象になる。
        self.sync_refr_materialization(
            seams.scene,
            seams.device,
            seams.queue,
            &**seams.render_context,
            seams.nif_cache,
            seams.materialization,
        );

        // 画面エフェクト (Image Space Modifier) — Phase 10c でレコード駆動化。
        // VM の active_imods (EDID) を IMAD レコードへ解決し、
        // ImageSpaceState のスタックで持続時間を評価する。フェード/ティント/
        // ブラーの適用はポストチェーン (提示側の合成) が行う。
        {
            let active_names: Vec<String> = self.vm.active_imods.clone();
            seams.image_space.active.retain(|a| {
                active_names
                    .iter()
                    .any(|n| a.record.edid.eq_ignore_ascii_case(n))
            });
            for name in &active_names {
                let already = seams
                    .image_space
                    .active
                    .iter()
                    .any(|a| a.record.edid.eq_ignore_ascii_case(name));
                if !already {
                    if let Some(rec) = self
                        .master_context
                        .imad_edid_map
                        .get(&name.to_ascii_uppercase())
                        .and_then(|fid| self.master_context.imad_map.get(fid))
                    {
                        seams.image_space.push_imad(rec.clone());
                    }
                }
            }
            seams.image_space.update(dt);
            // 旧フェード矩形は NewGame イントロの初期暗転専用として減衰のみ残す
            if self.screen_fade_alpha > 0.0 {
                self.screen_fade_alpha = (self.screen_fade_alpha - dt * 1.0).max(0.0);
            }
        }

        // アクター種別のインタラクト対象は、対象アクターの
        // 現在位置へ追従させる。配置位置はロード時の静的位置で
        // あり、射撃命中判定 (combat::gunshot) とフォーカス判定は
        // この表だけを読むため、同期が無いと移動したアクターへ
        // 永遠に当たらない (実測: CG02 ラッドローチはスポーン
        // 位置から 317 単位移動し、BB ガンの全弾が外れた)。
        for obj in &mut self.interactables {
            if matches!(obj.kind, crate::interact::InteractableKind::Actor { .. }) {
                if let Some(actor) = seams
                    .scene
                    .actors()
                    .iter()
                    .find(|a| a.form_id == obj.form_id)
                {
                    obj.position = actor.world_transform.translation;
                }
            }
        }

        // クエスト通知: ログに残しつつ、殻の HUD (Messages 分岐)
        // へ渡るキューへ表示順のまま移す (S-HUD-1 (a))。
        self.collect_hud_notifications(seams.hud_notifications);

        // プレイヤー正面の視線レイキャスト & オブジェクト検知
        // 参照元: Gamebryo 2.6 NiPick, FO3 実機インタラクト判定 (GMST fActivatePickLength = 180.0)
        let eye = seams.camera.eye_position();
        let forward = seams.camera.forward_vector();
        let prev_focus = self.focused_interactable.as_ref().map(|o| o.form_id);

        // 1. 画面中央（クロスヘア）からの物理レイキャストによる精密判定
        let ray_hit = self.player.physics().cast_ray_interaction(
            eye,
            forward,
            F_ACTIVATE_PICK_LENGTH,
        );
        // 2. NPC (物理コライダー非保持) が物理ヒットの手前・または着席中の家具内に
        //    いる場合は、椅子/壁より NPC 会話判定を優先する。
        let actor_max_dist = ray_hit
            .map(|h| (h.distance + 28.0).min(F_ACTIVATE_PICK_LENGTH))
            .unwrap_or(F_ACTIVATE_PICK_LENGTH);
        let mut new_focus = find_focused_actor_within(
            eye,
            forward,
            &self.interactables,
            actor_max_dist,
        )
        .cloned();

        if new_focus.is_none() {
            new_focus = find_focused_by_raycast(ray_hit, &self.interactables)
                .filter(|obj| {
                    // NPC が着席占有中の家具はプレイヤーが座れない (原典準拠)
                    if matches!(obj.kind, crate::interact::InteractableKind::Furniture { .. }) {
                        let occupied = self.ai.actors.values().any(|s| {
                            s.furniture
                                .as_ref()
                                .is_some_and(|f| f.chair.0 == obj.form_id)
                        });
                        if occupied {
                            return false;
                        }
                    }
                    true
                })
                .cloned();
        }

        // 3. コライダーを持たない一部アイテム等に対する幾何フォールバック (手前に遮蔽壁がない場合のみ)
        if new_focus.is_none() && ray_hit.is_none() {
            new_focus = find_focused_interactable(
                eye,
                forward,
                &self.interactables,
                F_ACTIVATE_PICK_LENGTH,
            )
            .cloned();
        }

        if let Some(ref focused) = new_focus {
            if prev_focus != Some(focused.form_id) {
                println!("[インタラクト検知] {}", focused.prompt_text());
            }
        }
        self.focused_interactable = new_focus;
    }
}
