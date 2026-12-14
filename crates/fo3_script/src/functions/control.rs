//! # プレイヤー制御・カメラ・UI関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp:98
//! 参照元: GECK DisablePlayerControls, EnablePlayerControls, SetInCharGen

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

/// `DisablePlayerControls` / `EnablePlayerControls` の引数式を全て評価する。
/// 省略された尾部引数の扱い (1 とみなす) は
/// `ScriptVm::apply_player_controls` 側で行うため、ここでは渡された分だけを返す。
fn eval_control_args(vm: &mut ScriptVm, args: &[Expr]) -> Result<Vec<f32>, ScriptError> {
    args.iter().map(|a| vm.eval_ast_expr(a, None)).collect()
}

pub fn execute(
    cmd: &str,
    args: &[Expr],
    _subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    match cmd {
        // DisablePlayerControls [Movement] [Pipboy] [Fighting] [POV] [Looking] [Sneaking] [Menu]
        // 引数順と省略時の扱いは `ScriptVm::apply_player_controls` 参照。
        // 全引数を評価して渡す (旧実装は第1引数しか解釈せず、CG00 の
        // `disableplayercontrols 1 1 1 1 1` でも視点・戦闘等が有効なまま残った)。
        "disableplayercontrols" => {
            let values = eval_control_args(vm, args)?;
            vm.apply_player_controls(&values, false);
            println!("[Script] DisablePlayerControls applied");
            Ok(Some(0.0))
        }
        // EnablePlayerControls [Movement] [Pipboy] [Fighting] [POV] [Looking] [Sneaking] [Menu]
        "enableplayercontrols" => {
            let values = eval_control_args(vm, args)?;
            vm.apply_player_controls(&values, true);
            println!("[Script] EnablePlayerControls applied");
            Ok(Some(0.0))
        }
        // FUN_GetPlayerControlsDisabled = 98
        "getplayercontrolsdisabled" => {
            let disabled = !vm.player_controls_enabled;
            Ok(Some(if disabled { 1.0 } else { 0.0 }))
        }
        // SetInCharGen [0/1]
        "setinchargen" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], None)? != 0.0;
                vm.in_chargen = flag;
            } else {
                vm.in_chargen = true;
            }
            Ok(Some(0.0))
        }
        // GetButtonPressed
        "getbuttonpressed" => {
            let btn = vm.last_button_pressed.take().unwrap_or(-1) as f32;
            Ok(Some(btn))
        }
        // ShowRaceMenu
        "showracemenu" => {
            vm.chargen_events.push("ShowRaceMenu".to_string());
            vm.chargen_menu_active = true;
            Ok(Some(0.0))
        }
        // ShowBarterMenu
        "showbartermenu" => {
            vm.show_messages.push("[BarterMenu]".to_string());
            Ok(Some(0.0))
        }
        // ShowRepairMenu
        "showrepairmenu" => {
            vm.show_messages.push("[RepairMenu]".to_string());
            Ok(Some(0.0))
        }
        // ShowWarning [Text]
        "showwarning" => {
            if !args.is_empty() {
                if let Expr::Variable(ref s) = args[0] {
                    vm.show_messages.push(format!("[Warning] {}", s));
                }
            }
            Ok(Some(0.0))
        }
        // FUN_IsPCSleeping = 175
        // 参照元: references/openmw/components/esm4/script.hpp:108
        // プレイヤーが睡眠中かどうか判定する (1.0 = 睡眠中, 0.0 = 起床中)
        "ispcsleeping" => {
            let sleeping = vm.locals.get("player_sleeping").copied().unwrap_or(0.0) != 0.0;
            Ok(Some(if sleeping { 1.0 } else { 0.0 }))
        }
        // DisableVanityMode
        // 参照元: GECK Wiki `DisableVanityMode`
        // 放置時の三人称自動カメラ回転（バニティモード）を無効化する
        "disablevanitymode" => {
            vm.player_controls.cam_switch = false;
            println!("[Script] DisableVanityMode applied");
            Ok(Some(0.0))
        }
        // EnableVanityMode
        // 参照元: GECK Wiki `EnableVanityMode`
        // バニティモードを再度有効化する
        "enablevanitymode" => {
            vm.player_controls.cam_switch = true;
            println!("[Script] EnableVanityMode applied");
            Ok(Some(0.0))
        }
        // FUN_IsPC1stPerson = 392
        // 参照元: references/openmw/components/esm4/script.hpp:248
        // プレイヤーが一人称視点かどうか判定する (1.0 = 一人称, 0.0 = 三人称)
        "ispc1stperson" => {
            let first_person = vm.locals.get("player_1st_person").copied().unwrap_or(1.0);
            Ok(Some(first_person))
        }
        // ForceFirstPerson
        // 参照元: GECK Wiki `ForceFirstPerson`
        // カメラを一人称視点に強制切り替えする
        "forcefirstperson" => {
            vm.locals.insert("player_1st_person".into(), 1.0);
            println!("[Script] ForceFirstPerson applied");
            Ok(Some(0.0))
        }
        // ForceThirdPerson
        // 参照元: GECK Wiki `ForceThirdPerson`
        // カメラを三人称視点に強制切り替えする
        "forcethirdperson" => {
            vm.locals.insert("player_1st_person".into(), 0.0);
            println!("[Script] ForceThirdPerson applied");
            Ok(Some(0.0))
        }
        // ToggleCamera
        // 参照元: GECK Wiki `ToggleCamera`
        // 一人称視点と三人称視点をトグル切り替えする
        "togglecamera" => {
            let cur = vm.locals.get("player_1st_person").copied().unwrap_or(1.0);
            let next = if cur == 1.0 { 0.0 } else { 1.0 };
            vm.locals.insert("player_1st_person".into(), next);
            println!("[Script] ToggleCamera applied: 1stPerson = {}", next);
            Ok(Some(0.0))
        }
        // TFC / ToggleFreeCamera
        // 参照元: GECK Wiki `TFC`
        // フリーカメラモードのトグル切り替え
        "tfc" | "con_tfc" => {
            let cur = vm.locals.get("free_camera_enabled").copied().unwrap_or(0.0);
            let next = if cur == 1.0 { 0.0 } else { 1.0 };
            vm.locals.insert("free_camera_enabled".into(), next);
            println!("[Script] TFC applied: FreeCamera = {}", next);
            Ok(Some(0.0))
        }
        // FUN_GetVATSMode = 224
        // 参照元: references/openmw/components/esm4/script.hpp:160
        // 現在のVATSモード状態を取得する (0 = なし, 1 = モード中など)
        "getvatsmode" => {
            let vats = vm.locals.get("vats_mode").copied().unwrap_or(0.0);
            Ok(Some(vats))
        }
        // FUN_GetPCMiscStat = 312
        // 参照元: references/openmw/components/esm4/script.hpp:179
        // プレイヤーの各種実績・統計値を取得する
        "getpcmiscstat" => {
            if !args.is_empty() {
                let stat_val = vm.eval_ast_expr(&args[0], _subject)?;
                let key = format!("pcmiscstat_{}", stat_val as u32);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // ShowNameMenu
        // 参照元: GECK Wiki `ShowNameMenu`
        // プレイヤーの名前入力メニューを表示する
        "shownamemenu" => {
            vm.chargen_events.push("shownamemenu".into());
            vm.chargen_menu_active = true;
            println!("[Script] ShowNameMenu requested");
            Ok(Some(0.0))
        }
        // ShowClassMenu
        // 参照元: GECK Wiki `ShowClassMenu`
        // クラス選択メニューを表示する
        "showclassmenu" => {
            vm.chargen_events.push("showclassmenu".into());
            vm.chargen_menu_active = true;
            println!("[Script] ShowClassMenu requested");
            Ok(Some(0.0))
        }
        // ShowSpecialBookMenu
        // 参照元: GECK Wiki `ShowSpecialBookMenu`
        // 赤ん坊の絵本（SPECIALステータス配分）メニューを表示する
        "showspecialbookmenu" => {
            vm.chargen_events.push("showspecialbookmenu".into());
            vm.chargen_menu_active = true;
            println!("[Script] ShowSpecialBookMenu requested");
            Ok(Some(0.0))
        }
        // FUN_WhichServiceMenu = 323
        // 参照元: references/openmw/components/esm4/script.hpp:184
        // 現在開かれているサービスメニューの種類を取得する (0 = なし)
        "whichservicemenu" => Ok(Some(0.0)),
        // FUN_IsPlayerGrabbedRef = 464
        // 参照元: references/openmw/components/esm4/script.hpp:276
        // オブジェクトが現在プレイヤーによって掴まれている (Zキー把持) か判定する
        "isplayergrabbedref" => Ok(Some(0.0)),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_control_opcodes() {
        let mut vm = ScriptVm::new();

        // disable / enable controls
        execute("disableplayercontrols", &[], None, &mut vm).unwrap();
        assert_eq!(
            execute("getplayercontrolsdisabled", &[], None, &mut vm).unwrap(),
            Some(1.0)
        );
        execute("enableplayercontrols", &[], None, &mut vm).unwrap();
        assert_eq!(
            execute("getplayercontrolsdisabled", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );

        // vanity mode
        execute("disablevanitymode", &[], None, &mut vm).unwrap();
        assert!(!vm.player_controls.cam_switch);
        execute("enablevanitymode", &[], None, &mut vm).unwrap();
        assert!(vm.player_controls.cam_switch);

        // 1st / 3rd person camera
        assert_eq!(
            execute("ispc1stperson", &[], None, &mut vm).unwrap(),
            Some(1.0)
        );
        execute("forcethirdperson", &[], None, &mut vm).unwrap();
        assert_eq!(
            execute("ispc1stperson", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
        execute("forcefirstperson", &[], None, &mut vm).unwrap();
        assert_eq!(
            execute("ispc1stperson", &[], None, &mut vm).unwrap(),
            Some(1.0)
        );
        execute("togglecamera", &[], None, &mut vm).unwrap();
        assert_eq!(
            execute("ispc1stperson", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );

        // free camera (tfc)
        execute("tfc", &[], None, &mut vm).unwrap();
        assert_eq!(vm.locals.get("free_camera_enabled"), Some(&1.0));

        // chargen menus
        execute("shownamemenu", &[], None, &mut vm).unwrap();
        assert!(vm.chargen_events.contains(&"shownamemenu".to_string()));
        execute("showclassmenu", &[], None, &mut vm).unwrap();
        assert!(vm.chargen_events.contains(&"showclassmenu".to_string()));
        execute("showspecialbookmenu", &[], None, &mut vm).unwrap();
        assert!(vm
            .chargen_events
            .contains(&"showspecialbookmenu".to_string()));

        // sleeping / vats / menus
        assert_eq!(
            execute("ispcsleeping", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("getvatsmode", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("whichservicemenu", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("isplayergrabbedref", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
    }

    /// 引数順と省略時の扱いが `Fallout3.esm` 実スクリプトの
    /// 開発者コメントと一致することの回帰テスト。
    /// 引数順: Movement, Pipboy, Fighting, POV, Looking, Sneaking, Menu。
    #[test]
    fn test_player_controls_argument_mapping() {
        let mut vm = ScriptVm::new();
        let n = Expr::Number;

        // CG00 ステージ5 Result Script の実引数 `1 1 1 1 1`:
        // 第1〜第5カテゴリに加え、省略された第6 (Sneaking)・第7 (Menu) も無効化される。
        execute(
            "disableplayercontrols",
            &[n(1.0), n(1.0), n(1.0), n(1.0), n(1.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert!(!vm.player_controls.movement);
        assert!(!vm.player_controls.pipboy);
        assert!(!vm.player_controls.fight);
        assert!(!vm.player_controls.pov);
        assert!(!vm.player_controls.looking);
        assert!(!vm.player_controls.sneaking);
        assert!(!vm.player_controls.menu);
        assert!(!vm.player_controls_enabled);

        // CG01 の実引数 `EnablePlayerControls 0 0 0 0 1 ; enable looking`:
        // 第5引数 (Looking) だけが有効化され、他は無効のまま。
        execute(
            "enableplayercontrols",
            &[n(0.0), n(0.0), n(0.0), n(0.0), n(1.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert!(vm.player_controls.looking);
        assert!(!vm.player_controls.movement);
        assert!(!vm.player_controls_enabled);

        // CG01 の実引数 `DisablePlayerControls 1 1 1 1 0 0 1 ; disable everything but looking`:
        // 視点としやがみ (0 指定) は維持され、メニューまで無効化される。
        execute("enableplayercontrols", &[], None, &mut vm).unwrap();
        execute(
            "disableplayercontrols",
            &[n(1.0), n(1.0), n(1.0), n(1.0), n(0.0), n(0.0), n(1.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert!(vm.player_controls.looking);
        assert!(vm.player_controls.sneaking);
        assert!(!vm.player_controls.movement);
        assert!(!vm.player_controls.pipboy);
        assert!(!vm.player_controls.fight);
        assert!(!vm.player_controls.pov);
        assert!(!vm.player_controls.menu);

        // MQ 系の実引数 `DisablePlayerControls 0 0 1` (戦闘のみを指定):
        // 移動と Pip-Boy は維持され、戦闘と省略カテゴリが無効化される。
        execute("enableplayercontrols", &[], None, &mut vm).unwrap();
        execute(
            "disableplayercontrols",
            &[n(0.0), n(0.0), n(1.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert!(vm.player_controls.movement);
        assert!(vm.player_controls.pipboy);
        assert!(!vm.player_controls.fight);
        assert!(!vm.player_controls.looking);
    }
}
