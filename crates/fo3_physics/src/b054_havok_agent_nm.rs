//! B054: エージェント Nm 機械 (台帳 G031 00a2c5b0)。
//! 両側コレクション形状に対する機械。キーペア全体で比較し、形状抽出は
//! 抽出済みキーキャッシュ (初期値どちらも無効キー) で省略される。
//! 1n 版にある潜在接触/溶接の後処理は無い。

use crate::b054_havok_agent::*;
use crate::b054_havok_agent_core::{
    run_sector_machine, KeyNm, MachineContext, MachineVariant,
};

/// Nm 版の差分フック実装。
pub struct MachineNm;

impl MachineVariant for MachineNm {
    type Key = KeyNm;

    fn extract_shapes(
        &mut self,
        disp: &mut dyn AgentDispatcher,
        pair: KeyNm,
        ctx: &mut MachineContext,
    ) {
        // 正典 extractShapes: B 側を先に、次に A 側を、キーが変わった場合だけ取得する。
        if ctx.extracted_keys.1 != pair.key_b {
            ctx.extracted_keys.1 = pair.key_b;
            let shape_type = disp.child_shape(1, pair.key_b);
            ctx.input.body_b.set_shape(shape_type, pair.key_b);
        }
        if ctx.extracted_keys.0 != pair.key_a {
            ctx.extracted_keys.0 = pair.key_a;
            let shape_type = disp.child_shape(0, pair.key_a);
            ctx.input.body_a.set_shape(shape_type, pair.key_a);
        }
    }

    fn create_enabled(
        &mut self,
        disp: &mut dyn AgentDispatcher,
        pair: KeyNm,
        ctx: &MachineContext,
    ) -> bool {
        disp.collision_enabled_nm(&ctx.input, pair.key_a, pair.key_b)
    }

    fn create_agent_type(&mut self, disp: &mut dyn AgentDispatcher, ctx: &MachineContext) -> u8 {
        disp.agent_type(
            ctx.input.body_a.shape_type,
            ctx.input.body_b.shape_type,
            ctx.input.create_predictive_agents,
        )
    }

    fn set_prev_shapes_tim(&mut self, pair: KeyNm, ctx: &mut MachineContext) {
        let (bt, bk) = (ctx.input.body_b.shape_type, pair.key_b);
        ctx.prev_temp.body_b.set_shape(bt, bk);
        let (at, ak) = (ctx.input.body_a.shape_type, pair.key_a);
        ctx.prev_temp.body_a.set_shape(at, ak);
    }

    fn set_prev_shapes_tim_flipped(&mut self, pair: KeyNm, ctx: &mut MachineContext) {
        // 正典: 一時ボディ A へ B 側の形状、B へ A 側の形状を設定する (交差が正典通り)。
        let (bt, bk) = (ctx.input.body_b.shape_type, pair.key_b);
        ctx.prev_flipped_temp.body_a.set_shape(bt, bk);
        let (at, ak) = (ctx.input.body_a.shape_type, pair.key_a);
        ctx.prev_flipped_temp.body_b.set_shape(at, ak);
    }

    fn flip_new_contacts(&mut self, output: &mut AgentProcessOutput, old_len: usize) {
        output.flip_new_contacts_flip_style(old_len);
    }
}

/// Nm 機械の実行。戻り値は TIM 早期終了数。
pub fn run_agent_machine_nm(
    track: &mut Vec<AgentSector>,
    new_keys: Option<&[(u32, u32)]>,
    input_in: &AgentProcessInput,
    output: &mut AgentProcessOutput,
    disp: &mut dyn AgentDispatcher,
) -> i32 {
    let mut input = input_in.clone();
    let mut modified_a = input.body_a.clone();
    modified_a.parent = Some(Box::new(input.body_a.clone()));
    input.body_a = modified_a;
    let mut modified_b = input.body_b.clone();
    modified_b.parent = Some(Box::new(input.body_b.clone()));
    input.body_b = modified_b;
    let mut ctx = MachineContext::new(input);
    let mut variant = MachineNm;
    run_sector_machine(&mut variant, disp, track, new_keys, &mut ctx, output)
}
