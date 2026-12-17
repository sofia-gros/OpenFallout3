//! # トランスフォーム・位置・セル・空間関連スクリプト関数
//! 参照元: references/openmw/components/esm4/script.hpp:6, 8, 10, 11, 32, 67, 310
//!
//! 再調査 (2026-12-14, reinv-parts/part-aicombat-movement.md):
//! 正典は Fallout3.exe v1.7.0.3 の ScriptFunction テーブル (VA 0xF54B78,
//! stride 0x28, exe 実データから抽出) と f3_decomp のハンドラ本体。
//! 各分岐の DOC に正典の関数名・アドレスを明記した。実オブジェクトの
//! 位置・セル等の状態は ScriptVm に存在しないため、その部分は vm.locals
//! 代替のままである (範囲外・要別レーンとして報告書に記録)。

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

/// 参照の記録済み位置 (locals の `"{:08X}.pos.x/y/z"`) を返す。
///
/// 原典の配置参照は常に 3 次元座標を持つため、3 軸そろって初めて
/// 位置とみなす (部分記録は位置ではない)。位置が無い = 未ロードの
/// 参照であり、距離計算では原典どおり「位置なし」として扱う。
pub(crate) fn ref_position(vm: &ScriptVm, id: FormId) -> Option<[f32; 3]> {
    let x = vm.locals.get(&format!("{:08X}.pos.x", id.0)).copied()?;
    let y = vm.locals.get(&format!("{:08X}.pos.y", id.0)).copied()?;
    let z = vm.locals.get(&format!("{:08X}.pos.z", id.0)).copied()?;
    Some([x, y, z])
}

/// 2 参照間の距離 (正典 FUN_0051e2f0 → FUN_0050eb80 → FUN_004edbf0)。
///
/// FUN_004edbf0 (f3blk_004e0000_o2.cpp) は戻り値を
/// DAT_00dcdb90 = FLT_MAX (3.4028235e38, exe 実データで確認) で
/// 初期化し、両参照が比較可能な空間 (同一セル、または同一の
/// 非ゼロ ワールドスペース) に位置する場合にだけ実距離
/// (FUN_004e7e00 のユークリッド長) で上書きする。位置の無い
/// (未ロードの) 参照との距離は FLT_MAX のままであり、0 には
/// ならない。FUN_0050eb80 も参照が null なら結果を書かない。
///
/// 旧実装は未記録の座標を 0.0 と読んでいたため、未ロード参照
/// 同士の距離が 0 になり、`player.getDistance xMS02BattleCenter
/// < 3500` のようなゲートがどこにいても成立していた
/// (MS02Battle の SayTo スパムの根本原因)。テキスト経路・
/// SCDA 経路 (scda.rs の GetDistance アーム) で共有する。
pub(crate) fn distance_between_refs(vm: &ScriptVm, a: FormId, b: FormId) -> f32 {
    let (Some(pa), Some(pb)) = (ref_position(vm, a), ref_position(vm, b)) else {
        return f32::MAX;
    };
    // セル / ワールドスペースが両方記録され食い違う場合は FLT_MAX
    // (FUN_004edbf0 のセル同一性・ワールドスペース同一性検査)。
    let cell_a = vm.locals.get(&format!("{:08X}.cell", a.0)).copied();
    let cell_b = vm.locals.get(&format!("{:08X}.cell", b.0)).copied();
    if let (Some(c1), Some(c2)) = (cell_a, cell_b) {
        if c1 != c2 {
            return f32::MAX;
        }
    }
    let ws_a = vm.locals.get(&format!("{:08X}.worldspace", a.0)).copied();
    let ws_b = vm.locals.get(&format!("{:08X}.worldspace", b.0)).copied();
    if let (Some(w1), Some(w2)) = (ws_a, ws_b) {
        if w1 != w2 {
            return f32::MAX;
        }
    }
    let dx = pa[0] - pb[0];
    let dy = pa[1] - pb[1];
    let dz = pa[2] - pb[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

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
        // FUN_GetPos = 6
        // GetPos [X/Y/Z]
        "getpos" => {
            if !args.is_empty() {
                let axis = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    _ => "x".to_string(),
                };
                let key = format!("{:08X}.pos.{}", target.0, axis);
                let pos = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(pos));
            }
            Ok(Some(0.0))
        }
        // SetPos [X/Y/Z] [Value]
        "setpos" => {
            if args.len() >= 2 {
                let axis = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    _ => "x".to_string(),
                };
                let val = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.pos.{}", target.0, axis);
                vm.locals.insert(key, val);
            }
            Ok(Some(0.0))
        }
        // FUN_GetAngle = 8
        // GetAngle [X/Y/Z]
        "getangle" => {
            if !args.is_empty() {
                let axis = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    _ => "z".to_string(),
                };
                let key = format!("{:08X}.angle.{}", target.0, axis);
                let angle = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(angle));
            }
            Ok(Some(0.0))
        }
        // SetAngle [X/Y/Z] [Value]
        "setangle" => {
            if args.len() >= 2 {
                let axis = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    _ => "z".to_string(),
                };
                let val = vm.eval_ast_expr(&args[1], subject)?;
                let key = format!("{:08X}.angle.{}", target.0, axis);
                vm.locals.insert(key, val);
            }
            Ok(Some(0.0))
        }
        // FUN_GetStartingPos = 10
        // 正典 FUN_00522a30 -> FUN_0050ed80: 配置時の開始位置
        // (ExtraStartingPosition, v92) の軸成分を返す。VM には開始位置
        // データが一切書き込まれないため、この分岐は未接続シーム
        // (常に 0)。範囲外・要別レーン (報告書参照)。
        "getstartingpos" => {
            if !args.is_empty() {
                let axis = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    _ => "x".to_string(),
                };
                let key = format!("{:08X}.startpos.{}", target.0, axis);
                let pos = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(pos));
            }
            Ok(Some(0.0))
        }
        // FUN_GetStartingAngle = 11
        // 正典 FUN_00522af0 -> FUN_0050ee00: 開始角度 (v91) に
        // 57.2957763671875 (DAT_00dcd110, exe 実データで確認) を掛けて返す。
        // GetStartingPos と同じく未接続シーム (常に 0)。範囲外・要別レーン。
        "getstartingangle" => {
            if !args.is_empty() {
                let axis = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    _ => "z".to_string(),
                };
                let key = format!("{:08X}.startangle.{}", target.0, axis);
                let angle = vm.locals.get(&key).copied().unwrap_or(0.0);
                return Ok(Some(angle));
            }
            Ok(Some(0.0))
        }
        // FUN_GetInCell = 67
        // GetInCell [CellFormID/EDID]
        // 正典 FUN_00525340 -> FUN_005100c0 (f3blk_00500000_o2.cpp): 比較は
        // FormID ではなくセル名の前方一致 (_strnicmp, 引数セルの名前の
        // 長さ分)。セル名 = EDID であることは実データで確定した
        // (引数セル Vault101 0x0001E7FC の FULL は
        // "Dummy cell for GetInCell" で、EDID の前方一致でのみ
        // CG04Script の `player.getInCell Vault101` が Vault101d 等で
        // 成立する)。ScriptVm::cell_name_matches が共有実装。
        "getincell" => {
            if !args.is_empty() {
                let cell_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.cell", target.0);
                let cur_cell = vm.locals.get(&key).copied().map(|c| FormId(c as u32));
                return Ok(Some(match cur_cell {
                    Some(cur) if vm.cell_name_matches(cur, cell_id) => 1.0,
                    _ => 0.0,
                }));
            }
            Ok(Some(0.0))
        }
        // FUN_GetIsInSameCell = 32
        // 正典の名前は GetInSameCell (idx 32, FUN_005254e0 -> FUN_00510040)。
        // "GetIsInSameCell" は正典テーブルに無い移植側の名前で、互換のため
        // 両方を受ける。正典は引数必須で、親セルの同一性を比較する。
        "getisinsamecell" | "getinsamecell" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let key1 = format!("{:08X}.cell", target.0);
                let key2 = format!("{:08X}.cell", other_ref.0);
                let cell1 = vm.locals.get(&key1).copied().unwrap_or(0.0);
                let cell2 = vm.locals.get(&key2).copied().unwrap_or(0.0);
                return Ok(Some(if cell1 == cell2 { 1.0 } else { 0.0 }));
            }
            // 引数なしは正典では引数抽出に失敗してコマンドが失敗する。
            // 旧実装の既定 1.0 は発明のため 0.0 に修正。
            Ok(Some(0.0))
        }
        // FUN_GetInWorldspace = 310
        // GetInWorldspace [WorldspaceID]
        "getinworldspace" => {
            if !args.is_empty() {
                let ws_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.worldspace", target.0);
                let cur_ws = vm.locals.get(&key).copied().map(|w| FormId(w as u32));
                return Ok(Some(if cur_ws == Some(ws_id) { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // PositionCell [X] [Y] [Z] [AngleZ] [CellID]
        // 注意: 正典の ScriptFunction テーブル (VA 0xF54B78) にも
        // コンソール表にも "PositionCell" は存在しない (Oblivion の
        // コマンド)。未同定・シームとして存置 (削除は要別レーン)。
        "positioncell" => {
            if args.len() >= 5 {
                // get_form_id クロージャは vm を不変借用するため、
                // eval_ast_expr (&mut) より前に解決しておく。
                let cell_id = get_form_id(&args[4])?;
                let x = vm.eval_ast_expr(&args[0], subject)?;
                let y = vm.eval_ast_expr(&args[1], subject)?;
                let z = vm.eval_ast_expr(&args[2], subject)?;
                let az = vm.eval_ast_expr(&args[3], subject)?;
                vm.locals.insert(format!("{:08X}.pos.x", target.0), x);
                vm.locals.insert(format!("{:08X}.pos.y", target.0), y);
                vm.locals.insert(format!("{:08X}.pos.z", target.0), z);
                vm.locals.insert(format!("{:08X}.angle.z", target.0), az);
                vm.locals
                    .insert(format!("{:08X}.cell", target.0), cell_id.0 as f32);
                println!(
                    "[Script] PositionCell: Target {:?} -> ({}, {}, {}) Cell {:?}",
                    target, x, y, z, cell_id
                );
            }
            Ok(Some(0.0))
        }
        // MoveTo [TargetRef] [OffsetX] [OffsetY] [OffsetZ]
        // 参照元: GECK: MoveTo
        "moveto" => {
            if !args.is_empty() {
                let (target_marker, marker_id) = match &args[0] {
                    Expr::Variable(v) => (v.clone(), vm.resolve_form_id(v).ok()),
                    Expr::Number(n) => {
                        let id = FormId(*n as u32);
                        (format!("{:08X}", id.0), Some(id))
                    }
                    _ => return Ok(Some(0.0)),
                };

                println!(
                    "[Script] MoveTo: Target {:?} moved to {}",
                    target, target_marker
                );
                if let Some(marker_id) = marker_id {
                    // 正典 FUN_00528a60 (idx 158 MoveToMarker) -> ワーカー
                    // FUN_00528730 (f3blk_00520000_o2.cpp): 移動先は
                    // 対象の位置 + 任意オフセット (引数2〜4)、角度と所属
                    // セルも対象に合わせる。旧実装はオフセット引数を
                    // 無視していたため適用する。
                    let offsets = [
                        if args.len() >= 2 {
                            vm.eval_ast_expr(&args[1], subject)?
                        } else {
                            0.0
                        },
                        if args.len() >= 3 {
                            vm.eval_ast_expr(&args[2], subject)?
                        } else {
                            0.0
                        },
                        if args.len() >= 4 {
                            vm.eval_ast_expr(&args[3], subject)?
                        } else {
                            0.0
                        },
                    ];
                    for (i, axis) in ["x", "y", "z"].iter().enumerate() {
                        let m_key = format!("{:08X}.pos.{}", marker_id.0, axis);
                        if let Some(&val) = vm.locals.get(&m_key) {
                            let t_key = format!("{:08X}.pos.{}", target.0, axis);
                            vm.locals.insert(t_key, val + offsets[i]);
                        }
                    }
                    for axis in &["x", "y", "z"] {
                        let m_key = format!("{:08X}.angle.{}", marker_id.0, axis);
                        if let Some(&val) = vm.locals.get(&m_key) {
                            let t_key = format!("{:08X}.angle.{}", target.0, axis);
                            vm.locals.insert(t_key, val);
                        }
                    }
                    if let Some(&cell) = vm.locals.get(&format!("{:08X}.cell", marker_id.0)) {
                        vm.locals.insert(format!("{:08X}.cell", target.0), cell);
                    }
                }
                vm.teleport_requests.push((Some(target), target_marker));
            }
            Ok(Some(0.0))
        }
        // MoveToMarker [MarkerRef]
        // 参照元: GECK: MoveToMarker
        "movetomarker" => {
            if !args.is_empty() {
                let (target_marker, marker_id) = match &args[0] {
                    Expr::Variable(v) => (v.clone(), vm.resolve_form_id(v).ok()),
                    Expr::Number(n) => {
                        let id = FormId(*n as u32);
                        (format!("{:08X}", id.0), Some(id))
                    }
                    _ => return Ok(Some(0.0)),
                };

                println!(
                    "[Script] MoveToMarker: Target {:?} moved to {}",
                    target, target_marker
                );
                if let Some(marker_id) = marker_id {
                    // MoveTo と同じ正典ワーカー FUN_00528730: 位置 +
                    // オフセット、角度・所属セルも対象に合わせる。
                    let offsets = [
                        if args.len() >= 2 {
                            vm.eval_ast_expr(&args[1], subject)?
                        } else {
                            0.0
                        },
                        if args.len() >= 3 {
                            vm.eval_ast_expr(&args[2], subject)?
                        } else {
                            0.0
                        },
                        if args.len() >= 4 {
                            vm.eval_ast_expr(&args[3], subject)?
                        } else {
                            0.0
                        },
                    ];
                    for (i, axis) in ["x", "y", "z"].iter().enumerate() {
                        let m_key = format!("{:08X}.pos.{}", marker_id.0, axis);
                        if let Some(&val) = vm.locals.get(&m_key) {
                            let t_key = format!("{:08X}.pos.{}", target.0, axis);
                            vm.locals.insert(t_key, val + offsets[i]);
                        }
                    }
                    for axis in &["x", "y", "z"] {
                        let m_key = format!("{:08X}.angle.{}", marker_id.0, axis);
                        if let Some(&val) = vm.locals.get(&m_key) {
                            let t_key = format!("{:08X}.angle.{}", target.0, axis);
                            vm.locals.insert(t_key, val);
                        }
                    }
                    if let Some(&cell) = vm.locals.get(&format!("{:08X}.cell", marker_id.0)) {
                        vm.locals.insert(format!("{:08X}.cell", target.0), cell);
                    }
                }
                vm.teleport_requests.push((Some(target), target_marker));
            }
            Ok(Some(0.0))
        }
        // FUN_GetDistance = 1
        // GetDistance [TargetRef]
        // 参照元: references/openmw/components/esm4/script.hpp:70 (FUN_GetDistance = 1)
        // 正典の意味論は distance_between_refs に集約した
        // (FUN_0051e2f0 → FUN_0050eb80 → FUN_004edbf0: 位置の無い
        // 参照・セル/ワールドスペース不一致は FLT_MAX)。
        "getdistance" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                return Ok(Some(distance_between_refs(vm, target, other_ref)));
            }
            Ok(Some(0.0))
        }
        // FUN_GetHeadingAngle = 99
        // GetHeadingAngle [TargetRef]
        // 参照元: references/openmw/components/esm4/script.hpp:126 (FUN_GetHeadingAngle = 99)
        "getheadingangle" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let x1 = vm
                    .locals
                    .get(&format!("{:08X}.pos.x", target.0))
                    .copied()
                    .unwrap_or(0.0);
                let y1 = vm
                    .locals
                    .get(&format!("{:08X}.pos.y", target.0))
                    .copied()
                    .unwrap_or(0.0);

                let x2 = vm
                    .locals
                    .get(&format!("{:08X}.pos.x", other_ref.0))
                    .copied()
                    .unwrap_or(0.0);
                let y2 = vm
                    .locals
                    .get(&format!("{:08X}.pos.y", other_ref.0))
                    .copied()
                    .unwrap_or(0.0);

                let dx = x2 - x1;
                let dy = y2 - y1;
                let target_angle_deg = dx.atan2(dy).to_degrees();

                let my_angle_deg = vm
                    .locals
                    .get(&format!("{:08X}.angle.z", target.0))
                    .copied()
                    .unwrap_or(0.0);
                let mut diff = target_angle_deg - my_angle_deg;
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
        // Rotate [Axis] [Speed]
        // 正典 FUN_00522720 (idx 4, f3blk_00520000_o2.cpp): その場で
        // 角度 += speed * FUN_00dc2df0 * DAT_01090bac とし [0, 360) 相当へ
        // 正規化して即時反映する。旧実装は速度を保存するだけで角度が
        // 変わらなかった。係数 FUN_00dc2df0 / DAT_01090bac (時間係数) の
        // 実体は未同定のため、角度反映は未同定・シーム (値は発明しない)。
        "rotate" => {
            if args.len() >= 2 {
                let axis = match &args[0] {
                    Expr::Variable(v) => v.to_ascii_lowercase(),
                    _ => "z".to_string(),
                };
                let speed = vm.eval_ast_expr(&args[1], subject)?;
                vm.locals
                    .insert(format!("{:08X}.rotatespeed.{}", target.0, axis), speed);
                println!(
                    "[Script] Rotate: Target {:?}, Axis {}, Speed {}",
                    target, axis, speed
                );
            }
            Ok(Some(0.0))
        }
        // FastTravel [MarkerRef]
        // 注意: 正典の ScriptFunction テーブルに "FastTravel" は存在しない
        // (あるのは EnableFastTravel idx 273)。ファストトラベル自体は
        // ゲーム側の移動処理で、敵対者近接・発見済み等の制限文字列
        // (sNoFastTravel* 群) が exe にある。この分岐は未同定・シーム
        // として存置する。
        "fasttravel" => {
            if !args.is_empty() {
                let marker_ref = get_form_id(&args[0])?;
                let player = FormId(0x14);
                let px = vm
                    .locals
                    .get(&format!("{:08X}.pos.x", marker_ref.0))
                    .copied()
                    .unwrap_or(0.0);
                let py = vm
                    .locals
                    .get(&format!("{:08X}.pos.y", marker_ref.0))
                    .copied()
                    .unwrap_or(0.0);
                let pz = vm
                    .locals
                    .get(&format!("{:08X}.pos.z", marker_ref.0))
                    .copied()
                    .unwrap_or(0.0);

                vm.locals.insert(format!("{:08X}.pos.x", player.0), px);
                vm.locals.insert(format!("{:08X}.pos.y", player.0), py);
                vm.locals.insert(format!("{:08X}.pos.z", player.0), pz);

                if let Some(&cell) = vm.locals.get(&format!("{:08X}.cell", marker_ref.0)) {
                    vm.locals.insert(format!("{:08X}.cell", player.0), cell);
                }
                println!("[Script] FastTravel to Marker {:?}", marker_ref);
            }
            Ok(Some(0.0))
        }
        // FUN_GetInCellParam = 230
        // GetInCellParam [CellID] [TargetRef]
        // 参照元: references/openmw/components/esm4/script.hpp:195 (FUN_GetInCellParam = 230)
        "getincellparam" => {
            if args.len() >= 2 {
                let cell_id = get_form_id(&args[0])?;
                let other_ref = get_form_id(&args[1])?;
                let key = format!("{:08X}.cell", other_ref.0);
                let cur_cell = vm.locals.get(&key).copied().map(|c| FormId(c as u32));
                // GetInCell と同じく名前前方一致 (FUN_005100c0 系)。
                return Ok(Some(match cur_cell {
                    Some(cur) if vm.cell_name_matches(cur, cell_id) => 1.0,
                    _ => 0.0,
                }));
            }
            Ok(Some(0.0))
        }
        // FUN_GetInZone = 446
        // GetInZone [ZoneID]
        // 参照元: references/openmw/components/esm4/script.hpp:270 (FUN_GetInZone = 446)
        "getinzone" => {
            if !args.is_empty() {
                let zone_id = get_form_id(&args[0])?;
                let key = format!("{:08X}.zone", target.0);
                let cur_zone = vm.locals.get(&key).copied().map(|z| FormId(z as u32));
                return Ok(Some(if cur_zone == Some(zone_id) { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // FUN_IsInInterior = 300
        // 参照元: references/openmw/components/esm4/script.hpp:220 (FUN_IsInInterior = 300)
        "isininterior" => {
            let key = format!("{:08X}.isinterior", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsMoving = 25
        // 正典 FUN_0052d860 -> FUN_00513100: 戻り値は真偽ではなく移動
        // 状態フラグ (FUN_006f58b0 & 15) の優先変換で 0〜4 を返す。
        // VM には移動状態が無いため未接続シーム (保存値/既定 0)。
        // 参照元: references/openmw/components/esm4/script.hpp:80 (FUN_IsMoving = 25)
        "ismoving" => {
            let key = format!("{:08X}.ismoving", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsTurning = 26
        // 正典 FUN_0052d8b0 -> FUN_00513170: フラグ & 0x10 で 1.0、
        // & 0x20 で DAT_00db75d0 (実行時初期化値のため未同定) を返す。
        // VM には移動状態が無いため未接続シーム (保存値/既定 0)。
        // 参照元: references/openmw/components/esm4/script.hpp:81 (FUN_IsTurning = 26)
        "isturning" => {
            let key = format!("{:08X}.isturning", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsRunning = 287
        // 参照元: references/openmw/components/esm4/script.hpp:217 (FUN_IsRunning = 287)
        "isrunning" => {
            let key = format!("{:08X}.isrunning", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsSneaking = 286
        // 参照元: references/openmw/components/esm4/script.hpp:216 (FUN_IsSneaking = 286)
        "issneaking" => {
            let key = format!("{:08X}.issneaking", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetLineOfSight = 27
        // GetLineOfSight [TargetRef]
        // 参照元: references/openmw/components/esm4/script.hpp:82 (FUN_GetLineOfSight = 27)
        "getlineofsight" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                let c1 = vm
                    .locals
                    .get(&format!("{:08X}.cell", target.0))
                    .copied()
                    .unwrap_or(0.0);
                let c2 = vm
                    .locals
                    .get(&format!("{:08X}.cell", other_ref.0))
                    .copied()
                    .unwrap_or(0.0);
                // 正典 FUN_00523370 (idx 27) -> FUN_00515850
                // (f3blk_00500000_o2.cpp): 視線はカメラフラスタム判定と
                // 物理レイキャスト (高さ 75%/50%/25% の 3 点) で判定する。
                // 「同一セルなら 1」というこの代替は相違 (範囲外・要別
                // レーン: 物理/描画状態が必要)。引数なしは正典では抽出
                // 失敗のため、旧実装の既定 1.0 を 0.0 に修正した。
                return Ok(Some(if c1 == c2 { 1.0 } else { 0.0 }));
            }
            Ok(Some(0.0))
        }
        // FUN_GetWalkSpeed = 142
        // 参照元: references/openmw/components/esm4/script.hpp:154 (FUN_GetWalkSpeed = 142)
        "getwalkspeed" => {
            // 正典 FUN_00528200 (idx 142) -> FUN_0050f1f0: アクターの
            // 歩行速度 (FUN_006f5ad0) をそのまま返す。旧実装の既定 100.0
            // は発明のため、未設定時はシームとして 0.0 に修正。
            let key = format!("{:08X}.walkspeed", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsWaterObject = 304
        // 参照元: references/openmw/components/esm4/script.hpp:221 (FUN_IsWaterObject = 304)
        "iswaterobject" => {
            let key = format!("{:08X}.iswaterobject", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsInDangerousWater = 332
        // 参照元: references/openmw/components/esm4/script.hpp:233 (FUN_IsInDangerousWater = 332)
        "isindangerouswater" => {
            let key = format!("{:08X}.isindangerouswater", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_IsPlayerMovingIntoNewSpace = 358
        // 参照元: references/openmw/components/esm4/script.hpp:238 (FUN_IsPlayerMovingIntoNewSpace = 358)
        "isplayermovingintonewspace" => {
            let val = vm
                .locals
                .get("player_moving_into_new_space")
                .copied()
                .unwrap_or(0.0);
            Ok(Some(val))
        }
        // FUN_GetScale = 24
        // 参照元: references/openmw/components/esm4/script.hpp:79 (FUN_GetScale = 24)
        "getscale" => {
            let key = format!("{:08X}.scale", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(1.0);
            Ok(Some(val))
        }
        // SetScale [Scale]
        // 参照元: GECK: SetScale
        "setscale" => {
            if !args.is_empty() {
                let scale = vm.eval_ast_expr(&args[0], subject)?;
                vm.locals.insert(format!("{:08X}.scale", target.0), scale);
                println!("[Script] SetScale: Target {:?}, Scale {}", target, scale);
            }
            Ok(Some(0.0))
        }
        // ModScale [Delta]
        // 参照元: GECK: ModScale
        "modscale" => {
            if !args.is_empty() {
                let delta = vm.eval_ast_expr(&args[0], subject)?;
                let key = format!("{:08X}.scale", target.0);
                let cur = vm.locals.get(&key).copied().unwrap_or(1.0);
                // 正典 FUN_005232c0 (idx 317): 新しいスケール =
                // 現在値 (FUN_004e6d80) + 引数 を [DAT_00dbe1e0, DAT_00dbcbd0]
                // = [0.5, 2.0] (exe 実データで確認) にクランプする。
                // 旧実装はクランプが無かったため追加した。
                vm.locals.insert(key, (cur + delta).clamp(0.5, 2.0));
            }
            Ok(Some(0.0))
        }
        // GetGroundHeight
        // 注意: 正典テーブルに "GetGroundHeight" は存在しない。未同定・
        // シームとして存置 (現在位置 z を返す旧実装は発明)。
        "getgroundheight" => {
            let key = format!("{:08X}.pos.z", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // Look / LookAt [TargetRef]
        // 正典は Look (idx 92, FUN_005267b0, 引数 [ObjectReferenceID]
        // [Integer (任意)]) のみで、"LookAt" という名前はテーブルに無い。
        // 第2引数が 0/省略なら対象を注視リストから外しプロセスへ追加、
        // 非0なら座標注視にする分岐がある (VM 内では未再現・範囲外)。
        "look" | "lookat" => {
            if !args.is_empty() {
                let other_ref = get_form_id(&args[0])?;
                vm.locals
                    .insert(format!("{:08X}.lookat", target.0), other_ref.0 as f32);
                println!(
                    "[Script] LookAt: Target {:?} looking at {:?}",
                    target, other_ref
                );
            }
            Ok(Some(0.0))
        }
        // StopLook / StopLookAt
        // 参照元: GECK: StopLook, StopLookAt
        "stoplook" | "stoplookat" => {
            vm.locals.insert(format!("{:08X}.lookat", target.0), 0.0);
            println!("[Script] StopLookAt: Target {:?}", target);
            Ok(Some(0.0))
        }
        // FUN_IsFacingUp = 106
        // 参照元: references/openmw/components/esm4/script.hpp:130 (FUN_IsFacingUp = 106)
        "isfacingup" => {
            let key = format!("{:08X}.isfacingup", target.0);
            let val = vm.locals.get(&key).copied().unwrap_or(0.0);
            Ok(Some(val))
        }
        // ResetFallPosition
        // 注意: 正典テーブルに "ResetFallPosition" は存在しない (あるのは
        // ResetFallDamageTimer idx 308)。未同定・シームとして存置。
        "resetfallposition" => {
            println!("[Script] ResetFallPosition: Target {:?}", target);
            Ok(Some(0.0))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_movement_opcodes_extended() {
        let mut vm = ScriptVm::new();
        let npc1 = FormId(0x1001);
        let marker = FormId(0x2001);

        // Position & Angle
        execute(
            "setpos",
            &[Expr::Variable("x".into()), Expr::Number(100.0)],
            Some(npc1),
            &mut vm,
        )
        .unwrap();
        execute(
            "setpos",
            &[Expr::Variable("y".into()), Expr::Number(200.0)],
            Some(npc1),
            &mut vm,
        )
        .unwrap();
        execute(
            "setpos",
            &[Expr::Variable("z".into()), Expr::Number(50.0)],
            Some(npc1),
            &mut vm,
        )
        .unwrap();
        execute(
            "setangle",
            &[Expr::Variable("z".into()), Expr::Number(90.0)],
            Some(npc1),
            &mut vm,
        )
        .unwrap();

        assert_eq!(
            execute("getpos", &[Expr::Variable("x".into())], Some(npc1), &mut vm).unwrap(),
            Some(100.0)
        );
        assert_eq!(
            execute(
                "getangle",
                &[Expr::Variable("z".into())],
                Some(npc1),
                &mut vm
            )
            .unwrap(),
            Some(90.0)
        );

        // MoveTo
        execute(
            "setpos",
            &[Expr::Variable("x".into()), Expr::Number(500.0)],
            Some(marker),
            &mut vm,
        )
        .unwrap();
        execute(
            "setpos",
            &[Expr::Variable("y".into()), Expr::Number(200.0)],
            Some(marker),
            &mut vm,
        )
        .unwrap();
        execute(
            "setpos",
            &[Expr::Variable("z".into()), Expr::Number(50.0)],
            Some(marker),
            &mut vm,
        )
        .unwrap();
        execute(
            "moveto",
            &[Expr::Number(marker.0 as f32)],
            Some(npc1),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            execute("getpos", &[Expr::Variable("x".into())], Some(npc1), &mut vm).unwrap(),
            Some(500.0)
        );

        // Distance
        let dist = execute(
            "getdistance",
            &[Expr::Number(marker.0 as f32)],
            Some(npc1),
            &mut vm,
        )
        .unwrap()
        .unwrap();
        assert!(dist < 0.001);

        // Scale
        execute("setscale", &[Expr::Number(1.5)], Some(npc1), &mut vm).unwrap();
        assert_eq!(
            execute("getscale", &[], Some(npc1), &mut vm).unwrap(),
            Some(1.5)
        );
        execute("modscale", &[Expr::Number(0.5)], Some(npc1), &mut vm).unwrap();
        assert_eq!(
            execute("getscale", &[], Some(npc1), &mut vm).unwrap(),
            Some(2.0)
        );
    }
}
