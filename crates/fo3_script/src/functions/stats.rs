//! # ステータス・ActorValue (能力値) 関連スクリプト関数
//! 参照元 (再調査 2026-12-14): 正典 Fallout3.exe の ScriptFunction 表
//! (@0xF54B78, stride 0x28) と f3_decomp のハンドラ/worker 本体。
//! 旧参照元 (OpenMW script.hpp) は番号の相互確認のみで、挙動の根拠は
//! 各アームの正典ハンドラ (FUN_0052xxxx / worker FUN_0050xxxx) に置く。
//! なお GetActorValue 系の既定値 50.0 は正典に無い仮値であり、実 AV
//! データ (AVIF/ベース値) の接続は範囲外・要別レーン (下記アーム参照)。

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

pub fn execute(
    cmd: &str,
    args: &[Expr],
    subject: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let target = subject.unwrap_or(FormId(0x14)); // Player fallback

    let get_form_id = |expr: &Expr| -> Result<FormId, ScriptError> {
        match expr {
            Expr::Number(n) => Ok(FormId(*n as u32)),
            Expr::Variable(v) => vm.resolve_form_id(v),
            _ => Err(ScriptError::InvalidArguments("Expected FormId".to_string())),
        }
    };

    match cmd {
        // FUN_GetActorValue = 14
        // 正典: ハンドラ FUN_00521760@0x00521760 → worker FUN_0050ef90。
        // 01節 I-5 是正: SCDA (`actor_values_by_index`)・CTDA と同じ既定値規則
        // (未設定時は AV 25..=31 のみ 100.0、それ以外は 0.0) に統一し、
        // 独自の仮値 50.0 を廃止する。
        "getactorvalue" | "getav" => {
            if !args.is_empty() {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                if let Some(av_idx) = fo3_esm::actor_values::av_index_of(&av_name) {
                    let av_u16 = av_idx as u16;
                    if let Some(&v) = vm
                        .actor_values_by_index
                        .get(&target)
                        .and_then(|m| m.get(&av_u16))
                    {
                        return Ok(Some(v as f32));
                    }
                    let key = format!("{:08X}.av.{}", target.0, av_name);
                    if let Some(&v) = vm.locals.get(&key) {
                        return Ok(Some(v));
                    }
                    let default_val = if (25..=31).contains(&av_u16) { 100.0 } else { 0.0 };
                    return Ok(Some(default_val));
                }
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetBaseActorValue = 277
        "getbaseactorvalue" | "getbaseav" => {
            if !args.is_empty() {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let key = format!("{:08X}.baseav.{}", target.0, av_name);
                let default_val = fo3_esm::actor_values::av_index_of(&av_name)
                    .map(|idx| if (25..=31).contains(&(idx as u16)) { 100.0 } else { 0.0 })
                    .unwrap_or(0.0);
                let val = vm.locals.get(&key).copied().unwrap_or(default_val);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetPermanentActorValue = 495
        // 正典: ハンドラ FUN_005217c0@0x005217c0 → worker FUN_0050f0a0 は
        // 永続値 (GetPerm 系) を読む。GetBaseActorValue の worker
        // FUN_0050f020 とは別の値であり、本アームが baseav キーをそのまま
        // 読んでいたのは相違。permav キーを優先し、未設定時のみ baseav へ
        // 落とす (conditions.rs の permanent→base フォールバックと同じ)。
        "getpermanentactorvalue" | "getpermav" => {
            if !args.is_empty() {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let perm_key = format!("{:08X}.permav.{}", target.0, av_name);
                if let Some(v) = vm.locals.get(&perm_key).copied() {
                    return Ok(Some(v));
                }
                let key = format!("{:08X}.baseav.{}", target.0, av_name);
                let val = vm.locals.get(&key).copied().unwrap_or(50.0);
                return Ok(Some(val));
            }
            Ok(Some(50.0))
        }
        // SetActorValue [ActorValue] [Value]
        "setactorvalue" | "setav" => {
            if args.len() >= 2 {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let val = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let base_key = format!("{:08X}.baseav.{}", target.0, av_name);
                vm.locals.insert(key, val);
                vm.locals.insert(base_key, val);
            }
            Ok(Some(0.0))
        }
        // ModActorValue [ActorValue] [Delta]
        "modactorvalue" | "modav" => {
            if args.len() >= 2 {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let delta = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let current = vm.locals.get(&key).copied().unwrap_or(50.0);
                vm.locals.insert(key, current + delta);
            }
            Ok(Some(0.0))
        }
        // ForceActorValue [ActorValue] [Value]
        "forceactorvalue" | "forceav" => {
            if args.len() >= 2 {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let val = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.av.{}", target.0, av_name);
                vm.locals.insert(key, val);
            }
            Ok(Some(0.0))
        }
        // DamageActorValue [ActorValue] [Damage]
        "damageactorvalue" | "damageav" => {
            if args.len() >= 2 {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                // 正典: ハンドラ FUN_00521ce0@0x00521ce0 は value を
                // -fabs(value) にして worker (V3a8) へ渡す (AV フラグ
                // bit9 の場合のみ符号を残す)。負の引数でも回復しない。
                // Health (av=0x10) の特殊経路は未同定・シーム。
                let dmg = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let current = vm.locals.get(&key).copied().unwrap_or(50.0);
                vm.locals.insert(key, (current - dmg.abs()).max(0.0));
            }
            Ok(Some(0.0))
        }
        // RestoreActorValue [ActorValue] [Amount]
        "restoreactorvalue" | "restoreav" => {
            if args.len() >= 2 {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                // 正典: ハンドラ FUN_00521e30@0x00521e30 は amount を
                // fabs(value) にして (AV の Negative フラグ時のみ -value)
                // FUN_006f6120 でダメージ分を回復する。負の引数でも
                // 減らないよう abs を取る。回復上限は未ダメージ値 = base。
                let amount = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let base_key = format!("{:08X}.baseav.{}", target.0, av_name);
                let current = vm.locals.get(&key).copied().unwrap_or(50.0);
                let max_val = vm.locals.get(&base_key).copied().unwrap_or(50.0);
                vm.locals.insert(key, (current + amount.abs()).min(max_val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetHealthPercentage = 431
        // 正典: ハンドラ FUN_005221a0@0x005221a0 → worker FUN_0050f190 は
        // アクターの FUN_006f65e0() (現在/最大ヘルスの割合) を返す。
        // 本 VM では AV locals の health/base 比で近似する
        // (実ヘルスデータの接続は範囲外・要別レーン)。
        "gethealthpercentage" => {
            let key = format!("{:08X}.av.health", target.0);
            let base_key = format!("{:08X}.baseav.health", target.0);
            let cur = vm.locals.get(&key).copied().unwrap_or(100.0);
            let max_val = vm.locals.get(&base_key).copied().unwrap_or(100.0);
            if max_val <= 0.0 {
                return Ok(Some(1.0));
            }
            Ok(Some(cur / max_val))
        }
        // FUN_GetFatiguePercentage = 128
        // 正典: ハンドラ FUN_00522180@0x00522180 → worker FUN_0050f130 は
        // FUN_006f6590() の割合を返す。本 VM では AV locals 比で近似する
        // (実データの接続は範囲外・要別レーン)。
        "getfatiguepercentage" => {
            let key = format!("{:08X}.av.fatigue", target.0);
            let base_key = format!("{:08X}.baseav.fatigue", target.0);
            let cur = vm.locals.get(&key).copied().unwrap_or(100.0);
            let max_val = vm.locals.get(&base_key).copied().unwrap_or(100.0);
            if max_val <= 0.0 {
                return Ok(Some(1.0));
            }
            Ok(Some(cur / max_val))
        }
        // FUN_GetLevel = 80
        // アクターのレベル取得
        "getlevel" => {
            // 正典 worker FUN_00510ab0 は結果を 0.0 で初期化する。
            // 既定 1.0 は actor.rs 側 (dispatch 優先) と合わせて廃止。
            let key = format!("{:08X}.level", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // SetLevel (index 307)
        // 正典: ハンドラ FUN_0052abc0@0x0052abc0 は引数 4 個
        // [Level:必須, UseCalc:任意, iMin:任意, iMax:任意] を取り、
        // ベースフォームのレベルデータを書き換える (プレイヤーは別経路)。
        // 本 VM では第 1 引数のみ locals に書く (残りは未同定・シーム)。
        "setlevel" => {
            if !args.is_empty() {
                let level = vm.eval_ast_expr(&args[0], subject)?;
                let key = format!("{:08X}.level", target.0);
                vm.locals.insert(key, level);
                println!("[Script] SetLevel: Target {:?}, Level: {}", target, level);
            }
            Ok(Some(0.0))
        }
        // ModPCLevel: 正典 ScriptFunction 表 (FO3) に ModPCLevel は無い
        // (レベル操作は AdvancePCLevel = 213 のみ)。未同定・シーム。
        "modpclevel" => {
            let delta = if !args.is_empty() {
                vm.eval_ast_expr(&args[0], subject)?
            } else {
                1.0
            };
            let key = format!("{:08X}.level", target.0);
            let cur = vm.locals.get(&key).copied().unwrap_or(1.0);
            vm.locals.insert(key, cur + delta);
            println!("[Script] ModPCLevel: Target {:?}, Delta: {}", target, delta);
            Ok(Some(0.0))
        }
        // AdvancePCLevel (index 213、正典名。正典表に AdvLevel は無い)
        // 正典: ハンドラ FUN_00529e00@0x00529e00 はプレイヤー
        // (DAT_0107a104) のレベルデータを現在レベル+1 に設定し
        // FUN_0061a080 を呼ぶ。対象参照ではなく常にプレイヤー。
        "advlevel" | "advancepclevel" => {
            let player = FormId(0x14);
            let key = format!("{:08X}.level", player.0);
            let cur = vm.locals.get(&key).copied().unwrap_or(1.0);
            vm.locals.insert(key, cur + 1.0);
            println!("[Script] AdvLevel: Target {:?}", player);
            Ok(Some(0.0))
        }
        // GetActorValueInfo / GetAVInfo: 正典ではスクリプト関数ではなく
        // コンソールコマンド (ハンドラ FUN_00521820@0x00521820、コンソール
        // 表 id 434) で、AV の内訳を印字するだけで戻り値は書かない。
        // 未同定・シーム (スクリプト関数としての対応物なし)。
        "getactorvalueinfo" | "getavinfo" => {
            if !args.is_empty() {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let val = vm.locals.get(&key).copied().unwrap_or(50.0);
                return Ok(Some(val));
            }
            Ok(Some(50.0))
        }
        // DamageActorValueInfo / DamageAVInfo: 正典表 (スクリプト/
        // コンソール双方) に存在しない。未同定・シーム。
        "damageactorvalueinfo" | "damageavinfo" => {
            if args.len() >= 2 {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let delta = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let current = vm.locals.get(&key).copied().unwrap_or(50.0);
                vm.locals.insert(key, current - delta);
            }
            Ok(Some(0.0))
        }
        // RestoreActorValueInfo / RestoreAVInfo: 正典表に存在しない。
        // 未同定・シーム。
        "restoreactorvalueinfo" | "restoreavinfo" => {
            if args.len() >= 2 {
                let av_name = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    Expr::Number(n) => format!("av_{}", *n as u32),
                    _ => "unknown".to_string(),
                };
                let delta = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.av.{}", target.0, av_name);
                let base_key = format!("{:08X}.baseav.{}", target.0, av_name);
                let current = vm.locals.get(&key).copied().unwrap_or(50.0);
                let base = vm.locals.get(&base_key).copied().unwrap_or(50.0);
                vm.locals.insert(key, (current + delta).min(base));
            }
            Ok(Some(0.0))
        }
        // FUN_GetBarterGold = 264
        // 正典: ハンドラ FUN_0052aba0@0x0052aba0 → worker FUN_00512600 は
        // アクターの場合のみベースの取引ゴールド (FUN_006f57f0) を書き、
        // それ以外は結果を書かない (= 0)。既定値 100.0 は正典に無いため
        // 0.0 に直す (実ベースデータの接続は範囲外・要別レーン)。
        "getbartergold" => {
            let key = format!("{:08X}.bartergold", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // SetBarterGold (index 263)
        // 正典: ハンドラ FUN_0052aae0@0x0052aae0 はベースが TESNPC の
        // 場合のみ、そのベースデータへ値を書く (FUN_0044f8e0)。
        // 本 VM では locals に書く近似 (ベース接続は範囲外・要別レーン)。
        "setbartergold" => {
            if !args.is_empty() {
                let gold = vm.eval_ast_expr(&args[0], subject)?;
                let key = format!("{:08X}.bartergold", target.0);
                vm.locals.insert(key, gold);
            }
            Ok(Some(0.0))
        }
        // ModBarterGold (index 262)
        // 正典: ハンドラ FUN_0052aa40@0x0052aa40 は引数を抽出するだけで
        // 値を一切使わず、ゴールドを変更しない (デバッグ印字のみ)。
        // 加算していたのは相違のため、正典どおり変更しない。
        "modbartergold" => {
            if !args.is_empty() {
                let _delta = vm.eval_ast_expr(&args[0], subject)?;
            }
            Ok(Some(0.0))
        }
        // FUN_GetRadiationLevel = 503
        // 正典: ハンドラ FUN_0052f6c0@0x0052f6c0 → worker FUN_00513c30 は
        // プロセスの 3 値 (GetValue760+750+758) の合計を返す。
        // 本 VM では locals の rads で近似 (実プロセス接続は範囲外)。
        "getradiationlevel" => {
            let key = format!("{:08X}.rads", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // DamageRadiation / DamageRad: 正典 ScriptFunction 表に
        // 放射線を増減するスクリプト関数は無い (あるのは
        // GetRadiationLevel = 503 のみ)。未同定・シーム。
        "damagerad" | "damageradiation" => {
            if !args.is_empty() {
                let delta = vm.eval_ast_expr(&args[0], subject)?;
                let key = format!("{:08X}.rads", target.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(0.0);
                vm.locals.insert(key, cur + delta);
            }
            Ok(Some(0.0))
        }
        // RestoreRadiation / RestoreRad: 正典表に無い。未同定・シーム。
        "restorerad" | "restoreradiation" => {
            if !args.is_empty() {
                let delta = vm.eval_ast_expr(&args[0], subject)?;
                let key = format!("{:08X}.rads", target.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(0.0);
                vm.locals.insert(key, (cur - delta).max(0.0));
            }
            Ok(Some(0.0))
        }
        // FUN_GetWeaponHealthPerc = 500
        // 正典: ハンドラ FUN_0052f970@0x0052f970 → worker FUN_00513d60 は
        // 装備武器が無い場合に 100.0 を返す (割合は百分率スケール)。
        // 本 VM の locals 既定 1.0 はスケール・出所とも未同定・シーム。
        "getweaponhealthperc" => {
            let key = format!("{:08X}.weaponhealthperc", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(1.0);
            Ok(Some(val))
        }
        // FUN_GetArmorRatingUpperBody = 274
        // 正典: ハンドラ FUN_0052b090@0x0052b090 → worker FUN_005126f0 は
        // 上半身装備 (種別 2) の有無で 1.0 または DAT_00db75d0 を返す
        // 二値的な値であり、DR の数値ではない。本 VM の locals 値は
        // 未同定・シーム。
        "getarmorratingupperbody" => {
            let key = format!("{:08X}.armordr", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetThreatRatio = 478
        // 正典: ハンドラ FUN_0052ef70@0x0052ef70 [Actor:type6:必須] →
        // worker FUN_005138d0 が実脅威比率を計算する。
        // 未同定・シーム: 戦闘 AI データ未接続 (範囲外・要別レーン)、
        // 現行の 1.0 固定は仮値。
        "getthreatratio" => {
            if !args.is_empty() {
                let _target_ref = get_form_id(&args[0])?;
            }
            Ok(Some(1.0))
        }
        // FUN_GetXPForNextLevel = 533
        // 正典: ハンドラ FUN_00526000@0x00526000 → worker FUN_00514260 は
        // 「次のレベルの累積 XP しきい値 FUN_005850f0(level+1) − 現在 XP」
        // を返し、最大レベル (DAT_00f62304) 以上では 0 を返す。
        // しきい値は GMST 由来定数 DAT_00f62310 / DAT_00f6231c で決まるが
        // その実値は本調査で未同定のため、level*1000 の発明式は置かず
        // 未同定・シームとして locals の上書き値か 0.0 を返す。
        "getxpfornextlevel" => {
            let key = format!("{:08X}.xpfornextlevel", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // RewardXP (index 375)
        // 正典: ハンドラ FUN_0052c940@0x0052c940 は対象参照ではなく
        // 常にプレイヤー (DAT_0107a104) の vtable[286] へ XP を渡す。
        // subject のキーに書いていたのは相違のためプレイヤー固定に直す。
        "rewardxp" => {
            if !args.is_empty() {
                let amount = vm.eval_ast_expr(&args[0], subject)?;
                let player = FormId(0x14);
                let key = format!("{:08X}.xp", player.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(0.0);
                vm.locals.insert(key, cur + amount);
                println!("[Script] RewardXP: Target {:?}, Amount: {}", player, amount);
            }
            Ok(Some(0.0))
        }
        // RewardKarma (index 516)
        // テキスト経路センサスで無言消失が判明 (TEXTPATH-CENSUS-REPORT)。
        // RewardXP と同じく対象は常にプレイヤー。Karma は Actor Value
        // index 23 であり、本体は ScriptVm::reward_karma
        // (execute_statement 経路と共有) が AV ストア両方へ加算する。
        // 金額引数は数値・変数・クエスト変数参照のいずれでも来る
        // (eval_ast_expr が解決する)。
        "rewardkarma" => {
            if !args.is_empty() {
                let amount = vm.eval_ast_expr(&args[0], subject)?;
                vm.reward_karma(amount);
            }
            Ok(Some(0.0))
        }
        // FUN_GetPCMiscStat = 312
        // 正典: ハンドラ FUN_0052b700@0x0052b700
        // [Miscellaneous Stat:type41:必須] → worker FUN_005127a0 は
        // DAT_0106f2f8[index]->unk04 を返す。type41 引数は統計名であり、
        // 数値以外を黙って 0 番に落としていたのは相違。名前は名前キーで引く。
        "getpcmiscstat" => {
            let key = if !args.is_empty() {
                match &args[0] {
                    Expr::Number(n) => format!("miscstat.{}", *n as u32),
                    Expr::Variable(v) => format!("miscstat.{}", v.to_ascii_lowercase()),
                    _ => "miscstat.0".to_string(),
                }
            } else {
                "miscstat.0".to_string()
            };
            let val = vm.globals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // ModPCMiscStat (index 311)
        // 正典: ハンドラ FUN_0052b6a0@0x0052b6a0 → FUN_0048c3a0 は
        // delta が 0 のとき何もせず、index が 0x1a (26) 以上のときも
        // 何もしない。その 2 ガードを正典どおり入れる。
        "modpcmiscstat" => {
            if args.len() >= 2 {
                let stat_idx = match &args[0] {
                    Expr::Number(n) => *n as u32,
                    _ => 0,
                };
                let delta = vm.eval_ast_expr(&args[1], subject)?;
                if delta != 0.0 && stat_idx < 0x1a {
                    let key = format!("miscstat.{}", stat_idx);
                    let cur = vm.globals.get(&key).copied().unwrap_or(0.0);
                    vm.globals.insert(key, cur + delta);
                }
            }
            Ok(Some(0.0))
        }
        // SetPCMiscStat: 正典 ScriptFunction 表に SetPCMiscStat は無い
        // (あるのは GetPCMiscStat = 312 と ModPCMiscStat = 311 のみ)。
        // 未同定・シーム。
        "setpcmiscstat" => {
            if args.len() >= 2 {
                let stat_idx = match &args[0] {
                    Expr::Number(n) => *n as u32,
                    _ => 0,
                };
                let val = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("miscstat.{}", stat_idx);
                vm.globals.insert(key, val);
            }
            Ok(Some(0.0))
        }

        // GetReputation 系 (573-575 とされる): 正典 Fallout3.exe の
        // ScriptFunction 表に Reputation 系は存在しない (Fallout: New
        // Vegas の機能)。番号 573-575 は FO3 表の別関数の番号であり、
        // 本アーム群は未同定・シーム (FO3 では到達しない想定)。
        "getreputation" => {
            if !args.is_empty() {
                let faction_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.rep.{:08X}", target.0, faction_id.0);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetReputationPct = 574
        // 勢力評判パーセンテージ (0〜100) を取得
        "getreputationpct" => {
            if !args.is_empty() {
                let faction_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.reppct.{:08X}", target.0, faction_id.0);
                let val = vm.locals.get(&key).copied().unwrap_or(50.0);
                return Ok(Some(val));
            }
            Ok(Some(50.0))
        }
        // FUN_GetReputationThreshold = 575
        // 勢力評判しきい値判定を取得
        "getreputationthreshold" => {
            if !args.is_empty() {
                let faction_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.repthresh.{:08X}", target.0, faction_id.0);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // SetReputation [FactionId] [Value]
        // 勢力評判を設定
        "setreputation" => {
            if args.len() >= 2 {
                let faction_id = get_form_id(&args[0])?;
                let val = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.rep.{:08X}", target.0, faction_id.0);
                vm.locals.insert(key, val);
            }
            Ok(Some(0.0))
        }
        // ModReputation [FactionId] [Delta]
        // 勢力評判を加算
        "modreputation" => {
            if args.len() >= 2 {
                let faction_id = get_form_id(&args[0])?;
                let delta = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.rep.{:08X}", target.0, faction_id.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(0.0);
                vm.locals.insert(key, cur + delta);
            }
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ステータス関連オペコードの実行テスト
    #[test]
    fn test_stats_opcodes_extended() {
        let mut vm = ScriptVm::new();
        let actor = FormId(0x1000);

        // レベル操作のテスト (未設定時は正典 worker の初期値 0.0)
        assert_eq!(
            execute("getlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute("setlevel", &[Expr::Number(5.0)], Some(actor), &mut vm).unwrap();
        assert_eq!(
            execute("getlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(5.0)
        );
        execute("modpclevel", &[Expr::Number(2.0)], Some(actor), &mut vm).unwrap();
        assert_eq!(
            execute("getlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(7.0)
        );
        // AdvancePCLevel は正典では常にプレイヤー対象 (FUN_00529e00)
        execute("advlevel", &[], Some(actor), &mut vm).unwrap();
        assert_eq!(
            execute("getlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(7.0)
        );
        assert_eq!(
            execute("getlevel", &[], Some(FormId(0x14)), &mut vm).unwrap(),
            Some(2.0)
        );

        // ActorValue情報の取得・ダメージ・回復
        execute(
            "setav",
            &[Expr::Variable("strength".into()), Expr::Number(10.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getavinfo",
                &[Expr::Variable("strength".into())],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(10.0)
        );
        execute(
            "damageavinfo",
            &[Expr::Variable("strength".into()), Expr::Number(3.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getavinfo",
                &[Expr::Variable("strength".into())],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(7.0)
        );
        execute(
            "restoreavinfo",
            &[Expr::Variable("strength".into()), Expr::Number(2.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getavinfo",
                &[Expr::Variable("strength".into())],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(9.0)
        );

        // 取引ゴールド (正典 FUN_00512600: 未設定時は結果を書かない = 0)
        assert_eq!(
            execute("getbartergold", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute(
            "setbartergold",
            &[Expr::Number(500.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getbartergold", &[], Some(actor), &mut vm).unwrap(),
            Some(500.0)
        );
        // ModBarterGold は正典 FUN_0052aa40 では値を変更しない
        execute(
            "modbartergold",
            &[Expr::Number(150.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getbartergold", &[], Some(actor), &mut vm).unwrap(),
            Some(500.0)
        );

        // 放射線
        assert_eq!(
            execute("getradiationlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute("damagerad", &[Expr::Number(50.0)], Some(actor), &mut vm).unwrap();
        assert_eq!(
            execute("getradiationlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(50.0)
        );
        execute("restorerad", &[Expr::Number(20.0)], Some(actor), &mut vm).unwrap();
        assert_eq!(
            execute("getradiationlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(30.0)
        );

        // 武器耐久度、アーマーDR、脅威比率、XP
        assert_eq!(
            execute("getweaponhealthperc", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("getarmorratingupperbody", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("getthreatratio", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );
        // GetXPForNextLevel は未同定・シーム (GMST 定数未同定)。
        // 発明式 level*1000 は廃止し、未設定時は 0.0。
        assert_eq!(
            execute("getxpfornextlevel", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute("rewardxp", &[Expr::Number(250.0)], Some(actor), &mut vm).unwrap();

        // 統計値（MiscStat）
        assert_eq!(
            execute("getpcmiscstat", &[Expr::Number(1.0)], None, &mut vm).unwrap(),
            Some(0.0)
        );
        execute(
            "setpcmiscstat",
            &[Expr::Number(1.0), Expr::Number(10.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getpcmiscstat", &[Expr::Number(1.0)], None, &mut vm).unwrap(),
            Some(10.0)
        );
        execute(
            "modpcmiscstat",
            &[Expr::Number(1.0), Expr::Number(5.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getpcmiscstat", &[Expr::Number(1.0)], None, &mut vm).unwrap(),
            Some(15.0)
        );

        // 評判（Reputation）
        let faction = FormId(0x3000);
        assert_eq!(
            execute(
                "getreputation",
                &[Expr::Number(faction.0 as f32)],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        execute(
            "setreputation",
            &[Expr::Number(faction.0 as f32), Expr::Number(80.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getreputation",
                &[Expr::Number(faction.0 as f32)],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(80.0)
        );
        execute(
            "modreputation",
            &[Expr::Number(faction.0 as f32), Expr::Number(10.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute(
                "getreputation",
                &[Expr::Number(faction.0 as f32)],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(90.0)
        );
        assert_eq!(
            execute(
                "getreputationpct",
                &[Expr::Number(faction.0 as f32)],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(50.0)
        );
        assert_eq!(
            execute(
                "getreputationthreshold",
                &[Expr::Number(faction.0 as f32)],
                Some(actor),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
    }
}
