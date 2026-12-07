//! m10: 画面効果の小規模状態群（開始・減衰・波形・進行・比率・蓄積・展開）。
use crate::reatk_b1_680000b::Log;

/// 0x0069e0f0: 状態開始。active=true、start=現在 tick、value=0。
pub fn state_start_69e0f0(now: u32) -> (bool, f32, f32) {
    (true, now as f32, 0.0)
}

/// 0x0069e150: 経過が duration を超えたら active を落とし、
/// それ以外は result = scale * (1 - 経過/duration)。
pub fn state_tick_69e150(active: &mut bool, result: &mut f32, start: f32, duration: f32, scale: f32, f: f32) {
    let v = f - start;
    if v > duration {
        *active = false;
    } else {
        let r = 1.0 - v / duration;
        *result = scale * r;
    }
}

/// 0x0069e1a0: amount に定数を掛け、seam 関数の2倍を通して2成分へ分配する。
pub fn float_pair_69e1a0(amount: f32, c_acc: f32, c_b8: f32, c_c8: f32, f: &mut dyn FnMut(f32) -> f32) -> (f32, f32) {
    let mut a = amount * c_acc;
    a = 2.0 * f(a);
    (c_b8 * a, a * c_c8)
}

/// 0x0069e1f0: value = (sin(定数 * time) + 1) * 0.5。
pub fn wave_69e1f0(time: f32, c: f32) -> f32 {
    ((c * time).sin() + 1.0) * 0.5
}

/// 0x0069e230 の状態。
pub struct ProgressState {
    pub active: bool,
    pub start: f32,
    pub next: f32,
}

/// 0x0069e230: 進行率 = 経過/duration。閾値+1 を超えたら active を落とし、
/// 次回時刻 = time + (乱数 % mod) を設定する。進行率を返す。
pub fn progress_69e230(st: &mut ProgressState, time: f32, duration: f32, threshold: f32, rand_mod: u32, rand_val: u32) -> f32 {
    let elapsed = time - st.start;
    let value = elapsed / duration;
    // 閾値との比較は倍精度 (閾値 + 1.0 の境界を正確に保つ)
    if (value as f64) > (threshold as f64) + 1.0 {
        st.active = false;
        st.next = time + (rand_val % rand_mod) as f32;
    }
    value
}

/// 0x0069e370: unk2B4 が非0なら unk2B5 = 1。
pub fn byte_flag_69e370(unk2b4: u8, unk2b5: &mut u8) {
    if unk2b4 != 0 {
        *unk2b5 = 1;
    }
}

/// 0x0069e390: 有効なら比率（分母>0 で割り、そうでなければ 0）を出して true、
/// 無効なら -1.0 を出して false。
pub fn ratio_69e390(enabled: &[bool], numerator: &[i32], denominator: &[i32], index: usize, output: &mut f32) -> bool {
    if enabled[index] {
        *output = if denominator[index] > 0 {
            numerator[index] as f32 / denominator[index] as f32
        } else {
            0.0
        };
        return true;
    }
    *output = -1.0;
    false
}

/// 0x0069e410: values[count] へ書いて count を進める。
pub fn push_value_69e410(values: &mut [i32], count: &mut usize, value: i32) {
    values[*count] = value;
    *count += 1;
}

/// 0x0069eab0 の入力。
#[derive(Default)]
pub struct FxIn {
    pub quad: (f32, f32, f32, f32),
    pub unk284: bool,
    pub unk28c: f32,
    pub unk2c4: u32,
    pub unk298: bool,
    pub unk2a8: f32,
    pub unk2ac: f32,
    pub unk2b0: f32,
    pub unk2c0: f32,
    pub source_ref: u32,
    pub flag: u8,
    pub d779e4: f32,
    pub d77a90: f32,
    pub d77a0c: f32,
    pub d77a18: f32,
    pub d77a70: f32,
    pub db38b8: f32,
}

/// 0x0069eab0 の出力グローバル群。
pub struct FxOut {
    pub m757c: u32,
    pub playing: bool,
    pub m7598: u32,
    pub m7570: f32,
    pub g8934: f32,
    pub m7574: f32,
    /// None は「変更なし」(正典の else 側はこの値に触れない)
    pub m7578: Option<bool>,
    pub m7568: f32,
    pub m7590: u32,
    pub m7580: u32,
    pub g8928: f32,
    pub g8924: f32,
    pub m7584: u32,
    pub m7588: u32,
    pub m758c: u32,
    pub g8938: f32,
    pub g892c: f32,
    pub g8930: f32,
    pub m756c: bool,
}

/// 0x0069eab0: 画面効果の展開。矩形の4成分をビット列として書き、
/// unk298 の時はスケール補正を掛ける。
pub fn screen_fx_69eab0(inp: &FxIn, log: &mut Log) -> FxOut {
    log.push("read_rect");
    let (m7570, g8934, m7574, m7578) = if inp.unk284 {
        (inp.d779e4, inp.d77a90, inp.unk28c, Some(false))
    } else {
        (0.0, 0.0, inp.db38b8, None)
    };
    let mut g8928 = inp.d77a0c + inp.unk2ac;
    let mut g8924 = inp.d77a18 + inp.unk2b0;
    if inp.unk298 {
        let one = 1.0f32;
        g8928 = (inp.unk2a8 * 0.5 + one) * g8928;
        g8924 = (one + inp.unk2a8) * g8924;
    }
    FxOut {
        m757c: 1,
        playing: true,
        m7598: inp.source_ref,
        m7570,
        g8934,
        m7574,
        m7578,
        m7568: 0.0,
        m7590: inp.unk2c4,
        m7580: inp.quad.0.to_bits(),
        g8928,
        g8924,
        m7584: inp.quad.1.to_bits(),
        m7588: inp.quad.2.to_bits(),
        m758c: inp.quad.3.to_bits(),
        g8938: inp.unk2c0,
        g892c: inp.d77a70,
        g8930: 1.0,
        m756c: inp.flag != 0,
    }
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn screen_fx_else_branch_leaves_flag_untouched() {
        let inp = FxIn::default();
        let out = screen_fx_69eab0(&inp, &mut Vec::new());
        assert_eq!(out.m7578, None);
    }
}
