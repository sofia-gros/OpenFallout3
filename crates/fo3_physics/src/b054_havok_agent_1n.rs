//! B054: エージェント 1n 機械 (台帳 G031 00a2b910)。
//! 1つのコレクション形状に対する機械。キーは B 側のみで比較し、
//! 終了時には潜在接触が積まれていれば溶接処理を呼ぶ後処理がある。

use crate::b054_havok_agent::*;
use crate::b054_havok_agent_core::{
    run_sector_machine, Key1n, MachineContext, MachineVariant,
};

/// 1n 版の差分フック実装。
pub struct Machine1n;

impl MachineVariant for Machine1n {
    type Key = Key1n;

    fn extract_shapes(
        &mut self,
        disp: &mut dyn AgentDispatcher,
        pair: Key1n,
        ctx: &mut MachineContext,
    ) {
        // 正典 extractChildShapes: B 側の子形状を無条件に取得して複製ボディへ設定する。
        let shape_type = disp.child_shape(1, pair.key_b);
        ctx.input.body_b.set_shape(shape_type, pair.key_b);
    }

    fn create_enabled(
        &mut self,
        disp: &mut dyn AgentDispatcher,
        pair: Key1n,
        ctx: &MachineContext,
    ) -> bool {
        disp.collision_enabled_1n(&ctx.input, pair.key_b)
    }

    fn create_agent_type(&mut self, disp: &mut dyn AgentDispatcher, ctx: &MachineContext) -> u8 {
        disp.agent_type(
            ctx.input.body_a.shape_type,
            ctx.input.body_b.shape_type,
            ctx.input.create_predictive_agents,
        )
    }

    fn set_prev_shapes_tim(&mut self, pair: Key1n, ctx: &mut MachineContext) {
        let (shape_type, shape_key) = (ctx.input.body_b.shape_type, pair.key_b);
        ctx.prev_temp.body_b.set_shape(shape_type, shape_key);
    }

    fn set_prev_shapes_tim_flipped(&mut self, pair: Key1n, ctx: &mut MachineContext) {
        // 正典: 反転版では一時ボディ A へ複製ボディ B の形状を設定する (交差が正典通り)。
        let (shape_type, shape_key) = (ctx.input.body_b.shape_type, pair.key_b);
        ctx.prev_flipped_temp.body_a.set_shape(shape_type, shape_key);
    }

    fn flip_new_contacts(&mut self, output: &mut AgentProcessOutput, old_len: usize) {
        output.flip_new_contacts_set_flipped_style(old_len);
    }
}

/// 1n 機械の実行。戻り値は TIM 早期終了数。
/// 開始時に潜在接触の受け皿が無く溶接が有効ならローカルの受け皿を差し、
/// 終了時に潜在接触が積まれていれば溶接を呼び、受け皿を元の状態へ戻す。
pub fn run_agent_machine_1n(
    track: &mut Vec<AgentSector>,
    new_keys: Option<&[u32]>,
    input_in: &AgentProcessInput,
    welding_enabled: bool,
    output: &mut AgentProcessOutput,
    disp: &mut dyn AgentDispatcher,
) -> i32 {
    let old_potential = output.potential_contacts.take();
    if old_potential.is_none() && welding_enabled {
        output.potential_contacts = Some(AgentPotentialContacts::default());
    } else {
        output.potential_contacts = None;
    }
    let mut input = input_in.clone();
    let mut modified_b = input.body_b.clone();
    modified_b.parent = Some(Box::new(input.body_b.clone()));
    input.body_b = modified_b;
    let mut ctx = MachineContext::new(input);
    let mut variant = Machine1n;
    let num_tim = run_sector_machine(&mut variant, disp, track, new_keys, &mut ctx, output);
    // 後処理: bodyB を親へ戻し、潜在接触があれば溶接する。
    ctx.input.body_b = ctx.input.body_b.parent_body();
    let has_potential = output
        .potential_contacts
        .as_ref()
        .map(|p| p.has_any())
        .unwrap_or(false);
    if has_potential {
        disp.weld(&ctx.input, output);
    }
    output.potential_contacts = old_potential;
    num_tim
}
