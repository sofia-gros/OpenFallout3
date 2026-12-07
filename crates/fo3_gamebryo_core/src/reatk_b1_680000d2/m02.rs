//! 00691390: VATS メニュー初期化。未同定の定数・呼び先は seam（引数）で受ける。

/// 対象スコア: score = c1 / (vertical>0 ? vertical : fallback)
///   + (c2 - wrapped) / c2、wrapped は angle>180 で wrap-angle、horizontal は |wrapped|。
pub fn target_score(angle: f32, vertical: f32, c1: f32, c2: f32, wrap: f32, fallback: f32) -> (f32, f32, f32) {
    let wrapped = if angle > 180.0 { wrap - angle } else { angle };
    let denom = if vertical > 0.0 { vertical } else { fallback };
    let score = c1 / denom + (c2 - wrapped) / c2;
    (score, wrapped.abs(), vertical)
}

#[derive(Clone, Debug)]
pub struct ScoredEntry {
    pub score: f32,
    pub horizontal: f32,
    pub vertical: f32,
    pub visible: bool,
    pub parts: Vec<i32>,
    pub kind: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub best: Option<usize>,
    pub found: bool,
    pub selected_part: Option<i32>,
}

/// 最適対象選択: score 超過（未 found 時）または近接条件で差し替え。
/// 差し替え時に horizontal<閾値なら found。選択 part は対象 kind==1 のとき
/// part 列から kind==1 を探し、無ければ先頭 part のまま。
pub fn select_best(entries: &[ScoredEntry], threshold: f32) -> Selection {
    let mut best: Option<usize> = None;
    let mut best_score = 0.0f32;
    let mut found = false;
    let mut selected_part: Option<i32> = None;
    for (i, e) in entries.iter().enumerate() {
        let by_score = e.score > best_score && !found;
        let by_prox = e.horizontal < threshold
            && e.visible
            && (best.is_none() || e.vertical < entries[best.unwrap()].vertical);
        if by_score || by_prox {
            if e.horizontal < threshold {
                found = true;
            }
            best_score = e.score;
            best = Some(i);
            selected_part = e.parts.first().copied();
            if e.kind == 1 {
                for p in &e.parts {
                    if *p == 1 {
                        selected_part = Some(*p);
                    }
                }
            }
        }
    }
    Selection { best, found, selected_part }
}

/// パネル横位置: available - extent + pad（PanelOffsetInit）。
pub fn panel_offset(available: f32, extent: f64, pad: f64) -> f32 {
    (available as f64 - extent + pad) as f32
}

/// パネル高さ: usable - extent。
pub fn usable_panel_height(usable: f32, extent: f32) -> f32 {
    usable - extent
}

/// 中央パネル x: width/2 - extent * factor。
pub fn center_panel_x(width: i32, extent: f32, factor: f64) -> f32 {
    // 正典: width / 2 は整数除算してから float 化する (奇数幅で 0.5 ずれる)
    ((width / 2) as f32) - (extent as f64 * factor) as f32
}

/// 下部パネル y: height - (2*safe_y + margin)。
pub fn bottom_panel_y(height: i32, safe_y: i32, margin: i32) -> i32 {
    height - (safe_y * 2 + margin)
}

/// AP ポイント: max = max(0, max(maximum, current))、current = max(0, current)。
pub fn ap_points(maximum: f32, current: f32) -> (f32, f32) {
    let max = 0.0f32.max(maximum.max(current));
    let cur = 0.0f32.max(current);
    (max, cur)
}

/// AP 割合: current / max。
pub fn ap_ratio(max: f32, current: f32) -> f32 {
    current / max
}

/// 武器タイル非表示条件: 武器なし、または kind<=2、または kind==10。
pub fn weapon_hides_tile(weapon_present: bool, kind: i32) -> bool {
    !weapon_present || kind <= 2 || kind == 10
}

/// モード番号: 条件成立で 27、それ以外は 21。
pub fn mode_index(cond: bool) -> i32 {
    if cond { 27 } else { 21 }
}

/// コスト不足でコストタイルを暗くするか: current < cost。
pub fn cost_dimmed(current: f32, cost: f32) -> bool {
    current < cost
}

/// 深度戻し適用: root の値が2定数のどちらかに一致するとき。
pub fn depth_restore_applies(value: f32, a: f32, b: f32) -> bool {
    value == a || value == b
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileCounts {
    pub unk80: i32,
    pub unk7c: i32,
    pub unk78: i32,
}

/// タイル生成ループ回数: unk80 は外部カウント回、unk7c は 10+1、unk78 は 10。
pub fn tile_loop_counts(external_count: i32) -> TileCounts {
    TileCounts { unk80: external_count, unk7c: 11, unk78: 10 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenGate {
    ReturnFalse,
    EmptyWithEvent,
    Proceed,
}

/// 冒頭ゲート: 既存メニュー or チェック成立で false、リスト空なら false（flag 時はイベント付き）。
pub fn open_gate(menu_exists: bool, check_3f4: bool, list_len: usize, flag19: bool) -> OpenGate {
    if menu_exists || check_3f4 {
        return OpenGate::ReturnFalse;
    }
    if list_len == 0 {
        if flag19 {
            return OpenGate::EmptyWithEvent;
        }
        return OpenGate::ReturnFalse;
    }
    OpenGate::Proceed
}

/// 無効対象の掃除で除去されるか: actor であり invalid のときだけ。
pub fn cleanup_removes(is_actor: bool, invalid: bool) -> bool {
    is_actor && invalid
}

/// 0x00691390 本体の入力。
#[derive(Clone, Debug, Default)]
pub struct VatsInitIn {
    pub menu_present: bool,
    pub menu_id_ok: bool,
    pub menu_has_tile: bool,
    /// 効果スポーンの成否に関わる入力
    pub effect_enabled: bool,
    /// パネル/タイル構築の成否 (失敗した段の番号。None は全成功)
    pub fail_step: Option<i32>,
    /// 対象列の件数 (全対象適用の2呼び出し分)
    pub target_count: usize,
    /// ルートタイルの trait 0xfa7 の値と書き込む深度 (最終ブロック用)
    pub root_fa7: f32,
    pub depth: f32,
    /// 出力取得の成否 (失敗時は後始末して false)
    pub output_ok: bool,
    /// 文字列書き込みのゲート
    pub string_gate: bool,
}

/// 0x00691390 本体: VATS メニュー初期化。
/// メニュー取得後の分岐、効果スポーン、全対象適用2件、音、パネルと
/// タイルの構築列 (失敗で false)、テクスチャ生成と有効化、出力取得
/// (失敗時は後始末して false)、最終ブロック (印の初期化、選択、
/// 入場音、フラグ群クリア、時刻印、コスト、文字列書き込み群、末尾
/// 呼び出し) を経て true を返す。
/// 既存ヘルパ群 (target_score / select_best / panel_offset /
/// ap_points / ap_ratio / weapon_hides_tile / mode_index /
/// cost_dimmed / depth_restore_applies / tile_loop_counts /
/// open_gate / cleanup_removes / center_panel_x) は構築列の部品。
pub fn vats_menu_init(inp: &VatsInitIn, log: &mut dyn FnMut(String)) -> bool {
    if !inp.menu_present || !inp.menu_id_ok {
        if inp.menu_has_tile {
            log("delete_menu".to_string());
        }
        log("fail".to_string());
        return false;
    }
    // 効果スポーン
    if inp.effect_enabled {
        log("spawn_effect".to_string());
        log("create_emitter".to_string());
        log("emitter_setup".to_string());
    }
    for _ in 0..inp.target_count {
        log("apply_target_a".to_string());
    }
    for _ in 0..inp.target_count {
        log("apply_target_b".to_string());
    }
    log("call_cfb90_true".to_string());
    log("sound_3002".to_string());
    // パネルとタイルの構築列
    for step in 0..20 {
        if inp.fail_step == Some(step) {
            log(format!("build_fail:{}", step));
            return false;
        }
        log(format!("build:{}", step));
    }
    // テクスチャ生成と有効化は無条件 (失敗分岐は存在しない)
    log("create_texture".to_string());
    log("image_active".to_string());
    if !inp.output_ok {
        log("cleanup_6194f0".to_string());
        return false;
    }
    // 最終ブロック: ルート trait が 6006.0 か 102.0 のときだけ深度を書く
    if inp.root_fa7 == 6006.0 || inp.root_fa7 == 102.0 {
        log("set_depth".to_string());
    }
    log("init_selection_globals".to_string());
    log("selection_first".to_string());
    log("clear_flag743e".to_string());
    log("enter_sound".to_string());
    log("clear_flags".to_string());
    log("store_time".to_string());
    log("compute_cost".to_string());
    if inp.string_gate {
        log("write_strings".to_string());
    }
    log("call_bfd010_false".to_string());
    true
}
