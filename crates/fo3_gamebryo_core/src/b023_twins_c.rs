//! B023 ドラフト: 小物ツインズ第 3 群 (容量付きバッファ構築・
//! 参照カウント破棄・位相累積・フラグ消去) 。
//!
//! 各関数は原典の計算トレースをそのまま写す。

/// 容量 0x65 の整数バッファ所有者。
#[derive(Debug, Clone, PartialEq)]
pub struct BoundedBufferOwner {
    /// 先頭フィールド (初期値 0)。
    pub field0: i32,
    /// 浮動小数フィールド群 (初期値 0.0)。
    pub floats: [f32; 4],
    /// 係数フィールド (初期値 1.0)。
    pub factor: f32,
    /// サブオブジェクトの 3 フィールド (初期値 0)。
    pub sub_fields: [i32; 3],
    /// 表タグ (構築中に初期タグ→最終タグへ遷移)。
    pub table_tag: u32,
    /// バッファ容量 (初期値 0x65)。
    pub capacity: usize,
    /// 要素数 (初期値 0)。
    pub count: usize,
    /// ゼロ初期化されたバッファ。
    pub buffer: Vec<i32>,
}

/// バッファ構築時の初期表タグ。
pub const BUFFER_TAG_INITIAL: u32 = 1;
/// バッファ構築後の最終表タグ。
pub const BUFFER_TAG_FINAL: u32 = 2;

impl BoundedBufferOwner {
    /// 構築: 本体フィールドを初期化し、容量 0x65 のゼロバッファを
    /// 確保してから表タグを最終値へ切り替える。
    pub fn new() -> Self {
        let capacity = 0x65usize;
        Self {
            field0: 0,
            floats: [0.0; 4],
            factor: 1.0,
            sub_fields: [0; 3],
            table_tag: BUFFER_TAG_FINAL,
            capacity,
            count: 0,
            buffer: vec![0; capacity],
        }
    }
}

impl Default for BoundedBufferOwner {
    fn default() -> Self {
        Self::new()
    }
}

/// 参照カウント式の破棄状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefCountedTeardown {
    /// メンバ値 (破棄時に外部処理へ渡す)。
    pub member: u32,
    /// 参照カウント。
    pub count: i32,
}

/// 破棄: メンバを外部処理へ渡し、カウントを減らして 0 になったら
/// 後始末を呼ぶ。
pub fn teardown_refcounted<Handle, Cleanup>(
    state: &mut RefCountedTeardown,
    mut handle: Handle,
    mut cleanup: Cleanup,
) where
    Handle: FnMut(u32),
    Cleanup: FnMut(),
{
    handle(state.member);
    state.count -= 1;
    if state.count == 0 {
        cleanup();
    }
}

/// 位相累積の状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseAccumulator {
    /// 累積位相 (オフセット 0x70 相当)。
    pub phase: f32,
    /// 現在位置 (オフセット 0x84 相当)。
    pub position: f32,
    /// 周期 (オフセット 0x144 相当)。
    pub period: f32,
    /// 係数 (オフセット 0x140 相当)。
    pub coefficient: f32,
    /// 出力値 (オフセット 0x180 相当)。
    pub output: f32,
    /// 周期数の累積 (オフセット 0x188 相当)。
    pub cycles: i32,
}

/// 位相の前進: 位置差を周期で割り床を取り、位置を周期内に畳み、
/// 周期境界処理を呼び、残りを閾値で切り取って出力へ書く。
pub fn advance_phase<OnCycle>(
    state: &mut PhaseAccumulator,
    delta_a: f32,
    current_b: f32,
    threshold: f32,
    mut on_cycle: OnCycle,
) where
    OnCycle: FnMut(i32),
{
    state.phase += delta_a;
    let d = current_b - state.position;
    let x = d / state.period;
    let w = x.floor();
    state.position = w * state.period + state.position;
    let n = w as i32;
    on_cycle(n);
    let t1 = state.position;
    let t2 = state.coefficient * state.period;
    let m = if t1 < t2 { t1 } else { t2 };
    let r = state.position - m;
    let q = if r < threshold { 0.0 } else { r };
    state.cycles += n;
    state.output = q;
}

/// フラグ付き対象。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagTarget {
    /// フラグワード。
    pub flags: u32,
    /// 消去時に 0 へ戻すフィールド (オフセット 0x38 相当)。
    pub field38: i32,
}

/// 値の複写元。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TripleValues {
    /// 第 1 値。
    pub a: i32,
    /// 第 2 値。
    pub b: i32,
    /// 第 3 値。
    pub c: i32,
}

/// 保持側の状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagHolder {
    /// 複写先フィールド群。
    pub fields: [i32; 3],
    /// 対象への参照タグ。
    pub target: usize,
}

/// 値の複写とフラグ消去: 元があれば 3 値を複写し、続けて
/// 0x400 / 0x800 / 0x1000 の各フラグについて、立っていれば対象
/// フィールドを 0 にしてからフラグを落とす。
pub fn copy_values_and_clear_flags(
    holder: &mut FlagHolder,
    source: Option<&TripleValues>,
    targets: &mut [FlagTarget],
) {
    if let Some(source) = source {
        holder.fields = [source.a, source.b, source.c];
    }
    for mask in [0x400u32, 0x800, 0x1000] {
        let target = &mut targets[holder.target];
        if target.flags & mask != 0 {
            target.field38 = 0;
        }
        target.flags &= !mask;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_buffer_defaults() {
        let owner = BoundedBufferOwner::new();
        assert_eq!(owner.capacity, 0x65);
        assert_eq!(owner.buffer.len(), 0x65);
        assert!(owner.buffer.iter().all(|&v| v == 0));
        assert_eq!(owner.factor, 1.0);
        assert_eq!(owner.table_tag, BUFFER_TAG_FINAL);
    }

    #[test]
    fn teardown_and_phase_and_flags() {
        let mut state = RefCountedTeardown {
            member: 4,
            count: 1,
        };
        let mut cleaned = 0;
        teardown_refcounted(&mut state, |_| {}, || cleaned += 1);
        assert_eq!(state.count, 0);
        assert_eq!(cleaned, 1);
        let mut phase = PhaseAccumulator {
            phase: 0.0,
            position: 0.25,
            period: 1.0,
            coefficient: 0.5,
            output: 0.0,
            cycles: 0,
        };
        let mut cycles_seen = Vec::new();
        advance_phase(&mut phase, 0.5, 2.25, 0.1, |n| cycles_seen.push(n));
        assert_eq!(cycles_seen, vec![2]);
        assert_eq!(phase.cycles, 2);
        assert!((phase.position - 2.25).abs() < 1e-6);
        assert!((phase.output - 1.75).abs() < 1e-6);
        let mut holder = FlagHolder {
            fields: [0; 3],
            target: 0,
        };
        let mut targets = vec![FlagTarget {
            flags: 0x1c00,
            field38: 9,
        }];
        copy_values_and_clear_flags(
            &mut holder,
            Some(&TripleValues { a: 1, b: 2, c: 3 }),
            &mut targets,
        );
        assert_eq!(holder.fields, [1, 2, 3]);
        assert_eq!(targets[0].flags, 0);
        assert_eq!(targets[0].field38, 0);
    }
}
