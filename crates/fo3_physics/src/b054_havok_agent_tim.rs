//! B054: エージェント機械の TIM 系コマンド配送 (台帳 G031 00a2b910 / 00a2c5b0)。
//! CALL_WITH_TIM と CALL_WITH_TIM_FLIPPED の本体。分離法線の時刻が開始時刻と
//! 一致しない場合の再計算 (戻し時間の補正 / 非連続物理時の初期化 / 前回入力での
//! 再導出) と、T1 時点距離による早期終了 (掃除または素通り) を正典順に組み立てる。
//! 反転版には戻し時間の補正分岐が無いこと、非連続物理時の係数が 0.5 (通常版は
//! 0.1) であることも正典通り。

use glam::Vec4;

use crate::b054_havok_agent::*;
use crate::b054_havok_agent_core::{MachineContext, MachineVariant};

/// TIM 配送の結果: (配送後の書き込み位置, numTim への加算分)。
type TimResult = (usize, i32);

/// TIM 系コマンドの配送。flipped が真なら反転版のトレースをたどる。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_tim<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    flipped: bool,
    pair: V::Key,
    ctx: &mut MachineContext,
    sector: &mut AgentSector,
    base: usize,
    output: &mut AgentProcessOutput,
) -> TimResult {
    if flipped {
        dispatch_tim_flipped(variant, disp, pair, ctx, sector, base, output)
    } else {
        dispatch_tim_normal(variant, disp, pair, ctx, sector, base, output)
    }
}

/// 現在のエントリの分離法線を読み出す。
fn read_normal(sector: &AgentSector, base: usize) -> Vec4 {
    entry_separating_normal(&sector.data[base..])
}

/// 分離法線をエントリへ書き戻す。
fn write_normal(sector: &mut AgentSector, base: usize, normal: Vec4) {
    set_entry_separating_normal(&mut sector.data[base..], normal);
}

/// 早期終了側: 距離が許容誤差以上なら法線の w を更新し、接触点が無ければ
/// 素通り、有れば掃除関数で締める。戻り値 Some が早期終了。
fn try_early_out(
    disp: &mut dyn AgentDispatcher,
    ctx: &MachineContext,
    sector: &mut AgentSector,
    base: usize,
    dist_at_t1: f32,
) -> Option<TimResult> {
    if dist_at_t1 < ctx.input.tolerance {
        return None;
    }
    let mut normal = read_normal(sector, base);
    normal.w = dist_at_t1;
    write_normal(sector, base, normal);
    if entry_num_contact_points(&sector.data[base..]) == 0 {
        let size = entry_size(&sector.data[base..]) as usize;
        Some((base + size, 1))
    } else {
        let size = disp.cleanup(&mut sector.data[base..]);
        set_entry_size(&mut sector.data[base..], size);
        Some((base + size, 1))
    }
}

/// T1 時点で処理関数を呼ぶ (通常版): dist_at_t1 を入力へ設定し、形状を抽出してから処理する。
#[allow(clippy::too_many_arguments)]
fn process_at_t1<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    pair: V::Key,
    ctx: &mut MachineContext,
    sector: &mut AgentSector,
    base: usize,
    output: &mut AgentProcessOutput,
    dist_at_t1: f32,
) -> TimResult {
    ctx.input.dist_at_t1 = dist_at_t1;
    variant.extract_shapes(disp, pair, ctx);
    let mut normal = read_normal(sector, base);
    let size = disp.process(&mut ctx.input, &mut sector.data[base..], Some(&mut normal), output);
    write_normal(sector, base, normal);
    set_entry_size(&mut sector.data[base..], size);
    (base + size, 0)
}

/// CALL_WITH_TIM の配送 (通常版)。
#[allow(clippy::too_many_arguments)]
fn dispatch_tim_normal<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    pair: V::Key,
    ctx: &mut MachineContext,
    sector: &mut AgentSector,
    base: usize,
    output: &mut AgentProcessOutput,
) -> TimResult {
    let mut dist_at_t1: f32;
    let time = entry_time_of_separating_normal(&sector.data[base..]);
    if time != ctx.input.start_time {
        if time >= ctx.input.end_time {
            // 戻し時間の補正: 終了時刻より後ろの法線を TIM 情報で引き戻す。
            let back_dt = time - ctx.input.end_time;
            let back_tim = disp.calc_tim_info(&ctx.input.body_a, &ctx.input.body_b, back_dt);
            let normal = read_normal(sector, base);
            let back_linear = dot3(back_tim, normal);
            let back_ang = back_tim.w;
            // 正典はこの値を後の共通計算で上書きする (分離法線自体は変わらない)。
            dist_at_t1 = normal.w + back_linear - back_ang;
            let _ = dist_at_t1;
        } else {
            let ci_min_separation = ctx.input.min_separation;
            if !ctx.input.use_continuous_physics {
                set_entry_time_of_separating_normal(
                    &mut sector.data[base..],
                    ctx.input.end_time,
                );
                dist_at_t1 = ci_min_separation * 0.1;
                write_normal(sector, base, Vec4::new(0.0, 0.0, 0.0, dist_at_t1));
                return process_at_t1(variant, disp, pair, ctx, sector, base, output, dist_at_t1);
            }
            if ctx.prev_input.is_none() {
                let view = init_input_at_time(&ctx.input, &mut ctx.prev_temp, disp);
                ctx.prev_input = Some(view);
            }
            variant.extract_shapes(disp, pair, ctx);
            variant.set_prev_shapes_tim(pair, ctx);
            let mut normal = read_normal(sector, base);
            let prev = ctx.prev_input.as_ref().unwrap().clone();
            disp.sep_normal(&prev, &sector.data[base..base + TIM_ENTRY_SIZE], &mut normal);
            write_normal(sector, base, normal);
        }
    }
    // 共通計算: 時刻を終了時刻へ進め、最悪ケースの距離変化を差し引く。
    // 戻し時間分岐で求めた値も正典ではここで上書きされる。
    set_entry_time_of_separating_normal(&mut sector.data[base..], ctx.input.end_time);
    let normal = read_normal(sector, base);
    let worst_case_delta = dot4xyz1(ctx.input.linear_tim_info, normal);
    dist_at_t1 = normal.w - worst_case_delta;
    if let Some(done) = try_early_out(disp, ctx, sector, base, dist_at_t1) {
        return done;
    }
    process_at_t1(variant, disp, pair, ctx, sector, base, output, dist_at_t1)
}

/// T1 時点で処理関数を呼ぶ (反転版): 処理後に新規接触点の反転と toi の反転を行う。
#[allow(clippy::too_many_arguments)]
fn process_at_t1_flipped<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    pair: V::Key,
    flipped: &mut AgentProcessInput,
    ctx: &mut MachineContext,
    sector: &mut AgentSector,
    base: usize,
    output: &mut AgentProcessOutput,
    dist_at_t1: f32,
) -> TimResult {
    flipped.dist_at_t1 = dist_at_t1;
    variant.extract_shapes(disp, pair, ctx);
    // 正典では反転入力のボディは複製ボディへのポインタであり、抽出後の形状が見える。
    // 値モデルではここで同期し直して同じ観測結果にする。
    flipped.body_a = ctx.input.body_b.clone();
    flipped.body_b = ctx.input.body_a.clone();
    let old_result_begin = output.contact_points.len();
    let old_toi = output.toi.time;
    let mut normal = read_normal(sector, base);
    let size = disp.process(flipped, &mut sector.data[base..], Some(&mut normal), output);
    write_normal(sector, base, normal);
    set_entry_size(&mut sector.data[base..], size);
    variant.flip_new_contacts(output, old_result_begin);
    if old_toi != output.toi.time {
        output.toi.flip();
    }
    (base + size, 0)
}

/// CALL_WITH_TIM_FLIPPED の配送 (反転版)。戻し時間の補正分岐は無い。
#[allow(clippy::too_many_arguments)]
fn dispatch_tim_flipped<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    pair: V::Key,
    ctx: &mut MachineContext,
    sector: &mut AgentSector,
    base: usize,
    output: &mut AgentProcessOutput,
) -> TimResult {
    let mut flipped = flip_process_input(&ctx.input);
    let mut dist_at_t1: f32;
    let time = entry_time_of_separating_normal(&sector.data[base..]);
    if time != flipped.start_time {
        if !flipped.use_continuous_physics {
            set_entry_time_of_separating_normal(&mut sector.data[base..], flipped.end_time);
            dist_at_t1 = flipped.min_separation * 0.5;
            write_normal(sector, base, Vec4::new(0.0, 0.0, 0.0, dist_at_t1));
            return process_at_t1_flipped(
                variant,
                disp,
                pair,
                &mut flipped,
                ctx,
                sector,
                base,
                output,
                dist_at_t1,
            );
        }
        if ctx.prev_flipped_input.is_none() {
            let view = init_input_at_time(&flipped, &mut ctx.prev_flipped_temp, disp);
            ctx.prev_flipped_input = Some(view);
            // 正典: 初期化直後に反転入力の bodyB の形状を一時ボディ B へ写す。
            let (shape_type, shape_key) = (flipped.body_b.shape_type, flipped.body_b.shape_key);
            ctx.prev_flipped_temp.body_b.set_shape(shape_type, shape_key);
        }
        variant.extract_shapes(disp, pair, ctx);
        variant.set_prev_shapes_tim_flipped(pair, ctx);
        let mut normal = read_normal(sector, base);
        let prev = ctx.prev_flipped_input.as_ref().unwrap().clone();
        disp.sep_normal(&prev, &sector.data[base..base + TIM_ENTRY_SIZE], &mut normal);
        write_normal(sector, base, normal);
    }
    set_entry_time_of_separating_normal(&mut sector.data[base..], flipped.end_time);
    let normal = read_normal(sector, base);
    let worst_case_delta = dot4xyz1(flipped.linear_tim_info, normal);
    dist_at_t1 = normal.w - worst_case_delta;
    // 早期終了判定は通常版と同じだが、許容誤差は反転入力側の値を正典は使う
    // (両版とも同じ入力値のコピーのため実値は一致する)。
    if dist_at_t1 >= flipped.tolerance {
        let mut n = read_normal(sector, base);
        n.w = dist_at_t1;
        write_normal(sector, base, n);
        if entry_num_contact_points(&sector.data[base..]) == 0 {
            let size = entry_size(&sector.data[base..]) as usize;
            return (base + size, 1);
        }
        let size = disp.cleanup(&mut sector.data[base..]);
        set_entry_size(&mut sector.data[base..], size);
        return (base + size, 1);
    }
    process_at_t1_flipped(
        variant,
        disp,
        pair,
        &mut flipped,
        ctx,
        sector,
        base,
        output,
        dist_at_t1,
    )
}
