//! # AI・派閥・敵対・犯罪・同行者関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp:61, 63, 71, 73, 122, 454, 455
//!
//! 再調査 (2026-12-14, reinv-parts/part-aicombat-movement.md):
//! 正典は Fallout3.exe v1.7.0.3 の ScriptFunction テーブル (VA 0xF54B78,
//! stride 0x28, exe 実データから抽出) と f3_decomp のハンドラ本体。
//! 各分岐の DOC に正典の関数名・アドレスを明記した。実アクター状態
//! (プロセス/派閥リスト等) は ScriptVm に存在しないため、その部分は
//! vm.locals 代替のままである (範囲外・要別レーンとして報告書に記録)。


use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let target = subject.unwrap_or(FormId(0x14));

    let get_form_id = |expr: &Expr| -> Result<FormId, ScriptError> {
        match expr {
            Expr::Number(n) => Ok(FormId(*n as u32)),
            Expr::Variable(v) => vm.resolve_form_id(v),
            _ => Err(ScriptError::InvalidArguments("Expected FormId".to_string())),
        }
    };

    match cmd {
        // SetPlayerTeammate [0/1]
        "setplayerteammate" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], subject)? != 0.0;
                let key = format!("{:08X}.teammate", target.0);
                vm.locals.insert(key, if flag { 1.0 } else { 0.0 });
                println!(
                    "[Script] SetPlayerTeammate: Target {:?}, Teammate: {}",
                    target, flag
                );
            }
            Ok(Some(0.0))
        }
        // FUN_GetPlayerTeammate = 454
        "getplayerteammate" => {
            let key = format!("{:08X}.teammate", target.0);
            let is_tm = vm.locals.get(&key).copied().unwrap_or(0.0) != 0.0;
            Ok(Some(if is_tm { 1.0 } else { 0.0 }))
        }
        // FUN_GetPlayerTeammateCount = 455
        "getplayerteammatecount" => {
            // 現在の仲間数を集計
            let count = vm
                .locals
                .iter()
                .filter(|(k, &v)| k.ends_with(".teammate") && v != 0.0)
                .count();
            Ok(Some(count as f32))
        }
        // FUN_GetInFaction = 71
        // GetInFaction [FactionFormID]
        "getinfaction" => {
            if !args.is_empty() {
                let faction_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.faction.{:08X}", target.0, faction_id.0);
                let in_f = vm.locals.get(&key).copied().unwrap_or(0.0) != 0.0;
                return Ok(Some(if in_f { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // FUN_GetFactionRank = 73
        // GetFactionRank [FactionFormID]
        "getfactionrank" => {
            if !args.is_empty() {
                let faction_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.factionrank.{:08X}", target.0, faction_id.0);
                let rank = vm.locals.get(&key).copied().unwrap_or(-1.0);
                return Ok(Some(rank));
            }
            Ok(Some(-1.0))
        }
        // SetFactionRank [FactionFormID] [Rank]
        "setfactionrank" => {
            if args.len() >= 2 {
                let faction_id = get_form_id(&args[0])?;
                let rank = vm.eval_ast_expr(&args[1], subject)?;
                let key_f = format!("{:08X}.faction.{:08X}", target.0, faction_id.0);
                let key_r = format!("{:08X}.factionrank.{:08X}", target.0, faction_id.0);
                // 正典 FUN_00525bc0 (idx 137) -> ワーカー FUN_0070b650
                // (f3blk_00700000_o2.cpp): rank == -1 のときは派閥エントリを
                // 削除する (cache->FUN_00421100)。それ以外は rank を設定。
                if rank == -1.0 {
                    vm.locals.remove(&key_f);
                    vm.locals.insert(key_r, -1.0);
                } else {
                    vm.locals.insert(key_f, 1.0);
                    vm.locals.insert(key_r, rank);
                }
            }
            Ok(Some(0.0))
        }
        // ModFactionRank [FactionFormID] [Delta]
        "modfactionrank" => {
            if args.len() >= 2 {
                let faction_id = get_form_id(&args[0])?;
                let delta = vm.eval_ast_expr(&args[1], subject)?;
                let key_r = format!("{:08X}.factionrank.{:08X}", target.0, faction_id.0);
                // 正典 FUN_00525c60 (idx 138) -> ワーカー FUN_0070b740
                // (f3blk_00700000_o2.cpp): 現在 rank が -1 超 (派閥所属時) の
                // 場合のみ加算し、結果が負なら 0 にクランプする。非所属の
                // アクターには何もしない (旧実装は非所属でも 0 から加算した)。
                let cur = vm.locals.get(&key_r).copied().unwrap_or(-1.0);
                if cur > -1.0 {
                    vm.locals.insert(key_r, (cur + delta).max(0.0));
                }
            }
            Ok(Some(0.0))
        }
        // AddToFaction [Faction] [Rank] (正典 idx 383)
        // テキスト経路センサスで無言消失が判明 (TEXTPATH-CENSUS-REPORT)。
        // 本体は ScriptVm::add_to_faction (execute_statement 経路と共有)
        // で、上記 SetFactionRank と同じ locals キー規約に書くため
        // GetInFaction がそのまま読める。出荷データの呼び出しは常に
        // ランク付き (例: `player.addtofaction MS02RobotSidekickFaction 1`)。
        "addtofaction" => {
            if !args.is_empty() {
                let faction_id = get_form_id(&args[0])?;
                let rank = if args.len() >= 2 {
                    vm.eval_ast_expr(&args[1], subject)?
                } else {
                    0.0
                };
                vm.add_to_faction(target, faction_id, rank);
            }
            Ok(Some(0.0))
        }
        // RemoveFromFaction [Faction] (正典 idx 384)
        // 引数なしの形は全派閥からの離脱 (GECK 仕様)。除去の形は
        // SetFactionRank の正典意味論 (ランク -1 = エントリ削除) と同じ。
        "removefromfaction" => {
            let faction = if !args.is_empty() {
                Some(get_form_id(&args[0])?)
            } else {
                None
            };
            vm.remove_from_faction(target, faction);
            Ok(Some(0.0))
        }
        // SetEnemy [Faction1] [Faction2] [Flag1] [Flag2]
        // 正典 FUN_00525e50 (idx 120, f3blk_00520000_o2.cpp): 両方向に
        // FUN_005513c0 で反応を設定する。第3引数が 0/省略なら反応 1 (Enemy)、
        // 非0なら 0 (Neutral)。第4引数は逆方向について同様。
        // 旧実装は引数を捨てて何もしなかった。
        "setenemy" => {
            if args.len() >= 2 {
                let f1 = get_form_id(&args[0])?;
                let f2 = get_form_id(&args[1])?;
                let flag1 = if args.len() >= 3 {
                    vm.eval_ast_expr(&args[2], subject)?
                } else {
                    0.0
                };
                let flag2 = if args.len() >= 4 {
                    vm.eval_ast_expr(&args[3], subject)?
                } else {
                    0.0
                };
                vm.locals.insert(
                    format!("{:08X}.combatreaction.{:08X}", f1.0, f2.0),
                    if flag1 == 0.0 { 1.0 } else { 0.0 },
                );
                vm.locals.insert(
                    format!("{:08X}.combatreaction.{:08X}", f2.0, f1.0),
                    if flag2 == 0.0 { 1.0 } else { 0.0 },
                );
                println!("[Script] SetEnemy: {:?} vs {:?}", f1, f2);
            }
            Ok(Some(0.0))
        }
        // SetAlly [Faction1] [Faction2] [Flag1] [Flag2]
        // 正典 FUN_00525d90 (idx 121, f3blk_00520000_o2_2.cpp): 両方向に
        // FUN_005513c0 で反応を設定する。引数が 0/省略なら反応 2 (Ally)、
        // 非0なら 3 (Friend)。第4引数は逆方向について同様。
        "setally" => {
            if args.len() >= 2 {
                let f1 = get_form_id(&args[0])?;
                let f2 = get_form_id(&args[1])?;
                let flag1 = if args.len() >= 3 {
                    vm.eval_ast_expr(&args[2], subject)?
                } else {
                    0.0
                };
                let flag2 = if args.len() >= 4 {
                    vm.eval_ast_expr(&args[3], subject)?
                } else {
                    0.0
                };
                vm.locals.insert(
                    format!("{:08X}.combatreaction.{:08X}", f1.0, f2.0),
                    if flag1 == 0.0 { 2.0 } else { 3.0 },
                );
                vm.locals.insert(
                    format!("{:08X}.combatreaction.{:08X}", f2.0, f1.0),
                    if flag2 == 0.0 { 2.0 } else { 3.0 },
                );
                println!("[Script] SetAlly: {:?} with {:?}", f1, f2);
            }
            Ok(Some(0.0))
        }
        // FUN_GetAlarmed = 61
        // 正典 FUN_00525160 -> FUN_0050fe20 (f3blk_00500000_o2.cpp):
        // アクターの状態文字列が "Alarm" (DAT_00dd237c) と一致すれば 1。
        // 実アクター状態は ScriptVm に無いため未接続シーム (常に 0 を返す
        // プレースホルダ)。範囲外・要別レーン (報告書参照)。
        "getalarmed" => Ok(Some(0.0)),
        // FUN_GetAttacked = 63
        // 正典 FUN_005252a0 -> FUN_0050fea0: アクターの被攻撃フラグ
        // (v280()) を返す。実アクター状態が無いため未接続シーム (常に 0)。
        // 範囲外・要別レーン (報告書参照)。
        "getattacked" => Ok(Some(0.0)),
        // FUN_GetCrime = 122
        // 正典 FUN_00528140 -> FUN_00511370 (f3blk_00500000_o2.cpp):
        // 引数は [Actor] [CrimeType (任意)] で、対象アクターがその種別の
        // 犯罪を犯したか (犯罪管理 DAT_0107c0a0.FUN_0078d1a0) を 0/1 で返す。
        // 旧実装の「crimegold グローバルが正なら 1」は無関係の発明。
        // 犯罪管理の実体は ScriptVm に無いため未接続シーム (範囲外・要別
        // レーン)。下の代入は互換のため残すが正典の意味ではない。
        "getcrime" => {
            let gold = vm.globals.get("crimegold").copied().unwrap_or(0.0);
            Ok(Some(if gold > 0.0 { 1.0 } else { 0.0 }))
        }
        // SetCrimeGold [Amount]
        // 注意: 正典の ScriptFunction テーブル (VA 0xF54B78, 568 件) にも
        // コンソールコマンド表にも "SetCrimeGold" は存在しない (Oblivion の
        // コマンド)。FO3 v1.7.0.3 では未同定・シームとして存置する
        // (functions/mod.rs の既存テストがこの分岐に依存するため削除は
        // 要別レーン)。
        "setcrimegold" => {
            if !args.is_empty() {
                let gold = vm.eval_ast_expr(&args[0], subject)?;
                vm.globals.insert("crimegold".to_string(), gold);
            }
            Ok(Some(0.0))
        }
        // GetCrimeGold
        // 注意: "SetCrimeGold" と同じく正典テーブルに存在しない。未同定・シーム。
        "getcrimegold" => {
            let gold = vm.globals.get("crimegold").copied().unwrap_or(0.0);
            Ok(Some(gold))
        }
        // PayFine
        // 注意: 正典テーブルに "PayFine" は存在しない (Oblivion のコマンド)。
        // 未同定・シームとして存置 (削除は要別レーン)。
        "payfine" => {
            vm.globals.insert("crimegold".to_string(), 0.0);
            println!("[Script] PayFine executed");
            Ok(Some(0.0))
        }
        // StartCombat [EnemyRef]
        // 参照元: GECK: StartCombat
        "startcombat" => {
            if !args.is_empty() {
                let enemy = get_form_id(&args[0])?;
                // 正典 FUN_00522fc0 (idx 22, f3blk_00520000_o2.cpp): 開始するのは
                // 呼び出し主体のプロセスのみ (process->Start(actor, target, ...))。
                // 両者生存が条件。相手側に incombat/combattarget を対称に書く
                // 旧実装は正典に無いため削除した。
                vm.locals.insert(format!("{:08X}.incombat", target.0), 1.0);
                vm.locals
                    .insert(format!("{:08X}.combattarget", target.0), enemy.0 as f32);
                println!("[Script] StartCombat: Target {:?} vs {:?}", target, enemy);
            }
            Ok(Some(0.0))
        }
        // StopCombat
        // 参照元: GECK: StopCombat
        "stopcombat" => {
            vm.locals.insert(format!("{:08X}.incombat", target.0), 0.0);
            vm.locals
                .insert(format!("{:08X}.combattarget", target.0), 0.0);
            println!("[Script] StopCombat: Target {:?}", target);
            Ok(Some(0.0))
        }
        // StopCombatAtOnce
        // 注意: 正典テーブルに "StopCombatAtOnce" は存在しない (正典は
        // StopCombat idx 23 のみ)。未同定・シームとして存置。
        "stopcombatatonce" => {
            vm.locals.insert(format!("{:08X}.incombat", target.0), 0.0);
            vm.locals
                .insert(format!("{:08X}.combattarget", target.0), 0.0);
            println!("[Script] StopCombatAtOnce: Target {:?}", target);
            Ok(Some(0.0))
        }
        // GetInCombat / IsInCombat
        // 参照元: references/openmw/components/esm4/script.hpp:219 (FUN_IsInCombat = 289)
        "getincombat" | "isincombat" => {
            let key = format!("{:08X}.incombat", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // GetCombatTarget
        // 参照元: GECK: GetCombatTarget
        "getcombattarget" => {
            let key = format!("{:08X}.combattarget", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // IsCombatTarget [TargetRef]
        // 参照元: references/openmw/components/esm4/script.hpp:291 (FUN_IsCombatTarget = 515)
        "iscombattarget" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let key = format!("{:08X}.combattarget", target.0);
                let ct = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(if ct == other_ref.0 as f32 { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // SetAlert [0/1]
        // 参照元: GECK: SetAlert
        "setalert" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], subject)?;
                // 正典 FUN_005266a0 (idx 90): ワーカー FUN_006f6f90(value > 0)。
                // 0 以下は解除、正の値のみ警戒。生値を保存しない。
                vm.locals.insert(
                    format!("{:08X}.alert", target.0),
                    if flag > 0.0 { 1.0 } else { 0.0 },
                );
                println!("[Script] SetAlert: Target {:?}, Flag {}", target, flag);
            }
            Ok(Some(0.0))
        }
        // GetAlert / GetIsAlerted
        // 参照元: references/openmw/components/esm4/script.hpp:124 (FUN_GetIsAlerted = 91)
        "getalert" | "getisalerted" => {
            let key = format!("{:08X}.alert", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // EvaluatePackage / EVP
        // 参照元: GECK: EvaluatePackage
        "evaluatepackage" | "evp" => {
            // 正典 FUN_005265f0 (idx 94): アクターの AI パッケージを再評価する。
            // エンジンが消費する evaluate_package_requests キューへ積む
            // (scda.rs の idx 94 と同じ経路)。
            vm.evaluate_package_requests.push(Some(target));
            vm.locals
                .insert(format!("{:08X}.evp_requested", target.0), 1.0);
            println!("[Script] EvaluatePackage: Target {:?}", target);
            Ok(Some(0.0))
        }
        // AddScriptPackage [PackageRef]
        // 参照元: GECK: AddScriptPackage
        "addscriptpackage" => {
            if !args.is_empty() {
                let pkg = get_form_id(&args[0])?;
                // 正典 FUN_005282c0 (idx 151): パッケージをプロセスへ組み込む。
                // エンジンが消費する script_package_requests キューへ積む
                // (scda.rs の idx 151 と同じ経路)。
                vm.script_package_requests
                    .push((Some(target), format!("{:08X}", pkg.0)));
                vm.locals
                    .insert(format!("{:08X}.scriptpackage", target.0), pkg.0 as f32);
                println!(
                    "[Script] AddScriptPackage: Target {:?}, Package {:?}",
                    target, pkg
                );
            }
            Ok(Some(0.0))
        }
        // RemoveScriptPackage [PackageRef]
        // 参照元: GECK: RemoveScriptPackage
        "removescriptpackage" => {
            vm.locals
                .insert(format!("{:08X}.scriptpackage", target.0), 0.0);
            println!("[Script] RemoveScriptPackage: Target {:?}", target);
            Ok(Some(0.0))
        }
        // GetCurrentPackage / GetCurrentAIPackage
        // 参照元: references/openmw/components/esm4/script.hpp:134 (FUN_GetCurrentAIPackage = 110)
        "getcurrentpackage" | "getcurrentaipackage" => {
            let key = format!("{:08X}.currentpackage", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // GetIsCurrentPackage [PackageRef]
        // 参照元: references/openmw/components/esm4/script.hpp:168 (FUN_GetIsCurrentPackage = 161)
        "getiscurrentpackage" => {
            if !args.is_empty() {
                let expected_pkg = get_form_id(&args[0])?;
                let key = format!("{:08X}.currentpackage", target.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(if cur == expected_pkg.0 as f32 {
                    1.0
                } else {
                    0.0
                }));
            }
            Ok(Some(0.0))
        }
        // GetCurrentAIProcedure
        // 参照元: references/openmw/components/esm4/script.hpp:155 (FUN_GetCurrentAIProcedure = 143)
        "getcurrentaiprocedure" => {
            let key = format!("{:08X}.currentprocedure", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // StartPursuing [TargetRef]
        // 参照元: GECK: StartPursuing
        "startpursuing" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                vm.locals
                    .insert(format!("{:08X}.pursuing", target.0), other_ref.0 as f32);
                println!(
                    "[Script] StartPursuing: Target {:?} pursuing {:?}",
                    target, other_ref
                );
            }
            Ok(Some(0.0))
        }
        // StopPursuing
        // 参照元: GECK: StopPursuing
        "stoppursuing" => {
            vm.locals.insert(format!("{:08X}.pursuing", target.0), 0.0);
            println!("[Script] StopPursuing: Target {:?}", target);
            Ok(Some(0.0))
        }
        // FUN_GetShouldAttack = 66
        // 参照元: references/openmw/components/esm4/script.hpp:108 (FUN_GetShouldAttack = 66)
        "getshouldattack" => {
            // 正典 FUN_005252e0 (idx 66) -> FUN_0050ff60
            // (f3blk_00500000_o2.cpp): 引数 [Actor] は必須で、対象への攻撃
            // 判定 (FUN_00710630) が成功すれば 100、そうでなければ 0 を返す
            // (1 ではない)。警戒フラグとの OR という旧実装の条件は正典に無い。
            // VM 内では戦闘中フラグを判定の代替とする (実判定は範囲外)。
            if args.is_empty() {
                return Ok(Some(0.0));
            }
            let incombat = vm
                .locals
                .get(&format!("{:08X}.incombat", target.0))
                .copied()
                .unwrap_or(0.0);
            Ok(Some(if incombat != 0.0 { 100.0 } else { 0.0 }))
        }
        // FUN_GetThreatRatio = 478
        // 参照元: references/openmw/components/esm4/script.hpp:282 (FUN_GetThreatRatio = 478)
        "getthreatratio" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let key = format!("{:08X}.threatratio.{:08X}", target.0, other_ref.0);
                // 正典 FUN_0052ef70 (idx 478) -> FUN_005138d0: 結果は 0.0 で
                // 初期化され、脅威値 (FUN_00700fc0) の比 自分/相手 を返す。
                // 計算できない場合は 0.0 (旧実装の既定 1.0 は発明)。
                // 脅威値そのものは VM に無いため未設定時はシームとして 0.0。
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetFactionCombatReaction = 411
        // 参照元: references/openmw/components/esm4/script.hpp:256 (FUN_GetFactionCombatReaction = 411)
        "getfactioncombatreaction" => {
            // 正典 FUN_0052d5a0 (idx 411) -> FUN_005130d0: 引数 [Faction]
            // [Faction] 必須で、第1派閥の第2派閥への反応値
            // (FUN_00459b70 のテーブル引き) を返す。旧実装は引数を無視して
            // 常に 0 を返した。VM 内では SetEnemy/SetAlly が保存した反応を
            // 引き、未設定なら 0 (Neutral) を返す。
            if args.len() >= 2 {
                let f1 = get_form_id(&args[0])?;
                let f2 = get_form_id(&args[1])?;
                let key = format!("{:08X}.combatreaction.{:08X}", f1.0, f2.0);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetGroupMemberCount = 416
        // 参照元: references/openmw/components/esm4/script.hpp:258 (FUN_GetGroupMemberCount = 416)
        // 正典 FUN_0052dad0 (idx 416) -> FUN_00515720: 結果は 0.0 で初期化
        // され、戦闘グループの人数を返す。旧実装の固定 1.0 は発明。
        // グループ実体は VM に無いため未設定時はシームとして 0.0。
        "getgroupmembercount" => {
            let key = format!("{:08X}.groupmembercount", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetGroupTargetCount = 417
        // 参照元: references/openmw/components/esm4/script.hpp:259 (FUN_GetGroupTargetCount = 417)
        "getgrouptargetcount" => {
            // 正典 FUN_0052daf0 (idx 417) -> FUN_00515770: 結果は 0.0 で
            // 初期化され、グループのターゲット数を返す。戦闘中なら 1 という
            // 旧実装の推定は正典に無い。未設定時はシームとして 0.0。
            let key = format!("{:08X}.grouptargetcount", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetDetected = 45
        // 参照元: references/openmw/components/esm4/script.hpp:92 (FUN_GetDetected = 45)
        "getdetected" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let key = format!("{:08X}.detected.{:08X}", target.0, other_ref.0);
                // 正典 FUN_005248d0 (idx 45) -> FUN_0050f740: 結果は 0.0 で
                // 初期化され、検知カウント (FUN_007086f0) が正のときだけ 1。
                // 旧実装の既定 1.0 (常時検知) は発明のため 0.0 に修正。
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetDetectionLevel = 180
        // 参照元: references/openmw/components/esm4/script.hpp:175 (FUN_GetDetectionLevel = 180)
        "getdetectionlevel" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let key = format!("{:08X}.detectionlevel.{:08X}", target.0, other_ref.0);
                // 正典 FUN_00528fa0 (idx 180) -> FUN_00511e00: 結果は 0.0 で
                // 初期化され、検知レベル (FUN_006f7610) を返す。旧実装の
                // 既定 3.0 (最大レベル固定) は発明のため 0.0 に修正。
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // SetUnconscious [0/1]
        // 参照元: GECK: SetUnconscious
        "setunconscious" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], subject)?;
                // 正典 FUN_00534fe0 (idx 241): value != 0 で気絶状態へ移行、
                // 0 で解除。GetUnconscious (FUN_00514c10) は 0/1 のみ返す
                // ため、生値ではなく 0/1 に正規化して保存する。
                vm.locals.insert(
                    format!("{:08X}.unconscious", target.0),
                    if flag != 0.0 { 1.0 } else { 0.0 },
                );
                println!(
                    "[Script] SetUnconscious: Target {:?}, Flag {}",
                    target, flag
                );
            }
            Ok(Some(0.0))
        }
        // FUN_GetUnconscious = 242
        // 参照元: references/openmw/components/esm4/script.hpp:198 (FUN_GetUnconscious = 242)
        "getunconscious" => {
            let key = format!("{:08X}.unconscious", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // SetRestrained [0/1]
        // 参照元: GECK: SetRestrained
        "setrestrained" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], subject)?;
                // 正典 FUN_0052a780 (idx 243): val != 0 で拘束 (FUN_007010b0(true))、
                // 0 で解除。GetRestrained (FUN_00514ca0) は 0/1 のみ返すため
                // 0/1 に正規化して保存する。
                vm.locals.insert(
                    format!("{:08X}.restrained", target.0),
                    if flag != 0.0 { 1.0 } else { 0.0 },
                );
                println!("[Script] SetRestrained: Target {:?}, Flag {}", target, flag);
            }
            Ok(Some(0.0))
        }
        // FUN_GetRestrained = 244
        // 参照元: references/openmw/components/esm4/script.hpp:199 (FUN_GetRestrained = 244)
        "getrestrained" => {
            let key = format!("{:08X}.restrained", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // ResetAI
        // 参照元: GECK: ResetAI
        "resetai" => {
            // 正典 FUN_005265a0 (idx 506): EvaluatePackage と同じ再評価
            // ワーカー FUN_00709630 を (0, 1) で呼ぶ。エンジン経路として
            // evaluate_package_requests へも積む。下の locals 初期化は
            // VM 内の互換表現であり、正典の直接の効果ではない。
            vm.evaluate_package_requests.push(Some(target));
            vm.locals.insert(format!("{:08X}.incombat", target.0), 0.0);
            vm.locals
                .insert(format!("{:08X}.combattarget", target.0), 0.0);
            vm.locals.insert(format!("{:08X}.alert", target.0), 0.0);
            vm.locals.insert(format!("{:08X}.pursuing", target.0), 0.0);
            println!("[Script] ResetAI: Target {:?}", target);
            Ok(Some(0.0))
        }
        // SetIgnoreFriendlyHits [0/1]
        // 参照元: GECK: SetIgnoreFriendlyHits
        "setignorefriendlyhits" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], subject)?;
                // 正典 FUN_0052bb90 (idx 337): 初期値 -1 のセンチネルで、
                // 引数が -1 のときは何もしない。それ以外は (value != 0) を
                // 保存する。生値を保存する旧実装は誤り。
                if flag != -1.0 {
                    vm.locals.insert(
                        format!("{:08X}.ignorefriendlyhits", target.0),
                        if flag != 0.0 { 1.0 } else { 0.0 },
                    );
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetIgnoreFriendlyHits = 338
        // 参照元: references/openmw/components/esm4/script.hpp:234 (FUN_GetIgnoreFriendlyHits = 338)
        "getignorefriendlyhits" => {
            let key = format!("{:08X}.ignorefriendlyhits", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ai_combat_opcodes_extended() {
        let mut vm = ScriptVm::new();
        let actor1 = FormId(0x1001);
        let actor2 = FormId(0x1002);
        let pkg_id = FormId(0x3001);

        // Combat
        assert_eq!(
            execute("getincombat", &[], Some(actor1), &mut vm).unwrap(),
            Some(0.0)
        );
        execute(
            "startcombat",
            &[Expr::Number(actor2.0 as f32)],
            Some(actor1),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getincombat", &[], Some(actor1), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("getcombattarget", &[], Some(actor1), &mut vm).unwrap(),
            Some(actor2.0 as f32)
        );
        assert_eq!(
            execute(
                "iscombattarget",
                &[Expr::Number(actor2.0 as f32)],
                Some(actor1),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );

        execute("stopcombatatonce", &[], Some(actor1), &mut vm).unwrap();
        assert_eq!(
            execute("getincombat", &[], Some(actor1), &mut vm).unwrap(),
            Some(0.0)
        );

        // Alert
        execute("setalert", &[Expr::Number(1.0)], Some(actor1), &mut vm).unwrap();
        assert_eq!(
            execute("getalert", &[], Some(actor1), &mut vm).unwrap(),
            Some(1.0)
        );

        // Package
        execute(
            "addscriptpackage",
            &[Expr::Number(pkg_id.0 as f32)],
            Some(actor1),
            &mut vm,
        )
        .unwrap();
        execute("evaluatepackage", &[], Some(actor1), &mut vm).unwrap();
        assert_eq!(
            vm.locals
                .get(&format!("{:08X}.evp_requested", actor1.0))
                .copied(),
            Some(1.0)
        );

        // Pursuing
        execute(
            "startpursuing",
            &[Expr::Number(actor2.0 as f32)],
            Some(actor1),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            vm.locals
                .get(&format!("{:08X}.pursuing", actor1.0))
                .copied(),
            Some(actor2.0 as f32)
        );
        execute("stoppursuing", &[], Some(actor1), &mut vm).unwrap();
        assert_eq!(
            vm.locals
                .get(&format!("{:08X}.pursuing", actor1.0))
                .copied(),
            Some(0.0)
        );

        // Unconscious & Restrained
        execute(
            "setunconscious",
            &[Expr::Number(1.0)],
            Some(actor1),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getunconscious", &[], Some(actor1), &mut vm).unwrap(),
            Some(1.0)
        );
        execute("setrestrained", &[Expr::Number(1.0)], Some(actor1), &mut vm).unwrap();
        assert_eq!(
            execute("getrestrained", &[], Some(actor1), &mut vm).unwrap(),
            Some(1.0)
        );
    }
}
