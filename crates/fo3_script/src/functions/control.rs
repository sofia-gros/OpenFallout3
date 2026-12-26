//! # プレイヤー制御・カメラ・UI関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp:98
//! 参照元: GECK DisablePlayerControls, EnablePlayerControls, SetInCharGen

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

/// `DisablePlayerControls` / `EnablePlayerControls` の引数式を全て評価する。
/// 省略された尾部引数の既定値 (Disable: `[1,1,1,0,0,0,0]`、Enable: `[1; 7]`) は
/// `ScriptVm::apply_player_controls` 側で原典関数別に適用するため、渡された分だけを返す。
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
        // GetPlayerControlsDisabled (ScriptFunction テーブル idx 98,
        // 実行ハンドラ FUN_00527a30 → 本体 FUN_00510c60):
        // 正典は Disable/Enable と同じ 7 個の任意引数 (省略時は全て 1) から
        // カテゴリマスクを作り、無効化ビット (disabledControls) とマスクの
        // 積が非 0 なら 1.0 を返す = 「指定カテゴリのいずれかが無効なら 1」。
        // 引数→カテゴリの対応は FUN_00527950 のフラグ構築と同じ
        // (1:Movement, 2:Pipboy, 3:Fighting, 4:POV, 5:Looking, 6:Sneaking, 7:Menu)。
        // 旧実装は引数を無視し「全カテゴリ無効か」だけを見ていたため、
        // 例えば Looking だけを調べる呼出で他カテゴリの状態を返していた。
        "getplayercontrolsdisabled" => {
            let values = eval_control_args(vm, args)?;
            let categories = [
                vm.player_controls.movement,
                vm.player_controls.pipboy,
                vm.player_controls.fight,
                vm.player_controls.pov,
                vm.player_controls.looking,
                vm.player_controls.sneaking,
                vm.player_controls.menu,
            ];
            let mut any_disabled = false;
            for i in 0..7 {
                let selected = values.get(i).copied().unwrap_or(1.0) != 0.0;
                if selected && !categories[i] {
                    any_disabled = true;
                }
            }
            Ok(Some(if any_disabled { 1.0 } else { 0.0 }))
        }
        // SetInChargen (idx 231, 実行ハンドラ FUN_005255a0):
        // 引数は必須の Integer (ParamInfo 0xF51658, optional=0)。
        // 正典は引数値の真偽でプレイヤーの chargen 状態 (FUN_0076cc00) を設定する。
        // 引数なしは ExtractParameters 失敗で何も起きないため、
        // 旧実装の「引数なしなら true」は発明として削除した。
        "setinchargen" => {
            if !args.is_empty() {
                let flag = vm.eval_ast_expr(&args[0], None)? != 0.0;
                vm.in_chargen = flag;
            }
            Ok(Some(0.0))
        }
        // ResetPipboyManager (CG02 ステージ 10 で Pip-Boy 付与直後に呼ばれる)
        "resetpipboymanager" => {
            vm.locals.insert("pipboy.reset".to_string(), 1.0);
            Ok(Some(0.0))
        }
        // AddAchievement (実績解除通知、CG02 ステージ 10 等)
        "addachievement" => {
            if !args.is_empty() {
                let id = vm.eval_ast_expr(&args[0], None)? as i32;
                vm.locals.insert(format!("achievement.{id}"), 1.0);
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
        // ShowBarterMenu (idx 371, 実行ハンドラ FUN_0052a230):
        // 正典は任意引数 (Integer) を取り、subject がプレイヤー以外でアクター
        // (または Talking Activator の話者) なら FUN_00619b10(actor, value) で
        // その相手との取引メニューを開く。
        // 未同定・シーム: 現行は引数と subject を無視するメッセージ記録のみで、
        // VM 側に取引メニューを開く受け口が無い (範囲外・要別レーン)。
        "showbartermenu" => {
            vm.show_messages.push("[BarterMenu]".to_string());
            Ok(Some(0.0))
        }
        // ShowRepairMenu (idx 378, 実行ハンドラ FUN_0052ca00):
        // 正典は subject が条件を満たせば FUN_00619a40(subject) で修理メニューを開く。
        // 未同定・シーム: 現行はメッセージ記録のみ (VM に修理メニューの受け口が無い)。
        "showrepairmenu" => {
            vm.show_messages.push("[RepairMenu]".to_string());
            Ok(Some(0.0))
        }
        // OpenTeammateContainer (idx 456) / ShowBarberMenu (idx 497) /
        // ShowPlasticSurgeonMenu (idx 498):
        // テキスト経路センサスで無言消失が判明 (TEXTPATH-CENSUS-REPORT)。
        // 会話 INFO 開始スクリプトに実使用がある (Barber 11 件 /
        // PlasticSurgeon 2 件 / TeammateContainer 19 件)。
        // 未同定・シーム: ShowBarterMenu と同じくメッセージ記録のみで、
        // VM 側に各メニューを開く受け口が無い (範囲外・要別レーン)。
        "openteammatecontainer" => {
            vm.show_messages.push("[TeammateContainer]".to_string());
            Ok(Some(0.0))
        }
        "showbarbermenu" => {
            vm.show_messages.push("[BarberMenu]".to_string());
            Ok(Some(0.0))
        }
        "showplasticsurgeonmenu" => {
            vm.show_messages.push("[PlasticSurgeonMenu]".to_string());
            Ok(Some(0.0))
        }
        // ShowMap (idx 85): マーカー配置参照を表示状態にする (S-TP-1)。
        // 出荷データの実使用は INFO / QUST / SCPT の素の行
        // `ShowMap <マーカーEDID>` と TERM 項目の `showMap X 0`。
        // 末尾フラグは出荷データでは 0 しか現れないため、意味を発明せず
        // 受け取るだけにする (非 0 の意味は未正典化のシーム)。
        "showmap" => {
            if let Some(arg) = args.first() {
                let marker = match arg {
                    Expr::Number(n) => Some(FormId(*n as u32)),
                    Expr::Variable(name) => vm.resolve_form_id(name).ok(),
                    _ => None,
                };
                if let Some(marker) = marker {
                    vm.show_map_marker(marker);
                }
            }
            Ok(Some(0.0))
        }
        // ShowAllMapMarkers: 正典表に名前が無く、出荷データの唯一の
        // 実使用 `ShowAllMapMarkers 1 0 0` (MS13 スクリプト) が根拠。
        // 第 1 引数 1 で全マーカー表示。0 の意味は出荷データに現れない。
        "showallmapmarkers" => {
            let flag = match args.first() {
                Some(e) => vm.eval_ast_expr(e, None)?,
                None => 1.0,
            };
            if flag != 0.0 {
                vm.show_all_map_markers();
            }
            Ok(Some(0.0))
        }
        // ForceTerminalBack (idx 547): ターミナルセッションへ「戻る」
        // 要求を記録する (S-TP-2)。消費は fo3_engine のターミナル処理
        // (項目スクリプト実行直後の 1 点)。出荷データでは TERM 項目
        // スクリプト 90 件に実使用がある (例: Satcom 端末の座標復号)。
        "forceterminalback" => {
            vm.request_terminal_back();
            Ok(Some(0.0))
        }
        // ShowTutorialMenu: 正典表に名前が無く、出荷データの実使用
        // (QUST 0x00059C85 ステージ 212 の
        // `ShowTutorialMenu HelpHealingLimbsXBox`) が根拠。
        // 未同定・シーム: 同上、メッセージ記録のみ。
        "showtutorialmenu" => {
            vm.show_messages.push("[TutorialMenu]".to_string());
            Ok(Some(0.0))
        }
        // ShowWarning (idx 441, 実行ハンドラ FUN_0053d430):
        // 引数は必須の String (ParamInfo 0xF51550)。正典は文字列を受けて
        // 警告表示処理 FUN_0053a370 へ渡す。文字列リテラルも対象に含めた
        // (旧実装は Variable のみで、リテラル指定時に無言で消えていた)。
        "showwarning" => {
            if !args.is_empty() {
                match &args[0] {
                    Expr::Variable(s) | Expr::String(s) => {
                        vm.show_messages.push(format!("[Warning] {}", s));
                    }
                    _ => {}
                }
            }
            Ok(Some(0.0))
        }
        // IsPCSleeping (idx 175, 実行ハンドラ 0x00528d20 → 本体 FUN_00511d40):
        // 本体はプレイヤーオブジェクトの睡眠状態フィールドを見て 1.0/0.0 を返す。
        // 未同定・シーム: 現行のデータ源は VM locals の "player_sleeping" キーで、
        // エンジン側からこのキーを書く経路が無いため実質常時 0.0 (範囲外・要別レーン)。
        "ispcsleeping" => {
            let sleeping = vm.locals.get("player_sleeping").copied().unwrap_or(0.0) != 0.0;
            Ok(Some(if sleeping { 1.0 } else { 0.0 }))
        }
        // DisableVanityMode
        // 非正典・シーム: ScriptFunction テーブル (exe 0xF54B78, 568 件) に
        // DisableVanityMode は存在しない (未同定シーム、GECK Wiki 由来の移植側追加)。
        "disablevanitymode" => {
            vm.player_controls.cam_switch = false;
            println!("[Script] DisableVanityMode applied");
            Ok(Some(0.0))
        }
        // EnableVanityMode
        // 非正典・シーム: DisableVanityMode と同じく正典テーブルに存在しない。
        "enablevanitymode" => {
            vm.player_controls.cam_switch = true;
            println!("[Script] EnableVanityMode applied");
            Ok(Some(0.0))
        }
        // IsPC1stPerson (idx 392, 実行ハンドラ 0x0052cdd0 → 本体 FUN_00512ec0):
        // 本体はプレイヤーの一人称状態フィールドが偽なら 1.0 を返す。
        // 現行は VM locals "player_1st_person" をデータ源とするモデルで、
        // 下記 ForceFirstPerson 等の非正典分岐と対で自己完結している (シーム)。
        "ispc1stperson" => {
            let first_person = vm.locals.get("player_1st_person").copied().unwrap_or(1.0);
            Ok(Some(first_person))
        }
        // ForceFirstPerson
        // 非正典・シーム: ScriptFunction テーブルに ForceFirstPerson は存在しない
        // (未同定シーム、GECK Wiki 由来の移植側追加)。
        "forcefirstperson" => {
            vm.locals.insert("player_1st_person".into(), 1.0);
            println!("[Script] ForceFirstPerson applied");
            Ok(Some(0.0))
        }
        // ForceThirdPerson
        // 非正典・シーム: ForceFirstPerson と同じく正典テーブルに存在しない。
        "forcethirdperson" => {
            vm.locals.insert("player_1st_person".into(), 0.0);
            println!("[Script] ForceThirdPerson applied");
            Ok(Some(0.0))
        }
        // ToggleCamera
        // 非正典・シーム: ScriptFunction テーブルに ToggleCamera は存在しない。
        "togglecamera" => {
            let cur = vm.locals.get("player_1st_person").copied().unwrap_or(1.0);
            let next = if cur == 1.0 { 0.0 } else { 1.0 };
            vm.locals.insert("player_1st_person".into(), next);
            println!("[Script] ToggleCamera applied: 1stPerson = {}", next);
            Ok(Some(0.0))
        }
        // TFC / ToggleFreeCamera
        // 非正典・シーム (スクリプト関数として): ScriptFunction テーブルに TFC は
        // 存在しない。フリーカメラは正典ではコンソール側の機能であり、
        // スクリプトからは呼べない (未同定シーム)。
        "tfc" | "con_tfc" => {
            let cur = vm.locals.get("free_camera_enabled").copied().unwrap_or(0.0);
            let next = if cur == 1.0 { 0.0 } else { 1.0 };
            vm.locals.insert("free_camera_enabled".into(), next);
            println!("[Script] TFC applied: FreeCamera = {}", next);
            Ok(Some(0.0))
        }
        // GetVATSMode (idx 224, 実行ハンドラ 0x00529f50 → 本体 FUN_005122d0):
        // 本体は大域値 DAT_0108d0a0 (VATS モード) をそのまま返す。
        // 未同定・シーム: 現行のデータ源は VM locals "vats_mode" キーで、
        // エンジン側から書く経路が無いため実質常時 0.0 (範囲外・要別レーン)。
        "getvatsmode" => {
            let vats = vm.locals.get("vats_mode").copied().unwrap_or(0.0);
            Ok(Some(vats))
        }
        // GetPCMiscStat (idx 312, 実行ハンドラ FUN_0052b700 → 本体 FUN_005127a0):
        // 引数は Miscellaneous Stat (ParamInfo 0xF52348, 型 41) で、本体は統計
        // テーブル DAT_0106f2f8[index] のカウンタ値を返す。
        // 未同定・シーム: 現行は引数を数値として locals の "pcmiscstat_N" を引く
        // モデルで、実統計テーブルと接続していない (範囲外・要別レーン)。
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
            // 引数 (SPECIAL 合計目標) があればイベントへ含める。
            // 本番の発火は SSBMP (idx 494、SCDA 経路) で、こちらは
            // テキスト経路の同名コマンド用。形式は scda.rs の
            // idx 494 アームと揃える。
            let total = if !args.is_empty() {
                (vm.eval_ast_expr(&args[0], _subject)? as i32).max(0)
            } else {
                0
            };
            if total > 0 {
                vm.chargen_events.push(format!("ssbmp:{}", total));
            } else {
                vm.chargen_events.push("showspecialbookmenu".into());
            }
            vm.chargen_menu_active = true;
            println!("[Script] ShowSpecialBookMenu requested");
            Ok(Some(0.0))
        }
        // SetSPECIALPoints (idx 536): CharGenMenu の SPECIAL ページ。
        // 本番の発火は SCDA 経路 (Vault101ExitScript の GameMode)
        // で、こちらはテキスト経路用。イベント形式は scda.rs の
        // idx 536 アームと揃える。
        "setspecialpoints" => {
            let total = if !args.is_empty() {
                (vm.eval_ast_expr(&args[0], _subject)? as i32).max(0)
            } else {
                0
            };
            if total > 0 {
                vm.chargen_events.push(format!("setspecialpoints:{}", total));
            } else {
                vm.chargen_events.push("setspecialpoints".into());
            }
            vm.chargen_menu_active = true;
            println!("[Script] SetSPECIALPoints requested");
            Ok(Some(0.0))
        }
        // AddSpecialPoints (idx 537): CharGenMenu の SPECIAL
        // ページ (追加配分形)。イベント形式は scda.rs の
        // idx 537 アームと揃える。
        "addspecialpoints" => {
            let extra = if !args.is_empty() {
                (vm.eval_ast_expr(&args[0], _subject)? as i32).max(0)
            } else {
                0
            };
            if extra > 0 {
                vm.chargen_events.push(format!("addspecialpoints:{}", extra));
            } else {
                vm.chargen_events.push("addspecialpoints".into());
            }
            vm.chargen_menu_active = true;
            println!("[Script] AddSpecialPoints requested");
            Ok(Some(0.0))
        }
        // SetTagSkills (idx 538): CharGenMenu のタグページ。
        // イベント形式は scda.rs の idx 538 アームと揃える。
        "settagskills" => {
            let count = if !args.is_empty() {
                (vm.eval_ast_expr(&args[0], _subject)? as u32)
            } else {
                0
            };
            if count > 0 {
                vm.chargen_events.push(format!("settagskills:{}", count));
            } else {
                vm.chargen_events.push("settagskills".into());
            }
            vm.chargen_menu_active = true;
            println!("[Script] SetTagSkills requested");
            Ok(Some(0.0))
        }
        // SetPlayerTagSkill (idx 461, 引数 [U16, Op]):
        // テキスト経路センサスで無言消失が判明 (TEXTPATH-CENSUS-REPORT)。
        // 出荷データの実使用はクラス決定会話 (INFO 0x0008D514 開始
        // スクリプトが Medicine 0 / Science 1 / Speech 2 を組で設定)。
        // 第 1 引数はスキル名 (AV 名) または AV 番号、第 2 引数は
        // タグスロット番号。本体は ScriptVm::set_player_tag_skill
        // (execute_statement 経路と共有)。
        "setplayertagskill" => {
            if args.len() >= 2 {
                let av_index = match &args[0] {
                    Expr::Variable(name) => fo3_esm::actor_values::av_index_of(name),
                    Expr::Number(n) => Some(*n as u32),
                    _ => None,
                };
                let slot = vm.eval_ast_expr(&args[1], _subject)? as u32;
                if let Some(av) = av_index {
                    vm.set_player_tag_skill(av, slot);
                }
            }
            Ok(Some(0.0))
        }
        // WhichServiceMenu (idx 323, 実行ハンドラ 0x0052b8c0 → 本体 FUN_005129e0):
        // 本体は *result = DAT_00f6a358 (現在開いているサービスメニューの ID) を返す。
        // その大域変数の exe 内初期値は -1 (メニュー無し)。
        // 旧実装の常時 0.0 は正典と相違 (0 は有効なメニュー種別側の値域)。
        // 未同定・シーム: VM にはサービスメニューの開閉状態が無いため、
        // 到達可能な唯一の状態である「メニュー無し」= -1.0 を返す。
        "whichservicemenu" => Ok(Some(-1.0)),
        // IsPlayerGrabbedRef (idx 464, 実行ハンドラ FUN_0052ec30 → 本体 FUN_00513840):
        // 本体は引数の参照がプレイヤーの把持中参照 (プレイヤー +0x598) と
        // 一致すれば 1.0 を返す。引数必須のコマンドである。
        // 未同定・シーム: 現行は引数を無視して常時 0.0。VM に把持状態が無い
        // (範囲外・要別レーン)。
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
            Some(-1.0)
        );
        assert_eq!(
            execute("isplayergrabbedref", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
    }

    /// GetPlayerControlsDisabled の正典マスク意味論 (FUN_00527a30 → FUN_00510c60):
    /// 引数で選んだカテゴリのいずれかが無効なら 1、引数省略時は全カテゴリ対象。
    #[test]
    fn test_get_player_controls_disabled_mask() {
        let mut vm = ScriptVm::new();
        let n = Expr::Number;
        // Looking だけを無効化 (他は全て有効)
        vm.player_controls.looking = false;
        // 引数なし (全カテゴリ対象): 無効なものがあるので 1
        assert_eq!(
            execute("getplayercontrolsdisabled", &[], None, &mut vm).unwrap(),
            Some(1.0)
        );
        // Movement のみ対象 (第1引数だけ 1、他は 0): Movement は有効なので 0
        assert_eq!(
            execute(
                "getplayercontrolsdisabled",
                &[n(1.0), n(0.0), n(0.0), n(0.0), n(0.0), n(0.0), n(0.0)],
                None,
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        // Looking のみ対象 (第5引数だけ 1): 無効なので 1
        assert_eq!(
            execute(
                "getplayercontrolsdisabled",
                &[n(0.0), n(0.0), n(0.0), n(0.0), n(1.0), n(0.0), n(0.0)],
                None,
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );
        // SetInChargen は引数なしでは何も変えない (FUN_005255a0, 引数必須)
        let mut vm2 = ScriptVm::new();
        execute("setinchargen", &[], None, &mut vm2).unwrap();
        assert!(!vm2.in_chargen);
        // WhichServiceMenu はメニュー無しで -1 (FUN_005129e0)
        assert_eq!(
            execute("whichservicemenu", &[], None, &mut vm2).unwrap(),
            Some(-1.0)
        );
    }

    /// 引数順と省略時の扱いが `Fallout3.esm` 実スクリプトの
    /// 開発者コメントと一致することの回帰テスト。
    /// 引数順: Movement, Pipboy, Fighting, POV, Looking, Sneaking, Menu。
    #[test]
    fn test_player_controls_argument_mapping() {
        let mut vm = ScriptVm::new();
        let n = Expr::Number;

        // CG00 ステージ5 Result Script の実引数 `1 1 1 1 1` (FUN_00527950):
        // 第1〜第5カテゴリが無効化され、省略された第6 (Sneaking)・第7 (Menu) は既定 0 で維持される。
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
        assert!(vm.player_controls.sneaking);
        assert!(vm.player_controls.menu);
        assert!(!vm.player_controls_enabled);

        // 引数なし DisablePlayerControls (FUN_00527950 既定 [1,1,1,0,0,0,0]):
        // Movement/Pipboy/Fighting のみ無効化され、POV/Looking/Sneaking/Menu は有効のまま。
        execute("enableplayercontrols", &[], None, &mut vm).unwrap();
        execute("disableplayercontrols", &[], None, &mut vm).unwrap();
        assert!(!vm.player_controls.movement);
        assert!(!vm.player_controls.pipboy);
        assert!(!vm.player_controls.fight);
        assert!(vm.player_controls.pov);
        assert!(vm.player_controls.looking);
        assert!(vm.player_controls.sneaking);
        assert!(vm.player_controls.menu);

        // CG01 の実引数 `EnablePlayerControls 0 0 0 0 1 ; enable looking` (FUN_00527870):
        // 省略された第6・第7引数は既定 1 で有効化され、第1〜第4引数は 0 のため維持。
        execute(
            "disableplayercontrols",
            &[n(1.0), n(1.0), n(1.0), n(1.0), n(1.0), n(1.0), n(1.0)],
            None,
            &mut vm,
        )
        .unwrap();
        execute(
            "enableplayercontrols",
            &[n(0.0), n(0.0), n(0.0), n(0.0), n(1.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert!(vm.player_controls.looking);
        assert!(vm.player_controls.sneaking);
        assert!(vm.player_controls.menu);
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

        // CG03 Stage 40/50 の実引数 `DisablePlayerControls 0 0 1` (FUN_00527950):
        // 戦闘のみが無効化され、移動・Pip-Boy・POV・Looking・Sneaking・Menu は維持される。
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
        assert!(vm.player_controls.pov);
        assert!(vm.player_controls.looking);
        assert!(vm.player_controls.sneaking);
        assert!(vm.player_controls.menu);
    }
}
