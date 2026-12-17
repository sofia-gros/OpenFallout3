//! # スクリプト被覆拡大: ワールド状態系コマンド (S-TP バーンダウン)
//!
//! 配置生成・所有権・表示名・セル/ゾーン状態など、ワールドの状態を
//! 読み書きするテキスト経路コマンド群。各コマンドのセマンティクスは
//! Fallout3.exe の ScriptFunction 表 (VA 0xF54B78) の本体アドレスと
//! f3_decomp の本体転記に基づく (個別の引用は各アームに記載)。
//! 引数処理の作法は coverage.rs と同じ (Err を返さず、抽出失敗は
//! 原典どおり no-op / 既定値)。

use crate::functions::coverage::{form_arg, num_arg, str_arg, PLAYER_REF};
use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let target = subject.unwrap_or(PLAYER_REF);
    match cmd {
        // PlaceAtMe (idx 37、本体 FUN_0053ca20)
        // subject の位置へ引数ベースフォームの参照を生成し、生成した
        // 参照の FormID を返す。任意引数: Count (既定 1)、
        // Distance (既定 0)、Direction (既定 0)。VM は新規 ID を
        // 割り当ててスポーン要求を記録し、その ID を返す
        // (実体化はエンジン側。S-TP-5)。
        "placeatme" => {
            let base = form_arg(vm, args, 0, subject);
            if base == FormId(0) {
                return Ok(Some(0.0));
            }
            let count = num_arg(vm, args, 1, subject, 1.0);
            let distance = num_arg(vm, args, 2, subject, 0.0);
            let direction = num_arg(vm, args, 3, subject, 0.0);
            let new_ref = vm.place_at_me(
                target,
                base,
                if count < 1.0 { 1 } else { count as u32 },
                distance as i32,
                direction as i32,
            );
            Ok(Some(new_ref.0 as f32))
        }
        // PlaceLeveledActorAtMe (idx 465、本体 FUN_0052ec90)
        // leveled ベースからアクターを解決して subject の位置・セルへ
        // 配置し、新規アクターの FormID を返す。任意引数:
        // LevelModifier、ForcedZone。
        "placeleveledactoratme" => {
            let base = form_arg(vm, args, 0, subject);
            if base == FormId(0) {
                return Ok(Some(0.0));
            }
            let level_modifier = num_arg(vm, args, 1, subject, 0.0);
            let zone = form_arg(vm, args, 2, subject);
            let new_ref = vm.place_leveled_actor_at_me(
                target,
                base,
                level_modifier as i32,
                if zone == FormId(0) { None } else { Some(zone) },
            );
            Ok(Some(new_ref.0 as f32))
        }
        // SetOwnership (idx 279、本体 FUN_0051e640)
        // subject 参照の所有者を設定する。引数省略 (0) のとき所有者は
        // プレイヤーのベースフォームになる (保持側で処理)。
        "setownership" => {
            let owner = form_arg(vm, args, 0, subject);
            vm.set_ownership(target, owner);
            Ok(Some(0.0))
        }
        // SetCellOwnership (idx 281、本体 FUN_0052b2e0)
        // 引数: (セル, 所有者 [任意])。subject がセルを指す形式
        // (セル参照への呼び出し) では引数 1 つが所有者になる。
        "setcellownership" => {
            if args.len() >= 2 {
                let cell = form_arg(vm, args, 0, subject);
                let owner = form_arg(vm, args, 1, subject);
                if cell != FormId(0) {
                    vm.set_cell_ownership(cell, owner);
                }
            } else {
                let owner = form_arg(vm, args, 0, subject);
                vm.set_cell_ownership(target, owner);
            }
            Ok(Some(0.0))
        }
        // SetCellFullName (idx 283、本体 FUN_00539c90)
        // 引数: (セル, メッセージ)。セルの名前を引数 MESG の
        // テキストへ差し替える。subject がセルを指す形式では
        // 引数 1 つがメッセージになる。
        "setcellfullname" => {
            let (cell, msg_index) = if args.len() >= 2 {
                (form_arg(vm, args, 0, subject), 1)
            } else {
                (target, 0)
            };
            if let Some(text) = full_name_text(vm, args, msg_index) {
                vm.cell_name_overrides.insert(cell, text);
            }
            Ok(Some(0.0))
        }
        // SetActorFullName (idx 284、本体 FUN_00539d20)
        // subject の表示名を引数 MESG のテキストへ差し替える。
        "setactorfullname" => {
            if let Some(text) = full_name_text(vm, args, 0) {
                vm.actor_name_overrides.insert(target, text);
            }
            Ok(Some(0.0))
        }
        // SetCellPublicFlag (idx 187、本体 FUN_00525470)
        // 引数: (セル, フラグ)。セルの公開フラグを (値 > 0) で設定。
        // subject がセルを指す形式では引数 1 つがフラグになる。
        "setcellpublicflag" => {
            if args.len() >= 2 {
                let cell = form_arg(vm, args, 0, subject);
                let value = num_arg(vm, args, 1, subject, 0.0);
                if cell != FormId(0) {
                    vm.cell_public_flags.insert(cell, value > 0.0);
                }
            } else if args.len() == 1 {
                let value = num_arg(vm, args, 0, subject, 0.0);
                vm.cell_public_flags.insert(target, value > 0.0);
            }
            Ok(Some(0.0))
        }
        // SetItemValue (idx 341、本体 FUN_0052bc60)
        // subject のベースフォーム (TESValueForm) の価値を引数の
        // 整数へ書き換える (ベース共有の書き換え)。
        "setitemvalue" => {
            if !args.is_empty() {
                let value = num_arg(vm, args, 0, subject, 0.0);
                let base = vm
                    .refr_base_map
                    .get(&target)
                    .copied()
                    .unwrap_or(target);
                vm.item_value_overrides.insert(base, value as i32);
            }
            Ok(Some(0.0))
        }
        // SetMerchantContainer (idx 439、本体 FUN_0052e1f0)
        // subject (商人) の取引コンテナを引数の参照へ結び付ける。
        "setmerchantcontainer" => {
            let container = form_arg(vm, args, 0, subject);
            if container != FormId(0) {
                vm.merchant_containers.insert(target, container);
            }
            Ok(Some(0.0))
        }
        // SetTalkingActivatorActor (idx 369、本体 FUN_0052c6b0)
        // 大域の「話すアクティベータ」の話者を引数アクターへ設定。
        // 原典は subject のベース種別 0x16 のときだけ作用する
        // (種別判定はエンジン側データの管轄)。
        "settalkingactivatoractor" => {
            let actor = form_arg(vm, args, 0, subject);
            vm.talking_activator_actor = if actor == FormId(0) {
                None
            } else {
                Some(actor)
            };
            Ok(Some(0.0))
        }
        // SetZoneRespawns (idx 490、本体 FUN_0052f7a0)
        // 引数: (遭遇ゾーン, 値)。値 0 でゾーンのリスポーンを無効化
        // (ゾーン +0x1E の bit0 を立てる)、非 0 で有効化する。
        "setzonerespawns" => {
            if args.len() >= 2 {
                let zone = form_arg(vm, args, 0, subject);
                let value = num_arg(vm, args, 1, subject, 0.0);
                if zone != FormId(0) {
                    vm.zone_respawn_flags.insert(zone, value != 0.0);
                }
            } else if args.len() == 1 {
                let value = num_arg(vm, args, 0, subject, 0.0);
                vm.zone_respawn_flags.insert(target, value != 0.0);
            }
            Ok(Some(0.0))
        }
        // DisableNavMesh (idx 447、本体 FUN_00521370) /
        // EnableNavMesh (idx 448、本体 FUN_00521460)
        // 文字列引数を 16 進 FormID として解釈し、対象 NavMesh の
        // 有効状態を切り替える。
        "disablenavmesh" => {
            if let Some(id) = navmesh_arg(vm, args) {
                vm.navmesh_disabled.insert(id);
            }
            Ok(Some(0.0))
        }
        "enablenavmesh" => {
            if let Some(id) = navmesh_arg(vm, args) {
                vm.navmesh_disabled.remove(&id);
            }
            Ok(Some(0.0))
        }
        // ResetInterior (idx 295、本体 FUN_0052b620)
        // 引数セル (省略時は subject のセル相当として subject 自身)
        // のリセットを要求として記録する。実リセットはエンジンの
        // セル再構築の管轄。
        "resetinterior" => {
            let cell = {
                let f = form_arg(vm, args, 0, subject);
                if f == FormId(0) { target } else { f }
            };
            vm.interior_reset_requests.push(cell);
            Ok(Some(0.0))
        }
        // ResetInventory (idx 493、本体 FUN_0052f830)
        // subject の所持品をベース状態へ戻す要求を記録する
        // (原典は対象参照へ Apply(0) を呼ぶ。ベース所持品の実体は
        // エンジン側が持つため、VM は要求の記録に留める)。
        "resetinventory" => {
            vm.reset_inventory_requests.push(target);
            Ok(Some(0.0))
        }
        // SetLastExtDoorActivated (idx 560、本体 FUN_00530560)
        // subject を「最後に開いた屋外ドア」として記録する。
        // 原典は併せて所属ワールドスペースを登録する (エンジン側)。
        "setlastextdooractivated" => {
            vm.last_ext_door_activated = Some(target);
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}

/// 名前上書き用テキストの解決: 引数が MESG フォームならその本文、
/// 文字列リテラルならその文字列を返す。
fn full_name_text(vm: &mut ScriptVm, args: &[Expr], index: usize) -> Option<String> {
    if let Some(s) = str_arg(args, index) {
        // 文字列リテラルはそのまま名前になる。変数名の場合はまず
        // MESG の EDID として解決を試みる。
        if let Some(Expr::String(_)) = args.get(index) {
            return Some(s);
        }
        if let Ok(id) = vm.resolve_form_id(&s) {
            if let Some(text) = vm.message_text(id) {
                return Some(text.to_string());
            }
        }
        return Some(s);
    }
    let id = form_arg(vm, args, index, None);
    if id != FormId(0) {
        if let Some(text) = vm.message_text(id) {
            return Some(text.to_string());
        }
    }
    None
}

/// NavMesh 引数の解決: 文字列は 16 進 FormID として解釈し、
/// 解釈できない場合は EDID 解決を試みる。数値はそのまま FormID。
fn navmesh_arg(vm: &mut ScriptVm, args: &[Expr]) -> Option<FormId> {
    match args.first() {
        Some(Expr::String(s)) | Some(Expr::Variable(s)) => {
            let t = s.trim().trim_start_matches("0x").trim_start_matches("0X");
            if let Ok(v) = u32::from_str_radix(t, 16) {
                if v != 0 {
                    return Some(FormId(v));
                }
                return None;
            }
            vm.resolve_form_id(s).ok().filter(|id| *id != FormId(0))
        }
        Some(Expr::Number(n)) => {
            let id = FormId(*n as u32);
            if id == FormId(0) {
                None
            } else {
                Some(id)
            }
        }
        _ => None,
    }
}
