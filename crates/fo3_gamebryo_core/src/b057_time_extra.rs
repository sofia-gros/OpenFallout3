//! 時間コントローラの表示・更新判定・索引付き値の下書き（分割モジュール）。

use crate::b057_time_controller::{build_app_time_string, build_cycle_string, TimeController, NEG_INF};

/// 表示用文字列列を作る。型名、5 つの浮動小数フィールド、対象、
/// アニメ種別文字列、サイクル文字列、有効と逆再生の順。
pub fn controller_viewer_strings(c: &TimeController, rtti_name: &str) -> Vec<String> {
    let mut out = vec![rtti_name.to_string()];
    out.push(format!("m_fFrequency = {}", c.frequency));
    out.push(format!("m_fPhase = {}", c.phase));
    out.push(format!("m_fLoKeyTime = {}", c.lo_key_time));
    out.push(format!("m_fHiKeyTime = {}", c.hi_key_time));
    out.push(format!("m_fStartTime = {}", c.start_time));
    out.push(format!("m_fLastTime = {}", c.last_time));
    out.push(format!("m_pkTarget = {}", c.has_target));
    let anim = (c.flags & 1) as i32;
    out.push(build_app_time_string("anim type", anim).1);
    let cycle = ((c.flags >> 1) & 3) as i32;
    out.push(build_cycle_string("cycle type", cycle).1);
    out.push(format!("Active = {}", (c.flags >> 3) & 1));
    out.push(format!("Play Backwards = {}", (c.flags >> 4) & 1));
    out
}

/// グローバル 4 値を宛先へ写す。引数の 4 値は大域定数シーム。
pub fn copy_globals_to_buffer(globals: [i32; 4]) -> [i32; 4] {
    globals
}

/// 更新可否判定の入力。
#[derive(Clone, Debug, Default)]
pub struct UpdateGate {
    /// 有効かどうか。
    pub active: bool,
    /// 強制更新かどうか。
    pub force_update: bool,
    /// 時刻換算を使うかどうか。
    pub compute_scaled: bool,
    /// 現在のコントローラ時刻。
    pub controller_time: f32,
    /// 最終時刻。
    pub last_time: f32,
}

/// 更新可否を判定する。換算時刻が現在と一致すれば真、
/// 時刻が変わっていれば無効化して偽、それ以外は真。
/// 換算時刻はシームとして引数で受ける。
pub fn update_gate_check(g: &mut UpdateGate, time: f32, scaled: Option<f32>) -> bool {
    if g.active {
        if g.last_time != time || g.force_update {
            if g.compute_scaled {
                if let Some(s) = scaled {
                    if g.controller_time == s && !g.force_update {
                        return true;
                    }
                    g.controller_time = s;
                }
            }
            g.active = false;
            return false;
        }
    }
    true
}

/// 索引付き値の初期化に使う大域定数シーム。
#[derive(Clone, Copy, Debug, Default)]
pub struct IndexedGlobals {
    /// 第 1 群（4 語）。
    pub group_a: [u32; 4],
    /// 第 2 群（3 語）。
    pub group_b: [u32; 3],
    /// 係数。
    pub factor: f32,
    /// 索引付き値。
    pub indexed: u32,
}

/// 索引付き値ブロック。部分着地: 代入順序はトレースどおりだが、
/// 大域定数の実値はシームから受ける。
#[derive(Clone, Debug, Default)]
pub struct IndexedBlock {
    /// 32 語の値（浮動小数番兵を含む）。
    pub words: [u32; 16],
    /// 浮動小数として置かれる番兵位置の値。
    pub float_sentinels: [f32; 6],
    /// 索引付き値。
    pub indexed: u32,
}

/// 索引付き値ブロックを初期化する（部分着地: 中核の代入順序を実装し、
/// 大域定数は名前付きシーム `globals` から受ける）。
pub fn init_indexed_block(globals: &IndexedGlobals) -> IndexedBlock {
    let mut b = IndexedBlock::default();
    b.words[0] = globals.group_a[0];
    b.words[1] = globals.group_a[1];
    b.words[2] = globals.group_a[2];
    b.words[3] = globals.group_b[0];
    b.words[4] = globals.group_b[1];
    b.words[5] = globals.group_b[2];
    b.words[6] = globals.group_a[3];
    b.words[7] = globals.factor.to_bits();
    b.words[8] = globals.group_a[0];
    b.words[9] = globals.group_a[1];
    b.words[10] = globals.group_a[2];
    b.words[11] = globals.group_b[0];
    b.words[12] = globals.group_b[1];
    b.words[13] = globals.group_b[2];
    b.words[14] = globals.group_a[3];
    b.words[15] = globals.factor.to_bits();
    b.float_sentinels = [NEG_INF, NEG_INF, NEG_INF, NEG_INF, NEG_INF, NEG_INF];
    b.indexed = globals.indexed;
    b
}
