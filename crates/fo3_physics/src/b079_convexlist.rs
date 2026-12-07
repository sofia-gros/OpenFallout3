//! B079 凸リストエージェント (ledger-G029:191) の部分着地。
//!
//! 本関数はモニタ/TLS/スタックアロケータ/キャッシュに強く結合した状態機械であり、
//! 中核の制御フロー (カウントダウン判定・フラグ遷移・フォールバック算術・結果整列) を着地させ、
//! プローブ/プロセス実行/キャッシュ内部は名前つきシームとして明示する。

use crate::b079_agents::{size_assert_assign, SizeAssertBlock};
use crate::b079_core::{MonitorLog, Transform};

/// 形状参照 (親辿り用)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ListShape {
    /// 子の数。
    pub child_count: i32,
    /// 半径。
    pub radius: f32,
    /// 親形状インデクス (なければ None)。
    pub parent: Option<usize>,
}

/// キャッシュ状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct ListCache {
    /// 先頭ワード。
    pub first: i32,
    /// 第2ワード。
    pub second: i32,
    /// 状態ワード。
    pub state: u32,
    /// 時刻。
    pub time: f32,
    /// 変換0。
    pub transform0: Transform,
}

/// エージェント状態。
#[derive(Clone, Debug, Default)]
pub struct ListAgent {
    /// フラグ (0x20=処理済み, 0x40=完了)。
    pub flags: u32,
    /// カウントダウン。
    pub countdown: i32,
    /// 保持数。
    pub count: i32,
    /// パック値。
    pub packed: i32,
    /// キャッシュ。
    pub cache: ListCache,
}

/// 衝突結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct ListCollisionOutput {
    /// 距離。
    pub distance: f32,
}

/// 出力 (キャッシュ・件数・保存接触)。
#[derive(Clone, Debug, Default)]
pub struct ListOutput {
    /// 所有者識別子。
    pub owner: usize,
    /// キャッシュ。
    pub cache: ListCache,
    /// 件数。
    pub count: i32,
    /// 保存接触バッファ (ある場合のみ 0x1008 バイト複写される)。
    pub saved_contacts: Option<Vec<u8>>,
}

/// 一時領域 (出力のスナップショット)。
#[derive(Clone, Debug, Default)]
pub struct ListTemporary {
    /// キャッシュ。
    pub cache: ListCache,
    /// 件数。
    pub count: i32,
    /// 保存接触の複写元。
    pub saved_contacts: Vec<u8>,
}

/// プロセス引数ブロック (代入演算で文脈から複写される)。
#[derive(Clone, Debug, Default)]
pub struct ProcessBlock {
    /// 複写部 (先頭+ステージ)。
    pub block: SizeAssertBlock,
    /// 追加フィールド群。
    pub extra: [f32; 6],
    /// マネージャ識別子。
    pub manager: usize,
    /// コレクタ容量 (プロセス実行時に 1 が設定される)。
    pub collector_capacity: i32,
    /// コレクタモード (プロセス実行時に 2 が設定される)。
    pub collector_mode: i32,
    /// コレクタのヒットフラグ (プロセス実行前に false、実行で更新される)。
    pub collector_hit: bool,
}

/// 文脈 (シーム)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ListContext {
    /// ボディA変換。
    pub transform_a: Transform,
    /// ボディB変換。
    pub transform_b: Transform,
    /// 形状Aインデクス。
    pub shape_a: usize,
    /// 形状Bインデクス。
    pub shape_b: usize,
    /// 許容誤差。
    pub tolerance: f32,
    /// 入力先頭ワード。
    pub input_unk00: i32,
    /// プロセスブロック複写元 (文脈側の代入元ブロック)。
    pub block: SizeAssertBlock,
    /// マネージャ識別子。
    pub manager: usize,
    /// 追加フィールド群。
    pub extra: [f32; 6],
}

/// スタックアロケータ (シーム構造)。
#[derive(Clone, Copy, Debug, Default)]
pub struct StackAlloc {
    /// 現在位置。
    pub cur: usize,
    /// 終端。
    pub end: usize,
    /// 基底。
    pub base: usize,
    /// ヒープへフォールバックしたか。
    pub fell_back: bool,
}

/// シーム群。
pub struct ConvexListSeams<'a> {
    /// プローブ実行 (成功で真)。
    pub probe: &'a mut dyn FnMut(&Transform, &ListContext, &mut ListAgent, &mut ListCollisionOutput) -> bool,
    /// キャッシュ初期化。
    pub init_cache: &'a mut dyn FnMut(&mut ListCache, i32, usize, usize),
    /// 一時領域のセットアップ。
    pub setup_temporary: &'a mut dyn FnMut(&mut ListTemporary, &ListContext, &mut ListOutput, usize),
    /// プロセス実行 (結果値とヒット有無を返す)。
    pub run_process: &'a mut dyn FnMut(&mut ProcessBlock, i32, &mut ListAgent, &mut ListCollisionOutput, &mut ListOutput) -> (usize, bool),
    /// マネージャのキャッシュ書き戻し。
    pub manager_writeback: &'a mut dyn FnMut(usize, &Transform),
    /// 再実行。
    pub rerun: &'a mut dyn FnMut(i32, &mut ListAgent, usize, usize),
    /// キャッシュリセット。
    pub reset_cache: &'a mut dyn FnMut(&mut ListCache),
    /// フォールバック構築 (結果値を返す)。
    pub fallback_build: &'a mut dyn FnMut(&mut ListCache, &ListContext, &[i32], &mut ListOutput) -> usize,
}

/// ルート形状まで辿って半径を返す。
fn root_radius(shapes: &[ListShape], mut idx: usize) -> f32 {
    while let Some(p) = shapes[idx].parent {
        idx = p;
    }
    shapes[idx].radius
}

/// 凸リストエージェントの処理 (ledger-G029:191、部分着地)。
///
/// 戻り値は 16 バイト整列された結果値 (原典のポインタ整列に対応するシーム表現)。
#[allow(clippy::too_many_arguments)]
pub fn convex_list_process(
    ctx: &ListContext,
    shapes: &[ListShape],
    stream: i32,
    agent: &mut ListAgent,
    collision_output: &mut ListCollisionOutput,
    output: &mut ListOutput,
    allocator: &mut StackAlloc,
    monitor: &mut MonitorLog,
    seams: &mut ConvexListSeams,
) -> usize {
    monitor.timer("CvxLst");
    let mut temporary = ListTemporary { cache: output.cache, count: output.count, saved_contacts: vec![0u8; 0x1008] };
    let mut first_entry = true;
    // メインループ: プローブ段階 → プロセス段階 → 後処理、を原典の goto 構造どおりに回す
    'main: loop {
        let skip_probe = if first_entry {
            agent.flags & 0x20 != 0
        } else {
            false
        };
        first_entry = false;
        if !skip_probe {
            monitor.timer("Stream");
            let old_countdown = agent.countdown;
            agent.countdown -= 1;
            if old_countdown >= 0 {
                break 'main; // フォールバックへ
            }
            agent.countdown = 25;
            let relative = Transform::set_mul_inverse_mul(&ctx.transform_b, &ctx.transform_a);
            if !(seams.probe)(&relative, ctx, agent, collision_output) {
                break 'main; // フォールバックへ
            }
            (seams.init_cache)(&mut agent.cache, ctx.input_unk00, ctx.manager, output.owner);
            agent.flags |= 0x20;
            agent.packed = 0;
            (seams.setup_temporary)(&mut temporary, ctx, output, ctx.manager);
        }
        // プロセス段階
        let mut process = ProcessBlock::default();
        size_assert_assign(&mut process.block, &ctx.block);
        process.extra = ctx.extra;
        process.manager = ctx.manager;
        process.collector_capacity = 1;
        process.collector_mode = 2;
        process.collector_hit = false;
        let (res, hit) = (seams.run_process)(&mut process, stream, agent, collision_output, output);
        let result = res;
        if !hit {
            if agent.count == 0 || (agent.flags & 0x40) != 0 {
                agent.flags |= 0x40;
                monitor.timer("end");
                return (result + 15) & !15;
            }
            let radius_b = root_radius(shapes, ctx.shape_b);
            let mut radius = root_radius(shapes, ctx.shape_a);
            radius = if radius < radius_b { radius * 1.0 } else { radius_b };
            let twice = radius * 2.0;
            if !(collision_output.distance < -twice) {
                agent.flags |= 0x40;
                monitor.timer("end");
                return (result + 15) & !15;
            }
        }
        if output.cache.time != temporary.cache.time {
            (seams.manager_writeback)(output.owner, &output.cache.transform0);
            output.cache = temporary.cache;
        }
        output.count = temporary.count;
        if let Some(saved) = &mut output.saved_contacts {
            saved.copy_from_slice(&temporary.saved_contacts[..0x1008]);
        }
        (seams.rerun)(stream, agent, ctx.manager, output.owner);
        agent.flags &= 0xdf;
        agent.cache.first = 0;
        agent.cache.second = 0;
        agent.cache.state = 0x8000_0000;
        (seams.reset_cache)(&mut agent.cache);
        agent.countdown = 25;
    }
    // フォールバック: 距離を番兵値へ、キー列を構築して構築シームへ
    collision_output.distance = -1.701410009187828e38_f32;
    let count = shapes[ctx.shape_b].child_count;
    let size = ((count * 4 + 0x14) & !0xf) as usize;
    let keys_offset = allocator.cur;
    let next = keys_offset + size;
    if next <= allocator.end {
        allocator.cur = next;
    } else {
        allocator.fell_back = true;
    }
    let mut keys = vec![0i32; (count + 1).max(0) as usize];
    for (i, k) in keys.iter_mut().enumerate().take(count.max(0) as usize) {
        *k = i as i32;
    }
    if count >= 0 {
        keys[count as usize] = -1;
    }
    let result = (seams.fallback_build)(&mut agent.cache, ctx, &keys, output);
    allocator.cur = keys_offset;
    if keys_offset == allocator.base {
        allocator.fell_back = false;
    }
    agent.flags |= 0x40;
    monitor.timer("end");
    (result + 15) & !15
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_seams(hit: bool, probe_ok: bool) -> ConvexListSeams<'static> {
        ConvexListSeams {
            probe: Box::leak(Box::new(move |_: &Transform, _: &ListContext, _: &mut ListAgent, _: &mut ListCollisionOutput| probe_ok)),
            init_cache: Box::leak(Box::new(|_: &mut ListCache, _: i32, _: usize, _: usize| {})),
            setup_temporary: Box::leak(Box::new(|_: &mut ListTemporary, _: &ListContext, _: &mut ListOutput, _: usize| {})),
            run_process: Box::leak(Box::new(move |_: &mut ProcessBlock, _: i32, _: &mut ListAgent, _: &mut ListCollisionOutput, _: &mut ListOutput| (32usize, hit))),
            manager_writeback: Box::leak(Box::new(|_: usize, _: &Transform| {})),
            rerun: Box::leak(Box::new(|_: i32, _: &mut ListAgent, _: usize, _: usize| {})),
            reset_cache: Box::leak(Box::new(|_: &mut ListCache| {})),
            fallback_build: Box::leak(Box::new(|_: &mut ListCache, _: &ListContext, _: &[i32], _: &mut ListOutput| 48usize)),
        }
    }

    #[test]
    fn fallback_on_countdown() {
        // countdown が 0 以上 → 即フォールバック。距離は番兵値、結果は整列される
        let ctx = ListContext::default();
        let shapes = [ListShape { child_count: 3, radius: 1.0, parent: None }, ListShape::default()];
        let mut agent = ListAgent { countdown: 5, ..Default::default() };
        let mut co = ListCollisionOutput::default();
        let mut out = ListOutput::default();
        let mut alloc = StackAlloc { cur: 0, end: 1024, base: 0, fell_back: false };
        let mut mon = MonitorLog::default();
        let mut seams = make_seams(true, true);
        let r = convex_list_process(&ctx, &shapes, 0, &mut agent, &mut co, &mut out, &mut alloc, &mut mon, &mut seams);
        assert_eq!(co.distance, -1.701410009187828e38_f32);
        assert_eq!(r, 48);
        assert!(agent.flags & 0x40 != 0);
        assert_eq!(alloc.cur, 0);
    }

    #[test]
    fn process_hit_finishes_when_count_zero() {
        // countdown 負 → プローブ通過 → プロセスでヒットなし・count=0 → 完了
        let ctx = ListContext::default();
        let shapes = [ListShape { child_count: 0, radius: 1.0, parent: None }, ListShape::default()];
        let mut agent = ListAgent { countdown: -1, count: 0, ..Default::default() };
        let mut co = ListCollisionOutput::default();
        let mut out = ListOutput::default();
        let mut alloc = StackAlloc { cur: 0, end: 1024, base: 0, fell_back: false };
        let mut mon = MonitorLog::default();
        let mut seams = make_seams(false, true);
        let r = convex_list_process(&ctx, &shapes, 0, &mut agent, &mut co, &mut out, &mut alloc, &mut mon, &mut seams);
        assert_eq!(r, 32);
        assert!(agent.flags & 0x40 != 0);
        assert!(agent.flags & 0x20 != 0);
    }
}
