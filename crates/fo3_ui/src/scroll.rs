//! スクロール刻み数の計算。
use crate::tile_state::{FloatTile, SCROLL_POS_TRAIT};

/// 主タイルの残量と経過量から刻み数を決める。
/// 主タイルが無ければ何もしない。残量が経過量の内側なら
/// progress = 乱数シーム * (経過 - 残量) / 経過、n = 丸めシーム(progress) + 1 とし、n > 2 のときだけ採用、
/// それ以外は 2。刻み数が 1 より大きければ主タイルへ刻み幅を書き、
/// 副タイルがあれば項目数 trait へ刻み数を書く。
pub fn scroll_step_count(
    primary: Option<&mut FloatTile>,
    secondary: Option<&mut FloatTile>,
    elapsed: f32,
    scroll_delta_trait: i32,
    number_of_items_trait: i32,
    random: impl Fn() -> f32,
    round: impl Fn(f32) -> i32,
) -> Option<i32> {
    let primary = primary?;
    let remaining = primary.get_float(SCROLL_POS_TRAIT);
    let mut count: i32 = 1;
    if elapsed > 0.0 && remaining > 0.0 && remaining < elapsed {
        let progress = random() * (elapsed - remaining) / elapsed;
        let n = round(progress) + 1;
        if n > 2 {
            count = n;
        }
    } else {
        count = 2;
    }
    if count > 1 {
        primary.set_float(scroll_delta_trait, (elapsed - remaining) / (count - 1) as f32, true);
    }
    if let Some(secondary) = secondary {
        secondary.set_float(number_of_items_trait, count as f32, true);
    }
    Some(count)
}
