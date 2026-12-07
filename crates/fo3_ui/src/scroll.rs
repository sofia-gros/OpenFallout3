//! スクロール刻み数の計算。
use crate::tile_state::{FloatTile, SCROLL_POS_TRAIT};

/// 主タイルの残量と経過量から刻み数を決める（原典 0x00661f20）。
/// 主タイルが無ければ何もしない。刻み数は 1 で初期化し、
/// 経過量が正で残量が経過量の内側にあるときだけ
/// progress = 件数シーム * (経過 - 残量) / 経過、n = 丸めシーム(progress) + 1 とし、
/// n > 2 なら n、それ以外は 2 を刻み数とする。この内側でのみ、
/// 刻み数が 1 より大きければ主タイルへ刻み幅を書く。
/// 条件の外では刻み数は 1 のまま。副タイルがあれば常に項目数 trait へ刻み数を書く。
pub fn scroll_step_count(
    primary: Option<&mut FloatTile>,
    secondary: Option<&mut FloatTile>,
    elapsed: f32,
    scroll_delta_trait: i32,
    number_of_items_trait: i32,
    item_count: impl Fn() -> u32,
    round: impl Fn(f32) -> i32,
) -> Option<i32> {
    let primary = primary?;
    let remaining = primary.get_float(SCROLL_POS_TRAIT);
    let mut count: i32 = 1;
    if elapsed > 0.0 && remaining > 0.0 && remaining < elapsed {
        let progress = item_count() as f32 * (elapsed - remaining) / elapsed;
        let n = round(progress) + 1;
        if n > 2 {
            count = n;
        } else {
            count = 2;
        }
        if count > 1 {
            primary.set_float(scroll_delta_trait, (elapsed - remaining) / (count - 1) as f32, true);
        }
    }
    if let Some(secondary) = secondary {
        secondary.set_float(number_of_items_trait, count as f32, true);
    }
    Some(count)
}
