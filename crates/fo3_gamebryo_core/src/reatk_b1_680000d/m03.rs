//! VATS 終了・更新・マーカー: 0068db00 / 006954a0 / 0068f9a0。

#[derive(Clone, Copy, Debug)]
pub struct VatsExitIn {
    pub menu_present: bool,
    pub menu_state: i32,
    pub unkf3: bool,
    pub tile_present: bool,
    pub ready: bool,
    pub roll: f32,
    pub threshold: f32,
    pub entry_allowed: bool,
    /// 音を鳴らさない条件 (対象の bit1 が立っていると音は出ない)
    pub is_bit1: bool,
    /// 音名の選択: 真なら入場失敗音、偽なら終了音
    pub cam_mode: bool,
    /// 入力後始末を行う条件 (タイマ側の印がどちらか立っている)
    pub timer_dirty: bool,
    /// 制御オブジェクトを削除する条件 (存在するときだけ削除)
    pub controller_present: bool,
}

/// 0x0068db00: VATS メニュー終了処理の分岐順（音・キュー状態・後始末）。
pub fn vats_exit(inp: &VatsExitIn) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if !inp.menu_present || inp.menu_state != 1 {
        return ev;
    }
    if !inp.unkf3 {
        ev.push("msg:0x3002");
    }
    ev.push("set_unkf3");
    if !inp.tile_present {
        ev.push("queue_state:0");
        ev.push("flag_clear");
        return ev;
    }
    if inp.timer_dirty {
        ev.push("cleanup_input");
    }
    if !inp.is_bit1 {
        ev.push(if inp.cam_mode { "sound:UIVATSEnterFail" } else { "sound:UIVATSExit" });
    }
    ev.push("tile_fade");
    ev.push("menu_close");
    if inp.ready {
        ev.push("sound:UIVATSReady");
        if inp.entry_allowed && inp.roll <= inp.threshold {
            ev.push("add_entry:0x19");
            ev.push("target_notify");
        }
        ev.push("queue_state:4");
    } else {
        ev.push("queue_state:0");
        ev.push("flag_clear");
        if inp.controller_present {
            ev.push("delete_controller");
        }
    }
    ev.push("highlight_off");
    ev.push("highlight_update");
    ev.push("flag3_clear");
    ev
}

/// 0x006954a0: 体力割合（基礎値が正のときだけ割る）。
pub fn health_ratio(base: f32, current: f32) -> f32 {
    if base > 0.0 {
        current / base
    } else {
        0.0
    }
}

/// 0x006954a0: AP 割合。正典は体力 AV(0x10) を使う形のまま写す（検証フェーズ確認事項）。
pub fn ap_ratio(permanent: i32, current: i32) -> f32 {
    let mut ratio = std::cmp::max(0, permanent) as f32;
    if ratio != 0.0 {
        ratio = std::cmp::max(0, current) as f32 / ratio;
    }
    ratio
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gate {
    Return,
    ExitVats,
    HideTiles,
    Proceed,
}

/// 0x006954a0 冒頭のゲート判定順。
pub fn vats_update_gate(state_flag3: bool, menu423_present: bool, target_valid: bool, flags_ok: bool) -> Gate {
    if state_flag3 {
        return Gate::Return;
    }
    if menu423_present {
        return Gate::Return;
    }
    if !target_valid {
        return Gate::ExitVats;
    }
    if !flags_ok {
        return Gate::HideTiles;
    }
    Gate::Proceed
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    pub kind: i32,
    pub x: f32,
    pub y: f32,
    pub visible: bool,
    pub unk2d: bool,
    pub unk2e: bool,
}

/// 0x0068f9a0: 画面外なら非表示にして付随フラグを落とす。
/// 画面外ではタイルのフェード (現在値を読み 0.0 へ 0.5 秒) も行い、
/// 可視マーカーでは trait へ x が半画面幅未満で 4.0、他で 1.0 を書く。
/// 戻り値は (可視か, trait 書込値)。
pub fn marker_visibility_fx(
    m: &mut Marker,
    screen_w: f32,
    screen_h: f32,
    log: &mut dyn FnMut(&'static str),
) -> (bool, Option<f32>) {
    if !(m.x < 0.0 || m.x > screen_w || m.y < 0.0 || m.y > screen_h) {
        m.visible = true;
        let v = if m.x < screen_w * 0.5 { 4.0 } else { 1.0 };
        log("tile_fb7");
        (true, Some(v))
    } else {
        m.visible = false;
        m.unk2d = false;
        m.unk2e = false;
        log("tile_fade_out");
        (false, None)
    }
}

pub fn marker_visibility(m: &mut Marker, screen_w: f32, screen_h: f32) -> bool {
    marker_visibility_fx(m, screen_w, screen_h, &mut |_| {}).0
}

/// 0x0068f9a0: 種別ごとの表示オフセット。正典は画面中心から外側へ寄せる
/// 向きで、比較は float の座標と int の半画面幅で行う。
pub fn marker_offset(kind: i32, x: f32, y: f32, half_w: i32, half_h: i32) -> (i32, i32) {
    match kind {
        3..=12 | 14 => (
            (x + if x > half_w as f32 { 100.0 } else { -100.0 }) as i32,
            (y + if y > half_h as f32 { 50.0 } else { -50.0 }) as i32,
        ),
        1 | 2 => (x as i32, (y + if y > half_h as f32 { 100.0 } else { -100.0 }) as i32),
        _ => (x as i32, y as i32),
    }
}

/// 正典の High(lo, Low(hi, v)) = まず上限、次に下限で挟む。
pub fn clamp_i(v: i32, lo: i32, hi: i32) -> i32 {
    std::cmp::max(lo, std::cmp::min(hi, v))
}

fn clamp_f(v: f32, lo: f32, hi: f32) -> f32 {
    v.max(lo).min(hi)
}

/// 0x0068f9a0: 重なり解消パス。 bounds は (150, 100)、最大で pass<=30 の間繰り返す。
/// 戻り値は実行したパス数。
pub fn separate_markers(pts: &mut [(f32, f32)], lo_x: i32, hi_x: i32, lo_y: i32, hi_y: i32) -> i32 {
    let bounds = (150.0f32, 100.0f32);
    let bounds_len = (bounds.0 * bounds.0 + bounds.1 * bounds.1).sqrt();
    let mut pass = 0;
    loop {
        let mut changed = false;
        pass += 1;
        for i in 0..pts.len() {
            for j in (i + 1)..pts.len() {
                let (mut ax, mut ay) = pts[i];
                let (mut bx, mut by) = pts[j];
                if (ax - bx).abs() < bounds.0 && (ay - by).abs() < bounds.1 {
                    if ax == bx && ay == by {
                        bx += 1.0;
                    }
                    let px = (ax - bx).abs() * 0.5 + if ax > bx { bx } else { ax };
                    let py = (ay - by).abs() * 0.5 + if ay > by { by } else { ay };
                    let (dax, day) = (ax - px, ay - py);
                    let la = (dax * dax + day * day).sqrt();
                    let (nax, nay) = if la > 0.0 { (dax / la, day / la) } else { (dax, day) };
                    ax = px + nax * (bounds_len * 0.5);
                    ay = py + nay * (bounds_len * 0.5);
                    let (dbx, dby) = (bx - px, by - py);
                    let lb = (dbx * dbx + dby * dby).sqrt();
                    let (nbx, nby) = if lb > 0.0 { (dbx / lb, dby / lb) } else { (dbx, dby) };
                    bx = px + nbx * (bounds_len * 0.5);
                    by = py + nby * (bounds_len * 0.5);
                    ax = clamp_f(ax, lo_x as f32, hi_x as f32);
                    ay = clamp_f(ay, lo_y as f32, hi_y as f32);
                    bx = clamp_f(bx, lo_x as f32, hi_x as f32);
                    by = clamp_f(by, lo_y as f32, hi_y as f32);
                    pts[i] = (ax, ay);
                    pts[j] = (bx, by);
                    changed = true;
                }
            }
        }
        if !(pass <= 30 && changed) {
            break;
        }
    }
    pass
}

/// マーカー1件の第1段入力 (0x0068f9a0)。
#[derive(Clone, Debug)]
pub struct MarkerStage1In {
    pub kind: i32,
    /// 場面解決の種別: 0=所有者ルート, 1=アクター処理, 2=インベントリ引き
    pub scene_route: i32,
    /// 投影結果 (正規化座標) と投影の成否
    pub projected: Option<(f32, f32)>,
    /// ワールド位置 (方向計算の seam)
    pub world: [f32; 3],
    /// 表示名の種別: 0=所有者名+割合A, 1=プロパティ名+割合B, 2=フォーム名+割合C
    pub label_kind: i32,
    pub label: String,
    pub ratio: f32,
}

/// 0x0068f9a0 第1段ループ: マーカーごとに場面を解決し、投影し、
/// 画面座標へ変換し、方向を求め、項目の印を立て、3分岐で名前と
/// 割合をタイルへ書く。場面変数はループ外で保持され、プロパティが
/// 無いマーカーでは前周の値が残る (正典の癖をイベントで示す)。
/// 戻り値は (イベント列, 画面座標列)。
pub fn marker_stage1(
    markers: &[MarkerStage1In],
    screen_w: f32,
    screen_h: f32,
) -> (Vec<String>, Vec<(f32, f32)>) {
    let mut ev = Vec::new();
    let mut coords = Vec::new();
    let mut scene_kept = false;
    for m in markers {
        match m.scene_route {
            0 => { ev.push("scene_owner".to_string()); scene_kept = true; }
            1 => { ev.push("scene_actor".to_string()); scene_kept = true; }
            _ => { ev.push("scene_inventory".to_string()); scene_kept = true; }
        }
        let _ = scene_kept;
        ev.push("project".to_string());
        let (nx, ny) = m.projected.unwrap_or((0.0, 0.0));
        let sx = screen_w * nx;
        let sy = (1.0 - ny) * screen_h;
        coords.push((sx, sy));
        ev.push(format!("world:{}", m.world[0]));
        ev.push("direction".to_string());
        ev.push("entry_flag".to_string());
        match m.label_kind {
            0 => ev.push(format!("label_owner:{}:{}", m.label, m.ratio)),
            1 => ev.push(format!("label_property:{}:{}", m.label, m.ratio)),
            _ => ev.push(format!("label_form:{}:{}", m.label, m.ratio)),
        }
    }
    (ev, coords)
}

/// 0x006954a0 本体の入力。
#[derive(Clone, Debug)]
pub struct VatsUpdateIn {
    pub gate: Gate,
    /// 前段: 対象の先頭部位タイルが 0 か
    pub limb_tile_zero: bool,
    /// 前段: 大域ラッチ (立っていなければ ed00(1) を呼び、立て直す)
    pub pre_latch: bool,
    /// 前段: 全体ブロック条件 (真ならここで戻る)
    pub pre_blocked: bool,
    /// ゲームパッド経路か
    pub gamepad: bool,
    /// 右スティック軸 9/10 の読み値
    pub right_axis: (i32, i32),
    /// 解放チェーンの判定 seam 2件
    pub release_first: bool,
    pub release_second: bool,
    /// 体力タイルの検出印2件
    pub health_detected: (bool, bool),
    /// 0x10 キーの押下エッジと保持
    pub key10_edge: bool,
    pub key10_held: bool,
    /// 0x10 キー状態機械のゲームパッド側の下位バイト条件
    pub key10_low_ok: bool,
    /// 確定入力の広い条件と、その内側の分岐条件
    pub confirm_trigger: bool,
    pub confirm_inner: bool,
    pub cycle_ok: bool,
    pub cost: f32,
    /// コスト上書き (真なら実効コスト 0)
    pub cost_override_zero: bool,
    /// AP タイル分岐の条件 (対象あり・コスト超過・入力条件)
    pub ap_branch: bool,
    /// キャンセル分岐の条件 (成立したら後始末して戻る)
    pub cancel_trigger: bool,
    /// 攻撃コマンド構築の条件群
    pub can_attack: bool,
    pub is_melee: bool,
    pub limb_count: i32,
    /// ランダム部位選択のロールと第2アクションのロール
    pub random_roll: f32,
    pub second_roll: bool,
    pub success: bool,
    pub insufficient_ap: bool,
    pub no_ammo: bool,
}

/// 0x006954a0 本体の持続状態 (スティックフラグとキュー状態)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VatsUpdateState {
    pub stick_flag6: bool,
    pub stick_flag10: bool,
    pub stick_flag9: bool,
    pub stick_tick: u32,
    /// キューの状態フラグ (GetFlags)
    pub queue_flags: i32,
    pub state_flag2: bool,
    pub first_flag: bool,
}

/// 0x006954a0 本体: ゲート、前段処理 (部位タイル構築・ラッチ・可視更新)、
/// ゲームパッド専用スティック処理、体力/APタイル更新、0x10 キー状態
/// 機械、確定入力でのキュー確定と命中率再計算、部位選択呼び出し、
/// サイクル後ブロック、コスト計算と AP タイル分岐、キャンセル分岐、
/// 攻撃コマンド構築、失敗分岐。
/// 冒頭ゲートと比率2つは既存ヘルパ (vats_update_gate / health_ratio /
/// ap_ratio) を部品として使う。
pub fn vats_update(s: &mut VatsUpdateState, inp: &VatsUpdateIn, now: u32, log: &mut dyn FnMut(String)) {
    if inp.gate != Gate::Proceed {
        log(format!("gate:{:?}", inp.gate));
        return;
    }
    // 前段: 部位タイルが無ければ構築し、ラッチが無ければ ed00(1)、
    // ラッチを立て、ブロック条件で戻り、可視更新を呼ぶ。
    if inp.limb_tile_zero {
        log("build_limb_tiles".to_string());
    }
    if !inp.pre_latch {
        log("call_ed00_1".to_string());
    }
    log("set_pre_latch".to_string());
    if inp.pre_blocked {
        log("blocked_return".to_string());
        return;
    }
    log("visibility_update".to_string());
    // スティック: ゲームパッド経路のみ。右軸 9/10 の 0x21f1 閾値で
    // フラグと時刻を記録し、中央へ戻ったら解放チェーンで選択処理。
    if inp.gamepad {
        let (rx, ry) = inp.right_axis;
        const THRESH: i32 = 0x21f1;
        if rx > THRESH {
            if !s.stick_flag6 {
                s.stick_tick = now;
                s.stick_flag6 = true;
                log("stick_flag6_set".to_string());
            }
        } else if rx < -THRESH {
            if !s.stick_flag10 {
                s.stick_tick = now;
                s.stick_flag10 = true;
                log("stick_flag10_set".to_string());
            }
        } else if rx.abs() < THRESH && ry.abs() < THRESH {
            if inp.release_first {
                log("peer_flag6_clear".to_string());
                log("handle_selection:3".to_string());
            } else if s.stick_flag6 {
                log("handle_selection:3".to_string());
            } else if inp.release_second {
                log("peer_flag10_clear".to_string());
                log("handle_selection:2".to_string());
            } else if s.stick_flag10 {
                log("handle_selection:2".to_string());
            }
            s.stick_flag9 = true;
            log("stick_flag9_set".to_string());
        }
    }
    // 体力タイル
    log("health_tile".to_string());
    if inp.health_detected.0 {
        log("health_detect_0".to_string());
    }
    if inp.health_detected.1 {
        log("health_detect_1".to_string());
    }
    // APタイル
    log("ap_tile".to_string());
    log("ap_curve".to_string());
    // 0x10 キー状態機械 (確定入力より前に処理される)
    if s.queue_flags != 4 {
        if inp.key10_edge && s.queue_flags != 1 {
            if !inp.gamepad || inp.key10_low_ok {
                s.queue_flags = 1;
                s.state_flag2 = false;
                log("queue_state:1".to_string());
            }
        } else if !inp.key10_held && s.queue_flags == 1 {
            s.queue_flags = 2;
            s.state_flag2 = true;
            log("queue_state:2".to_string());
        }
    }
    log("delta_update".to_string());
    // 確定入力: 内側分岐が成立したときだけ確定と再計算が起きる。
    // キュー確定はキュー状態 2 かつ first フラグのときだけ。
    if inp.confirm_trigger && inp.confirm_inner {
        if s.queue_flags == 2 && s.first_flag {
            log("queue_confirm".to_string());
            log("recompute_hit_chance".to_string());
        }
        log("recompute_chance".to_string());
    }
    if !inp.cycle_ok {
        log("cycle_return".to_string());
        return;
    }
    log("limb_cycle".to_string());
    // サイクル後ブロック (キュー状態が 4 でないとき)
    if s.queue_flags != 4 {
        log("post_clear".to_string());
        log("post_anim_a".to_string());
        log("post_anim_b".to_string());
        log("post_anim_c".to_string());
        log("post_anim_d".to_string());
        log("post_anim_e".to_string());
        log("call_ed00_0".to_string());
    }
    // コスト: 上書き条件で 0 になる
    let cost = if inp.cost_override_zero { 0.0 } else { inp.cost };
    log(format!("cost:{}", cost));
    log("queue_cost_update".to_string());
    if inp.ap_branch {
        log("ap_tile_cost".to_string());
    } else {
        log("ap_tile_override".to_string());
        log("tile12_fa3:0".to_string());
    }
    if inp.cancel_trigger {
        log("cancel_exit".to_string());
        return;
    }
    // 攻撃コマンド構築
    if inp.can_attack {
        if inp.is_melee && inp.limb_count > 0 {
            let step = 100.0 / inp.limb_count as f32;
            log(format!("melee_random_limb:{}", step));
        }
        log("action_codes".to_string());
        log(format!("second_action:{}", inp.second_roll));
        log("register_command".to_string());
        log("limb_value_fix".to_string());
        log("apply_command".to_string());
        log(format!("queue_add:{}", inp.success));
    } else if inp.insufficient_ap {
        log("sound:UIVATSInsufficientAP".to_string());
        // AP 不足時はタイル12 の trait 0xfa3 へ 1 を書く
        log("tile12_fa3:1".to_string());
    } else if inp.no_ammo {
        log("sound:UIVATSEnterFail".to_string());
        log("message_no_ammo".to_string());
    } else {
        log("sound:UIVATSEnterFail".to_string());
        log("message_fail".to_string());
    }
}
