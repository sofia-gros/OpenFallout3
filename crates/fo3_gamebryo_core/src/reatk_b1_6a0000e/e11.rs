//! 0x006ae220: 対象への押し出し効果量計算と適用。

/// 対象の要約。
#[derive(Clone, Debug, PartialEq)]
pub struct PushIn {
    pub bound_max_z: f32,
    pub bound_min_z: f32,
    pub pos: [f32; 3],
    pub av10: i32,
    pub av11: i32,
    pub rate: f32,
    pub name: String,
}

/// 0x006ae220: バウンド高さの 3/4 を中心に取り、中心と発生位置の距離・対象の
/// 値 2 つと率から減衰関数で効果量を求め、大域上限で丸める。
/// 閾値超なら process の slot414、中間帯なら術者座標系へ変換した 2 点とともに
/// slot468(術者, 量*2, 0)、正の量でデバッグ有効ならログ出力。
#[allow(clippy::too_many_arguments)]
pub fn push_effect(
    t: &PushIn,
    pos: [f32; 3],
    item_value: i32,
    fparam: f32,
    global_mult: f32,
    cap: f32,
    thresh: f32,
    caster_node: Option<bool>,
    global_a: [f32; 3],
    global_b: [f32; 3],
    debug_on: bool,
    mut falloff: impl FnMut(i32, i32, f32, i32, i32, f32) -> f32,
    mut transform: impl FnMut([f32; 3]) -> [f32; 3],
    mut ev: impl FnMut(String),
) {
    let height = t.bound_max_z - t.bound_min_z;
    let mut center = t.pos;
    center[2] += height * 0.75;
    let delta = [center[0] - pos[0], center[1] - pos[1], center[2] - pos[2]];
    let len = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
    let mut r = falloff(
        fparam as i32,
        (item_value as f32 * global_mult) as i32,
        len,
        t.av10,
        t.av11,
        t.rate,
    );
    if r > cap {
        r = cap;
    }
    if r > thresh {
        ev(format!("proc414:{}", r));
    } else if r > 0.0 {
        if let Some(has_node) = caster_node {
            let mut a = global_a;
            let mut b = global_b;
            if has_node {
                a = transform(pos);
                b = transform(center);
            }
            ev(format!("slot468:{}:{:?}:{:?}", r * 2.0, b, a));
        }
    }
    if r > 0.0 && debug_on {
        ev(format!("log:{}:{}", r, t.name));
    }
}
