//! 007cff00〜007d3430 区間: キュー/リスト操作と戦闘手続きの状態遷移の下書き。

use crate::b121::common::CallLog;

/// 行168: キューの排出。空なら帰る。先頭を取り除き、保持フラグがあれば掃除して落とす。
/// 以後、条件を満たす先頭を取り除き続け、満たさない先頭で止まる。
pub fn va007cff00_drain(
    items: &mut Vec<(bool, bool, f32)>, // (条件A: 参照の状態, 条件B: 時刻超過, 時刻) の先頭列モデル
    threshold_const: f32,
    has_f24: bool,
    log: &mut CallLog,
) {
    if items.is_empty() {
        return;
    }
    if items[0].0 && false {
        return; // 先頭ポインタが無い場合の早期帰還はモデル上は到達しない
    }
    items.remove(0);
    log.call("remove_head");
    if has_f24 {
        log.call("cleanup_current");
    }
    loop {
        if items.is_empty() {
            return;
        }
        let (cond_a, cond_b, t) = items[0];
        if cond_a || (cond_b && t > threshold_const) {
            items.remove(0);
            log.call("remove_head");
        } else {
            if cond_b {
                log.call("switch_current");
                log.call("notify(0x19,1)");
            }
            return;
        }
    }
}

/// 行173: リスト全消去。保持物があれば掃除シームを呼び、要素を順に破棄する。
pub fn va007d0630_clear(list_len: usize, has_handle: bool, log: &mut CallLog) {
    if has_handle {
        log.call("cleanup_current");
    }
    for _ in 0..list_len {
        log.call("delete_item");
    }
}

/// 行174: 所有者の後片付け。一覧消去、2つの解放、数値リセットの順。
pub fn va007d06c0_cleanup(has_unk10: bool, has_unk28: bool, has_unk2c: bool, log: &mut CallLog) -> (f32, f32, i32, i32) {
    va007d0630_clear(0, false, log);
    if has_unk10 {
        log.call("release10");
    }
    if has_unk28 {
        log.call("free28");
    }
    if has_unk2c {
        log.call("free2c");
    }
    (0.0, 0.0, 0, 0)
}

/// 行179: 破棄は行174の後片付けへの委譲。
pub fn va007d0a60_dtor(log: &mut CallLog) {
    log.call("cleanup_owner");
}

/// 行181: 構築。参照と境界を写し、値を 0 にし、参照があれば使用マークを付ける。
pub fn va007d1800_ctor(r: i32, b: i32, log: &mut CallLog) -> (i32, i32, i32) {
    if r != 0 {
        log.call("mark_used(1)");
    }
    (r, b, 0)
}

/// 行182: 対象クリア。保持対象と引数が一致したら対象を落とし、文言と状態を置く。
pub fn va007d1870_clear(target: &mut i32, arg: i32, message: &mut &'static str, state: &mut i32) {
    if *target == arg {
        *target = 0;
        *message = "Targeted reference pointer was cleared";
        *state = 1;
    }
}

/// 行188: 基底の構築。3つのフィールドを 0 にする。
pub fn va007d1d70_ctor() -> (i32, i32, i32) {
    (0, 0, 0)
}

/// 行189: 構築。ゼロ群、真フラグ、位置コピー、原点、引数フラグ、2つの volatile 0。
pub fn va007d1dd0_ctor(pos: crate::b121::common::Vec3, flag: u8, zero_vec: crate::b121::common::Vec3) -> (bool, crate::b121::common::Vec3, crate::b121::common::Vec3, u8, f32, f32) {
    (true, pos, zero_vec, flag, 0.0, 0.0)
}

/// 行198: 構築。3つの初期化子のみ（本体は空）。
pub fn va007d2670_ctor() -> (i32, f32, i32) {
    (0, 0.0, 0)
}

/// 行203: 距離の遅延計算。保持値が負なら計算シームで求めて保持し、それを返す。
pub fn va007d2b10_dist(held: &mut f32, computed: f32) -> f32 {
    if *held < 0.0 {
        *held = computed;
    }
    *held
}

/// 行204: 比較。a <= b + 定数シーム値(eps相当) なら 1。
pub fn va007d2b50_le(a: f32, b: f32, eps_const: f64) -> u8 {
    let mut result = 0u8;
    if (a as f64) <= (b as f64) + eps_const {
        result = 1;
    }
    result
}

/// 行205: 比較。first >= second + 定数シーム値 なら true。
pub fn va007d2b80_ge(first: f32, second: f32, eps_const: f64) -> bool {
    (first as f64) >= (second as f64) + eps_const
}

/// 行206: 文脈述語。文脈値が定数を超える場合に真を基本とし、
/// bit0 が立っていれば引数種別ごとに個別フィールドの正負で上書きする。
pub fn va007d2bb0_pred(ctx_value: f64, eps_const: f64, flags_a8: u32, which: i32, fields: [i32; 5]) -> bool {
    let mut result = false;
    if ctx_value > eps_const {
        result = true;
        if flags_a8 & 1 != 0 {
            match which {
                0x5c => result = fields[0] > 0,
                0x5d => result = fields[1] > 0,
                0x5e => result = fields[2] > 0,
                0x5f => result = fields[3] > 0,
                0x60 => result = fields[4] > 0,
                _ => {}
            }
        }
    }
    result
}

/// 行208: 距離の遅延計算（行203と同形の別関数）。
pub fn va007d2d10_dist(held: &mut f32, computed: f32) -> f32 {
    if *held < 0.0 {
        *held = computed;
    }
    *held
}

/// 行214: 構築。初期化子と本体代入の混在。大きな構造の初期値群を返す。
pub struct BigInit {
    pub name_token: u32,
    pub unk1c: i32,
    pub unk10: i32,
    pub m40: f32,
    pub unk14: i32,
    pub unk18: i32,
    pub m34: i32,
    pub m30: i32,
    pub m3c: f32,
    pub m38: f32,
}

/// 行214本体。
pub fn va007d30f0_ctor() -> BigInit {
    BigInit {
        name_token: 0x00e1d2d4,
        unk1c: 0xff,
        unk10: 0,
        m40: -f32::MAX,
        unk14: 3,
        unk18: 3,
        m34: 0x100,
        m30: 0,
        m3c: -1.0,
        m38: -1.0,
    }
}

/// 行215: 選択。index が 255 でなく現在対象がある場合だけ、
/// 選択シームが成功したら前対象を退避し、現在を落として選択 index を置く。
pub fn va007d31c0_select(index: i32, has_current: bool, select_ok: bool, current: &mut i32, previous: &mut i32, selected: &mut i32) {
    if index != 255 && has_current {
        if select_ok {
            *previous = *current;
            *current = 0;
            *selected = index;
        }
    }
}

/// 行217: 状態遷移。状態2で経過が duration を超えたら次状態2・状態3へ。
pub fn va007d3430_state(state: &mut i32, next: &mut i32, now: f32, start: f32, duration: f32) {
    if *state == 2 && now - start > duration {
        *next = 2;
        *state = 3;
    }
}

/// 行184: 保存列。基底保存→参照2件→フラグ1バイト。
pub fn va007d19e0_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write_ref(reference,0)", "write_ref(base_object,0)", "write(flag,1,0)"]
}

/// 行199: 保存列。基底保存→3つの4バイト→武器参照。
pub fn va007d2690_save_ops() -> Vec<&'static str> {
    vec!["base_save", "write(field10,4,0)", "write(field14,4,0)", "write(field18,4,0)", "write_ref(weapon,0)"]
}

/// 行212: 保存列。4つの4バイト、6つのタイマー保存、時刻保存、フラグと値。
pub fn va007d2f90_save_ops() -> Vec<&'static str> {
    vec![
        "base_save", "write(value10,4,0)", "write(value14,4,0)", "write(value18,4,0)", "write(value1c,4,0)",
        "save_timer20", "save_timer28", "save_timer30", "save_timer38", "save_timer40", "save_timer48",
        "save_timestamp60", "write(flag50,1,0)", "write(value54,4,0)",
    ]
}

/// 行218（部分）: 攻撃種別セレクタ。本体の候補収集・重み判定・優先選択を写し、
/// 状態読み取り系はシーム入力に分離する。乱数選択はシームで供給する。
pub struct SelectorSeams {
    pub busy: bool,
    pub ready: bool,
    pub special: bool,
    pub scale: f32,
    pub actor_rate: f32,
    pub speed_factor: f32,
    pub weights: [f32; 5],
    pub times: [f32; 5],
    pub context_flags: u32,
    pub direction_ok: [bool; 5],
    pub skill_mode: bool,
    pub chances: [i32; 5],
    pub random_pick: i32,   // 候補が複数の場合のシーム選択（choices への添字でなく乱数値）
    pub weighted_pick: i32, // 重み付き抽選のシーム乱数値
    pub input_threshold_const: f32,
    pub actor_flags: u32,
    pub table: [u32; 5],
}

/// 行218本体: 255 = 未選択。
pub fn va007d3460_select(input: f32, limit: f32, s: &SelectorSeams, log: &mut CallLog) -> u32 {
    let mut selected = 255u32;
    let mut count = 0usize;
    let mut weights_hit = [false; 5];
    let mut choices = [255u32; 5];
    if s.busy {
        return 255;
    }
    if !s.ready {
        log.call("prepare_state");
    }
    let special = s.special && !(input <= limit + 0.0);
    let scale = if special { s.scale } else { 1.0 };
    let actor_rate = if s.actor_rate <= 0.0 { 1.0 } else { s.actor_rate };
    let base_scale = scale * limit;
    for i in 0..5 {
        let weight = s.weights[i];
        if weight > 1.0 && !s.skill_mode {
            continue;
        }
        let threshold = (weight * scale).max(base_scale);
        let time = s.times[i];
        if time < 0.0 {
            continue;
        }
        let direction = (i + 92) as u32;
        if s.context_flags & 1 != 0 && !s.direction_ok[i] {
            continue;
        }
        let candidate = input + time * s.speed_factor / actor_rate;
        if !(candidate <= threshold && (weight <= base_scale || threshold * 0.66 < candidate)) {
            continue;
        }
        choices[count] = direction;
        count += 1;
        weights_hit[i] = true;
    }
    if count == 0 {
        return 255;
    }
    for i in count..5 {
        choices[i] = 255;
    }
    if count == 1 {
        selected = choices[0];
    } else if count > 1 && special && s.context_flags & 1 == 0 {
        // 乱数シーム: 候補数で割った余りで選ぶ
        selected = choices[(s.random_pick.unsigned_abs() as usize) % count];
    }
    if selected == 255 {
        if s.context_flags & 1 == 0 {
            let mut preference = 255usize;
            if weights_hit[2] && input < s.input_threshold_const {
                preference = 2;
            } else if weights_hit[1] && input > limit * 1.25 {
                preference = 1;
            } else if weights_hit[3] && s.actor_flags & 4 != 0 {
                preference = 3;
            } else if weights_hit[4] && s.actor_flags & 8 != 0 {
                preference = 4;
            } else if weights_hit[0] {
                preference = 0;
            }
            if preference != 255 {
                selected = s.table[preference];
            }
        }
        if selected == 255 {
            let mut total = 0i32;
            for i in 0..count {
                total += s.chances[(choices[i] - 92) as usize];
            }
            if total > 0 {
                let choice = s.weighted_pick;
                let mut sum = 0i32;
                for i in 0..count {
                    sum += s.chances[(choices[i] - 92) as usize];
                    if choice <= sum {
                        selected = choices[i];
                        break;
                    }
                }
            }
        }
    }
    selected
}

#[cfg(test)]
#[path = "m06_combat_a_tests.rs"]
mod tests;
