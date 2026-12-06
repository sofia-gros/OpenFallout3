//! B106: 関係・敵対・目標選択・消費の計算群 (台帳 G018)。
//! テストの期待値は台帳トレースだけから先に決めた。

/// VA 00710630 の入力。
pub struct RelationInput {
    pub self_flag181: bool,
    pub other_is_player: bool,
    pub other_flag181: bool,
    /// 自分が対象を所有リストに含むか (00703950)。
    pub self_holds_other: bool,
    /// 対象がプレイヤーを含むか。
    pub other_holds_player: bool,
    /// 対象が自分を含むか。
    pub other_holds_self: bool,
    /// 自分の関係値 (原典 FUN_006fa090)。
    pub self_relation: i32,
    /// 対象の関係値。
    pub other_relation: i32,
    /// 派閥反応 (0070b780 の戻り値)。
    pub faction_reaction: i32,
}

/// VA 00710630: 敵対関係の判定。
/// flag181 の分岐を先に処理し、関係値 3 は即 true。
/// b = (!a4 && other が自分を含む) || a2。
pub fn is_hostile_relation(input: &RelationInput, a2: bool, a4: bool, perk_hook: &mut dyn FnMut(&mut bool)) -> bool {
    if input.self_flag181 {
        if input.other_is_player {
            return input.self_holds_other;
        }
        return input.other_holds_player || input.other_holds_self;
    }
    if input.other_flag181 {
        // 再帰 (プレイヤー相手) の結果は呼び出し側で解決される分岐。
        // 本モデルでは other_holds_player を再帰結果の代わりに使わず、
        // 原典どおり「プレイヤーとの関係で判定する」印だけを残す。
        // ここでは下の通常経路へ進まず、self_relation を使う。
        return is_hostile_relation(
            &RelationInput {
                self_flag181: false,
                other_flag181: false,
                self_relation: input.self_relation,
                faction_reaction: input.faction_reaction,
                self_holds_other: input.self_holds_other,
                other_holds_player: input.other_holds_player,
                other_holds_self: input.other_holds_self,
                other_is_player: true,
                other_relation: input.other_relation,
            },
            a2,
            false,
            perk_hook,
        );
    }
    let r = input.self_relation;
    if r == 3 {
        return true;
    }
    let b = (!a4 && input.other_holds_self) || a2;
    let mut res = false;
    if input.other_is_player && input.self_holds_other {
        res = true;
    } else if b {
        if input.other_relation == 3 || (input.faction_reaction != 3 && input.faction_reaction != 2) {
            res = true;
        }
    } else {
        match r {
            3 => res = true,
            2 => {
                if input.faction_reaction <= 1 {
                    res = true;
                }
            }
            1 => {
                if input.faction_reaction == 1 {
                    res = true;
                }
            }
            _ => {}
        }
    }
    perk_hook(&mut res);
    res
}

/// VA 007107b0: 所有連鎖を辿る敵対判定の中核。
/// current が self に一致すれば true。usePlayer の場合は
/// プレイヤーへ切り替えて続行する (ループ構造は原典どおり)。
pub struct ChainStep {
    pub is_self: bool,
    pub is_player: bool,
    pub use_player: bool,
    pub has_owner: bool,
    pub holds_player: bool,
    pub holds_self: bool,
    pub self_query_blocked: bool,
    pub relation: i32,
    pub kind: i32,
    pub faction_state: i32,
}

pub fn chain_hostile(steps: &[ChainStep], self_blocked: bool) -> bool {
    for step in steps {
        if step.is_self {
            return true;
        }
        if step.use_player {
            if step.is_player {
                return !self_blocked;
            }
            if step.has_owner {
                if step.holds_player {
                    return false;
                }
                if step.holds_self {
                    return false;
                }
            }
            // self をプレイヤーに切り替えて次へ (原典の self 再代入)。
            continue;
        }
        if step.relation == 3 {
            return false;
        }
        let mut result = false;
        match step.kind {
            1 => {
                if step.faction_state == 2 {
                    result = true;
                }
            }
            2 => {
                if step.faction_state == 3 || step.faction_state == 2 {
                    result = true;
                }
            }
            _ => {}
        }
        return result;
    }
    false
}

/// VA 0070cf80 の入力値群 (取得はシーム済みの値)。
pub struct DispositionInput {
    pub has_target: bool,
    pub same_base: bool,
    pub owner_path: bool,
    pub race_reaction: i32,
    pub faction_reaction: i32,
    pub faction_flag: i32,
    pub combat_flag: i32,
    pub weapon_drawn: i32,
    pub disposition: i32,
    pub level: i32,
    pub target_av8: i32,
    pub value3: i32,
    pub target_av23: i32,
    pub is_creature: bool,
}

/// VA 0070cf80 の中核: 同一ベースなら 100。合成関数 (原典
/// FUN_00580c80) の結果へパークフックを適用し、[0,100] へ丸める。
/// 合成関数自体はシームで受ける。
pub fn disposition_value(
    input: &DispositionInput,
    compose: &dyn Fn(&DispositionInput) -> i32,
    perk_hook: &mut dyn FnMut(&mut f32),
) -> i32 {
    if !input.has_target {
        return 0;
    }
    if input.same_base {
        return 100;
    }
    let mut result = compose(input);
    let mut adjusted = result as f32;
    perk_hook(&mut adjusted);
    result = adjusted as i32;
    if result > 100 {
        result = 100;
    } else if result < 0 {
        result = 0;
    }
    result
}

/// VA 0070f2c0: 攻撃目標の選択。
/// 候補列を走査し、評価値 (00708fa0 シーム) が最大の候補を選ぶ。
/// 先頭要素の扱いは原典の do-while (sentinel で break) に合わせ、
/// 空列なら None。linked 経由の近接候補は呼び出し側で先に判定する。
pub fn select_best_target(candidates: &[usize], rating: &dyn Fn(usize) -> f32) -> Option<usize> {
    let mut best = 0.0f32;
    let mut result: Option<usize> = None;
    for &cand in candidates {
        let limit = rating(cand);
        if limit > best {
            result = Some(cand);
            best = limit;
        }
    }
    result
}

/// VA 00702db0 の中核: 射線の終端から後退した点でヒットを探し、
/// 無ければ球クエリへ切り替える。距離・中心スケール等の定数は
/// シームで受ける。戻り値はヒット対象の応答 (シーム) か 0。
#[allow(clippy::too_many_arguments)]
pub fn ray_probe(
    from: (f32, f32, f32),
    to: (f32, f32, f32),
    dist_const: f32,
    back_scale: f64,
    center_scale: f64,
    sphere_radius: f32,
    ray_hit: &dyn Fn((f32, f32, f32), (f32, f32, f32)) -> Option<usize>,
    sphere_hit: &dyn Fn((f32, f32, f32), f32) -> Option<usize>,
    respond: &dyn Fn(usize) -> usize,
) -> usize {
    let dir_raw = (to.0 - from.0, to.1 - from.1, to.2 - from.2);
    let len = (dir_raw.0 * dir_raw.0 + dir_raw.1 * dir_raw.1 + dir_raw.2 * dir_raw.2).sqrt();
    let dir = if len != 0.0 { (dir_raw.0 / len, dir_raw.1 / len, dir_raw.2 / len) } else { dir_raw };
    let step = (dir.0 * dist_const, dir.1 * dist_const, dir.2 * dist_const);
    let back = ((step.0 as f64 * back_scale) as f32, (step.1 as f64 * back_scale) as f32, (step.2 as f64 * back_scale) as f32);
    let start = (to.0 - back.0, to.1 - back.1, to.2 - back.2);
    let mut hit = ray_hit(start, dir);
    if hit.is_none() {
        let center = ((to.0 as f64 * center_scale) as f32, (to.1 as f64 * center_scale) as f32, (to.2 as f64 * center_scale) as f32);
        hit = sphere_hit(center, sphere_radius);
    }
    match hit {
        Some(h) => respond(h),
        None => 0,
    }
}

/// VA 00715950: 弾薬消費。消費後の残数を返す。
/// プロセス・武器・弾薬が揃わない場合は 0 を返し何もしない。
pub struct AmmoConsume {
    pub remaining_ammo: u32,
    pub weapon_multiplier: Option<u32>,
    pub capacity: u32,
}

pub fn consume_ammo(state: &mut AmmoConsume, requested_in: u32, ops: &mut Vec<&'static str>) -> u32 {
    let Some(_mult) = state.weapon_multiplier else {
        return 0;
    };
    let mut remaining = state.remaining_ammo;
    let mut requested = requested_in;
    if requested == 0xffff_ffff {
        requested = state.capacity;
    }
    if let Some(mult) = state.weapon_multiplier {
        requested = requested.wrapping_mul(mult);
    }
    if requested > remaining {
        requested = remaining;
    }
    remaining -= requested;
    state.remaining_ammo = remaining;
    ops.push("set_ammo_count");
    remaining
}

/// VA 00714830 の中核: トラップ接触ダメージの係数計算。
/// テーブル引きで得た damage/push/min_speed/continuous/death_push を
/// 入力とし、速度条件と抵抗を適用した最終ダメージを返す。
pub struct TrapParams {
    pub damage: f32,
    pub level: f32,
    pub level_weight: f32,
    pub push: f32,
    pub min_speed: f32,
    pub continuous: bool,
    pub death_push: Option<f32>,
    pub speed: f32,
    pub rel_speed: f32,
    pub resist_layer16: Option<f32>,
    pub resist_default: f32,
    pub dt: f32,
}

pub fn trap_damage(p: &TrapParams) -> (f32, f32, f32) {
    let mut damage = p.damage + p.level * p.level_weight;
    let mut push = p.push;
    let min_speed = if p.min_speed < 0.0 { 0.0 } else { p.min_speed.abs() };
    let death_push = p.death_push.unwrap_or(push / 10.0);
    let mut speed_mult = 1.0f32;
    if min_speed == 0.0 || p.speed >= min_speed {
        let div = if min_speed != 0.0 { min_speed } else { 10.0 };
        speed_mult = p.rel_speed / div;
        if speed_mult > 2.0 {
            speed_mult = 2.0;
        }
    } else {
        damage = 0.0;
    }
    if damage > 0.0 {
        let resist = match p.resist_layer16 {
            Some(r) => 1.0 - (r / 100.0).min(1.0),
            None => p.resist_default,
        };
        damage *= resist;
        if p.continuous {
            damage *= p.dt * speed_mult;
        }
        if p.continuous {
            push *= p.dt * speed_mult;
        }
    }
    (damage, push, death_push)
}

#[cfg(test)]
#[path = "nw_b106_relation_tests.rs"]
mod tests;
