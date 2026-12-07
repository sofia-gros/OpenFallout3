//! B118 下書き: 0x00580000 台ブロックの状態操作・補助群 (その3)。
//!
//! 根拠: 正典 staging ファイルの各関数本体トレース。未モデル化の
//! callee・グローバルは名前つきシームとして分離する。
//! 下書き段階であり検証は後段。

/// 原典 0x0059fcf0 の対象: 次回時刻を持つタイマ。
pub struct VaTimer {
    /// 次回時刻
    pub next: f32,
}

impl VaTimer {
    /// 原典 0x0059fcf0: 経過 0 は即 true。未設定なら
    /// `elapsed + interval + (interval / divisor) * counter` を設定して
    /// counter を進め true。設定済みで next < elapsed なら
    /// `elapsed + interval` へ進めて true、それ以外は false。
    /// counter/interval/divisor はグローバル側のシーム。
    pub fn va_0059fcf0_tick(
        &mut self,
        elapsed: f32,
        counter: &mut u8,
        interval: f32,
        divisor: i32,
    ) -> bool {
        if elapsed == 0.0 {
            return true;
        }
        if self.next == 0.0 {
            self.next = elapsed + interval + (interval / divisor as f32) * *counter as f32;
            // 原典: ((unsigned char)(counter + 1)) % int 除数。除数を u8 化してから
            // 剰余を取るのではない。
            *counter = ((*counter).wrapping_add(1) as i32 % divisor) as u8;
            return true;
        }
        let mut result = false;
        if self.next < elapsed {
            self.next = elapsed + interval;
            result = true;
        }
        result
    }
}

/// 共有予備グローバルの読み: 設定が無い場合は予備グローバルへ 0.0f を
/// 書き込み、その値を返す (原典の各設定引きヘルパーの共通形)。
fn va_setting_or_fallback(settings: &[Option<f32>], index: usize, fallback: &mut f32) -> f32 {
    match settings[index] {
        Some(v) => v,
        None => {
            *fallback = 0.0;
            *fallback
        }
    }
}

/// 原典 0x00581730: id テーブルと設定テーブルから (id, 値) を引く。
/// 設定が無い場合は共有予備グローバルへ 0.0 を書いてその値を返す。
pub fn va_00581730_lookup(
    ids: &[i32],
    settings: &[Option<f32>],
    index: usize,
    fallback: &mut f32,
) -> (i32, f32) {
    let out_id = ids[index];
    let out_value = va_setting_or_fallback(settings, index, fallback);
    (out_id, out_value)
}

/// 設定テーブル引きの共通形: index<=9 のときだけ引く。設定が無い場合は
/// 共有予備グローバルへ 0.0 を書いてその値を返す。
fn va_setting_or_zero(settings: &[Option<f32>], index: u32, fallback: &mut f32) -> f32 {
    if index <= 9 {
        return va_setting_or_fallback(settings, index as usize, fallback);
    }
    0.0
}

/// 原典 0x005836d0: 既定 0.0 の設定引き。
pub fn va_005836d0_setting(settings: &[Option<f32>], index: u32, fallback: &mut f32) -> f32 {
    let mut result = 0.0f32;
    if index <= 9 {
        result = va_setting_or_zero(settings, index, fallback);
    }
    result
}

/// 原典 0x00583770: 既定 0.5 の設定引き。
pub fn va_00583770_setting(settings: &[Option<f32>], index: u32, fallback: &mut f32) -> f32 {
    let mut result = 0.5f32;
    if index <= 9 {
        result = va_setting_or_zero(settings, index, fallback);
    }
    result
}

/// 原典 0x00583720: 既定 0.0 の設定引き (ポインタ経由の同形)。
pub fn va_00583720_setting(settings: &[Option<f32>], index: u32, fallback: &mut f32) -> f32 {
    let mut result = 0.0f32;
    if index <= 9 {
        result = va_setting_or_zero(settings, index, fallback);
    }
    result
}

/// 原典 0x005837c0: 既定 1.0 の設定引き。
pub fn va_005837c0_setting(settings: &[Option<f32>], index: u32, fallback: &mut f32) -> f32 {
    let mut result = 1.0f32;
    if index <= 9 {
        result = va_setting_or_zero(settings, index, fallback);
    }
    result
}

/// 原典 0x00584110 の倍率補助: amount を整数化して設定を引き、
/// 範囲外なら 1。scale は double 定数シーム。設定が無い場合は
/// 共有予備グローバルへ 0.0 を書いてその値を返す。
pub fn va_00584110_multiplier(
    amount: f32,
    settings: &[Option<f32>],
    scale: f64,
    fallback: &mut f32,
) -> f32 {
    let index = (amount as f64 * scale) as i32;
    let mut result = 1.0f32;
    if (index as u32) <= 9 {
        result = va_setting_or_fallback(settings, index as usize, fallback);
    }
    result
}

/// 原典 0x00584110: kind<=2 は倍率×base、それ以外は倍率×別計算 (シーム)。
/// 最後に count 倍する。
pub fn va_00584110_value(
    kind: u8,
    base: f32,
    count: u8,
    amount: f32,
    settings: &[Option<f32>],
    scale: f64,
    fallback: &mut f32,
    other: &dyn Fn() -> f32,
) -> f32 {
    let result = if kind <= 2 {
        va_00584110_multiplier(amount, settings, scale, fallback) * base
    } else {
        let factor = va_00584110_multiplier(amount, settings, scale, fallback);
        other() * factor
    };
    count as f32 * result
}

/// 原典 0x0058c730: 行列要素の二乗和。
pub fn va_0058c730_sum_squares(values: &[f32], rows: u32, columns: u32) -> f32 {
    let mut total = 0.0f32;
    for i in 0..rows {
        for j in 0..columns {
            let value = values[(i * columns + j) as usize];
            let square = value * value;
            total += square;
        }
    }
    total
}

/// 原典 0x0058dc00: rows×cols の 0 埋め行列を構築する。
pub struct VaMatrix {
    /// 要素 (行優先)
    pub values: Vec<f32>,
    /// 行数
    pub rows: i32,
    /// 列数
    pub cols: i32,
}

/// 原典 0x0058dc00 の構築子。
pub fn va_0058dc00_new(rows: i32, cols: i32) -> VaMatrix {
    VaMatrix {
        values: vec![0.0; (rows * cols) as usize],
        rows,
        cols,
    }
}

/// 原典 0x005949c0 のブロック (コピーは callee シーム側の責務)。
#[derive(Clone, Copy, Default)]
pub struct VaBlock {
    /// 4 つの符号なしフィールド
    pub fields: [u32; 4],
}

/// 原典 0x005949c0 の値: スカラ部と 3 ブロックを持つ。
#[derive(Clone, Copy, Default)]
pub struct VaComposite {
    /// スケール
    pub scale: f32,
    /// 残りのスカラ 3 つ
    pub rest: [u32; 3],
    /// ブロック群
    pub blocks: [VaBlock; 3],
}

/// 原典 0x005949c0: スカラ部をコピーし、ブロックは順に block_copy シームへ渡す。
pub fn va_005949c0_assign(
    dst: &mut VaComposite,
    src: &VaComposite,
    block_copy: &mut dyn FnMut(&VaBlock, &mut VaBlock),
) {
    dst.scale = src.scale;
    dst.rest = src.rest;
    for i in 0..3 {
        block_copy(&src.blocks[i], &mut dst.blocks[i]);
    }
}

/// 原典 0x0059c3d0: 制御子があればその照会結果、無ければ 0。
pub fn va_0059c3d0_query(controller: Option<&dyn Fn() -> u16>) -> u16 {
    match controller {
        Some(c) => c(),
        None => 0,
    }
}

/// 原典 0x0059c3f0: 制御子があれば照会結果の下位 16 ビット、無ければ 0。
pub fn va_0059c3f0_query(controller: Option<&dyn Fn() -> i32>) -> i32 {
    if let Some(c) = controller {
        let r = c();
        return r & 0xffff;
    }
    0
}

/// 原典 0x00596870: 3 段チェーン。input が無ければ false、
/// 第2段の失敗では out を None に戻して false。
pub fn va_00596870_chain<T>(
    input_present: bool,
    out: &mut Option<T>,
    step1: &mut dyn FnMut(&mut Option<T>) -> bool,
    step2: &mut dyn FnMut(&Option<T>) -> bool,
) -> bool {
    if !input_present {
        return false;
    }
    if !step1(out) {
        return false;
    }
    if !step2(out) {
        *out = None;
        return false;
    }
    true
}

/// 原典 0x00599880: 回転行列のコピーを返す。
pub fn va_00599880_rotation(rotation: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    *rotation
}

/// 原典 0x0058f300 のグローバル状態 (値フィールドを持つ)。
pub struct VaGlobalValue {
    /// 値フィールド
    pub value: i32,
}

/// 原典 0x0058f300: グローバルが無ければ init シームで作り、値への参照を返す。
pub fn va_0058f300_access<'a>(
    global: &'a mut Option<VaGlobalValue>,
    init: impl FnOnce() -> VaGlobalValue,
) -> &'a mut i32 {
    if global.is_none() {
        *global = Some(init());
    }
    &mut global.as_mut().unwrap().value
}

/// 原典 0x0058ef50: グローバルが無ければ init シームで作り、その参照を返す。
pub fn va_0058ef50_access<'a, T>(global: &'a mut Option<T>, init: impl FnOnce() -> T) -> &'a mut T {
    if global.is_none() {
        *global = Some(init());
    }
    global.as_mut().unwrap()
}

/// 原典 0x0058a820: グローバルが無ければ 0、あればその値フィールド。
pub fn va_0058a820_global_value(global: Option<&VaGlobalValue>) -> i32 {
    match global {
        None => 0,
        Some(g) => g.value,
    }
}

/// 原典 0x00599260: グローバル側の要素があればそれ、無ければ予備値を返す。
pub fn va_00599260_pick<'a>(global_entry: Option<&'a [f32; 3]>, fallback: &'a [f32; 3]) -> &'a [f32; 3] {
    match global_entry {
        Some(v) => v,
        None => fallback,
    }
}

/// 原典 0x00581b50: 3 引数版へ (a, b, 0) で委譲する転送。
pub fn va_00581b50_forward(a: i32, b: i32, target: &mut dyn FnMut(i32, i32, i32)) {
    target(a, b, 0);
}
