//! # アクター・NPC関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp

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
        // FUN_GetIsSex = 70 (0 = Male, 1 = Female)
        // 正典: ScriptFunction 表 (Fallout3.exe @0xF54B78) index 70、
        // ハンドラ FUN_005256c0@0x005256c0 が ParamInfo 0xf51d48
        // [Sex:type18:必須] を FUN_00517950 で抽出し worker FUN_00510390 へ渡す。
        // 引数なしは正典では抽出失敗で結果スロットに書かれない (= 0 のまま)。
        "getissex" => {
            if !args.is_empty() {
                let target_sex = vm.eval_ast_expr(&args[0], subject)? as u32;
                let is_player = subject.is_none() || subject == Some(FormId(0x00000014));
                if is_player {
                    let actual_sex = if vm.player_is_female { 1 } else { 0 };
                    return Ok(Some(if target_sex == actual_sex { 1.0 } else { 0.0 }));
                }
                // 未同定・シーム: プレイヤー以外のアクター性別データは VM に
                // 接続されていない (範囲外・要別レーン)。現行は男性前提の
                // 仮値を返すため、正典の性別値とは限らない。
                return Ok(Some(if target_sex == 0 { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // SexChange: 正典 ScriptFunction 表 index 487、ハンドラ
        // FUN_0053cae0@0x0053cae0。ParamInfo 0xf51d54 は
        // [Sex:type18:任意, Integer:任意]。value=-1 はトグル、
        // 対象はプレイヤー (thisObj がプレイヤーの場合のみ差し替え)、
        // 現在値と同値なら何もしない。正典コメントの旧番号 111 は誤り。
        "sexchange" => {
            let is_female = if !args.is_empty() {
                match &args[0] {
                    Expr::Variable(name) => {
                        if name.eq_ignore_ascii_case("female") {
                            true
                        } else if name.eq_ignore_ascii_case("male") {
                            false
                        } else {
                            (vm.eval_ast_expr(&args[0], subject)? as u32) != 0
                        }
                    }
                    _ => (vm.eval_ast_expr(&args[0], subject)? as u32) != 0,
                }
            } else {
                !vm.player_is_female
            };
            let is_player = subject.is_none() || subject == Some(FormId(0x00000014));
            if is_player {
                vm.player_is_female = is_female;
                println!("[Script] SexChange: プレイヤー性別変更 is_female={}", is_female);
            }
            Ok(Some(1.0))
        }
        // MatchRace (idx 485、ハンドラ FUN_0053c300 系): 対象
        // アクターの種族を引数のアクターへ合わせる。記録は
        // ScriptVm::apply_match_race が担う (SCDA 経路・テキスト
        // 経路と同一の接続点)。実適用はエンジン側消費者の管轄
        // (シーム S-GUI-4)。実スクリプト: CG00 ステージ 65。
        "matchrace" => {
            if let (Some(target), Some(src_expr)) = (subject, args.first()) {
                let source = get_form_id(src_expr)?;
                if !vm.apply_match_race(target, source) {
                    println!(
                        "[Script] MatchRace: 複写元の種族が未解決のため記録しません (対象 {:08X})",
                        target.0
                    );
                }
            }
            Ok(Some(0.0))
        }
        // MatchFaceGeometry (idx 479): 引数は (複写元, 顔テンプ
        // レート) の順。記録は ScriptVm::apply_match_face_geometry
        // が担い、実適用は FaceGen 消費者の管轄 (シーム S-GUI-4)。
        "matchfacegeometry" => {
            if let (Some(target), Some(src_expr), Some(tpl_expr)) =
                (subject, args.first(), args.get(1))
            {
                let source = get_form_id(src_expr)?;
                let template = get_form_id(tpl_expr)?;
                vm.apply_match_face_geometry(target, source, template);
            }
            Ok(Some(0.0))
        }
        // FUN_GetIsID = 72
        // 正典: ハンドラ FUN_00525920@0x00525920 [ObjectID:type21:必須] →
        // worker FUN_00510610 は「参照のベースフォーム ID」と比較する。
        // 配置参照の FormID そのものとの比較は正典と違うため、
        // vm.refr_base_map でベースへ解決してから比較する
        // (conditions.rs の subject_base_id と同じ解決規則)。
        "getisid" => {
            if !args.is_empty() {
                let base_id = get_form_id(&args[0])?;
                if let Some(s) = subject {
                    let resolved = vm.refr_base_map.get(&s).copied().unwrap_or(s);
                    return Ok(Some(if resolved == base_id { 1.0 } else { 0.0 }));
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetDead = 46
        // 正典: ハンドラ FUN_00524930@0x00524930 → worker FUN_0050f840 が
        // アクターの死亡状態を読む。本 VM では kill/resurrect が書く
        // locals の dead フラグを読む (実アクター状態は範囲外・要別レーン)。
        "getdead" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.dead", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // KillActor (正典名。index 139、ハンドラ FUN_00522030@0x00522030。
        // ParamInfo は任意引数 3 個 [整数] で殺害者/死因/部位を受ける。
        // 本 VM では引数の解釈は未同定・シームとし、死亡フラグのみ立てる)
        "kill" | "killactor" => {
            let target = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.dead", target.0);
            vm.locals.insert(key, 1.0);
            println!("[Script] Kill: Target {:?}", target);
            Ok(Some(0.0))
        }
        // ResurrectActor (正典名。index 140、ハンドラ FUN_00531aa0@0x00531aa0。
        // 任意の整数引数 1 個を取り、value==1 を復活フラグとして渡す。
        // 本 VM では死亡フラグの解除のみ行う)
        "resurrect" | "resurrectactor" => {
            let target = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.dead", target.0);
            vm.locals.insert(key, 0.0);
            println!("[Script] Resurrect: Target {:?}", target);
            Ok(Some(0.0))
        }

        // FUN_GetDistance = 1
        // 正典: ハンドラ FUN_0051e2f0@0x0051e2f0 [ObjectReferenceID:type4:必須]
        // → exec FUN_0050eb80@0x0050eb80 が FUN_004edbf0 で 2 参照間の
        // 実距離を返す。固定値 500.0 は正典に無い。意味論は
        // movement.rs の distance_between_refs に集約した (位置の無い
        // 参照との距離は FLT_MAX であって 0 ではない。旧実装は未記録
        // 座標を 0.0 と読み、未ロード参照同士の距離が 0 になっていた)。
        "getdistance" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let me = subject.unwrap_or(FormId(0x14));
                return Ok(Some(super::movement::distance_between_refs(
                    vm, me, other_ref,
                )));
            }
            Ok(Some(0.0))
        }
        // FUN_GetLevel = 80
        // 正典: ハンドラ FUN_00526100@0x00526100 → worker FUN_00510ab0 は
        // 結果を 0.0 で初期化し、アクターの場合のみレベル値を書く。
        // 固定値 1.0 は正典に無いため、stats.rs と同じ locals の
        // level キーを読む (実レベルデータの接続は範囲外・要別レーン)。
        "getlevel" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.level", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetIsRace = 69
        // 正典: ハンドラ FUN_00525600@0x00525600 [Race:type15:必須] →
        // worker FUN_005102b0 はアクターのベースが持つ種族と比較する。
        // 未同定・シーム: VM にアクターごとの種族データが無いため
        // (範囲外・要別レーン)、現行の参照 ID 比較は正典と一致しない。
        "getisrace" => {
            if !args.is_empty() {
                let race_id = get_form_id(&args[0])?;
                if let Some(s) = subject {
                    return Ok(Some(if s == race_id { 1.0 } else { 0.0 }));
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetIsClass = 68
        // 正典: ハンドラ FUN_00525540@0x00525540 [Class:type16:必須] →
        // worker FUN_00510230 はアクターのベースが持つクラスと比較する。
        // 未同定・シーム: VM にアクターごとのクラスデータが無いため
        // (範囲外・要別レーン)、現行の参照 ID 比較は正典と一致しない。
        "getisclass" => {
            if !args.is_empty() {
                let class_id = get_form_id(&args[0])?;
                if let Some(s) = subject {
                    return Ok(Some(if s == class_id { 1.0 } else { 0.0 }));
                }
            }
            Ok(Some(0.0))
        }
        // StartCombat [TargetRef]
        "startcombat" => {
            if !args.is_empty() {
                let enemy = get_form_id(&args[0])?;
                let caller = subject.unwrap_or(FormId(0x14));
                println!("[Script] StartCombat: Caller {:?} vs {:?}", caller, enemy);
            }
            Ok(Some(0.0))
        }
        // StopCombat
        "stopcombat" => {
            let caller = subject.unwrap_or(FormId(0x14));
            println!("[Script] StopCombat: Caller {:?}", caller);
            Ok(Some(0.0))
        }
        // FUN_IsInCombat = 289
        // 正典: ハンドラ FUN_0052b3e0@0x0052b3e0 → worker FUN_005154e0。
        // ai_combat.rs と同じ locals の incombat キーを読む。
        "isincombat" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.incombat", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // EvaluatePackage / EVP
        "evp" | "evaluatepackage" => {
            // 正典 FUN_005265f0: フラグ bit11/bit5 が両方 0 のときだけ
            // FUN_00709630(0, 0) でパッケージ再評価する。エンジン側の
            // 実行は vm.evaluate_package_requests 経由 (範囲外・要別レーン
            // の実行部に委ね、ここでは要求の登録までを行う)。
            let caller = subject.unwrap_or(FormId(0x14));
            vm.evaluate_package_requests.push(Some(caller));
            println!("[Script] EvaluatePackage: Caller {:?}", caller);
            Ok(Some(0.0))
        }
        // ResetAI
        "resetai" => {
            // 正典 FUN_005265a0 (index 506): EvaluatePackage と同じ
            // フラグ条件で FUN_00709630(0, 1) を呼ぶ。実行は
            // evaluate_package_requests 経由でエンジン側 (範囲外)。
            let caller = subject.unwrap_or(FormId(0x14));
            vm.evaluate_package_requests.push(Some(caller));
            println!("[Script] ResetAI: Caller {:?}", caller);
            Ok(Some(0.0))
        }
        // FUN_GetHeadingAngle = 99
        // 正典: ハンドラ FUN_00527b10@0x00527b10
        // [ObjectReferenceID:type4:必須] → worker FUN_00510d00。
        // 対象への方位 (北=+Y 基準・時計回り) と自向きの差を -180..180 に
        // 正規化する (conditions.rs の FN_GET_HEADING_ANGLE と同じ計算)。
        // 自向きは locals の "{:08X}.angle.z" (movement.rs の SetAngle 規約)。
        "getheadingangle" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let me = subject.unwrap_or(FormId(0x14));
                let pos = |id: FormId, axis: &str| {
                    vm.locals
                        .get(&format!("{:08X}.pos.{}", id.0, axis))
                        .copied()
                        .unwrap_or(0.0)
                };
                let dx = pos(other_ref, "x") - pos(me, "x");
                let dy = pos(other_ref, "y") - pos(me, "y");
                if dx == 0.0 && dy == 0.0 {
                    return Ok(Some(0.0));
                }
                let bearing = dx.atan2(dy).to_degrees();
                let heading = vm
                    .locals
                    .get(&format!("{:08X}.angle.z", me.0))
                    .copied()
                    .unwrap_or(0.0);
                let mut diff = bearing - heading;
                while diff > 180.0 {
                    diff -= 360.0;
                }
                while diff < -180.0 {
                    diff += 360.0;
                }
                return Ok(Some(diff));
            }
            Ok(Some(0.0))
        }
        // LookAt: 正典 ScriptFunction 表に LookAt は無い。正典の Look
        // (index 92、ハンドラ FUN_005267b0@0x005267b0) は引数
        // [参照, フラグ] でプロセスへの対象着脱を行う別関数であり、
        // 本アームの「見るだけ」とは一致しない。未同定・シーム。
        "lookat" => {
            if !args.is_empty() {
                let target_ref = get_form_id(&args[0])?;
                let caller = subject.unwrap_or(FormId(0x14));
                println!(
                    "[Script] LookAt: Caller {:?} looking at {:?}",
                    caller, target_ref
                );
            }
            Ok(Some(0.0))
        }
        // SetGhost [0/1]
        // 対象のゴースト（無敵・物理すり抜け）フラグを設定
        "setghost" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let flag = if !args.is_empty() {
                vm.eval_ast_expr(&args[0], subject)?
            } else {
                1.0
            };
            let key = format!("{:08X}.isghost", caller.0);
            // 正典 FUN_0052a610 は value>0 を bool として渡すため 0/1 に正規化
            vm.locals.insert(key, if flag > 0.0 { 1.0 } else { 0.0 });
            println!("[Script] SetGhost: Target {:?}, Ghost: {}", caller, flag);
            Ok(Some(0.0))
        }
        // FUN_GetIsGhost = 237
        // ゴースト状態判定
        "getisghost" | "getghost" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.isghost", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsEssential = 354
        // 不死属性（Essential）判定
        "isessential" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.essential", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // SetEssential [BaseId] [0/1]
        // ベースアクターの不死属性を設定
        "setessential" => {
            if !args.is_empty() {
                let base_id = get_form_id(&args[0])?;
                let flag = if args.len() >= 2 {
                    vm.eval_ast_expr(&args[1], subject)?
                } else {
                    1.0
                };
                let key = format!("{:08X}.essential", base_id.0);
                // 正典 FUN_00528ea0 は value>0 を bool として渡すため 0/1 に正規化
                vm.locals.insert(key, if flag > 0.0 { 1.0 } else { 0.0 });
                println!(
                    "[Script] SetEssential: Base {:?}, Essential: {}",
                    base_id, flag
                );
            }
            Ok(Some(0.0))
        }
        // FUN_IsActor = 353
        // 正典: ハンドラ FUN_0052c520@0x0052c520 → worker FUN_00512c40 は
        // 参照がアクターか判定する。
        // 未同定・シーム: VM に参照種別データが接続されておらず
        // (範囲外・要別レーン)、現行の 1.0 固定は仮値。
        "isactor" => Ok(Some(1.0)),
        // FUN_IsChild = 365
        // 子供判定
        "ischild" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.ischild", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetPlayerTeammate = 454
        // 正典名は GetPlayerTeammate (ハンドラ FUN_0052e8d0@0x0052e8d0 →
        // worker FUN_005135e0)。IsPlayerTeammate という名前は正典表に無い。
        "getplayerteammate" | "isplayerteammate" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.teammate", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetDisposition = 76
        // 対象に対する好感度を取得 (0〜100, デフォルト 50)
        "getdisposition" => {
            // 正典: ハンドラ FUN_00526080@0x00526080 [Actor:type6:必須] →
            // worker FUN_00510960 は「対象アクターに対する」好感度を返す。
            // 引数の対象を無視していたため、setdisposition と同じ
            // 対象別キーを引くように直す (対象別が無ければ共通キー)。
            let caller = subject.unwrap_or(FormId(0x14));
            if !args.is_empty() {
                let target_ref = get_form_id(&args[0])?;
                let key = format!("{:08X}.disposition.{:08X}", caller.0, target_ref.0);
                if let Some(v) = vm.locals.get(&key).copied() {
                    return Ok(Some(v));
                }
            }
            let key = format!("{:08X}.disposition", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(50.0);
            Ok(Some(val))
        }
        // SetDisposition [TargetRef] [Value]
        // 好感度を設定
        "setdisposition" => {
            if args.len() >= 2 {
                let target_ref = get_form_id(&args[0])?;
                let val = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!(
                    "{:08X}.disposition.{:08X}",
                    subject.unwrap_or(FormId(0x14)).0,
                    target_ref.0
                );
                vm.locals.insert(key, val);
            }
            Ok(Some(0.0))
        }
        // ModDisposition [TargetRef] [Delta]
        // 好感度を加算
        "moddisposition" => {
            if args.len() >= 2 {
                let target_ref = get_form_id(&args[0])?;
                let delta = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!(
                    "{:08X}.disposition.{:08X}",
                    subject.unwrap_or(FormId(0x14)).0,
                    target_ref.0
                );
                let cur = vm.locals.get(&key).copied().unwrap_or(50.0);
                vm.locals.insert(key, cur + delta);
            }
            Ok(Some(0.0))
        }

        // FUN_GetSleeping = 49
        // 睡眠状態判定 (0: 起きている, 1: 睡眠中, 2: 睡眠中かつ目覚め不能)
        "getsleeping" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.sleeping", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsSneaking = 286
        // スニーク中判定
        "issneaking" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.sneaking", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsRunning = 287
        // 走行中判定
        "isrunning" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.running", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsMoving = 25
        // 移動中判定
        "ismoving" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.moving", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsTurning = 26
        // 正典: ハンドラ FUN_0052d8b0@0x0052d8b0 → worker FUN_00513170。
        // 他の状態判定と同じく locals の turning キーを読む。
        "isturning" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.turning", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsWeaponOut = 101
        // 武器を構えているか判定
        "isweaponout" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.weaponout", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // SetWeaponOut: 正典 ScriptFunction 表に SetWeaponOut は無い
        // (あるのは IsWeaponOut = 101 のみ)。未同定・シーム。
        // 武器の構え状態を設定
        "setweaponout" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let flag = if !args.is_empty() {
                vm.eval_ast_expr(&args[0], subject)?
            } else {
                1.0
            };
            let key = format!("{:08X}.weaponout", caller.0);
            vm.locals.insert(key, flag);
            println!("[Script] SetWeaponOut: Target {:?}, Out: {}", caller, flag);
            Ok(Some(0.0))
        }
        // FUN_GetKnockedState = 107
        // ノックダウン/転倒状態コード (0: 通常, 1: 転倒中, 2: 仰向け, 3: 起き上がり中)
        "getknockedstate" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.knockedstate", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetWeaponAnimType = 108
        // 正典: ハンドラ FUN_00527d80@0x00527d80 → worker FUN_00510f70 が
        // 装備武器のアニメーション種別を返す。固定値ではなく
        // locals の weaponanimtype キーを読む。
        "getweaponanimtype" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.weaponanimtype", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsGuard = 125
        // 衛兵NPC判定
        "isguard" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.isguard", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetWalkSpeed = 142
        // 正典: ハンドラ FUN_00528200@0x00528200 → worker FUN_0050f1f0 が
        // アクターの実歩行速度を返す。
        // 未同定・シーム: 実速度データは VM に接続されておらず
        // (範囲外・要別レーン)、現行の 100.0 は仮値。
        "getwalkspeed" => Ok(Some(100.0)),
        // FUN_GetIsCreature = 64
        // クリーチャー判定
        "getiscreature" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.iscreature", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetIsCreatureType = 438
        // 正典: ハンドラ FUN_00525660@0x00525660 [Integer:type1:必須] →
        // worker FUN_00510330 は引数の種別値とアクターの種別を比較する。
        // 引数を無視して 0 固定だったため、locals の creaturetype と比較する。
        "getiscreaturetype" => {
            if !args.is_empty() {
                let want = vm.eval_ast_expr(&args[0], subject)?;
                let caller = subject.unwrap_or(FormId(0x14));
                let key = format!("{:08X}.creaturetype", caller.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(if cur == want { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // FUN_IsActorEvil = 313
        // 正典: ハンドラ FUN_0052b760@0x0052b760 → worker FUN_005127f0
        // (カルマ/アライメント由来の悪判定)。locals の actorevil を読む。
        "isactorevil" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.actorevil", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsActorAVictim = 314
        // 正典: ハンドラ FUN_0052b780@0x0052b780 → worker FUN_00512890。
        // locals の actoravictim を読む。
        "isactoravictim" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.actoravictim", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetIsPlayableRace = 254
        // 正典: ハンドラ FUN_00525720@0x00525720 → worker FUN_00510490 は
        // ベースの種族がプレイ可能か判定する。GetIsPlayable という名前は
        // 正典表に無い。
        // 未同定・シーム: 種族データ未接続 (範囲外・要別レーン)、1.0 は仮値。
        "getisplayable" | "getisplayablerace" => Ok(Some(1.0)),
        // FUN_GetIsVoiceType = 427
        // 音声タイプ一致判定
        "getisvoicetype" => {
            if !args.is_empty() {
                let voice_id = get_form_id(&args[0])?;
                let caller = subject.unwrap_or(FormId(0x14));
                let key = format!("{:08X}.voicetype", caller.0);
                if let Some(&v) = vm.locals.get(&key) {
                    return Ok(Some(if v as u32 == voice_id.0 { 1.0 } else { 0.0 }));
                }
            }
            Ok(Some(0.0))
        }
        // FUN_GetLineOfSight = 27
        // 正典: ハンドラ FUN_00523370@0x00523370
        // [ObjectReferenceID:type4:必須] → worker FUN_00515850 が実 LOS 判定。
        // 未同定・シーム: LOS 判定はエンジン側に接続されておらず
        // (範囲外・要別レーン)、現行の 1.0 固定は仮値。
        // なお GetLOS という名前は正典表に無い (正典名は GetLineOfSight)。
        "getlineofsight" | "getlos" => {
            if !args.is_empty() {
                let _target_ref = get_form_id(&args[0])?;
            }
            Ok(Some(1.0))
        }
        // FUN_GetDetected = 45
        // 対象を探知しているか判定
        "getdetected" => {
            if !args.is_empty() {
                let _target_ref = get_form_id(&args[0])?;
            }
            Ok(Some(0.0))
        }
        // FUN_GetDetectionLevel = 180
        // 探知レベル取得 (0: 未検知, 1: 警戒, 2: 捜索, 3: 発見)
        "getdetectionlevel" => {
            if !args.is_empty() {
                let _target_ref = get_form_id(&args[0])?;
            }
            Ok(Some(0.0))
        }
        // FUN_GetShouldAttack = 66
        // 攻撃すべきか判定
        "getshouldattack" => Ok(Some(0.0)),
        // Dismount: 正典 ScriptFunction 表 (FO3) に Dismount は無い
        // (騎乗自体が FO3 に無い Oblivion 由来名)。未同定・シーム。
        "dismount" => {
            let caller = subject.unwrap_or(FormId(0x14));
            println!("[Script] Dismount: Target {:?}", caller);
            Ok(Some(0.0))
        }
        // FUN_IsRidingHorse = 327
        // 乗馬中判定
        "isridinghorse" => Ok(Some(0.0)),
        // FUN_GetActorsInHigh = 557
        // 正典: ハンドラ FUN_00530380@0x00530380 → worker FUN_00514400 は
        // グローバル DAT_0108c3f4 (ハイプロセス中アクター数) をそのまま返す。
        // 未同定・シーム: その実数は VM に接続されておらず
        // (範囲外・要別レーン)、現行の 1.0 固定は仮値。
        "getactorsinhigh" => Ok(Some(1.0)),
        // FUN_GetIgnoreFriendlyHits = 338
        // 味方誤射無視フラグ取得
        "getignorefriendlyhits" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.ignorefriendlyhits", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // SetIgnoreFriendlyHits [0/1]
        // 味方誤射無視フラグ設定
        "setignorefriendlyhits" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let flag = if !args.is_empty() {
                vm.eval_ast_expr(&args[0], subject)?
            } else {
                1.0
            };
            let key = format!("{:08X}.ignorefriendlyhits", caller.0);
            // 正典 FUN_0052bb90 は value!=0 を bool として渡すため 0/1 に正規化
            vm.locals.insert(key, if flag != 0.0 { 1.0 } else { 0.0 });
            Ok(Some(0.0))
        }
        // FUN_IsPlayersLastRiddenHorse = 339
        // プレイヤーが最後に乗った馬か判定
        "isplayerslastriddenhorse" => Ok(Some(0.0)),
        // FUN_GetTimeDead = 361
        // 死亡経過時間を取得
        "gettimedead" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.timedead", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetCauseofDeath = 397
        // 正典: ハンドラ FUN_00522220@0x00522220 → worker FUN_00512ee0。
        // locals の causeofdeath を読む。
        "getcauseofdeath" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.causeofdeath", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsLimbGone = 398
        // 正典: ハンドラ FUN_00522240@0x00522240 [Integer:type1:必須] →
        // worker FUN_00512f50 は引数の部位の欠損を判定する。
        // 引数を無視していたため、部位別 locals キーを読む。
        "islimbgone" => {
            if !args.is_empty() {
                let limb = vm.eval_ast_expr(&args[0], subject)? as u32;
                let caller = subject.unwrap_or(FormId(0x14));
                let key = format!("{:08X}.limbgone.{}", caller.0, limb);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_HasFriendDisposition = 403
        // 正典: ハンドラ FUN_005222c0@0x005222c0 → worker FUN_00513000。
        // 未同定・シーム: 好感度計算はエンジン側 (範囲外・要別レーン)、
        // 現行の 1.0 固定は仮値。
        "hasfrienddisposition" => Ok(Some(1.0)),
        // FUN_IsKiller = 409
        // 正典: ハンドラ FUN_0052d4e0@0x0052d4e0 [Actor:type6:必須] →
        // worker FUN_00513050 は引数アクターを殺したか判定する。
        // 引数を無視していたため、対象別 locals キーを読む。
        "iskiller" => {
            if !args.is_empty() {
                let victim = get_form_id(&args[0])?;
                let caller = subject.unwrap_or(FormId(0x14));
                let key = format!("{:08X}.killer.{:08X}", caller.0, victim.0);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_IsKillerObject = 410
        // 正典: ハンドラ FUN_0052d540@0x0052d540 [Form List:type37:必須] →
        // worker FUN_00515680。引数を無視していたため対象別 locals を読む。
        "iskillerobject" => {
            if !args.is_empty() {
                let list = get_form_id(&args[0])?;
                let caller = subject.unwrap_or(FormId(0x14));
                let key = format!("{:08X}.killerobject.{:08X}", caller.0, list.0);
                let val = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(val));
            }
            Ok(Some(0.0))
        }
        // FUN_GetKillingBlowLimb = 496
        // 正典: ハンドラ FUN_005222a0@0x005222a0 → worker FUN_00512f90。
        // locals の killingblowlimb を読む。
        "getkillingblowlimb" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.killingblowlimb", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetConcussed = 489
        // 正典: ハンドラ FUN_0052f660@0x0052f660 → worker FUN_00513b90
        // (引数は部位インデックス)。locals の concussed を読む。
        "getconcussed" => {
            let caller = subject.unwrap_or(FormId(0x14));
            let key = format!("{:08X}.concussed", caller.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsCombatTarget = 515
        // 正典: ハンドラ FUN_0052fb20@0x0052fb20 [Actor:type6:必須] →
        // worker FUN_00513e70 は引数アクターの戦闘対象が自分か判定する。
        // ai_combat.rs と同じ combattarget キー (対象参照 ID) で比較する。
        "iscombattarget" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let caller = subject.unwrap_or(FormId(0x14));
                let key = format!("{:08X}.combattarget", caller.0);
                let ct = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(if ct == other_ref.0 as f32 { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // FUN_IsInCriticalStage = 531
        // 正典: ハンドラ FUN_0052ff00@0x0052ff00 [CriticalStage:type55:必須]
        // → worker FUN_00512420 は引数の段階と現在の段階を比較する。
        // 引数を無視していたため、locals の criticalstage と比較する。
        "isincriticalstage" => {
            if !args.is_empty() {
                let want = vm.eval_ast_expr(&args[0], subject)?;
                let caller = subject.unwrap_or(FormId(0x14));
                let key = format!("{:08X}.criticalstage", caller.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(if cur == want { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // PlayGroup (正典 ScriptFunction テーブル index 19、引数は
        // [アニメーショングループ, フラグ])。対象参照の
        // NiControllerManager 内蔵シーケンスを再生する命令であり、
        // SCDA 経路 (scda.rs idx 19) と同一の接続点
        // `ScriptVm::queue_playgroup` へ積む。テキスト経路では
        // 第 1 引数はグループ名の字面 (例: `playgroup forward 0`) で
        // 来るため変数名/文字列をそのまま使い、数値で来た場合は
        // SCDA と同じ列挙解釈 (3=Forward, 4=Backward) を適用する。
        // 第 2 引数 (フラグ) は SCDA 経路でも再生先の決定に使われない。
        // 実データの使用箇所: INFO 開始/終了スクリプト (遺伝子
        // プロジェクターの昇降、クレーン、橋、ポッド) 等 9 件。
        "playgroup" => {
            if let (Some(target), Some(g)) = (subject, args.first()) {
                match g {
                    Expr::Variable(v) => vm.queue_playgroup(target, v),
                    Expr::String(s) => vm.queue_playgroup(target, s),
                    Expr::Number(n) => {
                        let name = match *n as i32 {
                            3 => "Forward".to_string(),
                            4 => "Backward".to_string(),
                            other => format!("Group{other}"),
                        };
                        vm.playgroup_queue.push((target, name));
                    }
                    _ => {}
                }
            }
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// アクター関連オペコードの実行テスト
    #[test]
    fn test_actor_opcodes_extended() {
        let mut vm = ScriptVm::new();
        let actor = FormId(0x1000);

        // ゴースト属性のテスト
        assert_eq!(
            execute("getisghost", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute("setghost", &[Expr::Number(1.0)], Some(actor), &mut vm).unwrap();
        assert_eq!(
            execute("getisghost", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("getghost", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );

        // 不死（Essential）判定のテスト
        assert_eq!(
            execute("isessential", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute(
            "setessential",
            &[Expr::Number(actor.0 as f32), Expr::Number(1.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("isessential", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );

        // アクター、子供、チームメイト判定
        assert_eq!(
            execute("isactor", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("ischild", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("isplayerteammate", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );

        // 好感度（Disposition）のテスト
        assert_eq!(
            execute("getdisposition", &[], Some(actor), &mut vm).unwrap(),
            Some(50.0)
        );
        let target_npc = FormId(0x2000);
        execute(
            "setdisposition",
            &[Expr::Number(target_npc.0 as f32), Expr::Number(75.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        execute(
            "moddisposition",
            &[Expr::Number(target_npc.0 as f32), Expr::Number(10.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();

        // 状態判定（睡眠、スニーク、走行、移動、武器構え）
        assert_eq!(
            execute("getsleeping", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("issneaking", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("isrunning", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("ismoving", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("isweaponout", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute("setweaponout", &[Expr::Number(1.0)], Some(actor), &mut vm).unwrap();
        assert_eq!(
            execute("isweaponout", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );

        // 誤射無視フラグ
        assert_eq!(
            execute("getignorefriendlyhits", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        execute(
            "setignorefriendlyhits",
            &[Expr::Number(1.0)],
            Some(actor),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getignorefriendlyhits", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );

        // その他の判定
        assert_eq!(
            execute("getknockedstate", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("isguard", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
        assert_eq!(
            execute("getisplayable", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("getactorsinhigh", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("hasfrienddisposition", &[], Some(actor), &mut vm).unwrap(),
            Some(1.0)
        );
        assert_eq!(
            execute("iscombattarget", &[], Some(actor), &mut vm).unwrap(),
            Some(0.0)
        );
    }
}
