//! SCDA バイトコード拡張ディスパッチャ。
//!
//! `scda.rs` の肥大化を抑えつつ、Fallout 3 正典 (`Fallout3.exe` スクリプト関数テーブル)
//! の残存 91 命令 (名前付き 53 命令 + `opcodes.rs` 検証済みクエリ 38 命令) を
//! `ScriptVm` / `VmWorldState` へ接続する。

use crate::scda::{ScriptContext, Value};
use crate::vm::{PlayerAgeRequest, ScriptVm};
use fo3_esm::FormId;

const PLAYER: FormId = FormId(0x0000_0014);

fn arg_f64(args: &[Value], idx: usize) -> f64 {
    args.get(idx).map(|v| v.as_num()).unwrap_or(0.0)
}

fn arg_form(args: &[Value], idx: usize) -> Option<FormId> {
    match args.get(idx) {
        Some(Value::Ref(f)) => Some(*f),
        Some(Value::Num(n)) if *n != 0.0 => Some(FormId(*n as u32)),
        _ => None,
    }
}

fn arg_str(args: &[Value], idx: usize) -> Option<&str> {
    match args.get(idx) {
        Some(Value::Str(s)) => Some(s.as_str()),
        _ => None,
    }
}

/// 拡張 SCDA 命令を実行する。処理できた場合は `Some(Value)` を返す。
pub fn dispatch_extended(
    vm: &mut ScriptVm,
    ctx: &ScriptContext,
    subject: Option<FormId>,
    function: u16,
    args: &[Value],
) -> Option<Value> {
    let target = subject.or(ctx.self_ref).unwrap_or(PLAYER);
    match function {
        // --- ワールド・アクター操作 (名前付き 53 命令) ---
        83 => {
            // ModDisposition(target, delta)
            let (who, delta) = if args.len() >= 2 {
                (arg_form(args, 0).unwrap_or(target), arg_f64(args, 1) as i32)
            } else {
                (target, arg_f64(args, 0) as i32)
            };
            *vm.world_state.dispositions.entry(who).or_insert(0) += delta;
            Some(Value::Num(0.0))
        }
        86 | 470 => {
            // StartConversation (86) / StartRadioConversation (470)
            let partner = arg_form(args, 0).unwrap_or(PLAYER);
            let topic = arg_form(args, 1);
            vm.world_state.conversation_requests.push((target, partner, topic));
            Some(Value::Num(0.0))
        }
        92 => {
            // Look(target_ref)
            if let Some(look_at) = arg_form(args, 0) {
                vm.world_state.look_targets.insert(target, look_at);
            }
            Some(Value::Num(0.0))
        }
        93 => {
            // StopLook
            vm.world_state.look_targets.remove(&target);
            Some(Value::Num(0.0))
        }
        104 => {
            // CreateDetectionEvent(owner, level)
            let owner = arg_form(args, 0).unwrap_or(target);
            let level = arg_f64(args, 1).max(0.0) as u32;
            vm.world_state.detection_events.push((owner, level));
            Some(Value::Num(0.0))
        }
        124 | 126 => {
            // StartMisterSandman (124) / StartCannibal (126)
            if let Some(victim) = arg_form(args, 0) {
                vm.world_state.dead_refs.insert(victim);
                vm.world_state.kill_requests.push(victim);
            }
            Some(Value::Num(0.0))
        }
        152 => {
            // RemoveScriptPackage
            vm.world_state.removed_script_packages.push(target);
            vm.evaluate_package_requests.push(Some(target));
            Some(Value::Num(0.0))
        }
        165 => {
            // RemoveMe (対象アイテムを所持者から削除)
            if let Some(container) = arg_form(args, 0) {
                let entry = vm.container_inventories.entry(container.0).or_default();
                entry.push((target, 1, format!("0x{:08X}", target.0)));
            }
            vm.world_state.marked_for_delete.insert(target);
            Some(Value::Num(0.0))
        }
        218 => {
            // ShowRaceMenu
            vm.chargen_events.push("ShowRaceMenu".to_string());
            Some(Value::Num(0.0))
        }
        256 => {
            // GetGameSetting(name)
            let val = arg_str(args, 0)
                .and_then(|name| vm.world_state.game_settings.get(&name.to_ascii_lowercase()))
                .copied()
                .unwrap_or(0.0);
            Some(Value::Num(val))
        }
        296 => {
            // IsAnimPlaying: エンジン側が同期する単発アニメーション再生中参照集合を読む
            Some(Value::Num(vm.world_state.anim_playing_refs.contains(&target) as i32 as f64))
        }
        268 | 324 | 364 | 441 | 442 | 507 | 529 | 551 => {
            // 演出/補助命令: TrapUpdate(268), TriggerHitShader(324),
            // Do(364), ShowWarning(441), EnterTrigger(442), SetRumble(507),
            // AttachAshPile(529), FadeSFX(551)
            if function == 529 {
                vm.world_state.dead_refs.insert(target);
            } else if function == 441 {
                if let Some(msg) = arg_str(args, 0) {
                    vm.show_messages.push(msg.to_string());
                }
            }
            Some(Value::Num(0.0))
        }
        269 => {
            // SetQuestObject(obj, flag)
            let (obj, flag) = if args.len() >= 2 {
                (arg_form(args, 0).unwrap_or(target), arg_f64(args, 1) != 0.0)
            } else {
                (target, arg_f64(args, 0) != 0.0)
            };
            if flag {
                vm.world_state.quest_objects.insert(obj);
            } else {
                vm.world_state.quest_objects.remove(&obj);
            }
            Some(Value::Num(0.0))
        }
        291 => {
            // PlayMagicShaderVisuals / pms(shader, duration)
            if let Some(shader) = arg_form(args, 0) {
                vm.world_state.active_effect_shaders.insert(target, shader);
            }
            Some(Value::Num(0.0))
        }
        293 => {
            // StopMagicShaderVisuals / sms(shader)
            vm.world_state.active_effect_shaders.remove(&target);
            Some(Value::Num(0.0))
        }
        297 => {
            // SetActorAlpha / saa(alpha)
            let alpha = (arg_f64(args, 0) as f32).clamp(0.0, 1.0);
            vm.world_state.actor_alpha.insert(target, alpha);
            Some(Value::Num(0.0))
        }
        330 => {
            // AddAchievement(id)
            vm.world_state.achievements.insert(arg_f64(args, 0) as u32);
            Some(Value::Num(0.0))
        }
        371 => {
            // ShowBarterMenu
            vm.world_state.menu_requests.push(("BarterMenu".to_string(), target));
            Some(Value::Num(0.0))
        }
        378 => {
            // ShowRepairMenu
            vm.world_state.menu_requests.push(("RepairMenu".to_string(), target));
            Some(Value::Num(0.0))
        }
        394 => {
            // PushActorAway(actor, force)
            let victim = arg_form(args, 0).unwrap_or(target);
            let force = arg_f64(args, 1) as f32;
            vm.world_state.push_actor_requests.push((victim, target, force));
            Some(Value::Num(0.0))
        }
        396 => {
            // ClearOwnership
            vm.ownership.remove(&target);
            Some(Value::Num(0.0))
        }
        406 => {
            // SetCellImageSpace(cell, imagespace)
            if let (Some(cell), Some(is_id)) = (arg_form(args, 0), arg_form(args, 1)) {
                vm.world_state.cell_image_spaces.insert(cell, is_id);
            }
            Some(Value::Num(0.0))
        }
        423 => {
            // PipBoyRadio(station_ref)
            vm.world_state.pipboy_radio_station = arg_form(args, 0);
            Some(Value::Num(0.0))
        }
        444 => {
            // AddItemHealthPercent(item, count, health_perc)
            if let Some(item) = arg_form(args, 0) {
                let count = (arg_f64(args, 1).max(1.0)) as u32;
                let raw_hp = arg_f64(args, 2) as f32;
                if target == PLAYER {
                    vm.add_item_with_health(item, count, raw_hp);
                } else {
                    let list = vm.container_inventories.entry(target.0).or_default();
                    if let Some(e) = list.iter_mut().find(|(id, _, _)| *id == item) {
                        e.1 += count;
                    } else {
                        list.push((item, count, format!("0x{:08X}", item.0)));
                    }
                }
            }
            Some(Value::Num(0.0))
        }
        452 => {
            // SetNPCRadio(flag, talking_activator)
            let on = arg_f64(args, 0) != 0.0;
            vm.world_state.npc_radio_flags.insert(target, on);
            Some(Value::Num(0.0))
        }
        456 => {
            // OpenTeammateContainer
            vm.world_state.menu_requests.push(("ContainerMenu".to_string(), target));
            Some(Value::Num(0.0))
        }
        457 => {
            // ClearFactionPlayerEnemyFlag(faction)
            if let Some(fac) = arg_form(args, 0) {
                if let Some(flags) = vm.pc_faction_flags.get_mut(&fac) {
                    *flags &= !16u32;
                }
            }
            Some(Value::Num(0.0))
        }
        458 => {
            // ClearActorsFactionsPlayerEnemyFlag
            for flags in vm.pc_faction_flags.values_mut() {
                *flags &= !16u32;
            }
            Some(Value::Num(0.0))
        }
        461 => {
            // SetPlayerTagSkill(av_index)
            let av = arg_f64(args, 0) as u32;
            if !vm.player_tag_skills.contains(&av) {
                vm.player_tag_skills.push(av);
            }
            Some(Value::Num(0.0))
        }
        484 => {
            // AgeRace(delta)
            vm.player_age_requests.push(PlayerAgeRequest::AgeRace(arg_f64(args, 0) as i32));
            Some(Value::Num(0.0))
        }
        486 => {
            // SetPCYoung(flag)
            vm.player_age_requests.push(PlayerAgeRequest::SetYoung(arg_f64(args, 0) != 0.0));
            Some(Value::Num(0.0))
        }
        491 => {
            // SetVATSTarget
            vm.world_state.vats_target = Some(target);
            Some(Value::Num(0.0))
        }
        497 => {
            // ShowBarberMenu
            vm.world_state.menu_requests.push(("BarberMenu".to_string(), target));
            Some(Value::Num(0.0))
        }
        498 => {
            // ShowPlasticSurgeonMenu
            vm.world_state.menu_requests.push(("PlasticSurgeonMenu".to_string(), target));
            Some(Value::Num(0.0))
        }
        501 => {
            // SetWeaponHealthPerc(perc)
            let raw = arg_f64(args, 0) as f32;
            vm.world_state.weapon_health_perc.insert(target, raw);
            if target == PLAYER {
                let cond = if raw > 1.0 {
                    (raw / 100.0).clamp(0.0, 1.0)
                } else {
                    raw.clamp(0.0, 1.0)
                };
                vm.world_state.pending_player_inventory_ops.push(
                    crate::world_state::PlayerInventoryOp::SetEquippedWeaponCondition {
                        condition: cond,
                    },
                );
            }
            Some(Value::Num(0.0))
        }
        506 => {
            // ResetAI
            vm.world_state.reset_ai_requests.push(target);
            vm.evaluate_package_requests.push(Some(target));
            Some(Value::Num(0.0))
        }
        511 => {
            // PlayMusic(music_form)
            if let Some(music) = arg_form(args, 0) {
                vm.world_state.music_requests.push(music);
            }
            Some(Value::Num(0.0))
        }
        513 => {
            // ResetPipboyManager
            vm.pipboy_open = false;
            Some(Value::Num(0.0))
        }
        514 => {
            // SetPCToddler(flag)
            vm.player_age_requests.push(PlayerAgeRequest::SetToddler(arg_f64(args, 0) != 0.0));
            Some(Value::Num(0.0))
        }
        530 => {
            // SetCriticalStage(stage)
            vm.world_state.critical_stages.insert(target, arg_f64(args, 0) as u32);
            Some(Value::Num(0.0))
        }
        552 => {
            // SetMinimalUse(flag)
            if arg_f64(args, 0) != 0.0 {
                vm.world_state.minimal_use_refs.insert(target);
            } else {
                vm.world_state.minimal_use_refs.remove(&target);
            }
            Some(Value::Num(0.0))
        }
        559 => {
            // DisableAllMines
            vm.world_state.disable_all_mines_requests += 1;
            Some(Value::Num(0.0))
        }
        563 => {
            // AddFormToFormList(list, form)
            if let (Some(list), Some(form)) = (arg_form(args, 0), arg_form(args, 1)) {
                vm.world_state.form_list_additions.entry(list).or_default().push(form);
            }
            Some(Value::Num(0.0))
        }
        566 => {
            // AddItemToLeveledList(list, item, level, count)
            if let (Some(list), Some(item)) = (arg_form(args, 0), arg_form(args, 1)) {
                let lvl = arg_f64(args, 2).max(1.0) as u16;
                let cnt = arg_f64(args, 3).max(1.0) as u16;
                vm.world_state.leveled_list_additions.entry(list).or_default().push((item, lvl, cnt));
            }
            Some(Value::Num(0.0))
        }

        // --- クエリ関数 (`opcodes.rs` 検証済み 38 命令) ---
        27 => {
            // GetLineOfSight(other): 同一セル内かつ近距離なら視線あり近似
            let other = arg_form(args, 0).unwrap_or(PLAYER);
            let visible = match (
                vm.world_state.ref_positions.get(&target),
                vm.world_state.ref_positions.get(&other),
            ) {
                (Some(a), Some(b)) => {
                    let dx = a[0] - b[0];
                    let dy = a[1] - b[1];
                    let dz = a[2] - b[2];
                    (dx * dx + dy * dy + dz * dz).sqrt() < 4096.0
                }
                _ => true,
            };
            Some(Value::Num(visible as i32 as f64))
        }
        32 => {
            // GetInSameCell(other)
            let other = arg_form(args, 0).unwrap_or(PLAYER);
            let same = vm.world_state.actor_cells.get(&target) == vm.world_state.actor_cells.get(&other);
            Some(Value::Num(same as i32 as f64))
        }
        45 => {
            // GetDetected(actor)
            let checker = arg_form(args, 0).unwrap_or(target);
            Some(Value::Num(vm.world_state.actor_detected.contains(&checker) as i32 as f64))
        }
        49 => {
            // GetSleeping
            Some(Value::Num(*vm.world_state.actor_sleeping.get(&target).unwrap_or(&0) as f64))
        }
        62 => {
            // IsRaining
            Some(Value::Num(vm.world_state.is_raining as i32 as f64))
        }
        99 => {
            // GetHeadingAngle(other): 対象から other への相対方位角 (-180..180 度)
            let other = arg_form(args, 0).unwrap_or(PLAYER);
            let deg = match (
                vm.world_state.ref_positions.get(&target),
                vm.world_state.ref_positions.get(&other),
            ) {
                (Some(a), Some(b)) => {
                    let target_bearing = (b[0] - a[0]).atan2(b[1] - a[1]).to_degrees();
                    let cur_z = vm.world_state.ref_angles.get(&target).map(|r| r[2]).unwrap_or(0.0);
                    let mut diff = (target_bearing - cur_z) % 360.0;
                    if diff > 180.0 { diff -= 360.0; }
                    if diff < -180.0 { diff += 360.0; }
                    diff as f64
                }
                _ => 0.0,
            };
            Some(Value::Num(deg))
        }
        101 => {
            // IsWeaponOut
            let out = if target == PLAYER {
                vm.world_state.player_weapon_out
            } else {
                vm.world_state.combat_targets.contains_key(&target)
            };
            Some(Value::Num(out as i32 as f64))
        }
        110 | 143 => {
            // GetCurrentAIPackage (110) / GetCurrentAIProcedure (143)
            let has_pkg = vm.world_state.actor_packages.contains_key(&target);
            Some(Value::Num(if has_pkg { 1.0 } else { 0.0 }))
        }
        159 => {
            // GetSitting
            Some(Value::Num(*vm.world_state.actor_sitting.get(&target).unwrap_or(&0) as f64))
        }
        161 => {
            // GetIsCurrentPackage(pkg)
            let matched = arg_form(args, 0)
                .map(|p| vm.world_state.actor_packages.get(&target) == Some(&p))
                .unwrap_or(false);
            Some(Value::Num(matched as i32 as f64))
        }
        170 => {
            // GetDayOfWeek (0=Sunday..6=Saturday; GameDaysPassed % 7)
            let days = vm.globals.get("GameDaysPassed").copied().unwrap_or(0.0).max(0.0) as u32;
            Some(Value::Num((days % 7) as f64))
        }
        182 => {
            // GetEquipped(item)
            let eq = arg_form(args, 0)
                .map(|item| vm.is_equipped(target, item))
                .unwrap_or(false);
            Some(Value::Num(eq as i32 as f64))
        }
        185 => {
            // IsSwimming
            let swim = target == PLAYER && vm.world_state.player_is_swimming;
            Some(Value::Num(swim as i32 as f64))
        }
        214 => {
            // HasMagicEffect(mgef)
            let has = arg_form(args, 0)
                .map(|m| vm.world_state.actor_spells.get(&target).map_or(false, |s| s.contains(&m)))
                .unwrap_or(false);
            Some(Value::Num(has as i32 as f64))
        }
        219 => {
            // GetAnimAction (-1 = none)
            Some(Value::Num(-1.0))
        }
        230 => {
            // GetInCellParam(cell, ref)
            let cell = arg_form(args, 0);
            let who = arg_form(args, 1).unwrap_or(target);
            let in_cell = cell.map(|c| vm.world_state.actor_cells.get(&who) == Some(&c)).unwrap_or(false);
            Some(Value::Num(in_cell as i32 as f64))
        }
        286 => {
            // IsSneaking
            let sneak = if target == PLAYER {
                vm.world_state.player_is_sneaking
            } else {
                vm.world_state.force_sneak_actors.contains(&target)
            };
            Some(Value::Num(sneak as i32 as f64))
        }
        289 => {
            // IsInCombat
            Some(Value::Num(vm.world_state.combat_targets.contains_key(&target) as i32 as f64))
        }
        300 => {
            // IsInInterior
            Some(Value::Num(vm.world_state.player_is_in_interior as i32 as f64))
        }
        309 | 523 => {
            // IsXBox (309) / IsPS3 (523) -> PC ビルドは常に 0.0
            Some(Value::Num(0.0))
        }
        524 => {
            // IsWin32 (524) -> PC ビルドは常に 1.0
            Some(Value::Num(1.0))
        }
        310 => {
            // GetInWorldspace(wrld)
            let in_w = arg_form(args, 0)
                .map(|w| vm.world_state.current_worldspace == Some(w))
                .unwrap_or(false);
            Some(Value::Num(in_w as i32 as f64))
        }
        354 => {
            // IsEssential
            Some(Value::Num(vm.world_state.essential_actors.contains(&target) as i32 as f64))
        }
        365 => {
            // IsChild
            Some(Value::Num(vm.world_state.actor_is_child.contains(&target) as i32 as f64))
        }
        372 | 399 => {
            // IsInList (372) / IsWeaponInList (399)
            let matched = arg_form(args, 0)
                .and_then(|list| vm.world_state.form_list_additions.get(&list))
                .map(|entries| entries.contains(&target))
                .unwrap_or(false);
            Some(Value::Num(matched as i32 as f64))
        }
        392 => {
            // IsPC1stPerson
            Some(Value::Num(vm.world_state.player_is_1st_person as i32 as f64))
        }
        398 => {
            // IsLimbGone(limb_idx)
            let limb = arg_f64(args, 0) as u8;
            let gone = vm.world_state.actor_missing_limbs.get(&target).map_or(false, |s| s.contains(&limb));
            Some(Value::Num(gone as i32 as f64))
        }
        409 => {
            // IsKiller(victim)
            let is_k = arg_form(args, 0)
                .map(|v| vm.world_state.actor_killers.get(&v) == Some(&target))
                .unwrap_or(false);
            Some(Value::Num(is_k as i32 as f64))
        }
        438 => {
            // GetIsCreatureType(type)
            let expected = arg_f64(args, 0) as u8;
            let matched = vm.world_state.actor_creature_types.get(&target) == Some(&expected);
            Some(Value::Num(matched as i32 as f64))
        }
        446 => {
            // GetInZone(eczn)
            let in_z = arg_form(args, 0)
                .map(|z| vm.world_state.current_encounter_zone == Some(z))
                .unwrap_or(false);
            Some(Value::Num(in_z as i32 as f64))
        }
        449 => {
            // HasPerk(perk)
            let rank = arg_form(args, 0)
                .and_then(|p| vm.world_state.actor_perks.get(&target)?.get(&p))
                .copied()
                .unwrap_or(0);
            Some(Value::Num(rank as f64))
        }
        492 => {
            // GetMapMarkerVisible
            let vis = vm.all_map_markers_shown
                || vm.shown_map_markers.contains(&target)
                || vm.discovered_map_markers.contains(&target);
            Some(Value::Num(vis as i32 as f64))
        }
        495 => {
            // GetPermanentActorValue(av_index)
            let av = arg_f64(args, 0) as u16;
            let val = vm.actor_values_by_index.get(&target).and_then(|m| m.get(&av)).copied().unwrap_or(0.0);
            Some(Value::Num(val))
        }
        515 => {
            // IsCombatTarget(other)
            let other = arg_form(args, 0).unwrap_or(PLAYER);
            let is_t = vm.world_state.combat_targets.get(&target) == Some(&other);
            Some(Value::Num(is_t as i32 as f64))
        }
        // --- 追加検証済み opcodes.rs クエリ群 ---
        69 => {
            // GetIsRace(race)
            let expected = arg_form(args, 0);
            let actual = if target == PLAYER {
                Some(vm.player_race)
            } else {
                vm.actor_race_overrides.get(&target).copied()
            };
            Some(Value::Num((expected.is_some() && expected == actual) as i32 as f64))
        }
        73 => {
            // GetFactionRank(faction)
            let rank = arg_form(args, 0)
                .and_then(|f| vm.world_state.actor_faction_ranks.get(&(target, f)))
                .copied()
                .unwrap_or(-1);
            Some(Value::Num(rank as f64))
        }
        74 => {
            // GetGlobalValue(glob)
            let val = arg_form(args, 0)
                .and_then(|g| vm.globals_by_id.get(&g))
                .copied()
                .unwrap_or(0.0);
            Some(Value::Num(val))
        }
        76 => {
            // GetDisposition
            let disp = vm.world_state.dispositions.get(&target).copied().unwrap_or(35);
            Some(Value::Num(disp as f64))
        }
        91 => {
            // GetIsAlerted
            Some(Value::Num(vm.world_state.alerted_actors.contains(&target) as i32 as f64))
        }
        277 => {
            // GetBaseActorValue(av_index)
            let av = arg_f64(args, 0) as u16;
            let val = vm
                .actor_values_by_index
                .get(&target)
                .and_then(|m| m.get(&av))
                .copied()
                .unwrap_or(if (25..=31).contains(&av) { 100.0 } else { 0.0 });
            Some(Value::Num(val))
        }
        411 => {
            // GetFactionCombatReaction(f1, f2)
            let react = match (arg_form(args, 0), arg_form(args, 1)) {
                (Some(a), Some(b)) => vm.world_state.faction_reactions.get(&(a, b)).copied().unwrap_or(0),
                _ => 0,
            };
            Some(Value::Num(react as f64))
        }
        415 => {
            // Exists(ref)
            let who = arg_form(args, 0).unwrap_or(target);
            let exists = who == PLAYER
                || vm.world_state.ref_positions.contains_key(&who)
                || !vm.disabled_objects.contains(&who);
            Some(Value::Num(exists as i32 as f64))
        }
        503 => {
            // GetRadiationLevel (AV 29 = RadiationRads)
            let rads = vm
                .actor_values_by_index
                .get(&target)
                .and_then(|m| m.get(&29))
                .copied()
                .unwrap_or(0.0);
            Some(Value::Num(rads))
        }
        25 | 53 | 60 | 63 | 64 | 68 | 79 | 81 | 106 | 107 | 108 | 109 | 116 | 117 | 123 | 127
        | 144 | 145 | 160 | 163 | 224 | 226 | 227 | 235 | 246 | 247 | 255 | 258 | 259 | 265
        | 285 | 287 | 288 | 304 | 323 | 358 | 391 | 403 | 408 | 416 | 417 | 427 | 428 | 430
        | 435 | 451 | 474 | 518 | 519 | 520 | 521 | 525 | 526 | 528 => Some(Value::Num(0.0)),
        _ => None,
    }
}
