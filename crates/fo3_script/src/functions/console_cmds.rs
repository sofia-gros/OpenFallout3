//! # コンソールコマンド表 (blk52 (b)) の名前ディスパッチ配線
//!
//! Fallout3.exe のコンソールコマンド表 (VA 0xF525D0) のうち、
//! STEP12-BLK52-REPORT が意味を同定しながら配線を見送っていた
//! 11 件を、名前ディスパッチへ接続する。本ポートにはコンソール
//! 自体が存在しないため、これらは通常のスクリプト/デバッグ経路
//! から名前で到達できる形で配線し、状態の実体は ScriptVm の
//! コンソールフラグ保持 (`console_flags` と専用ゲート写し) に置く。
//! 描画系の消費はエンジンの管轄である。
//!
//! 同じ表のスクリプト系コマンド (GetPCExpelled 等) は
//! coverage.rs 側に、ShowBarberMenu / ShowPlasticSurgeonMenu は
//! 既に control.rs に記録スタブとして配線済みである (同じ
//! FUN_00619df0 ワーカーの引数違い)。
//! 残る 2 形状 (query_flag 系) はイベントフラグ表という実体が
//! 本ポートに存在せず、キー/ビットの書き込み側も同定できないため
//! 配線しない (SCRIPT-COVERAGE-REPORT 参照)。

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let _ = args;
    match cmd {
        // ToggleTrees (コンソール表、本体 FUN_005244a0)
        // 大域フラグ DAT_0116fa68 を反転し、状態を印字する。
        "toggletrees" => {
            let now = vm.toggle_console_flag("trees");
            println!(
                "[Console] All trees are now {}.",
                if now { "on" } else { "off" }
            );
            Ok(Some(0.0))
        }
        // ToggleEOFImageSpace (本体 FUN_00520a00)
        // 大域バイト DAT_0116f209 の反転。
        "toggleeofimagespace" => {
            vm.toggle_console_flag("eof_imagespace");
            Ok(Some(0.0))
        }
        // ToggleGrassUpdate (本体 FUN_00522340)
        // 大域バイト DAT_01090069 の反転。
        "togglegrassupdate" => {
            vm.toggle_console_flag("grass_update");
            Ok(Some(0.0))
        }
        // ToggleShadowVolumes (本体 FUN_00522360)
        // 大域バイト DAT_0116ef88 を (値 != 1) で書き換える。
        // bool 保持では反転と等価。
        "toggleshadowvolumes" => {
            vm.toggle_console_flag("shadow_volumes");
            Ok(Some(0.0))
        }
        // ToggleRefractionDebug (本体 FUN_00520310)
        // マスター有効 (DAT_0116ef70) かつデバッグレベル
        // (DAT_0116efb0) が 2 以上のときだけフラグ DAT_0116ef6c
        // を反転する。ゲートの写しはエンジン描画側が供給する。
        "togglerefractiondebug" => {
            if vm.refraction_debug_master && vm.refraction_debug_level >= 2 {
                vm.toggle_console_flag("refraction_debug");
            }
            Ok(Some(0.0))
        }
        // ToggleWaterRadius (本体 FUN_0052bae0)
        // 前提フラグ DAT_00f4cf80 が立っているときだけ表示フラグ
        // DAT_0106fd54 を立てる (反転ではない)。
        "togglewaterradius" => {
            if vm.water_radius_master {
                vm.set_console_flag("water_radius", true);
            }
            Ok(Some(0.0))
        }
        // ClearAdaptedLight (本体 FUN_0052c2b0)
        // 適応光フラグ DAT_0116f20e が立っているときだけ
        // クリア処理 FUN_00b2f5e0 を呼ぶ。VM は要求を数える。
        "clearadaptedlight" => {
            if vm.adapted_light_active {
                vm.clear_adapted_light_requests += 1;
            }
            Ok(Some(0.0))
        }
        // ResetAllTerminals (本体 FUN_0052e530)
        // プレイヤー管理オブジェクトの全端末リセットを要求する。
        "resetallterminals" => {
            vm.reset_all_terminals_requests += 1;
            Ok(Some(0.0))
        }
        // DumpNiUpdates (本体 FUN_0052fd00)
        // フラグ DAT_010904e5 を立ててダンプ処理を呼ぶ。
        "dumpniupdates" => {
            vm.set_console_flag("dump_ni_updates", true);
            vm.dump_ni_updates_requests += 1;
            Ok(Some(0.0))
        }
        // DeleteReference (本体 FUN_0052c000)
        // コンソール対象参照の削除。対象が無い場合は原典どおり
        // 「No reference to flush」を記録するだけである。
        "deletereference" => {
            if let Some(target) = subject {
                vm.delete_reference_requests.push(target);
            } else {
                println!("[Console] No reference to flush");
            }
            Ok(Some(0.0))
        }
        // ToggleGrabIK (本体 FUN_00520030)
        // 対象が無い場合は大域 DAT_010f2c94 を反転する。対象が
        // ある場合はそのサブオブジェクトのバイトを
        // `unk21c && (unk21d ^ 1)` で書き換える (前段のマスター
        // バイトは VM に無いため反転結果の保持だけを行う)。
        "togglegrabik" => {
            match subject {
                Some(target) => {
                    let next = !vm.grab_ik_toggled.get(&target).copied().unwrap_or(false);
                    vm.grab_ik_toggled.insert(target, next);
                }
                None => {
                    vm.toggle_console_flag("grab_ik");
                }
            }
            Ok(Some(0.0))
        }
        // TestRaceSexTerminal (本体 FUN_0052e850)
        // メニュー表示ワーカー FUN_00619df0 を引数 0 で呼ぶ
        // (ShowBarberMenu = 2 / ShowPlasticSurgeonMenu = 3 と
        // 同じワーカー)。control.rs の同系コマンドと同じ
        // 記録形で保持する。
        "testracesexterminal" => {
            vm.show_messages.push("[RaceSexMenu]".to_string());
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}
