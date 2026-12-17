//! フレーム更新のアクター群パート (`GameState::update_actors`)
//! (Phase 3 Step 8 S8-8 で旧ビューアーの `app/update.rs` から移送)。
//!
//! 開閉アニメーションの物理／描画追従、プレイヤーアクターの姿勢更新、
//! 全 NPC アクターのアニメーションと経路移動、キャラメイク中の固定
//! 視点カメラを担う。GPU バッファ書き込みは [`FrameSeams`] の
//! デバイス／キュー継ぎ目経由で行う。
//!
//! 参照元: Gamebryo 2.6 `bhkRigidBody` (MO_SYS_KEYFRAMED) 追従、
//! `NiActorManager` 相当のアクター更新

use fo3_esm::FormId;

use crate::camera::CameraViewMode;
use crate::frame::{FrameInput, FrameSeams};
use crate::GameState;

impl GameState {
    /// アクター群の毎フレーム更新。[`GameState::update`] から
    /// 音声更新の後に呼ばれる (移送前の処理順序を維持)。
    pub(crate) fn update_actors(
        &mut self,
        dt: f32,
        input: &FrameInput,
        seams: &mut FrameSeams<'_>,
    ) {
        // プレイヤーの年齢状態 (SetPCYoung / SetPCToddler / AgeRace /
        // SetScale) の適用。スクリプトが前フレームまでに記録した要求を
        // アクター更新の前に消化する (シーム S17-3、player_age 参照)。
        self.apply_player_age_requests(seams);

        // 装備状態のモデル反映 (S-MF-1)。年齢再構築で素のパーツへ
        // 戻った場合も含め、装備モデルとの食い違いをここで直す。
        self.refresh_player_equipment_model(seams);

        // 使用した ALCH 等の持続効果の時間進行 (S-MF-1)。
        self.tick_player_effects(dt);

        // プレイヤー攻撃アニメーションの駆動 (S-PLR-4/5/6)。
        // 打撃の照準はプレイヤーブロックと同じカメラ継ぎ目から取る
        // ため、プレイヤーアクター更新より前に置く。
        crate::player_attack::tick_player_attack(self, seams, &input.player, dt);

        // 開閉アニメーションの進行および物理剛体・GPUメッシュの追従更新
        // 参照元: Gamebryo 2.6 `bhkRigidBody` (MO_SYS_KEYFRAMED) 追従
        for (_form_id, animator) in self.animators.iter_mut() {
            if animator.is_animating() {
                animator.update(dt);
                let part_transforms = animator.compute_part_transforms();
                for (mesh_indices, rigid_bodies, world_mat, pos, rot) in part_transforms {
                    // 1. 可動パーツの物理剛体の位置・回転を同期
                    for rb in rigid_bodies {
                        self.player
                            .physics_mut()
                            .set_rigid_body_transform(*rb, pos, rot);
                    }
                    // 2. 可動パーツの GPU 描画メッシュのワールド行列を同期
                    // (物理専用モードでは見た目を配置物自身の
                    // シーケンスが所有するため書き込まない)。
                    if !animator.physics_only {
                        let model_mat = world_mat.to_cols_array_2d();
                        for &mesh_idx in mesh_indices {
                            if let Some(mesh) = seams.scene.meshes().get(mesh_idx) {
                                seams.queue.write_buffer(
                                    &mesh.model_uniform_buffer,
                                    0,
                                    bytemuck::cast_slice(&[model_mat]),
                                );
                            }
                        }
                    }
                }
            }
        }

        // プレイヤーアクター (三人称・一人称) の姿勢・位置・ロコモーション・GPUスキニング更新
        if let Some(ref mut player) = self.player.player_actor {
            let feet_pos = self.player.character_controller.feet_position();
            let cam_yaw = self.player.player_camera.yaw;
            let is_moving = input.player.forward
                || input.player.backward
                || input.player.left
                || input.player.right;
            let fwd = glam::Vec3::new(cam_yaw.cos(), cam_yaw.sin(), 0.0).normalize();
            let rgt = glam::Vec3::new(cam_yaw.sin(), -cam_yaw.cos(), 0.0).normalize();
            let mut m_dir = glam::Vec3::ZERO;
            if input.player.forward {
                m_dir += fwd;
            }
            if input.player.backward {
                m_dir -= fwd;
            }
            if input.player.right {
                m_dir += rgt;
            }
            if input.player.left {
                m_dir -= rgt;
            }
            let move_opt = if is_moving {
                Some(m_dir.normalize())
            } else {
                None
            };

            let cam_pitch = self.player.player_camera.pitch;
            let cam_eye = self.player.player_camera.current_eye;
            // 両レジストリを同時に消費するため分割借用で受け取る
            let (actors, meshes) = seams.scene.actors_and_meshes_mut();
            player.update(
                dt,
                feet_pos,
                cam_yaw,
                cam_pitch,
                cam_eye,
                is_moving,
                move_opt,
                seams.device,
                seams.queue,
                actors,
                meshes,
            );
        }

        // 単体 Anim / Actor モード時のスキニング・アニメーション更新
        self.anim
            .update(dt, seams.device, seams.queue, seams.scene);

        // 全 NPC アクターのアニメーション・ボーン姿勢・メッシュ更新と NavPath に沿った移動。
        // このループが全アクターの唯一の更新箇所である。前段で同じ actor.update を
        // 呼ぶと CPU スキニングと GPU バッファ書き込みを一フレームに二重実行する。
        let walk_speed = 60.0; // 簡易的な歩行速度 (units/sec)

        // プレイヤー所有アクター (三人称全身・一人称腕) は、この関数の
        // 前段で PlayerActor::update が当フレーム分を更新済みである。
        // ここで再び更新するとプレイヤーだけアニメーション時刻が毎
        // フレーム 2 倍進み、カメラが読む Camera3rd ノード姿勢の
        // サンプリング間隔が実効 2dt に広がって、原典の上下動が
        // エイリアシングして視点が上下に震える (Step 17 スライス3)。
        // 原典のモデル更新は 1 フレームに 1 回であり (原典の視点は
        // ポーズ済みノードのワールド位置そのもの: FUN_0077d670)、
        // プレイヤーも NPC と同じ歩調でなければならない。そのため
        // プレイヤー所有アクターは経路移動と再更新の対象から外す
        // (ワールド変換の正本はコントローラ経由の PlayerActor::update)。
        let player_owned_indices: [Option<usize>; 2] = match &self.player.player_actor {
            Some(p) => [
                Some(p.third_person_actor_idx),
                p.first_person_arms_actor_idx,
            ],
            None => [None, None],
        };

        // Step 18: 死亡アクターのラグドール起動。
        // 死亡アニメーションの再生が終わった個体から、姿勢の駆動を
        // アニメーションから物理へ引き渡す (原典 bhkRagdollController
        // のセットアップ FUN_008e7d40 に相当する接続点。ブレンド
        // FUN_008e6d70 はシーム S18R-3)。プレイヤー所有アクターは
        // 対象外 (プレイヤー死亡は S14-3)。
        {
            let (actors, _) = seams.scene.actors_and_meshes_mut();
            for (actor_idx, actor) in actors.iter_mut().enumerate() {
                if player_owned_indices.contains(&Some(actor_idx)) {
                    continue;
                }
                let fid = FormId(actor.form_id);
                if !self.ai.is_dead(fid) || self.ai.ragdolls.contains_key(&fid) {
                    continue;
                }
                // 死亡アニメーション再生中は起動しない。
                let anim_driving = actor.sequence_manager.is_some()
                    || actor
                        .anim_player
                        .as_ref()
                        .is_some_and(|p| !p.is_finished());
                if anim_driving {
                    continue;
                }
                if let Some(active) = crate::ragdoll::activate(actor, self.player.physics_mut()) {
                    self.ai.ragdolls.insert(fid, active);
                }
            }
        }

        // ラグドールが 1 体でも有効なら物理ワールドを 1 ステップ
        // 進める。本番フレーム経路で PhysicsBackend::step を呼ぶ
        // 最初の接続点 (台帳 S18R-6)。
        if !self.ai.ragdolls.is_empty() {
            self.player.physics_mut().step(dt);
        }

        // 両レジストリを同時に消費するため分割借用で受け取る
        let (actors, meshes) = seams.scene.actors_and_meshes_mut();
        // 視線目標の位置解決用に、このフレームの全アクター位置を
        // 先に控える (S-NPC-1。ループ中は対象アクターを可変借用
        // しているため、相手の位置はこちらの控えから引く)。
        let scene_positions: std::collections::HashMap<u32, glam::Vec3> = actors
            .iter()
            .map(|a| (a.form_id, a.world_transform.translation))
            .collect();
        for (actor_idx, actor) in actors.iter_mut().enumerate() {
            let is_player_owned = player_owned_indices.contains(&Some(actor_idx));
            // 非実体化中 (Disable 状態) のアクターは処理対象から
            // 外す (S19-9)。原典では Disable された配置は存在
            // しないものとして扱われ、経路移動もアニメーション
            // 更新も行われない。体は実体化側でカリング済み。
            if !is_player_owned
                && seams.materialization.dematerialized.contains_key(&actor.form_id)
            {
                continue;
            }
            // 死亡したアクターは経路移動しない (AI 側の死亡伝播と対。
            // アニメーション更新自体は死亡 KF の再生のため継続する)。
            let actor_dead = self.ai.is_dead(FormId(actor.form_id));
            // 視線・対面 (S-NPC-1): 目標位置を先に解決する (体の
            // 対面と頭部追従で共有)。家具着席中は椅子が体の向きを
            // 所有するため体の対面は行わない (頭だけが追従する)。
            let look_pos = if !actor_dead && !is_player_owned {
                self.ai
                    .look_targets
                    .get(&FormId(actor.form_id))
                    .and_then(|t| {
                        crate::look_at::look_target_position(self, &scene_positions, *t)
                    })
            } else {
                None
            };
            let seated = self
                .ai
                .actors
                .get(&FormId(actor.form_id))
                .map(|s| s.furniture.is_some())
                .unwrap_or(false);
            if !actor_dead && !is_player_owned {
                if let Some(ai_state) = self.ai.actors.get_mut(&FormId(actor.form_id)) {
                if let Some(path) = &ai_state.current_path {
                    if ai_state.path_target_index < path.points.len() {
                        let target_pos = path.points[ai_state.path_target_index];
                        let current_pos = actor.world_transform.translation;
                        let dir = target_pos - current_pos;
                        let dist = dir.length();

                        if dist < 10.0 {
                            ai_state.path_target_index += 1;
                        } else {
                            let move_dist = (walk_speed * dt).min(dist);
                            let move_dir = dir / dist;
                            actor.world_transform.translation += move_dir * move_dist;
                            // Yaw (Z軸回転) を進行方向に向ける
                            // The original heading for travel direction d is
                            // theta = atan2(d.x, d.y), facing (sin, cos). A
                            // +Y-forward model under rotation_z(a) faces
                            // (-sin a, cos a), so a = atan2(d.y, d.x) - PI/2.
                            let yaw = move_dir.y.atan2(move_dir.x)
                                - std::f32::consts::FRAC_PI_2;
                            actor.world_transform.rotation = glam::Mat3::from_rotation_z(yaw);
                        }
                    } else {
                        // 経路を歩き切った。到着 (パッケージ完了) の
                        // 判定は AiManager 側が実距離と併せて行うため、
                        // ここでは消費済みの信号だけを残す。
                        ai_state.path_exhausted = true;
                        ai_state.current_path = None;
                    }
                } else if let (Some(lp), false) = (look_pos, seated) {
                    // 経路が無い間の対面 (S-NPC-1): 会話相手・注視
                    // 対象へ体を向ける。歩行中は経路追従が向きを
                    // 所有し、着席中は椅子が所有する。
                    crate::look_at::apply_body_facing(actor, lp);
                }
                }
            }

            // リップシンク (Step 18): 発話中アクターの顔重みを現在の .lip
            // フレームで更新する。原典は台詞開始時に表を顔へ適用し
            // (FUN_0048bd00) 音声時刻で再生する。本ポートは SoundEngine の
            // 公開状態から毎フレームサンプルして保持する (ジオメトリへの
            // 適用はシーム S18-LIP-GEOM、SEAMS.md)。
            actor.face_weights = crate::lipsync::current_face_weights(
                &self.sound_engine,
                FormId(actor.form_id),
            )
            .unwrap_or_default();

            // 瞬き (S-NPC-2): TRI の BlinkLeft / BlinkRight
            // (モディファイア 0 / 1) へ決定的タイマーの包絡を
            // max 合成する。従来は本番で重みを書くコードが無く、
            // 全 NPC が一切瞬きしなかった。
            if !actor_dead {
                let w = crate::look_at::blink_weight(
                    &mut self.ai,
                    FormId(actor.form_id),
                    dt,
                );
                if w > 0.0 {
                    actor.face_weights.modifiers[0] =
                        actor.face_weights.modifiers[0].max(w);
                    actor.face_weights.modifiers[1] =
                        actor.face_weights.modifiers[1].max(w);
                }
            }

            // プレイヤー所有アクターは前段で更新済みのため再更新しない
            // (二重更新の禁止は上記 player_owned_indices のコメント参照)。
            if !is_player_owned {
                // ラグドール有効な死体は、剛体変換を姿勢へ書き戻して
                // からスキニングする (アニメーションプレイヤーは
                // 起動時に切り離し済みで、以後は物理だけが駆動する)。
                if let Some(active) = self.ai.ragdolls.get(&FormId(actor.form_id)) {
                    crate::ragdoll::drive_pose(actor, active, self.player.physics());
                }
                actor.update(dt, seams.device, seams.queue, &mut *meshes);
                // 頭部追従 (S-NPC-1): ポーズ評価の後に頭ボーンの
                // 上書きを仕掛ける (次フレームの評価で、クリップが
                // 頭を動かさない範囲で効く。look_at 参照)。
                // 目標が無い場合は残った上書きを外す。
                if !actor_dead {
                    match look_pos {
                        Some(tp) => crate::look_at::apply_head_tracking(actor, tp),
                        None => crate::look_at::clear_head_tracking(actor),
                    }
                }
            }
            // KF アニメーション完了時、OnAnimationEnd を 1 回だけ発行する
            // 参照元: `references/openmw/apps/openmw/mwlua/engineevents.hpp:63` (OnAnimationEnded)
            if let Some(ref mut player) = actor.anim_player {
                if player.is_finished() && !player.end_dispatched {
                    player.end_dispatched = true;
                    self.dispatcher
                        .push_event(fo3_script::GameEvent::OnAnimationEnd {
                            actor: fo3_esm::types::FormId(actor.form_id),
                        });
                }
            }
        }

        // キャラクター作成・拘束中の視点カメラ (SetInCharGen 1 かつ Looking 無効時)
        // 固定するのは視点回転 (Looking) が無効な間だけ。CG01 のように
        // Looking のみ有効化された区間では視点移動が可能でなければならない
        // (実スクリプト: `EnablePlayerControls 0 0 0 0 1 ; enable looking`)。
        // 全体可否 (player_controls_enabled) で判定すると Looking 単独有効の
        // 区間でも毎フレーム固定値へ上書きされてしまうため、カテゴリ別
        // フラグ player_controls.looking を参照する。
        // 視点そのものは原典の一人称分岐 (PlayerCharacter::FUN_0077d670) に従い
        // 姿勢済みモデルの Camera ノードから決める。読むのは一人称モデルの
        // Camera1st (posed_camera_first)。実 Meshes BSA の全数センサス
        // (characters\ 配下 KF 1,730 件、STEP17F) で、カメラ名ノードを
        // 持つ 260 件は全て Camera1st を動かし、Camera3rd を動かす KF は
        // 出荷データに 0 件だった。出生セクション KF
        // (cg00playersection00〜05) のノード集合は {Bip, Bip01 Neck1,
        // Bip01 NonAccum, Camera1st} で一人称スケルトンと一致し、
        // Camera1st のバインド Z は 118.000 (実測)。旧実装は三人称側の
        // Camera3rd バインドを読んでいたため、出生シーンのカメラ
        // モーションは一度も駆動されなかった (S17-5 で前提誤りを是正、
        // 旧 S17-4 の代用は廃止)。
        if self.vm.in_chargen && !self.vm.player_controls.looking {
            let node_pose = self
                .player
                .player_actor
                .as_ref()
                .and_then(|actor| actor.posed_camera_first);
            if let Some(node) = node_pose {
                self.player
                    .player_camera
                    .update_from_camera_nodes(&node, None, 0.0, true);
            }
            seams.camera.override_eye = Some(self.player.player_camera.current_eye);
            // 提示側へはそのフレームの実効の向き (ノード由来) を渡す。
            // 保持角は拘束が解けた後の通常視点のために温存される
            // (原典 FUN_0077d670 のノード回転分岐は保持角へ書き戻さない)。
            seams.camera.yaw = self.player.player_camera.effective_yaw();
            seams.camera.pitch = self.player.player_camera.effective_pitch();
        } else if input.simulate_player
            && self.player.player_camera.mode == CameraViewMode::FirstPerson
        {
            // 通常経路の一人称視点 (S17-8)。原典の一人称分岐
            // (PlayerCharacter::FUN_0077d670) は拘束の有無によらず
            // 姿勢済みモデルの Camera1st ノードのワールド位置を目位置に
            // する。向きは保持角が正 (ノード回転へ切り替わるのは
            // モーダル制御状態だけ) のため、位置のみをノードから取る。
            // 本ブロックはプレイヤーアクターの姿勢更新 (前段の
            // PlayerActor::update) より後に置かれており、そのフレームの
            // 姿勢済みノードを読む (フレーム順序 WR-2 の充足)。
            // 自由周回カメラ等の非標準モード (simulate_player が偽) では
            // 従来の足元 + 固定高の目位置を維持する。
            if let Some(node) = self
                .player
                .player_actor
                .as_ref()
                .and_then(|actor| actor.posed_camera_first)
            {
                self.player
                    .player_camera
                    .update_from_camera_nodes(&node, None, 0.0, false);
                seams.camera.override_eye = Some(self.player.player_camera.current_eye);
                seams.camera.yaw = self.player.player_camera.effective_yaw();
                seams.camera.pitch = self.player.player_camera.effective_pitch();
            }
        }
    }
}

#[cfg(test)]
#[path = "update_actors_tests.rs"]
mod tests;
