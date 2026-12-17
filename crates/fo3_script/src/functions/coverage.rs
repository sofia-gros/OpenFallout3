//! # スクリプト被覆拡大: アクター / AI 状態系コマンド (S-TP バーンダウン)
//!
//! テキスト経路センサス (TEXTPATH-CENSUS-REPORT) で「名前は知られて
//! いるが実装が無く黙って落ちていた」コマンド群のうち、アクターと
//! AI 状態に関わるものを実装する。各コマンドのセマンティクスは
//! Fallout3.exe の ScriptFunction 表 (VA 0xF54B78) の本体アドレスと
//! f3_decomp の本体転記に基づく (個別の引用は各アームに記載)。
//!
//! 本モジュール群のアームは決して Err を返さない: 原典では引数抽出
//! 失敗は「何もせず false を返す」であり、テキスト経路で Err を
//! 伝播させるとスクリプト全体がその行で中断してしまうため、
//! 引数の欠落・解決失敗はすべて無言の no-op / 既定値として扱う。

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

/// プレイヤー参照 (PRID)。subject 省略時の既定対象。
pub(crate) const PLAYER_REF: FormId = FormId(0x14);

/// フォーム引数を寛容に解決する (失敗時は FormId(0))。
/// Number はそのまま、Variable は式評価 (ローカル変数 → フォーム
/// 解決の順) の結果を FormID とみなす。
pub(crate) fn form_arg(
    vm: &mut ScriptVm,
    args: &[Expr],
    index: usize,
    subject: Option<FormId>,
) -> FormId {
    match args.get(index) {
        Some(expr) => {
            let v = vm.eval_ast_expr(expr, subject).unwrap_or(0.0);
            FormId(v as u32)
        }
        None => FormId(0),
    }
}

/// 数値引数を寛容に解決する (失敗・欠落時は `default`)。
pub(crate) fn num_arg(
    vm: &mut ScriptVm,
    args: &[Expr],
    index: usize,
    subject: Option<FormId>,
    default: f32,
) -> f32 {
    match args.get(index) {
        Some(expr) => vm.eval_ast_expr(expr, subject).unwrap_or(default),
        None => default,
    }
}

/// 文字列引数をそのまま取り出す (文字列リテラル / 変数名)。
/// 数値など文字列でない引数は None (原典の文字列パラメータ抽出
/// 失敗 = no-op に対応する)。
pub(crate) fn str_arg(args: &[Expr], index: usize) -> Option<String> {
    match args.get(index) {
        Some(Expr::String(s)) => Some(s.clone()),
        Some(Expr::Variable(v)) => Some(v.clone()),
        _ => None,
    }
}

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let target = subject.unwrap_or(PLAYER_REF);
    match cmd {
        // SetCombatStyle (idx 177、本体 FUN_00528de0)
        // 引数の戦闘スタイル (CSTY) を対象アクターへ設定する。
        // 引数省略 (ParamInfo 上は任意) は値 0 = スタイル解除として
        // 抽出される。AI データ再構築はエンジン側の管轄で、VM は
        // 上書き値の保持だけを行う。
        "setcombatstyle" => {
            let style = form_arg(vm, args, 0, subject);
            vm.set_combat_style(
                target,
                if style == FormId(0) { None } else { Some(style) },
            );
            Ok(Some(0.0))
        }
        // IgnoreCrime (idx 171、本体 FUN_0052fa80)
        // 対象アクターの犯罪無視フラグを (引数 > 0) で設定する。
        // 原典は犯罪追跡の可否チェック (Check) を通った場合のみ
        // 設定するが、その判定はエンジン側の犯罪追跡状態であり
        // VM では常時設定する (保持と消費の分離)。
        "ignorecrime" => {
            let value = num_arg(vm, args, 0, subject, 0.0);
            vm.set_ignore_crime(target, value > 0.0);
            Ok(Some(0.0))
        }
        // StopCombatAlarmOnActor (idx 257、本体 FUN_00523220)
        // テキスト経路では略称 SCAOnActor が正式名 (正典表の名前)。
        // 対象アクターの戦闘警報の停止を要求として記録する。
        "stopcombatalarmonactor" | "scaonactor" => {
            vm.request_combat_alarm_stop(target);
            Ok(Some(0.0))
        }
        // SendAssaultAlarm (idx 95、本体 FUN_0052f120)
        // subject (被害側) が襲撃を通報する。引数 Actor がプレイヤー
        // 以外ならそのアクターが襲撃者、省略時はプレイヤーが襲撃者。
        // 引数 Faction があればその派閥の警備が警報を受ける。
        "sendassaultalarm" => {
            let actor_arg = form_arg(vm, args, 0, subject);
            let faction_arg = form_arg(vm, args, 1, subject);
            vm.record_assault_alarm(crate::vm::AssaultAlarmEvent {
                reporter: target,
                assaulter: if actor_arg == FormId(0) || actor_arg == PLAYER_REF {
                    None
                } else {
                    Some(actor_arg)
                },
                faction: if faction_arg == FormId(0) {
                    None
                } else {
                    Some(faction_arg)
                },
            });
            Ok(Some(0.0))
        }
        // Wait (idx 183、本体 FUN_005290c0)
        // 対象アクターが引数パッケージで待機する。原典は対象の
        // 現在パッケージと一致する場合のみ作用し、Follow (種別 2)
        // ではプロセス状態 2 への遷移を伴う。現在パッケージの
        // 判定は AI 側の状態のため、VM は要求を記録するに留める。
        "wait" => {
            if !args.is_empty() {
                let package = form_arg(vm, args, 0, subject);
                vm.request_wait(target, package);
            }
            Ok(Some(0.0))
        }
        // StopWaiting (idx 184、本体 FUN_005291d0)
        // Wait の対。Follow ではプロセス状態 3 へ戻す。
        "stopwaiting" => {
            if !args.is_empty() {
                let package = form_arg(vm, args, 0, subject);
                vm.request_stop_waiting(target, package);
            }
            Ok(Some(0.0))
        }
        // PlayIdle (idx 400、本体 FUN_00534c40)
        // 引数は IDLE フォームの EditorID 名 (文字列パラメータ)。
        // 原典は名前からフォームを引き、再生中チェックとパッケージ
        // 状態のガードを通してコントローラへ再生を指示する。
        // ガード判定はアニメーション側の管轄で、VM は要求を記録する。
        "playidle" => {
            if let Some(name) = str_arg(args, 0) {
                vm.request_play_idle(target, &name);
            }
            Ok(Some(0.0))
        }
        // GetAmountSoldStolen (idx 190、CTDA 本体 FUN_00511f00)
        // プレイヤーオブジェクト +0x638 の「盗品売却額」統計を返す。
        // subject に依らない (常にプレイヤーの値)。
        "getamountsoldstolen" => Ok(Some(vm.amount_sold_stolen as f32)),
        // IsSwimming (idx 185、CTDA 本体 FUN_00511e90)
        // 対象のプロセス遊泳バイト (+0x141) を読む。テキスト経路では
        // GetIsGhost と同じ作法で、エンジンが供給する locals の
        // `<REF>.isswimming` を読む (CTDA 経路は SubjectState の
        // is_swimming が既に担う)。
        "isswimming" => {
            let key = format!("{:08X}.isswimming", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // プレイヤー対派閥フラグ群 (idx 193..200)。
        // 共通セッタ FUN_005512f0(mask, bool) が読み書きする派閥ごと
        // のワードが実体で、ビット割当は coverage_state の定数参照。
        // GetPCExpelled 本体 FUN_00529450 → FUN_00511f00 系の
        // アダプタ群、SetPCExpelled 本体 FUN_005294b0、
        // SetPCFactionMurder 本体 FUN_005295a0、
        // SetPCEnemyofFaction 本体 FUN_00529680、
        // SetPCFactionAttack 本体 FUN_00529760。
        "getpcexpelled" => Ok(Some(pc_faction_get(
            vm,
            args,
            subject,
            crate::coverage_state::PC_FACTION_EXPELLED,
        ))),
        "setpcexpelled" => {
            pc_faction_set(vm, args, subject, crate::coverage_state::PC_FACTION_EXPELLED);
            Ok(Some(0.0))
        }
        "getpcfactionmurder" => Ok(Some(pc_faction_get(
            vm,
            args,
            subject,
            crate::coverage_state::PC_FACTION_MURDER,
        ))),
        "setpcfactionmurder" => {
            pc_faction_set(vm, args, subject, crate::coverage_state::PC_FACTION_MURDER);
            Ok(Some(0.0))
        }
        "getpcenemyoffaction" => Ok(Some(pc_faction_get(
            vm,
            args,
            subject,
            crate::coverage_state::PC_FACTION_ENEMY,
        ))),
        "setpcenemyoffaction" => {
            pc_faction_set(vm, args, subject, crate::coverage_state::PC_FACTION_ENEMY);
            Ok(Some(0.0))
        }
        "getpcfactionattack" => Ok(Some(pc_faction_get(
            vm,
            args,
            subject,
            crate::coverage_state::PC_FACTION_ATTACK,
        ))),
        "setpcfactionattack" => {
            pc_faction_set(vm, args, subject, crate::coverage_state::PC_FACTION_ATTACK);
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}

/// 派閥引数の解決: 第 1 引数を派閥とし、引数が無く subject が
/// プレイヤーでない場合は subject 自身を派閥とみなす
/// (`SomeFaction.GetPCExpelled` 形式の実使用に対応)。
fn faction_of(
    vm: &mut ScriptVm,
    args: &[Expr],
    index: usize,
    subject: Option<FormId>,
) -> FormId {
    let f = form_arg(vm, args, index, subject);
    if f != FormId(0) {
        f
    } else if let Some(s) = subject {
        if s != PLAYER_REF {
            return s;
        }
        FormId(0)
    } else {
        FormId(0)
    }
}

/// GetPC* 系の共通読み出し (該当ビットが立っていれば 1.0)。
fn pc_faction_get(
    vm: &mut ScriptVm,
    args: &[Expr],
    subject: Option<FormId>,
    mask: u32,
) -> f32 {
    let faction = faction_of(vm, args, 0, subject);
    if faction == FormId(0) {
        0.0
    } else if vm.pc_faction_flag(faction, mask) {
        1.0
    } else {
        0.0
    }
}

/// SetPC* 系の共通書き込み: 引数は (派閥, 値)。
/// 引数が 1 つだけで subject が派閥を指す場合は (値) として扱う。
fn pc_faction_set(vm: &mut ScriptVm, args: &[Expr], subject: Option<FormId>, mask: u32) {
    if args.len() >= 2 {
        let faction = form_arg(vm, args, 0, subject);
        let value = num_arg(vm, args, 1, subject, 0.0);
        if faction != FormId(0) {
            vm.set_pc_faction_flag(faction, mask, value != 0.0);
        }
    } else if args.len() == 1 {
        // 引数 1 つは「subject が派閥を指し、引数が値」の形だけを
        // 受け付ける。それ以外 (派閥のみ) は原典の必須引数抽出が
        // 失敗するケースであり、何もしない。
        if let Some(s) = subject {
            if s != PLAYER_REF {
                let value = num_arg(vm, args, 0, subject, 0.0);
                vm.set_pc_faction_flag(s, mask, value != 0.0);
            }
        }
    }
}
