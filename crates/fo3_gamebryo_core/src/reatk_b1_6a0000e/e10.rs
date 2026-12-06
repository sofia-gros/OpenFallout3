//! 0x006adc20: 範囲効果の対象走査。

/// リスト要素の参照要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AreaRef {
    pub target: i32,
    pub actor: Option<i32>,
    pub eligible: i32,
    pub distance: f32,
    pub blocked: bool,
}

/// 0x006adc20: 無効なら即 return。範囲値が正なら、大域係数*scale を int 化して
/// 乗じた半径でリストを走査する（空要素で停止）。術者自身・除外対象・不適格・
/// 半径外・遮蔽中の actor を除き、フィルタ受理と適用が成功した対象へ通知し、
/// 除外対象が無く未通知で術者がいて種別が 0 か 5 のとき一度だけ完了通知する。
#[allow(clippy::too_many_arguments)]
pub fn area_apply(
    enabled: i32,
    area_value: i32,
    global_mult: f32,
    scale: f32,
    exclude: Option<i32>,
    has_filter: bool,
    source: Option<i32>,
    magic_kind: i32,
    effect_id: i32,
    refs: &[Option<AreaRef>],
    done: &mut bool,
    mut accepts: impl FnMut(i32) -> bool,
    mut apply: impl FnMut(i32) -> bool,
    mut ev: impl FnMut(String),
) {
    if enabled == 0 {
        return;
    }
    let mut radius = area_value;
    if radius > 0 {
        radius *= (global_mult * scale) as i32;
        let mut notified = *done;
        for node in refs {
            let r = match node {
                Some(r) => *r,
                None => break,
            };
            let is_source = source.is_some() && r.actor == source;
            if !is_source
                && Some(r.target) != exclude
                && r.eligible != 0
                && r.distance <= radius as f32
                && (r.actor.is_none() || !r.blocked)
                && (!has_filter || accepts(r.target))
                && apply(r.target)
            {
                if has_filter {
                    ev(format!("applied:{}", r.target));
                }
                if exclude.is_none() && !notified && source.is_some() && (magic_kind == 0 || magic_kind == 5) {
                    notified = true;
                    *done = true;
                    ev(format!("notify:{}", effect_id));
                }
            }
        }
    }
}
