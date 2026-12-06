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
    (width as f32 / 2.0) - (extent as f64 * factor) as f32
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
