pub mod actor;
pub mod blk52_handlers;
pub mod blk52_eval_handlers;
pub mod blk52_eval_handlers2;
pub mod blk52_eval_handlers3;
pub mod blk52_handlers2;
pub mod ai_combat;
pub mod console_cmds;
pub mod control;
pub mod coverage;
pub mod dialogue;
pub mod item;
pub mod magic;
pub mod math;
pub mod movement;
pub mod quest;
pub mod requests;
pub mod state;
pub mod stats;
pub mod worldcmds;

use crate::parser::Expr;
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

/// スクリプト組み込み関数およびコマンドの総合ディスパッチャ。
/// 参照元: eferences/openmw/components/esm4/script.hpp
///
/// ディスパッチ完全性メモ (2026-12-14 再調査):
/// - 正典 (Fallout3.exe) のコマンド/条件関数は登録テーブル経由で一意に
///   引かれ、1 関数に複数の本体は存在しない。本ディスパッチャはモジュール
///   順の先勝ち方式のため、同名コマンドの重複登録があると後続モジュールの
///   実装が到達不能になる。quest.rs / state.rs については重複を棚卸しし、
///   state.rs 側の定数スタブ重複 12 件を削除して movement.rs /
///   ai_combat.rs / item.rs の正規実装へ到達可能にした (state.rs 冒頭参照)。
///   残る重複は HasLoaded3D のみで、state.rs / magic.rs とも同一の
///   定数 1.0 スタブ (未同定・シーム) のため挙動差は無い。
/// - blk52_* モジュール群はアドレス単位の移植ユニットで execute() を
///   持たず、名前ディスパッチには参加しない (宣言のみ)。
/// - 未登録コマンドは Ok(None) を返し、呼び出し側 (ast_vm.rs) の
///   フォールバックに委ねる。正典では未登録コマンドは存在しないため、
///   None は「このモジュール群に未実装」の印である。
pub fn dispatch(
    cmd: &str,
    args: &[Expr],
    subject_id: Option<FormId>,
    vm: &mut ScriptVm,
) -> Result<Option<f32>, ScriptError> {
    let lower_cmd = cmd.to_ascii_lowercase();

    if let Some(res) = actor::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = item::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = quest::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = state::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = math::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = stats::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = magic::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = control::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = movement::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = dialogue::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = ai_combat::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    // スクリプト被覆拡大モジュール群 (S-TP / blk52 バーンダウン)。
    // 既存モジュールの正規実装を横取りしないよう、ディスパッチの
    // 最後に置く (重複名は各モジュール側で持たない)。
    if let Some(res) = coverage::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = worldcmds::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = requests::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }
    if let Some(res) = console_cmds::execute(&lower_cmd, args, subject_id, vm)? {
        return Ok(Some(res));
    }

    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opcode_dispatch_all_11_modules() {
        let mut vm = ScriptVm::new();
        let player = FormId(0x14);
        let quest_id = FormId(0x1000);
        let item_id = FormId(0x0000000F); // Caps
        let door_id = FormId(0x2000);
        let perk_id = FormId(0x3000);

        // 1. Math
        assert_eq!(dispatch("iswin32", &[], None, &mut vm).unwrap(), Some(1.0));
        assert_eq!(dispatch("isps3", &[], None, &mut vm).unwrap(), Some(0.0));
        // GetSecondsPassed は固定値ではなく VM の delta_time を返す
        // (本体 FUN_0050ef00 はフレーム経過秒数の大域値を返す。固定 1/60 は
        // 旧実装の発明で、2026-12-14 再調査で math.rs 側を正典準拠へ修正済み)。
        // 既定値 (0.016) とも 1/60 とも違う値を入れて追従を確認する。
        vm.delta_time = 0.025;
        assert_eq!(
            dispatch("getsecondspassed", &[], None, &mut vm).unwrap(),
            Some(0.025)
        );
        dispatch(
            "setglobalvalue",
            &[Expr::Variable("myglob".into()), Expr::Number(42.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getglobalvalue",
                &[Expr::Variable("myglob".into())],
                None,
                &mut vm
            )
            .unwrap(),
            Some(42.0)
        );

        // 2. Item
        dispatch(
            "additem",
            &[Expr::Number(item_id.0 as f32), Expr::Number(100.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getitemcount",
                &[Expr::Number(item_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(100.0)
        );
        assert_eq!(
            dispatch("getgold", &[], Some(player), &mut vm).unwrap(),
            Some(100.0)
        );

        // 3. Quest
        dispatch(
            "setstage",
            &[Expr::Number(quest_id.0 as f32), Expr::Number(10.0)],
            None,
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getstage",
                &[Expr::Number(quest_id.0 as f32)],
                None,
                &mut vm
            )
            .unwrap(),
            Some(10.0)
        );
        assert_eq!(
            dispatch(
                "getstagedone",
                &[Expr::Number(quest_id.0 as f32), Expr::Number(10.0)],
                None,
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );

        // 4. State
        dispatch("disable", &[], Some(door_id), &mut vm).unwrap();
        assert_eq!(
            dispatch("getdisabled", &[], Some(door_id), &mut vm).unwrap(),
            Some(1.0)
        );
        dispatch("enable", &[], Some(door_id), &mut vm).unwrap();
        assert_eq!(
            dispatch("getdisabled", &[], Some(door_id), &mut vm).unwrap(),
            Some(0.0)
        );

        // 5. Actor
        assert_eq!(
            dispatch("getissex", &[Expr::Number(0.0)], Some(player), &mut vm).unwrap(),
            Some(1.0)
        );
        // GetDistance は locals の実座標から実距離を計算する
        // (正典 FUN_0050eb80 が 2 参照間の実距離を返す。固定値 500.0 の
        // スタブは正典に無く、再調査で actor.rs 側を実座標化済み)。
        // 両端点に位置を記録し、実距離が 500.0 になることを確認する。
        vm.locals.insert("00000014.pos.x".into(), 0.0);
        vm.locals.insert("00000014.pos.y".into(), 0.0);
        vm.locals.insert("00000014.pos.z".into(), 0.0);
        vm.locals.insert("00002000.pos.x".into(), 300.0);
        vm.locals.insert("00002000.pos.y".into(), 400.0);
        vm.locals.insert("00002000.pos.z".into(), 0.0);
        assert_eq!(
            dispatch(
                "getdistance",
                &[Expr::Number(door_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(500.0)
        );
        // 位置の無い (未ロードの) 参照との距離は原典 FUN_004edbf0 の
        // 初期値 FLT_MAX であり 0 ではない (MS02Battle スパム対策)。
        assert_eq!(
            dispatch(
                "getdistance",
                &[Expr::Number(629145.0)], // 0x00099999: 位置の無い参照
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(f32::MAX)
        );

        // 6. Stats (GetAV, SetAV, ModAV, HealthPercentage)
        dispatch(
            "setav",
            &[Expr::Variable("strength".into()), Expr::Number(8.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getav",
                &[Expr::Variable("strength".into())],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(8.0)
        );
        dispatch(
            "modav",
            &[Expr::Variable("strength".into()), Expr::Number(2.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getav",
                &[Expr::Variable("strength".into())],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(10.0)
        );
        assert_eq!(
            dispatch("gethealthpercentage", &[], Some(player), &mut vm).unwrap(),
            Some(1.0)
        );

        // 7. Magic (AddPerk, HasPerk, RemovePerk)
        assert_eq!(
            dispatch(
                "hasperk",
                &[Expr::Number(perk_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );
        dispatch(
            "addperk",
            &[Expr::Number(perk_id.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "hasperk",
                &[Expr::Number(perk_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(1.0)
        );
        dispatch(
            "removeperk",
            &[Expr::Number(perk_id.0 as f32)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "hasperk",
                &[Expr::Number(perk_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(0.0)
        );

        // 8. Control (DisablePlayerControls, EnablePlayerControls)
        dispatch("disableplayercontrols", &[], None, &mut vm).unwrap();
        assert_eq!(
            dispatch("getplayercontrolsdisabled", &[], None, &mut vm).unwrap(),
            Some(1.0)
        );
        dispatch("enableplayercontrols", &[], None, &mut vm).unwrap();
        assert_eq!(
            dispatch("getplayercontrolsdisabled", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );

        // 9. Movement (SetPos, GetPos, SetAngle, GetAngle)
        dispatch(
            "setpos",
            &[Expr::Variable("x".into()), Expr::Number(1234.5)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getpos",
                &[Expr::Variable("x".into())],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(1234.5)
        );
        dispatch(
            "setangle",
            &[Expr::Variable("z".into()), Expr::Number(90.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getangle",
                &[Expr::Variable("z".into())],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(90.0)
        );

        // 10. Dialogue (Say, IsTalking)
        dispatch(
            "say",
            &[Expr::Variable("TestTopic".into())],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch("istalking", &[], Some(player), &mut vm).unwrap(),
            Some(1.0)
        );

        // 11. AI Combat (SetPlayerTeammate, GetPlayerTeammate, SetFactionRank, GetFactionRank, CrimeGold)
        dispatch(
            "setplayerteammate",
            &[Expr::Number(1.0)],
            Some(door_id),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch("getplayerteammate", &[], Some(door_id), &mut vm).unwrap(),
            Some(1.0)
        );
        let fac_id = FormId(0x4000);
        dispatch(
            "setfactionrank",
            &[Expr::Number(fac_id.0 as f32), Expr::Number(3.0)],
            Some(player),
            &mut vm,
        )
        .unwrap();
        assert_eq!(
            dispatch(
                "getfactionrank",
                &[Expr::Number(fac_id.0 as f32)],
                Some(player),
                &mut vm
            )
            .unwrap(),
            Some(3.0)
        );
        dispatch("setcrimegold", &[Expr::Number(500.0)], None, &mut vm).unwrap();
        assert_eq!(
            dispatch("getcrimegold", &[], None, &mut vm).unwrap(),
            Some(500.0)
        );
        dispatch("payfine", &[], None, &mut vm).unwrap();
        assert_eq!(
            dispatch("getcrimegold", &[], None, &mut vm).unwrap(),
            Some(0.0)
        );
    }
}
