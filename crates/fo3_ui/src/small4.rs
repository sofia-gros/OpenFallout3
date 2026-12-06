//! 小規模関数群（数値・文字列・メニューサイズ）。

/// VA 00634dd0: サンプルシームを 2 回呼び、(int)(s1 - (s2*0.5 + base)) を返す。
pub fn sample_offset<S: FnMut() -> f32>(base: f32, sample: &mut S) -> i32 {
    let s = sample();
    (s - (sample() * 0.5 + base)) as i32
}


/// VA 0063f510: (int)(乱数シーム * 0.5 + offset) を返す。
pub fn half_random<R: FnMut() -> f32>(offset: f32, random: &mut R) -> i32 {
    (random() * 0.5 + offset) as i32
}


/// VA 0063f530: (float)(first * c1 / c2 * second)。c1/c2 は未特定定数シーム。
pub fn float_scale(first: f32, second: f32, c1: f32, c2: f32) -> f32 {
    first * c1 / c2 * second
}


/// VA 00683a60: グローバルハンドルを返すだけの getter。
pub fn global_handle(handle: usize) -> usize {
    handle
}


/// VA 0063fdf0: 配列を破棄する（take して drop）。
pub fn holder_clear<T>(items: &mut Option<Vec<T>>) {
    let _ = items.take();
}


/// VA 0063fd80: 対象シームの結果 * 2 - 1。
pub fn random_sign<T: FnMut(i32) -> i32>(target: &mut T) -> i32 {
    let result = target(2);
    result * 2 - 1
}


/// VA 0063fcd0: 32 未満のバイト値の最頻度を返す。
pub fn buffer_max_count(data: &[u8]) -> u32 {
    let mut counts = [0u32; 32];
    for b in data {
        if *b < 32 {
            counts[*b as usize] += 1;
        }
    }
    let mut maximum: u32 = 0;
    for c in counts {
        if maximum <= c {
            maximum = c;
        }
    }
    maximum
}

/// VA 00620be0 のグローバル状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuSizeGlobals {
    pub width: i32,
    pub height: i32,
    pub alt_width: i32,
    pub alt_height: i32,
}

/// VA 00620be0: メニューサイズをグローバルへ設定し、タイル特性へ反映する。
/// gate: 代替寸法を使うか判定するシーム（2 回呼ばれる）。
/// screen_w/screen_h: 画面寸法シーム。fallback_w/fallback_h: 未特定定数シーム。
pub fn menu_set_size<T: crate::seam::TileProps, G: FnMut() -> bool>(
    g: &mut MenuSizeGlobals,
    tile: &mut T,
    width: i32,
    height: i32,
    gate: &mut G,
    screen_w: f32,
    screen_h: f32,
    fallback_w: f32,
    fallback_h: f32,
) {
    if width > 0 {
        g.width = width;
        g.height = height;
        if height <= 0 {
            g.height = width;
        }
    }
    let v = if gate() { g.alt_width } else { g.width };
    tile.set_f32(0xfc0, v as f32, true);
    let v = if gate() { g.alt_height } else { g.height };
    tile.set_f32(0xfbf, v as f32, true);
    let w = screen_w;
    let h = screen_h;
    let r = if w > h { w / h * 960.0 } else { fallback_w };
    tile.set_f32(0xfb1, r, true);
    let w2 = screen_w;
    let h2 = screen_h;
    let r2 = if h2 > w2 { h2 / w2 * 1280.0 } else { fallback_h };
    tile.set_f32(0xfb0, r2, true);
}

/// VA 0063d290: フラグで状態 2、さもなくば乱数シーム一致で状態 1。
pub fn data_state<R: FnMut(u32, u32) -> u32>(part_flags: u8, index: u32, state: &mut i32, random: &mut R) {
    if part_flags & 1 != 0 {
        *state = 2;
    } else if index == random(1, 2) {
        *state = 1;
    }
}

/// VA 00625b00: 現在オブジェクトへの色設定シーム呼び出し。
pub fn set_current_color<S: FnMut(u32)>(color: u32, set: &mut S) {
    set(color);
}

/// VA 00625ae0 (HELD 行、自明な getter として下書きに含む):
/// 内包オブジェクトがあればその field04、無ければグローバルを 0 にして返す。
pub fn held_getter_5ae0(inner_field04: Option<u32>, global: &mut u32) -> u32 {
    if let Some(v) = inner_field04 {
        return v;
    }
    *global = 0;
    *global
}
