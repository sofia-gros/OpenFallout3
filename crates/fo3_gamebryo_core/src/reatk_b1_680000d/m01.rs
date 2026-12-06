//! VATS 部位命中率まわり: 0068f0d0 / 0068f570 / 006931c0。

/// 部位エントリ（limb_index は部位種別からの変換を seam で済ませた値）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbChance {
    pub kind: i32,
    pub limb_index: i32,
    pub has_tile: bool,
    pub meter: f32,
    pub hit_chance: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PercentOpts {
    pub no_weapon_or_melee: bool,
    pub actor_flag: bool,
    /// キュー先頭が同部位のときの基礎数（本体は別関数の戻り）。一致しない場合は無効として扱うため
    /// 呼び出し側は一致時のみ Some 相当として base+1 を使う。不一致時は i32::MIN を渡す。
    pub queued_count_base: i32,
    pub state_flag4: bool,
    pub bonus_per_count: f32,
}

/// 0x0068f0d0: 同部位エントリ同士で meter は小さい方へ寄せ、hit_chance は大きい方へ寄せた後、
/// 各エントリの命中率表示文字列を作る。タイル生成などの副作用は呼び出し側 seam。
pub fn limb_percent_texts(items: &mut [LimbChance], opts: &PercentOpts) -> Vec<String> {
    let n = items.len();
    for i in 0..n {
        if (1..=12).contains(&items[i].kind) {
            for j in (i + 1)..n {
                if items[j].limb_index == items[i].limb_index {
                    if items[j].meter < items[i].meter {
                        items[i].meter = items[j].meter;
                    }
                    if items[j].hit_chance > items[i].hit_chance {
                        items[i].hit_chance = items[j].hit_chance;
                    }
                }
            }
        }
    }
    let mut texts = Vec::with_capacity(n);
    for item in items.iter_mut() {
        let count = if opts.queued_count_base >= 0 { opts.queued_count_base + 1 } else { 0 };
        let pct = if opts.no_weapon_or_melee && opts.actor_flag {
            item.hit_chance = 0.0;
            0
        } else if count > 0 && opts.state_flag4 {
            ((item.hit_chance * 100.0 + opts.bonus_per_count * count as f32) as i32).clamp(0, 95)
        } else {
            ((item.hit_chance * 100.0) as i32).clamp(0, 95)
        };
        texts.push(format!("{}%", pct));
    }
    texts
}

#[derive(Clone, Copy, Debug)]
pub struct HitChanceIn {
    pub target_present: bool,
    pub base_result: f32,
    pub bound_x: f32,
    pub bound_fallback: f32,
    pub close_weapon_or_none: bool,
    /// 視線トレース結果。None はトレース失敗（既定値へ戻す正典分岐）。
    pub los_minimum: Option<f32>,
    pub los_default: f32,
    pub distance: f32,
    pub effects_value: f32,
    pub target_chance: f32,
    pub limb_byte: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitChanceOut {
    pub result: f32,
    pub bound_x: f32,
    pub state_flag4: bool,
    pub target_chance: f32,
    pub limb: i32,
}

/// 0x0068f570: 命中率の本体計算（基礎値は seam）。範囲・視線・効果の後処理を正典順で行う。
pub fn compute_hit_chance(inp: &HitChanceIn) -> HitChanceOut {
    if !inp.target_present {
        return HitChanceOut { result: 0.0, bound_x: 0.0, state_flag4: false, target_chance: inp.target_chance, limb: -1 };
    }
    let mut bound_x = inp.bound_x;
    if bound_x < 1.0 {
        bound_x = inp.bound_fallback;
    }
    let result = inp.base_result;
    let mut invalid = false;
    if inp.close_weapon_or_none {
        let minimum = inp.los_minimum.unwrap_or(inp.los_default);
        if minimum > inp.distance * 2.0 {
            invalid = true;
        }
    }
    let maximum = if invalid { 0.0 } else { result };
    let state_flag4 = inp.effects_value != 0.0;
    let mut result = result;
    if maximum > result {
        result = maximum;
    }
    let mut target_chance = inp.target_chance;
    if target_chance == 0.0 && result > 0.0 {
        target_chance = result;
    }
    HitChanceOut { result, bound_x, state_flag4, target_chance, limb: inp.limb_byte }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbState {
    pub done: bool,
    pub started: bool,
    pub failed: bool,
    pub chance: f32,
    pub active: bool,
    pub limb: i32,
}

/// 0x006931c0 のタイムアウト補完: 完了済みの平均を未完了（chance<=0）へ入れ、全て完了扱いにする。
pub fn fill_missing_chances(limbs: &mut [LimbState]) {
    let mut count: i32 = 0;
    let mut sum: f32 = 0.0;
    for limb in limbs.iter() {
        if limb.done {
            count += 1;
            sum += limb.chance;
        }
    }
    for limb in limbs.iter_mut() {
        if !limb.done {
            if limb.chance <= 0.0 {
                limb.chance = sum / count as f32;
            }
            limb.done = true;
            limb.started = true;
            limb.failed = false;
        }
    }
}

/// 0x006931c0 の全完了判定: 未完了かつアクティブな部位が無く、次の対象が無いこと。
pub fn all_limbs_done(limbs: &[LimbState], next_exists: bool) -> bool {
    let all = limbs.iter().all(|l| l.done || !l.active);
    all && !next_exists
}
