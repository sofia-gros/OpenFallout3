//! スクリプト VM への実位置・所属セルの同期。
//!
//! 原典では参照の位置はシーン上の実位置そのものであり、
//! GetDistance (FUN_0051e2f0 -> FUN_0050eb80 -> FUN_004edbf0、
//! f3blk_00500000_o2.cpp) は 2 参照の現在位置と所属セル/ワールド
//! スペースを読んで距離を返す。GetInCell (FUN_005100c0) も
//! GetParentCell の実セルを読む。本ポートの VM は位置を
//! `"{:08X}.pos.x"` 等の locals キーで保持するが、その書き手は
//! MoveTo 系スクリプト関数しかなく、エンジン側が実位置を供給
//! していなかったため、MoveTo されたことのない参照同士の
//! GetDistance は常に FLT_MAX、GetInCell は未記録 = 0 になっていた
//! (CG02DadSCRIPT の `getDistance player > 250` ゲート、
//! CG04Script の `player.getInCell Vault101` ゲートが実害箇所)。
//!
//! 本モジュールは毎フレーム、シーンアクターとプレイヤーの実位置
//! (と所属セル) を同じキー規約で VM へ供給する。供給は実位置が
//! 常に勝つ原典セマンティクスそのもので、MoveTo の記録を実位置で
//! 上書きしてよい (原典では MoveTo 自体が実位置を動かす)。
//! シーンに無い参照 (他セル等) は従来どおり最後の記録が残る。

use fo3_esm::FormId;
use glam::Vec3;

use crate::renderer_backend::RendererBackend;
use crate::GameState;

/// プレイヤー参照の FormID (原典の固定値)。
const PLAYER_REF: FormId = FormId(0x0000_0014);

impl GameState {
    /// シーンアクターとプレイヤーの実位置・所属セルを VM の
    /// locals へ同期する。AI 評価とスクリプト実行より前に呼ぶ。
    pub fn sync_script_ref_positions(&mut self, scene: &dyn RendererBackend) {
        // 屋内セルでは全アクターの所属セルは現在セルで確定する。
        // 屋外では中心セルの誤帰属を避け、アクターにはセルを書かない
        // (プレイヤーは遷移の性質上つねに中心セルに居る)。
        let interior_cell = self
            .current_cell
            .as_ref()
            .filter(|c| c.is_interior())
            .map(|c| c.form_id);
        let current_cell = self.current_cell.as_ref().map(|c| c.form_id);
        let worldspace = self.current_worldspace_form_id();

        for actor in scene.actors() {
            let id = FormId(actor.form_id);
            let p = actor.world_transform.translation;
            write_pos(&mut self.vm, id, p);
            // 向き (GetHeadingAngle が読む angle.z。正典の方位は
            // 北 (+Y) 基準・時計回り (度) で、読み手 movement.rs の
            // atan2(dx, dy) 規約と一致させる)。
            let fwd = actor.world_transform.rotation * Vec3::Y;
            write_angle(&mut self.vm, id, fwd);
            if let Some(cell) = interior_cell {
                write_cell(&mut self.vm, id, cell);
            }
            if let Some(ws) = worldspace {
                write_worldspace(&mut self.vm, id, ws);
            }
        }

        // プレイヤー: アクター実体があればその足元位置、無ければ
        // カプセル中心 (足元 +64) から逆算する。
        let player_pos = self
            .player
            .player_actor
            .as_ref()
            .map(|a| a.position)
            .unwrap_or_else(|| {
                self.player.character_controller.position - Vec3::new(0.0, 0.0, 64.0)
            });
        write_pos(&mut self.vm, PLAYER_REF, player_pos);
        // プレイヤーの向きはカメラ方位から (コントローラの前方向は
        // (cos yaw, sin yaw)、controller.rs の移動基底と同じ)。
        let cam_yaw = self.player.player_camera.yaw;
        write_angle(
            &mut self.vm,
            PLAYER_REF,
            Vec3::new(cam_yaw.cos(), cam_yaw.sin(), 0.0),
        );
        if let Some(cell) = current_cell {
            write_cell(&mut self.vm, PLAYER_REF, cell);
        }
        if let Some(ws) = worldspace {
            write_worldspace(&mut self.vm, PLAYER_REF, ws);
        }
    }

    /// 現在のワールドスペース FormID (屋外表示中のみ)。
    fn current_worldspace_form_id(&self) -> Option<FormId> {
        let streamer = self.streamer.as_ref()?;
        if streamer.world_edid.is_empty() {
            return None;
        }
        self.master_context
            .edid_map
            .get(&streamer.world_edid)
            .copied()
            .or_else(|| {
                self.master_context
                    .edid_map
                    .iter()
                    .find(|(edid, _)| edid.eq_ignore_ascii_case(&streamer.world_edid))
                    .map(|(_, id)| *id)
            })
    }
}

/// 位置キーを書く (movement.rs の読み手と同じキー規約)。
/// `world_state.ref_positions` へも同期し、`GetHeadingAngle` 等と整合させる。
fn write_pos(vm: &mut fo3_script::ScriptVm, id: FormId, p: Vec3) {
    vm.locals.insert(format!("{:08X}.pos.x", id.0), p.x);
    vm.locals.insert(format!("{:08X}.pos.y", id.0), p.y);
    vm.locals.insert(format!("{:08X}.pos.z", id.0), p.z);
    vm.world_state.ref_positions.insert(id, [p.x, p.y, p.z]);
}

/// 向きキーを書く (北基準・時計回りの度数)。
/// `world_state.ref_angles` へも同期し、`GetHeadingAngle` (idx 99) が実向きを読む。
fn write_angle(vm: &mut fo3_script::ScriptVm, id: FormId, fwd: Vec3) {
    let deg = fwd.x.atan2(fwd.y).to_degrees();
    vm.locals.insert(format!("{:08X}.angle.z", id.0), deg);
    vm.world_state.ref_angles.insert(id, [0.0, 0.0, deg]);
}

/// 所属セルキーを書く。
fn write_cell(vm: &mut fo3_script::ScriptVm, id: FormId, cell: FormId) {
    vm.locals
        .insert(format!("{:08X}.cell", id.0), cell.0 as f32);
}

/// 所属ワールドスペースキーを書く。
fn write_worldspace(vm: &mut fo3_script::ScriptVm, id: FormId, ws: FormId) {
    vm.locals
        .insert(format!("{:08X}.worldspace", id.0), ws.0 as f32);
}
