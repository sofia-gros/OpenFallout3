//! プロセス／所有者まわりの下書き群（第3群）。

/// VA 00765440: 上限を条件で差し替え、値を [下限, 上限] へ収めて設定する。
/// トレース: 下限より小さい→下限、上限より大きい→上限、それ以外は値そのまま。
pub fn clamp_and_set(
    value: f32,
    lower: f32,
    default_limit: f32,
    alt_limit: f32,
    use_alt: bool,
    mut set: impl FnMut(f32),
) {
    let mut limit = default_limit;
    if use_alt {
        limit = alt_limit;
    }
    if lower > value {
        set(lower);
    } else if limit < value {
        set(limit);
    } else {
        set(value);
    }
}

/// VA 007662d0: 位置差分を作り、z 範囲内なら z 差分を 0 にし、
/// 追加フラグで半径を広げて距離判定する。
pub fn within_radius(
    me: [f32; 3],
    p: [f32; 3],
    radius_in: f32,
    extra: bool,
    mut dist_le: impl FnMut([f32; 3], f32) -> bool,
) -> bool {
    let mut d = [me[0] - p[0], me[1] - p[1], me[2] - p[2]];
    let lo = me[2] - 30.0;
    if p[2] > lo {
        let hi = me[2] + 128.0 + 30.0;
        if p[2] < hi {
            d[2] = 0.0;
        }
    }
    let mut radius = radius_in;
    if extra {
        radius += 32.0;
    }
    dist_le(d, radius)
}

/// VA 007664d0: 対象を引き、照会が 0 でなければフラグ分岐で設定を書き込む。
pub fn form_setting(
    form: Option<&mut (i32, u8, u8, u8)>,
    setting: u8,
) {
    // (query, flag_b, flag_c, value) のタプルで表現する
    let (query, flag_b, flag_c, value) = match form {
        Some(f) => f,
        None => return,
    };
    if *query == 0 {
        return;
    }
    if *flag_b == 0 {
        *flag_c = 0;
        *value = setting;
    } else {
        *flag_b = 0;
    }
}

/// VA 00766430: 俳優でなければ何もしない。flag77 を立て、flag75 が真なら
/// flag74 も立てる。プロセスデータの種別が 0x1c のときだけ値を書き換える
/// （flag77 は直前に立てたため、到達すれば値は常に 0.3 になる）。
pub fn actor_mark(
    is_actor: bool,
    flag77: &mut bool,
    flag75: bool,
    flag74: &mut bool,
    proc: Option<&mut (u32, f32)>,
) {
    if !is_actor {
        return;
    }
    *flag77 = true;
    if flag75 {
        *flag74 = true;
    }
    let (kind, value) = match proc {
        Some(p) => p,
        None => return,
    };
    if *kind != 0x1c {
        return;
    }
    if *flag77 {
        *value = 0.3;
    } else {
        *value = 20.0;
    }
}

/// VA 00765510: 参照→データ→ノードと辿れたら座標を 6.999040126800537 倍して返す。
/// 辿れなければ大域の既定座標を返す。
pub fn scaled_position(
    chain: Option<[f32; 3]>,
    default_pos: [f32; 3],
) -> [f32; 3] {
    if let Some(p) = chain {
        return [
            p[0] * 6.999040126800537,
            p[1] * 6.999040126800537,
            p[2] * 6.999040126800537,
        ];
    }
    default_pos
}

/// VA 00763a00: 回数上限つきで本人のステップと対象解決・対象ステップを繰り返す。
/// 常に false を返す。
pub fn step_loop(
    scale: f32,
    mut is_busy: impl FnMut() -> bool,
    mut step_self: impl FnMut(),
    mut resolve: impl FnMut() -> Option<usize>,
    mut target_busy: impl FnMut(usize) -> bool,
    mut step_target: impl FnMut(usize),
    mut reset_target: impl FnMut(usize),
) -> bool {
    let mut count = (scale * 4.0) as i32;
    let mut target: Option<usize> = None;
    while count != 0 {
        if is_busy() {
            break;
        }
        step_self();
        target = resolve();
        if let Some(t) = target {
            if !target_busy(t) {
                step_target(t);
            }
        }
        count -= 1;
    }
    if let Some(t) = target {
        if !target_busy(t) {
            reset_target(t);
        }
    }
    false
}

/// VA 007618c0: 話題の種別で分岐する応答選択。
pub fn topic_response(
    is_current: bool,
    kind: i32,
    talker: i32,
    info_owner: i32,
    mut fallback: impl FnMut() -> i32,
    mut case28: impl FnMut() -> i32,
    mut applicable: impl FnMut() -> bool,
    mut apply: impl FnMut() -> i32,
    has_unk08: bool,
    mut case13a: impl FnMut() -> i32,
    has_unk40: bool,
    mut case13b: impl FnMut() -> i32,
) -> i32 {
    let mut result = 0i32;
    let current = is_current;
    match kind {
        15 => {
            if info_owner == talker {
                result = talker;
            } else {
                result = fallback();
            }
        }
        28 => {
            result = case28();
        }
        1 | 2 | 7 => {
            if applicable() {
                result = apply();
            }
        }
        13 => {
            if current && has_unk08 {
                result = case13a();
            }
            if !has_unk40 {
                result = case13b();
            }
        }
        _ => {
            result = fallback();
        }
    }
    result
}

/// VA 00760260: リセット処理。フィールド初期化とリスト全解放の順序を写す。
/// 仮想呼び出し群はシームの記録列で表現する。
pub fn reset_object(
    fields: &mut (u8, i32, i32, i32, Option<usize>),
    list_entries: &mut Vec<Option<usize>>,
    mut seq: impl FnMut(&str),
    mut release: impl FnMut(usize),
    arg_ready: bool,
    self_ready: bool,
) {
    let (m30, m164, m194, m44, m64) = fields;
    seq("kind2");
    seq("v118_0");
    seq("v120_1");
    seq("v12c_0");
    seq("v49c");
    seq("reset524");
    *m30 &= !0x40;
    *m164 = 0;
    if let Some(p) = m64.take() {
        release(p);
    }
    seq("arg_reset");
    seq("v430_0");
    // リスト: 先頭を取り出して解放し、pop する操作を要素が尽きるまで繰り返す
    while list_entries.iter().any(|e| e.is_some()) || !list_entries.is_empty() {
        let p = list_entries.remove(0);
        if let Some(v) = p {
            release(v);
        }
        seq("pop_front");
        if list_entries.is_empty() {
            break;
        }
    }
    *m194 = 0;
    seq("clear_d0");
    seq("clear_6c");
    *m44 = 0;
    if !arg_ready && self_ready {
        seq("v84_arg");
    }
    seq("v64c_1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_clamp_and_set() {
        let mut got = Vec::new();
        clamp_and_set(5.0, 10.0, 100.0, 50.0, false, |v| got.push(v));
        clamp_and_set(500.0, 10.0, 100.0, 50.0, false, |v| got.push(v));
        clamp_and_set(50.0, 10.0, 100.0, 50.0, false, |v| got.push(v));
        clamp_and_set(80.0, 10.0, 100.0, 50.0, true, |v| got.push(v));
        assert_eq!(got, vec![10.0, 100.0, 50.0, 50.0]);
    }

    #[test]
    fn t_within_radius() {
        // z が範囲内なら d.z=0 になることを dist シームで観測する
        let mut seen = Vec::new();
        let r = within_radius([0.0, 0.0, 100.0], [3.0, 4.0, 120.0], 10.0, false, |d, rad| {
            seen.push((d, rad));
            true
        });
        assert!(r);
        assert_eq!(seen[0].0, [-3.0f32, -4.0, 0.0]);
        // z が範囲外なら d.z は残る。追加フラグで半径 +32。
        let mut seen2 = Vec::new();
        within_radius([0.0, 0.0, 100.0], [0.0, 0.0, 300.0], 10.0, true, |d, rad| {
            seen2.push((d, rad));
            false
        });
        assert_eq!(seen2[0].0[2], -200.0);
        assert_eq!(seen2[0].1, 42.0);
    }

    #[test]
    fn t_form_setting() {
        let mut f = (1i32, 0u8, 9u8, 0u8);
        form_setting(Some(&mut f), 7);
        assert_eq!(f, (1, 0, 0, 7));
        let mut g = (1i32, 1u8, 9u8, 0u8);
        form_setting(Some(&mut g), 7);
        assert_eq!(g, (1, 0, 9, 0));
        let mut h = (0i32, 0u8, 9u8, 0u8);
        form_setting(Some(&mut h), 7);
        assert_eq!(h, (0, 0, 9, 0));
    }

    #[test]
    fn t_topic() {
        // 種別15: 情報所有者==話者 → 話者
        assert_eq!(
            topic_response(false, 15, 42, 42, || 9, || 8, || false, || 7, false, || 6, false, || 5),
            42
        );
        // 種別15: 不一致 → fallback
        assert_eq!(
            topic_response(false, 15, 42, 1, || 9, || 8, || false, || 7, false, || 6, false, || 5),
            9
        );
        // 種別13: current かつ unk08 ありで上書き、その後 unk40 無しで再上書き
        assert_eq!(
            topic_response(true, 13, 0, 0, || 9, || 8, || false, || 7, true, || 6, false, || 5),
            5
        );
        // 種別1: 適用可能なら apply
        assert_eq!(
            topic_response(false, 1, 0, 0, || 9, || 8, || true, || 7, false, || 6, false, || 5),
            7
        );
        // 既定 → fallback
        assert_eq!(
            topic_response(false, 99, 0, 0, || 9, || 8, || false, || 7, false, || 6, false, || 5),
            9
        );
    }

    #[test]
    fn t_step_loop() {
        use std::cell::Cell;
        let steps = Cell::new(0i32);
        let r = step_loop(
            1.0,
            || false,
            || steps.set(steps.get() + 1),
            || Some(2usize),
            |_| false,
            |_| steps.set(steps.get() + 10),
            |_| steps.set(steps.get() + 100),
        );
        assert!(!r);
        // 4 回反復: self 4 + target 40、最後に reset 100
        assert_eq!(steps.get(), 4 + 40 + 100);
    }
}
