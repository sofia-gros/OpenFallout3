//! 背の高い草のインスタンス配置の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

use super::b022_grass::{
    get_or_create_grass_group_located, ArrayHolder, GrassGroupSeams, GrassParamBlock,
};

/// 草インスタンス配置の乱数シーム。
pub struct GrassRandom<'a> {
    /// 位置パック値で乱数を初期化する。
    pub seed: &'a mut dyn FnMut(u32),
    /// 次の乱数値を返す（0..=65535 系）。
    pub next: &'a mut dyn FnMut() -> u32,
}

/// 草インスタンスを配置する。
///
/// 全体カウンタへ個数を加算し、残量が尽きるまでグループを取得して
/// インスタンスを詰める。グループが得られない（ジオメトリが引け
/// ない）場合はその場で戻り、範囲更新もノード更新も VB セット生
/// 成も行わない。使うグループは取得・生成処理が返したものそのも
/// ので、後から条件で探し直すことはしない。各インスタンスでは
/// 位置パックで乱数を初期化し、第 1 乱数でスケール
/// （(1 - m + m*0.5*r) × 入力スケール、1 以上は 0.99、負は 0 へ
/// クランプ）、第 2 乱数で角度成分（floor(第3値 × r2 × 100)）を
/// 加える。乱数式とスケール式は倍精度で評価し、代入時に 1 回だけ
/// 単精度へ丸める。第 3 値との積は単精度同士の積を倍精度で
/// 100 倍し、単精度へ丸める。グループごとに範囲更新を呼び、最後
/// にノード更新シームと VB セット生成シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn populate_grass_instances(
    holder: &mut ArrayHolder,
    total_counter: &mut u32,
    key: usize,
    cell_x: i32,
    cell_y: i32,
    param: &GrassParamBlock,
    positions: &[[f32; 3]],
    scales: &[f32],
    mut count: u16,
    seams: &mut GrassGroupSeams,
    random: &mut GrassRandom,
    pack_position: impl Fn(&[f32; 3]) -> u32,
    node_update: impl FnOnce(),
    vb_create: impl FnOnce(usize, usize),
) {
    *total_counter += count as u32;
    let mut index = 0usize;
    while count > 0 {
        // 取得・生成が返したグループをそのまま使う。得られなけれ
        // ば即座に戻る（範囲更新・後段処理は一切行わない）。
        let Some((cache_idx, gi, remaining)) =
            get_or_create_grass_group_located(holder, param, cell_x, cell_y, seams)
        else {
            return;
        };
        for _ in 0..remaining {
            if count == 0 {
                break;
            }
            (random.seed)(pack_position(&positions[index]));
            let mut instance = [
                positions[index][0],
                positions[index][1],
                positions[index][2],
                0.0,
            ];
            // 倍精度で評価し、代入時に 1 回だけ単精度へ丸める。
            let rand1 = ((random.next)() as f64 / 65534.0 - 1.0) as f32;
            instance[3] = ((1.0 - param.spread_factor as f64
                + param.spread_factor as f64 * 0.5 * rand1 as f64)
                * scales[index] as f64) as f32;
            if instance[3] >= 1.0 {
                instance[3] = 0.99;
            } else if instance[3] < 0.0 {
                instance[3] = 0.0;
            }
            let rand2 = ((random.next)() as f64 / 32767.0 * 2.0 - 1.0) as f32;
            // 第 3 値（浮動小数）との積は単精度同士で取り、それを
            // 倍精度で 100 倍してから単精度へ丸める。
            let value = ((param.third_value * rand2) as f64 * 100.0) as f32;
            instance[3] = value.floor() + instance[3];
            holder.caches[cache_idx].groups[gi]
                .instances
                .push((instance, key));
            count -= 1;
            index += 1;
        }
        holder.caches[cache_idx].groups[gi].bounds_updates += 1;
    }
    node_update();
    if let Some(cache_idx) = holder.get_at(param.word_at_04) {
        let _ = cache_idx;
        vb_create(key, key);
    }
}

#[cfg(test)]
mod tests;
