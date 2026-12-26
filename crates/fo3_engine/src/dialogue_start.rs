//! Dialogue パッケージの会話開始の発火 (S-NPC-12)。
//!
//! `AiManager::update` が Dialogue 手続きの接近完了を検出して
//! `dialogue_events` へ積み、`GameState::update` が完了通知
//! (OnPackageDone) の直後に本モジュールの `dispatch_dialogue_starts`
//! を呼んで会話状態へ変換する。
//!
//! - 相手がプレイヤーの場合: プレイヤー作動の会話入口と共有の
//!   構築 (`action::build_npc_dialog_state`) で DialogState を作り、
//!   `AiManager::pending_dialog` へ置く。殻は毎フレーム
//!   `take_pending_dialog` で引き取り、既存の会話モードへ入る
//!   (原典の ForceGreet 相当: NPC が近づいて話しかける)。
//! - 相手が他アクターの場合: 会話は NPC 同士のものとして、視線の
//!   相互設定 (AiManager 側で完了済み) とパッケージ Begin
//!   セクションの TNAM トピック (say_queue 経由の発話) で成立する
//!   ため、ここでは追加の構築はしない。
//!
//! pending が埋まっている間 (前の会話が未引き取り) はプレイヤー
//! 向けイベントをキューに残し、引き取り後に再試行する。

use fo3_esm::FormId;

use crate::renderer_backend::RendererBackend;
use crate::ui::DialogState;
use crate::GameState;

/// プレイヤーの FormID (原典の Player 参照)。
const PLAYER: FormId = FormId(0x00000014);

impl GameState {
    /// Dialogue パッケージの会話開始イベントを会話状態へ変換する。
    /// `GameState::update` が `dispatch_package_completions` の直後に
    /// 呼ぶ (会話開始も手続き完了の一形態であり、同じ引き渡し点に
    /// 揃える)。
    pub fn dispatch_dialogue_starts(&mut self, scene: &dyn RendererBackend) {
        if self.ai.dialogue_events.is_empty() {
            return;
        }
        let events: Vec<(FormId, FormId)> = self.ai.dialogue_events.drain(..).collect();
        let player_pos = self.player.character_controller.feet_position();
        for (actor, partner) in events {
            if partner != PLAYER {
                // 相手が登録アクターでない場合 (TACT 通話装置等) は
                // TalkingActivatorActor を直接優先解決する。
                let is_actor = self.ai.actors.contains_key(&partner);
                let resolved_partner = if !is_actor {
                    self.vm.talking_activator_actor.unwrap_or(partner)
                } else {
                    partner
                };
                if !is_actor && resolved_partner == partner {
                    println!(
                        "[Dialogue] NPC 0x{:08X} の対象 0x{:08X} は未バインド TACT のため待機",
                        actor.0, partner.0
                    );
                    continue;
                }
                let active_pack = self
                    .ai
                    .actors
                    .get(&actor)
                    .and_then(|s| s.current_package)
                    .and_then(|pid| self.master_context.pack_map.get(&pid));
                let topic_fid = active_pack
                    .and_then(|p| p.dialogue.as_ref())
                    .map(|d| d.field_04)
                    .filter(|&id| id != 0);
                if let Some(tid) = topic_fid {
                    let topic_fid = FormId(tid);
                    let topic_key = self
                        .master_context
                        .topic_map
                        .values()
                        .find(|(d, _)| d.form_id == topic_fid)
                        .map(|(d, _)| d.edid.clone())
                        .unwrap_or_else(|| format!("0x{:08X}", topic_fid.0));
                    println!(
                        "[Dialogue] NPC 0x{:08X} が 0x{:08X} (元 0x{:08X}) へ PKDD 会話を開始 (Topic={} / 0x{:08X})",
                        actor.0, resolved_partner.0, partner.0, topic_key, topic_fid.0
                    );
                    self.vm.say_queue.push((Some(actor), topic_key));
                    self.vm.say_listeners.push(Some(resolved_partner));
                } else {
                    println!(
                        "[Dialogue] NPC 0x{:08X} が 0x{:08X} へ会話を開始 (NPC 間会話)",
                        actor.0, resolved_partner.0
                    );
                }
                continue;
            }
            if self.ai.pending_dialog.is_some() {
                // 前の会話が未引き取り: イベントを残して次フレームに
                // 再試行する (挨拶の取りこぼし防止)。
                self.ai.dialogue_events.push((actor, partner));
                continue;
            }
            let Some(state) = self.ai.actors.get(&actor) else {
                continue;
            };
            let base = state.base_form_id;
            let active_pack = state
                .current_package
                .and_then(|pid| self.master_context.pack_map.get(&pid));
            // 原典 PackType::Dialogue の PKDD (PackDialogueData):
            //   field_04 = Topic FormID (例: CG02DadTowardsPlayerInDiner 0x309A5 -> 0x1F574 CG02DadSpeech)
            //   field_20 = DialogueType (0 = Conversation/SayTo, 1 = SayTo, 2 = ForceGreet)
            // ForceGreet (2) 以外かつ Topic 指定ありの Dialogue パッケージは DialogMenu を開かず
            // SayTo で台詞＋結果スクリプト (例: INFO 0x1F9C2 -> setstage CG02 12 -> EnablePlayerControls)
            // を直接実行する。
            if let Some(pkdd) = active_pack.and_then(|p| p.dialogue.as_ref()) {
                if pkdd.field_20 != 2 && pkdd.field_04 != 0 {
                    let topic_fid = FormId(pkdd.field_04);
                    let topic_key = self
                        .master_context
                        .topic_map
                        .values()
                        .find(|(d, _)| d.form_id == topic_fid)
                        .map(|(d, _)| d.edid.clone())
                        .unwrap_or_else(|| format!("0x{:08X}", topic_fid.0));
                    println!(
                        "[Dialogue] NPC 0x{:08X} が PKDD Conversation/SayTo (Topic={} / 0x{:08X}) を実行",
                        actor.0, topic_key, topic_fid.0
                    );
                    self.vm.say_queue.push((Some(actor), topic_key));
                    self.vm.say_listeners.push(Some(partner));
                    continue;
                }
            }
            let name = self
                .master_context
                .npc_map
                .get(&base)
                .and_then(|n| n.full_name.clone())
                .unwrap_or_else(|| "NPC".to_string());
            let speaker_pos = scene
                .actors()
                .iter()
                .find(|a| a.form_id == actor.0)
                .map(|a| a.world_transform.translation)
                .unwrap_or(player_pos);
            match crate::action::build_npc_dialog_state(
                self,
                &name,
                base,
                Some(actor),
                speaker_pos,
                player_pos,
            ) {
                Some(dialog) => {
                    println!(
                        "[Dialogue] NPC 0x{:08X} ({}) がプレイヤーへ話しかけた (強制挨拶)",
                        actor.0, name
                    );
                    self.ai.pending_dialog = Some(dialog);
                }
                None => {
                    println!(
                        "[Dialogue] NPC 0x{:08X} ({}) の会話データが引けず挨拶を中止",
                        actor.0, name
                    );
                }
            }
        }
    }

    /// 構築済みの会話状態を殻が引き取る (S-NPC-12)。
    /// Dialogue パッケージの強制挨拶で生成された場合のみ Some を
    /// 返し、引き取りは 1 回限り (以後は None)。
    pub fn take_pending_dialog(&mut self) -> Option<DialogState> {
        self.ai.pending_dialog.take()
    }
}
