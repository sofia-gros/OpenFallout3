//! # スクリプト被覆拡大: 要求キュー系コマンド (S-TP バーンダウン)
//!
//! 音声・ラジオ・セーブ・睡眠など、エンジン側サブシステムへの
//! 「要求」として表れるテキスト経路コマンド群。原典の各ハンドラは
//! 対応する管理オブジェクトへ即時に作用するが、本ポートでは
//! ScriptVm が要求を保持し、各サブシステムがポーリングして消費する
//! 既存の作法 (ForceTerminalBack の terminal_back_requests と同じ)
//! に統一する。各コマンドのセマンティクスは Fallout3.exe の
//! ScriptFunction 表 (VA 0xF54B78) の本体と f3_decomp の転記に
//! 基づく (個別の引用は各アームに記載)。

use crate::functions::coverage::{form_arg, num_arg, PLAYER_REF};
use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm, WeaponUseRequest};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let target = subject.unwrap_or(PLAYER_REF);
    match cmd {
        // PlaySound3D (idx 178、本体 FUN_00523640)
        // 引数 SOUN を subject の位置で 3D 再生する。非位置の
        // sound_queue とは意味が異なるため位置用キューへ積む
        // (S-TP-12)。
        "playsound3d" => {
            let sound = form_arg(vm, args, 0, subject);
            if sound != FormId(0) {
                vm.sound3d_queue.push((sound, target));
            }
            Ok(Some(0.0))
        }
        // SetBroadcastState (idx 469、本体 FUN_0052e080)
        // subject (ラジオ参照) の放送状態を (引数 > 0) で設定する。
        // RadioManager への反映はエンジン側の管轄 (S-TP-11)。
        "setbroadcaststate" => {
            let value = num_arg(vm, args, 0, subject, 0.0);
            vm.broadcast_states.insert(target, value > 0.0);
            Ok(Some(0.0))
        }
        // PipBoyRadioOff (idx 548、本体 FUN_00530350)
        // ラジオ管理へ Pip-Boy ラジオの停止を要求する。
        "pipboyradiooff" => {
            vm.request_pipboy_radio_off();
            Ok(Some(0.0))
        }
        // ForceRadioStationUpdate (idx 556、本体 FUN_0052e0e0)
        // ラジオ局情報の強制更新を要求する。
        "forceradiostationupdate" => {
            vm.request_radio_station_update();
            Ok(Some(0.0))
        }
        // Autosave (idx 350、本体 FUN_00524230)
        // セーブ管理へオートセーブを要求する (S-TP-14 の VM 側。
        // 実保存はセーブ系が要求回数をポーリングして行う)。
        "autosave" => {
            vm.request_autosave();
            Ok(Some(0.0))
        }
        // ForceSave (idx 535、本体 FUN_00524250)
        // 保存可能条件を満たす場合の強制セーブ要求。条件判定と
        // 実保存はセーブ系の管轄で、VM は要求を数えるだけである。
        "forcesave" => {
            vm.request_force_save();
            Ok(Some(0.0))
        }
        // SetPCSleepHours (idx 189、本体 FUN_00529380)
        // プレイヤー文脈へ睡眠時間を格納し pending 状態にする。
        // 睡眠/待機系が pc_sleep_hours を消費する。
        "setpcsleephours" => {
            let hours = num_arg(vm, args, 0, subject, 0.0);
            vm.pc_sleep_hours = Some(hours as i32);
            Ok(Some(0.0))
        }
        // EnableFastTravel (idx 273、本体 FUN_0052b030)
        // プレイヤーのファストトラベル可否を (引数 != 0) で設定。
        "enablefasttravel" => {
            let value = num_arg(vm, args, 0, subject, 0.0);
            vm.fast_travel_enabled = value != 0.0;
            Ok(Some(0.0))
        }
        // SetPCCanUsePowerArmor (idx 553、本体 FUN_00530440)
        // プレイヤー文脈の enabled バイトへ (引数 != 0) を書く。
        "setpccanusepowerarmor" => {
            let value = num_arg(vm, args, 0, subject, 0.0);
            vm.pc_can_use_power_armor = value != 0.0;
            Ok(Some(0.0))
        }
        // AddTagSkills (idx 539、本体 FUN_0052d3e0)
        // SetTagSkills (idx 538) と同じキャラメイク画面ワーカー
        // FUN_0061a0a0 を種別 1 で呼び、タグスキル選択ページを
        // 開く要求。保持形は SetTagSkills の既存配線 (control.rs /
        // scda.rs idx 538 の chargen_events 形式) に揃える。
        // 必須の整数引数が無い呼び出しは原典でも抽出失敗で何も
        // 起きない (出荷データの CG04 ステージ 40 の引数なし
        // AddTagSkills が該当する)。
        "addtagskills" => {
            if !args.is_empty() {
                let count = num_arg(vm, args, 0, subject, 0.0) as u32;
                if count > 0 {
                    vm.chargen_events.push(format!("addtagskills:{}", count));
                } else {
                    vm.chargen_events.push("addtagskills".into());
                }
                vm.chargen_menu_active = true;
                println!("[Script] AddTagSkills requested");
            }
            Ok(Some(0.0))
        }
        // KillQuestUpdates (idx 561、本体 FUN_005305e0)
        // 大域構造 +0x218 のクエスト更新停止フラグを立てる。
        "killquestupdates" => {
            vm.quest_updates_killed = true;
            Ok(Some(0.0))
        }
        // AutoDisplayObjectives (idx 549、本体 FUN_0052a350)
        // 目標の自動表示フラグを (引数 > 0) で設定する。
        "autodisplayobjectives" => {
            let value = num_arg(vm, args, 0, subject, 0.0);
            vm.auto_display_objectives = value > 0.0;
            Ok(Some(0.0))
        }
        // SetLocationSpecificLoadScreensOnly (idx 512、
        // 本体 FUN_005238c0) 大域フラグを (引数 != 0) で設定する。
        "setlocationspecificloadscreensonly" => {
            let value = num_arg(vm, args, 0, subject, 0.0);
            vm.location_specific_load_screens_only = value != 0.0;
            Ok(Some(0.0))
        }
        // SetNoActivationSound (idx 508、本体 FUN_00538320)
        // 引数サウンドを音響管理へ登録し、大域の起動音へ設定する。
        "setnoactivationsound" => {
            let sound = form_arg(vm, args, 0, subject);
            vm.no_activation_sound = if sound == FormId(0) {
                None
            } else {
                Some(sound)
            };
            Ok(Some(0.0))
        }
        // ClearNoActivationSound (idx 509、本体 FUN_0052fa30)
        // 大域の起動音を 0 へ戻す。
        "clearnoactivationsound" => {
            vm.no_activation_sound = None;
            Ok(Some(0.0))
        }
        // CastImmediateOnSelf (idx 473、本体 FUN_005233d0)
        // 引数のマジックアイテムを subject 自身へ即時適用する要求。
        // 原典はアイテム種別 4 の除外と所属セルロード済みの条件を
        // 持ち、効果適用は魔法系の管轄であるため、VM は要求を
        // 記録するに留める。
        "castimmediateonself" => {
            let item = form_arg(vm, args, 0, subject);
            if item != FormId(0) {
                vm.cast_requests.push((target, item));
            }
            Ok(Some(0.0))
        }
        // FireWeapon (idx 482、本体 FUN_0052f2b0)
        // subject が引数の武器 (WEAP) を発射する要求。原典は
        // 非 WEAP の引数をエラーとして弾く (種別判定はエンジン側
        // データの管轄で、VM は要求を記録する)。
        "fireweapon" => {
            let weapon = form_arg(vm, args, 0, subject);
            if weapon != FormId(0) {
                vm.weapon_fire_requests.push((target, weapon));
            }
            Ok(Some(0.0))
        }
        // UseWeapon (idx 412、本体 FUN_0052d950)
        // 引数: Weapon, Location, Target, NumAttacks,
        // CrouchToReload (省略時 1), HoldFire (省略時 1),
        // AlwaysHit (省略時 0), DoNoDamage (省略時 0),
        // TargetLocation。原典本体の引数渡し順 (TargetLocation が
        // 5 番目に渡る) を含め、抽出形のまま要求へ保持する。
        "useweapon" => {
            let weapon = form_arg(vm, args, 0, subject);
            if weapon != FormId(0) {
                let request = WeaponUseRequest {
                    subject: target,
                    weapon,
                    location: form_arg(vm, args, 1, subject),
                    target: form_arg(vm, args, 2, subject),
                    num_attacks: num_arg(vm, args, 3, subject, 0.0) as i32,
                    crouch_to_reload: num_arg(vm, args, 4, subject, 1.0) != 0.0,
                    hold_fire: num_arg(vm, args, 5, subject, 1.0) != 0.0,
                    always_hit: num_arg(vm, args, 6, subject, 0.0) != 0.0,
                    do_no_damage: num_arg(vm, args, 7, subject, 0.0) != 0.0,
                    target_location: form_arg(vm, args, 8, subject),
                };
                vm.weapon_use_requests.push(request);
            }
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}
