//! # オブジェクト・ワールド状態関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp
//!
//! 再調査メモ (2026-12-14): 正典の関数表 (script.hpp の FunctionIndices) では
//! 1 関数 = 1 実装が原則。本ファイルに重複していた以下のコマンドは、
//! 状態保持する正規実装が movement.rs / ai_combat.rs / item.rs にあり、
//! mod.rs のディスパッチ順 (state が先) のため本ファイルの定数スタブが
//! 正規実装を横取りしていた。重複アームは削除済み:
//! GetScale/SetScale, GetInCell, GetInWorldspace, GetInZone,
//! GetIsInSameCell, IsInInterior (以上 movement.rs),
//! GetUnconscious/SetUnconscious, GetRestrained/SetRestrained
//! (以上 ai_combat.rs), DamageObject (item.rs)。

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let get_form_id = |expr: &Expr| -> Result<FormId, ScriptError> {
        match expr {
            Expr::Number(n) => Ok(FormId(*n as u32)),
            Expr::Variable(v) => vm.resolve_form_id(v),
            _ => Err(ScriptError::InvalidArguments("Expected FormId".to_string())),
        }
    };

    match cmd {
        // Enable
        "enable" => {
            if let Some(t) = subject {
                vm.disabled_objects.remove(&t);
                vm.enabled_objects.insert(t);
            }
            Ok(Some(0.0))
        }
        // Disable
        "disable" => {
            if let Some(t) = subject {
                vm.enabled_objects.remove(&t);
                vm.disabled_objects.insert(t);
            }
            Ok(Some(0.0))
        }
        // FUN_GetDisabled = 35
        "getdisabled" => {
            if let Some(t) = subject {
                let disabled = vm.disabled_objects.contains(&t);
                return Ok(Some(if disabled { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // Unlock (idx 115, 実行ハンドラ FUN_00527fb0)
        "unlock" => {
            if let Some(t) = subject {
                vm.unlocked_objects.insert(t);
            }
            Ok(Some(0.0))
        }
        // Lock (idx 114, 実行ハンドラ FUN_00527e70 → 本体は vv139_520000 の
        // 転写 lock_reference): 引数 (レベル, 所有者として扱うか) を取り、
        // 錠がある参照ではレベル引数が 0 でない場合のみレベルを上書きし、
        // 施錠状態にする。錠が無い参照への作成経路 (ドア固有レベル /
        // エクストラ新規作成) はシーム S13-7。
        "lock" => {
            if let Some(t) = subject {
                vm.unlocked_objects.remove(&t);
                if !args.is_empty() {
                    let level = vm.eval_ast_expr(&args[0], subject)? as i32;
                    vm.apply_lock_level(t, level);
                }
            }
            Ok(Some(0.0))
        }
        // GetLocked (idx 5, 条件ハンドラ FUN_0050f380): 錠データ (原典の
        // ロックエクストラ) が無い参照は施錠されていない (0)。旧実装は
        // 解錠集合への非所属をそのまま施錠とみなし、錠の無い全参照に
        // 1 を返していた (Step 13 で正典経路へ置換)。
        "getlocked" => {
            if let Some(t) = subject {
                return Ok(Some(vm.locked_state(t)));
            }
            Ok(Some(0.0))
        }
        // GetLockLevel (idx 65, 条件ハンドラ FUN_0050f430): ロック
        // エクストラのレベルを返す。錠データはセルロード時にエンジンが
        // XLOC から VM へ登録する (ScriptVm::register_lock_data)。
        // 錠が無い参照は原典既定 0 (ドア固有レベル経路はシーム S13-7)。
        "getlocklevel" => {
            if let Some(t) = subject {
                return Ok(Some(vm.lock_level_of(t).map(|l| l as f32).unwrap_or(0.0)));
            }
            Ok(Some(0.0))
        }
        // FUN_GetOpenState = 157 (1=Open, 2=Opening, 3=Closed, 4=Closing)
        // 修正 (2026-12-14 再調査): 従来実装は「解錠済みなら Open」と開閉状態と
        // 解錠状態を混同していた。正典では別プロパティ (FUN_GetLocked = 5 と
        // FUN_GetOpenState = 157 は別関数)。開閉状態は専用キーで保持する。
        // なお遷移中状態 2=Opening / 4=Closing は未同定・シーム (即時遷移のみ)。
        "getopenstate" => {
            if let Some(t) = subject {
                let key = format!("{:08X}.openstate", t.0);
                let state = vm.locals.get(&key).copied().unwrap_or(3.0);
                return Ok(Some(state));
            }
            Ok(Some(3.0)) // Closed
        }
        // SetOpenState [0=Close, 1=Open]
        // 修正 (2026-12-14 再調査): 解錠集合ではなく開閉状態キーへ書く (上記参照)。
        "setopenstate" => {
            if !args.is_empty() {
                let state = vm.eval_ast_expr(&args[0], subject)? as u32;
                if let Some(t) = subject {
                    let key = format!("{:08X}.openstate", t.0);
                    vm.locals.insert(key, if state == 1 { 1.0 } else { 3.0 });
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetScale = 24 / SetScale は movement.rs が正規の実装を持つため
        // ここには置かない (重複アーム削除の経緯はファイル冒頭コメント参照)。
        // FUN_GetDestroyed = 203
        // 修正 (2026-12-14 再調査): 従来は Get/Set とも無条件スタブだった。
        // 正典には TESForm::SetDestroyed(bool) が存在する
        // (f3_decomp/src/fallout_shared/tesscriptfunctions_o2_variant.cpp の
        // TESForm 宣言)。破壊フラグは専用キーで保持し Get/Set を対にする。
        "getdestroyed" => {
            if let Some(t) = subject {
                let key = format!("{:08X}.destroyed", t.0);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // SetDestroyed [1 or 0]
        "setdestroyed" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], subject)?;
                if let Some(t) = subject {
                    let key = format!("{:08X}.destroyed", t.0);
                    vm.locals.insert(key, flag);
                }
            }
            Ok(Some(0.0))
        }
        // PlaySound [SoundEDID]
        "playsound" => {
            if !args.is_empty() {
                let s_id = if let Expr::Variable(ref name) = args[0] {
                    name.clone()
                } else {
                    format!("{:08X}", get_form_id(&args[0]).unwrap_or(fo3_esm::FormId(0)).0)
                };
                println!("[Script] PlaySound: {:?}", s_id);
                vm.sound_queue.push(s_id);
            }
            Ok(Some(0.0))
        }
        // ShowMessage [MessageEDID]
        "showmessage" => {
            if !args.is_empty() {
                if let Expr::Variable(ref name) = args[0] {
                    vm.show_messages.push(name.clone());
                } else if let Ok(fid) = get_form_id(&args[0]) {
                    vm.show_messages.push(format!("{:08X}", fid.0));
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetMenuMode = 36
        // 未同定・シーム: VM にメニューモード状態が無く、定数 0 は仮値。
        "getmenumode" => {
            let in_menu = vm.pause_open
                || vm.pipboy_open
                || vm.chargen_menu_active
                || !vm.show_messages.is_empty();
            Ok(Some(if in_menu { 1.0 } else { 0.0 }))
        }
        // Activate [ActionRef] [DoDefault]
        // 参照元: GECK Wiki `Activate`, references/openmw/components/esm4/script.hpp
        // F-23: SCDA 経路 (fn 13) と共通の有効化要求キューへ
        // 積み、エンジンが毎フレーム消化する (対象の OnActivate
        // 実行と既定動作はエンジン側)。従来は無言の no-op で、
        // 結果スクリプトからの連動有効化が消えていた。
        "activate" => {
            if let Some(t) = subject {
                let action = if args.is_empty() {
                    None
                } else {
                    get_form_id(&args[0]).ok()
                };
                vm.activation_requests.push((t, action));
            }
            Ok(Some(1.0))
        }
        // FUN_IsActionRef / IsActionRef [ActorRef]
        // 参照元: GECK Wiki `IsActionRef`
        // 相違 (2026-12-14 再調査で記録): 正典は「このオブジェクトを
        // アクティベートした参照」と引数を比較するが、VM にはアクション
        // 参照の文脈が無い。従来実装は「引数がプレイヤー (0x14) なら無条件に
        // 1」という発明ロジックであり誤判定する。文脈の保持は vm.rs 側の
        // 根本原因 (範囲外・要別レーン) のため、ここでは値を発明し直さず
        // 未同定・シームとして明示する。
        "isactionref" => {
            if !args.is_empty() {
                let expected = get_form_id(&args[0]).unwrap_or(FormId(0x14));
                // デフォルトではプレイヤー (0x14) によるアクションを想定
                let is_player = expected == FormId(0x14);
                return Ok(Some(if is_player { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // FUN_GetDestructionStage = 471
        // 参照元: references/openmw/components/esm4/script.hpp:280
        // 未同定・シーム: 破壊段階の保持が VM に無く、定数 0 は仮値。
        // 正典には Script::OnDestructionStageChangeFunction の存在のみ確認
        // (f3_decomp/src/fallout_shared/tesscriptfunctions_o2_variant.cpp)。
        "getdestructablestate" | "getdestructionstage" => Ok(Some(0.0)),
        // SetDestructionStage [Stage]
        // 参照元: GECK Wiki `SetDestructionStage`
        // 未同定・シーム: 引数を評価するだけで何も保持しない (上記参照)。
        "setdestructablestate" | "setdestructionstage" => {
            if !args.is_empty() {
                let _ = vm.eval_ast_expr(&args[0], subject)?;
            }
            Ok(Some(0.0))
        }
        // DamageObject は item.rs が正規の実装を持つためここには置かない
        // (重複アーム削除の経緯はファイル冒頭コメント参照)。
        // ResetHealth
        // 参照元: GECK Wiki `ResetHealth`
        // 未同定・シーム: ヘルス保持はアクター側 (範囲外) で、本ハンドラは無操作。
        "resethealth" => Ok(Some(0.0)),
        // FUN_IsOwner = 278
        // 参照元: references/openmw/components/esm4/script.hpp:166
        // 未同定・シーム: 所有権データ (参照/セルの owner) が VM に無く、
        // 定数 0.0 は仮値。正典本体は未同定のため値を発明しない。
        "isowner" => {
            let expected = if !args.is_empty() {
                get_form_id(&args[0]).ok()
            } else {
                Some(FormId(0x0000_0007))
            };
            let is_own = subject
                .and_then(|s| vm.ownership.get(&s))
                .map(|o| Some(*o) == expected)
                .unwrap_or(false);
            Ok(Some(if is_own { 1.0 } else { 0.0 }))
        }
        "iscellowner" => {
            let expected = if !args.is_empty() {
                get_form_id(&args[0]).ok()
            } else {
                Some(FormId(0x0000_0007))
            };
            let is_own = subject
                .and_then(|s| vm.cell_ownership.get(&s))
                .map(|o| Some(*o) == expected)
                .unwrap_or(false);
            Ok(Some(if is_own { 1.0 } else { 0.0 }))
        }
        // FUN_IsInInterior = 300 / FUN_GetInWorldspace = 310 /
        // FUN_GetInCell = 67 / FUN_GetIsInSameCell = 32 / FUN_GetInZone = 446 は
        // movement.rs が正規の実装を持つためここには置かない
        // (重複アーム削除の経緯はファイル冒頭コメント参照)。
        // FUN_GetDefaultOpen = 215
        // 参照元: references/openmw/components/esm4/script.hpp:161
        // 修正 (2026-12-14 再調査): 従来は Get が定数 0、Set が無操作だった。
        // Set/Get の対として専用キーで保持する (SetDestroyed と同じ方針)。
        "getdefaultopen" => {
            if let Some(t) = subject {
                let key = format!("{:08X}.defaultopen", t.0);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // SetDefaultOpen [0/1]
        // 参照元: GECK Wiki `SetDefaultOpen`
        "setdefaultopen" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], subject)?;
                if let Some(t) = subject {
                    let key = format!("{:08X}.defaultopen", t.0);
                    vm.locals.insert(key, flag);
                }
            }
            Ok(Some(0.0))
        }
        // 天候系 6 件は未同定・シーム (2026-12-14 再調査): VM に天候システムが
        // 無く、正典本体 (Script::GetIsRaining 等の宣言は f3_decomp の
        // tesscriptfunctions_o2_variant.cpp に存在) の計算は未同定。
        // 特に IsPleasant / GetCurrentWeatherPercent / GetIsCurrentWeather の
        // 定数 1.0 は「常に対象天候」という発明値であり、そのまま信用しないこと。
        // FUN_IsRaining = 62
        // 参照元: references/openmw/components/esm4/script.hpp:104
        "israining" => Ok(Some(0.0)),
        // FUN_IsSnowing = 75
        // 参照元: references/openmw/components/esm4/script.hpp:117
        "issnowing" => Ok(Some(0.0)),
        // FUN_IsCloudy = 267
        // 参照元: references/openmw/components/esm4/script.hpp:164
        "iscloudy" => Ok(Some(0.0)),
        // FUN_IsPleasant = 266
        // 参照元: references/openmw/components/esm4/script.hpp:163
        "ispleasant" => Ok(Some(1.0)),
        // FUN_GetCurrentWeatherPercent = 148
        // 参照元: references/openmw/components/esm4/script.hpp:148
        "getcurrentweatherpercent" => Ok(Some(1.0)),
        // FUN_GetIsCurrentWeather = 149
        // 参照元: references/openmw/components/esm4/script.hpp:149
        "getiscurrentweather" => {
            if !args.is_empty() {
                let _ = get_form_id(&args[0]);
            }
            Ok(Some(1.0))
        }
        // FUN_GetIsObjectType = 433
        // 参照元: references/openmw/components/esm4/script.hpp:265
        // 未同定・シーム: 引数の種別を問わず定数 1.0 を返す発明値。
        // 対象のフォーム種別判定は ESM 側データが必要 (範囲外)。
        "getisobjecttype" => {
            if !args.is_empty() {
                let _ = vm.eval_ast_expr(&args[0], subject)?;
            }
            Ok(Some(1.0))
        }
        // FUN_GetIsReference = 136
        // 参照元: references/openmw/components/esm4/script.hpp:136
        // オブジェクトの参照IDが指定されたRefと一致するか判定する
        "getisreference" => {
            if !args.is_empty() {
                let target_ref = get_form_id(&args[0])?;
                if let Some(s) = subject {
                    return Ok(Some(if s == target_ref { 1.0 } else { 0.0 }));
                }
            }
            Ok(Some(0.0))
        }
        // FUN_HasLoaded3D = 558
        // 参照元: references/openmw/components/esm4/script.hpp:298
        // 未同定・シーム: 定数 1.0 は仮値 (未ロードのセル内参照では本来 0)。
        // magic.rs にも同一スタブが重複登録されている (そちらは担当外)。
        "hasloaded3d" => Ok(Some(1.0)),
        // FUN_GetIsLockBroken = 522
        // 参照元: references/openmw/components/esm4/script.hpp:292
        // 未同定・シーム: ロック破壊状態の保持が VM に無く、定数 0.0 は仮値。
        "getislockbroken" => Ok(Some(0.0)),
        // FUN_GetUnconscious = 242 / SetUnconscious / FUN_GetRestrained = 244 /
        // SetRestrained は ai_combat.rs が正規の実装を持つためここには置かない
        // (重複アーム削除の経緯はファイル冒頭コメント参照)。
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_opcodes() {
        let mut vm = ScriptVm::new();
        let player = FormId(0x14);
        let obj = FormId(0x1000);

        // enable / disable / getdisabled
        assert_eq!(
            execute("getdisabled", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );
        execute("disable", &[], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getdisabled", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        execute("enable", &[], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getdisabled", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );

        // lock / unlock / getlocked / getlocklevel (Step 13: 錠データ登録制)
        // 錠データの無い参照は原典 FUN_0050f380 でも施錠されていない (0)。
        assert_eq!(
            execute("getlocked", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("getlocklevel", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );
        // セルロード時の XLOC 登録を模す (レベル 50 の錠)。
        vm.register_lock_data(obj, 50, None, 0);
        assert_eq!(
            execute("getlocked", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("getlocklevel", &[], Some(obj), &mut vm).unwrap(),
            Some(50.0)
        );
        execute("unlock", &[], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getlocked", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );
        // Lock (レベル引数 75) で再施錠しレベルも上書きされる。
        execute("lock", &[Expr::Number(75.0)], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getlocked", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("getlocklevel", &[], Some(obj), &mut vm).unwrap(),
            Some(75.0)
        );
        // Lock (レベル引数 0) ではレベルは据え置き。
        execute("unlock", &[], Some(obj), &mut vm).unwrap();
        execute("lock", &[Expr::Number(0.0)], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getlocklevel", &[], Some(obj), &mut vm).unwrap(),
            Some(75.0)
        );
        execute("unlock", &[], Some(obj), &mut vm).unwrap();

        // activate / isactionref
        assert_eq!(
            execute("activate", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute(
                "isactionref",
                &[Expr::Number(player.0 as f32)],
                Some(obj),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute(
                "isactionref",
                &[Expr::Number(0x9999 as f32)],
                Some(obj),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // destruction / health
        assert_eq!(
            execute("getdestructablestate", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("resethealth", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );

        // destroyed / defaultopen / openstate の Set/Get 往復 (2026-12-14 修正)
        assert_eq!(
            execute("getdestroyed", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );
        execute("setdestroyed", &[Expr::Number(1.0)], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getdestroyed", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        execute("setdefaultopen", &[Expr::Number(1.0)], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getdefaultopen", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        // 開閉状態は解錠状態と独立 (GetOpenState 既定は Closed = 3)
        assert_eq!(
            execute("getopenstate", &[], Some(obj), &mut vm).unwrap(),
            Some(3.0)
        );
        execute("setopenstate", &[Expr::Number(1.0)], Some(obj), &mut vm).unwrap();
        assert_eq!(
            execute("getopenstate", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        // 開いた状態でも解錠とは独立: ここでは unlock 済みのため getlocked は 0
        assert_eq!(
            execute("getlocked", &[], Some(obj), &mut vm).unwrap(),
            Some(0.0)
        );

        // world / cell / weather
        // (isininterior / getisinsamecell は movement.rs の正規実装で検証する)
        assert_eq!(
            execute("ispleasant", &[], None, &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(execute("israining", &[], None, &mut vm).unwrap(), Some(0.0));

        // references / load
        assert_eq!(
            execute(
                "getisreference",
                &[Expr::Number(obj.0 as f32)],
                Some(obj),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute(
                "getisreference",
                &[Expr::Number(player.0 as f32)],
                Some(obj),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("hasloaded3d", &[], Some(obj), &mut vm).unwrap(),
            Some(1.0)
        );
        // getunconscious は ai_combat.rs の正規実装で検証する
    }
}
