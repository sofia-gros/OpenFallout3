//! VATS 部位命中率まわり: 0068f0d0 / 0068f570 / 006931c0。

/// 部位エントリ（limb_index は部位種別からの変換を seam で済ませた値）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbChance {
    pub kind: i32,
    pub limb_index: i32,
    pub has_tile: bool,
    pub meter: f32,
    pub hit_chance: f32,
    /// この項目に対するキュー件数 (先頭コマンドの種別が一致するときだけ
    /// 基礎数+1、他は 0。正典は項目ごとに求める)
    pub queued_count: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct PercentOpts {
    pub no_weapon_or_melee: bool,
    pub actor_flag: bool,
    /// キュー先頭が同部位のときの基礎数（本体は別関数の戻り）。一致しない場合は無効として扱うため
    /// 呼び出し側は一致時のみ Some 相当として base+1 を使う。不一致時は i32::MIN を渡す。
    pub queued_count_base: i32,
    pub state_flag4: bool,
    /// 件数あたりの加算量 (整数の大域値)
    pub bonus_per_count: i32,
}

/// 0x0068f0d0: 同部位エントリ同士で meter は小さい方へ寄せ、hit_chance は大きい方へ寄せた後、
/// 各エントリの命中率表示文字列を作る。タイル生成などの副作用は呼び出し側 seam。
pub fn limb_percent_texts(
    items: &mut [LimbChance],
    opts: &PercentOpts,
    log: &mut dyn FnMut(&'static str),
) -> Vec<String> {
    let n = items.len();
    for i in 0..n {
        if (1..=12).contains(&items[i].kind) {
            for j in (i + 1)..n {
                if items[j].limb_index == items[i].limb_index {
                    // 正典: 相手のタイルが無ければ生成し、種別で宛先を変えて
                    // trait へ 0.0 を書く
                    if !items[j].has_tile {
                        log("create_tile_other");
                        items[j].has_tile = true;
                    }
                    if items[j].kind == 1 {
                        log("tile_fa3_zero_self");
                    } else {
                        log("tile_fa3_zero_other");
                    }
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
        // 正典: 文字列書き込みの直前に、タイルが無ければ生成する
        if !item.has_tile {
            log("create_tile_item");
            item.has_tile = true;
        }
        let count = item.queued_count;
        let pct = if opts.no_weapon_or_melee && opts.actor_flag {
            item.hit_chance = 0.0;
            0
        } else if count > 0 && opts.state_flag4 {
            // パーセント計算は double で行い切り捨てる
            ((item.hit_chance as f64 * 100.0 + opts.bonus_per_count as f64 * count as f64) as i32).clamp(0, 95)
        } else {
            ((item.hit_chance as f64 * 100.0) as i32).clamp(0, 95)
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
    /// 検証呼び出しが書き換えた後の最大値 (呼び出しが値を返す場合のみ)
    pub maximum_after_call: Option<f32>,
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
    // bound_x >= 1.0 でも早期リターンは無い: 後段の処理は全て実行される。
    // 代替値への差し替えだけが bound_x < 1.0 のときの単文 if。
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
    let mut maximum = if invalid { 0.0 } else { result };
    // 正典: 検証呼び出しは最大値を書き換え得る
    if let Some(m) = inp.maximum_after_call {
        maximum = m;
    }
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

/// 0x006931c0 本体の状態。
#[derive(Clone, Debug, Default)]
pub struct VatsMainState {
    /// 対象キューの状態 (1 = 点灯経路、3 = 遷移済み)
    pub state: i32,
    pub lit: bool,
    pub enabled: bool,
    /// 状態3へ遷移した時刻 (タイムアウト判定の基準)
    pub state_since: u32,
    /// 完了時に落とされる大域フラグ
    pub flag44c: bool,
    /// 対象の完了が本体側で確定したか
    pub target_done: bool,
}

/// 0x006931c0 本体の対象 seam。
#[derive(Clone, Copy, Debug)]
pub struct VatsMainTarget {
    /// 対象が完了済みか
    pub complete: bool,
    /// 部位位置がマーカー大域と一致するか (値取得ループ用)
    pub pos_is_marker: bool,
    /// 値取得 seam の成否 (false の部位は処理されない)
    pub start_ok: bool,
    /// 頭部エントリまでの距離 (300 未満で優先選択)
    pub header_value: f32,
    /// 頭部エントリが存在するか
    pub header_present: bool,
    /// この対象が前回対象の大域と同一か
    pub is_previous: bool,
    /// 前回選択の部位が一覧に存在するか
    pub prior_present: bool,
    /// 一覧先頭の部位 (前回選択が無いときの fallback)
    pub first_limb: i32,
    /// 胴体部位の識別子 (部位 0 のエントリ値)
    pub limb: i32,
    /// 対象の種別 (2 のとき完了時に追加呼び出し)
    pub target_type: i32,
    /// 対象アクターの v40 判定 (false のときだけ準備呼び出し2件)
    pub actor_v40: bool,
}

/// 完了ブロックの現在対象選択: 頭部エントリが近く前回対象でなければ
/// それを、 前回対象なら前回選択 (無ければ先頭部位) を、胴体があれば
/// 26 を、それ以外は現在部位の写像値を選ぶ。
fn completion_select(
    s: &VatsMainState,
    t: &VatsMainTarget,
    torso: Option<i32>,
    previous_selection: i32,
    log: &mut dyn FnMut(&'static str),
) -> i32 {
    let _ = s;
    if t.header_present && t.header_value < 300.0 && !t.is_previous {
        log("select_header");
        25
    } else if t.is_previous {
        if t.prior_present {
            previous_selection
        } else {
            t.first_limb
        }
    } else if torso.is_some() {
        log("select_torso");
        26
    } else {
        log("select_current");
        t.limb
    }
}

/// 0x006931c0 本体: 入口ゲート (対象なし/閉鎖中は false)、状態1の
/// 点灯経路 (点灯処理は lit でないときだけ、末尾呼び出しは毎回)、
/// lit 解除経路、未完了対象の処理 (準備呼び出し、状態3遷移または
/// 2000ms 超過での chance 補完、命中率再計算、完了ブロック、次候補、
/// 値取得ループ、第2完了ブロック)、完了済み対象での状態3→2 遷移。
#[allow(clippy::too_many_arguments)]
pub fn vats_main_update(
    s: &mut VatsMainState,
    target: Option<&VatsMainTarget>,
    closing: bool,
    unk2b4: bool,
    now: u32,
    limbs: &mut [LimbState],
    heading: bool,
    proc_v6a: bool,
    has_weapon: bool,
    is_melee: bool,
    previous_selection: i32,
    log: &mut dyn FnMut(&'static str),
) -> bool {
    // 入口ゲート
    let t = match target {
        Some(t) if !closing => t,
        _ => return false,
    };
    if s.state == 1 {
        if !s.lit {
            s.enabled = true;
            log("enable_targets");
            s.lit = true;
            log("light_on");
        }
        // 状態1では毎回呼ばれる末尾呼び出し
        log("call_e770");
        return true;
    }
    if s.lit {
        s.lit = false;
        log("unlight");
        // 正典: lit 解除では呼び出しが2件 (対象解除 → 追加解除) あり、
        // その後に enabled を落とす。
        log("highlight_clear_a");
        log("highlight_clear_b");
        s.enabled = false;
        log("call_ed00_1");
        return false;
    }
    if t.complete {
        // 状態3の処理は末尾: 完了済み対象でのみ状態を 2 へ戻す
        if s.state == 3 {
            s.state = 2;
            log("to_state2_marker");
        }
        return true;
    }
    // 未完了対象
    if !unk2b4 && !s.flag44c {
        log("target_prepare_a");
        if !t.actor_v40 {
            log("target_prepare_b");
            log("target_prepare_c");
        }
    }
    if s.state != 3 {
        s.state = 3;
        s.state_since = now;
        log("to_state3");
    } else if now.wrapping_sub(s.state_since) > 2000 {
        // 正典: done 走査の後、補完ループの前に準備呼び出しがある。
        log("target_prepare_c");
        log("fill_chances");
        fill_missing_chances(limbs);
        s.state_since = now;
    }
    log("recompute_chance");
    // 胴体 (部位 0) と次候補の走査
    let torso = limbs.iter().find(|l| l.limb == 0).map(|l| l.limb);
    let next_idx = limbs
        .iter()
        .position(|l| !l.done && !l.started && (!heading || l.active));
    if all_limbs_done(limbs, next_idx.is_some()) {
        // 完了ブロック (第1)
        log("recompute_percent");
        log("call_e400");
        let _selection = completion_select(s, t, torso, previous_selection, log);
        s.target_done = true;
        s.flag44c = false;
        s.state = 2;
        log("to_state2");
        log("target_prepare_c");
        if t.target_type == 2 || proc_v6a || !has_weapon || is_melee {
            log("call_ed00_1");
        }
        log("visibility_update");
        return true;
    }
    if let Some(i) = next_idx {
        log("update_current");
        if !limbs[i].started {
            log("call_ed00_1");
            limbs[i].started = true;
        }
    }
    // 値取得ループ
    log("limb_values");
    let mut ok = true;
    let n = limbs.len();
    for i in 0..n {
        if !limbs[i].started {
            continue;
        }
        if !t.start_ok {
            log("start_failed");
            continue;
        }
        if t.pos_is_marker {
            log("refresh_markers");
        }
        if limbs[i].failed {
            // 検証失敗: failed のまま started を落とす
            limbs[i].started = false;
        } else {
            limbs[i].done = true;
        }
        if !limbs[i].done && limbs[i].active {
            ok = false;
        }
        log("limb_chance");
        if ok && i + 1 == n {
            // 完了ブロック (第2)
            log("recompute_percent");
            log("call_e400");
            let _selection = completion_select(s, t, torso, previous_selection, log);
            s.target_done = true;
            s.state = 2;
            log("to_state2");
            log("target_prepare_c");
            log("visibility_update");
            if t.target_type == 2 || proc_v6a || !has_weapon || is_melee {
                log("call_ed00_1");
            }
            s.flag44c = false;
            return true;
        }
    }
    log("tail_call_a");
    log("tail_call_b");
    true
}
