//! # 会話・スクリプト条件式 (`CTDA`) 評価エンジン
//!
//! 参照元:
//! - `references/openmw/components/esm4/loadinfo.cpp:81-105`
//! - `references/openmw/components/esm4/script.hpp:330-345`

use crate::opcodes::functions::*;
use fo3_esm::{FormId, TargetCondition};
use glam::Vec3;
use std::collections::{HashMap, HashSet};

/// 条件式評価に必要なゲーム実行コンテキスト。
#[derive(Clone, Debug, Default)]
pub struct ConditionContext {
    /// 会話の話者 (NPC) FormID
    pub speaker: Option<FormId>,
    /// 会話の対象 (プレイヤー) FormID
    pub target: Option<FormId>,
    /// 話者の空間座標
    pub speaker_pos: Vec3,
    /// プレイヤーの空間座標
    pub player_pos: Vec3,
    /// クエストごとの現在ステージマップ (`QuestFormID -> Stage`)
    pub quest_stages: HashMap<FormId, u32>,
    /// クエストのステージ履歴 (`QuestFormID -> Set<Stage>`)
    pub quest_stage_history: HashMap<FormId, HashSet<u32>>,
    /// プレイヤーのインベントリ (`ItemFormID -> Count`)
    pub inventory: HashMap<FormId, u32>,
    /// プレイヤー性別 (true: Female=1, false: Male=0)
    pub is_female: bool,
    /// 話者のボイスタイプ FormID (VTYP)
    pub speaker_voice_type: Option<FormId>,
    /// スクリプト変数 (`(RefrFormID, VarIndex) -> f32`)
    pub script_vars: HashMap<(FormId, u32), f32>,
}

/// 単一の `TargetCondition` を評価する。
pub fn evaluate_single_condition(cond: &TargetCondition, ctx: &ConditionContext, vm: &crate::vm::ScriptVm) -> bool {
    let actual_value = match cond.function_index {
        FN_GET_IS_SEX | FN_GET_PC_IS_SEX => {
            // 対象の性別 (param1: 0 = Male, 1 = Female)
            let current_sex = if ctx.is_female { 1 } else { 0 };
            if current_sex == cond.param1 {
                1.0
            } else {
                0.0
            }
        }
        FN_GET_IS_ID => {
            // 話者の Base FormID と比較
            if let Some(speaker_id) = ctx.speaker {
                if speaker_id.0 == cond.param1 {
                    1.0
                } else {
                    0.0
                }
            } else {
                0.0
            }
        }
        FN_GET_STAGE => {
            // クエストステージ取得
            let q_id = FormId(cond.param1);
            let stage = ctx.quest_stages.get(&q_id).copied().unwrap_or(0);
            stage as f32
        }
        FN_GET_STAGE_DONE => {
            // クエストステージ到達判定 (param1: Quest, param2 または comparison_value: Stage)
            let q_id = FormId(cond.param1);
            let target_stage = if cond.param2 != 0 {
                cond.param2
            } else {
                cond.comparison_value as u32
            };
            let done = ctx
                .quest_stage_history
                .get(&q_id)
                .map(|h| h.contains(&target_stage))
                .unwrap_or(false);
            if done {
                1.0
            } else {
                0.0
            }
        }
        FN_GET_QUEST_RUNNING => {
            // クエスト実行中判定 (ステージ > 0)
            let q_id = FormId(cond.param1);
            let running = ctx.quest_stages.get(&q_id).map(|&s| s > 0).unwrap_or(false);
            if running {
                1.0
            } else {
                0.0
            }
        }
        FN_GET_ITEM_COUNT => {
            // アイテム所持数
            let item_id = FormId(cond.param1);
            let count = ctx.inventory.get(&item_id).copied().unwrap_or(0);
            count as f32
        }
        FN_GET_DISTANCE => {
            // 距離
            ctx.speaker_pos.distance(ctx.player_pos)
        }
        FN_GET_SCRIPT_VARIABLE => {
            // 対象オブジェクトまたはクエストのローカル変数 (param1: Refr/Quest FormID, param2: Var Index)
            let target_id = FormId(cond.param1);
            let var_idx = cond.param2;
            
            // 1. クエスト変数の解決 (target_id が Quest の場合)
            let mut val = 0.0;
            if let Some(quest) = vm.quest_manager.quests.get(&target_id) {
                if let Some(s_id) = quest.script_form_id {
                    if let Some(scpt) = vm.scripts.get(&s_id) {
                        if let Some(local_var) = scpt.local_vars.iter().find(|v| v.index == var_idx)
                            .or_else(|| scpt.local_vars.get(var_idx as usize))
                        {
                            let var_name_lower = local_var.name.to_lowercase();
                            if let Some(v) = vm.quest_manager.get_quest_variable(target_id, &var_name_lower) {
                                val = v as f32;
                            } else {
                                let cross_ref_key = format!("{:08X}.{}", target_id.0, var_name_lower);
                                if let Some(&v) = vm.globals.get(&cross_ref_key).or_else(|| vm.locals.get(&cross_ref_key)) {
                                    val = v;
                                }
                            }
                        }
                    }
                }
            }

            // 2. Refr FormID にアタッチされているスクリプトを特定 (Refrまたは直接Script FormID)
            let script_id = vm.attached_scripts.get(&target_id).copied()
                .or_else(|| vm.scripts.get(&target_id).map(|s| s.form_id));
            
            if val == 0.0 {
                if let Some(s_id) = script_id {
                    // 3. スクリプトレコードから変数名を取得
                    if let Some(scpt) = vm.scripts.get(&s_id) {
                        if let Some(local_var) = scpt.local_vars.iter().find(|v| v.index == var_idx)
                            .or_else(|| scpt.local_vars.get(var_idx as usize))
                        {
                            let var_name_lower = local_var.name.to_lowercase();
                            let cross_ref_key = format!("{:08X}.{}", target_id.0, var_name_lower);
                            let cross_ref_key_lower = format!("{:08x}.{}", target_id.0, var_name_lower);
                            
                            // pending_var_updates から最新値を取得
                            if let Some((_, _, v)) = vm.pending_var_updates.iter().rev()
                                .find(|(id, name, _)| *id == target_id && name.eq_ignore_ascii_case(&var_name_lower))
                            {
                                val = *v as f32;
                            } else if let Some(&v) = vm.globals.get(&cross_ref_key) {
                                val = v;
                            } else if let Some(&v) = vm.globals.get(&cross_ref_key_lower) {
                                val = v;
                            } else if let Some(&v) = vm.locals.get(&cross_ref_key) {
                                val = v;
                            } else if let Some(&v) = vm.locals.get(&cross_ref_key_lower) {
                                val = v;
                            } else if let Some(&v) = vm.locals.get(&var_name_lower) {
                                val = v;
                            } else if let Some((edid, _)) = vm.edid_map.iter().find(|(_, &id)| id == target_id) {
                                let edid_key = format!("{}.{}", edid.to_lowercase(), var_name_lower);
                                if let Some(&v) = vm.globals.get(&edid_key).or_else(|| vm.locals.get(&edid_key)) {
                                    val = v;
                                }
                            }
                        }
                    }
                } else if let Some((_, _, v)) = vm.pending_var_updates.iter().rev().find(|(id, _, _)| *id == target_id) {
                    val = *v as f32;
                }
            }
            val
        }
        FN_GET_IS_VOICE_TYPE => {
            // 話者のボイスタイプ (VTYP) と比較
            if let Some(vt) = ctx.speaker_voice_type {
                if vt.0 == cond.param1 {
                    1.0
                } else {
                    0.0
                }
            } else {
                0.0
            }
        }
        _ => {
            // 未実装関数は一旦true扱い(Fallout 3 の進行停止を防ぐため)
            return true;
        }
    };

    // 参照元: Bethesda ESM CTDA 仕様 (OpenMW loadctda.hpp)
    // - Bit 0 (0x01): OR 結合フラグ (0 = AND, 1 = OR)
    // - Bits 5..7 (0xE0 >> 5): 比較演算子 (0: ==, 1: !=, 2: >, 3: >=, 4: <, 5: <=)
    let op_type = (cond.operator >> 5) & 0x07;
    match op_type {
        0 => (actual_value - cond.comparison_value).abs() < 1e-4, // ==
        1 => (actual_value - cond.comparison_value).abs() >= 1e-4, // !=
        2 => actual_value > cond.comparison_value + 1e-4,         // >
        3 => actual_value >= cond.comparison_value - 1e-4,        // >=
        4 => actual_value < cond.comparison_value - 1e-4,         // <
        5 => actual_value <= cond.comparison_value + 1e-4,        // <=
        _ => true,
    }
}

/// 複数条件式リスト（AND / OR 結合）を順次評価する。
///
/// 参照元: `references/openmw/components/esm4/loadinfo.cpp:81-105`
/// `operator` の bit 0 (0x01) がセットされていれば OR 条件
pub fn evaluate_conditions(conditions: &[TargetCondition], ctx: &ConditionContext, vm: &crate::vm::ScriptVm) -> bool {
    if conditions.is_empty() {
        return true;
    }

    let mut current_or_group = false;
    let mut in_or_chain = false;

    for cond in conditions {
        let is_or = (cond.operator & 0x01) != 0;
        let result = evaluate_single_condition(cond, ctx, vm);

        if is_or {
            current_or_group = current_or_group || result;
            in_or_chain = true;
        } else if in_or_chain {
            current_or_group = current_or_group || result;
            if !current_or_group {
                return false;
            }
            in_or_chain = false;
            current_or_group = false;
        } else if !result {
            return false;
        }
    }

    if in_or_chain && !current_or_group {
        return false;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_conditions_speaker_and_stage() {
        let mut ctx = ConditionContext::default();
        let npc_id = FormId(0x00012345);
        let quest_id = FormId(0x000abcde);

        ctx.speaker = Some(npc_id);
        ctx.quest_stages.insert(quest_id, 20);

        // 条件 1: GetIsID == 0x00012345 (一致)
        let cond1 = TargetCondition {
            operator: 0, // ==
            comparison_value: 1.0,
            function_index: FN_GET_IS_ID,
            param1: npc_id.0,
            param2: 0,
            run_on: 0,
            reference: FormId(0),
        };

        // 条件 2: GetStage == 20 (一致)
        let cond2 = TargetCondition {
            operator: 0, // ==
            comparison_value: 20.0,
            function_index: FN_GET_STAGE,
            param1: quest_id.0,
            param2: 0,
            run_on: 0,
            reference: FormId(0),
        };

        let vm = crate::vm::ScriptVm::default();
        assert!(evaluate_conditions(&[cond1.clone(), cond2.clone()], &ctx, &vm));

        // ステージが異なる場合は不一致
        ctx.quest_stages.insert(quest_id, 30);
        assert!(!evaluate_conditions(&[cond1, cond2], &ctx, &vm));
    }
}
