//! B026 ドラフト: セル境界・水リスナー・汎用ステート・毎フレーム更新の
//! 関数群 (ステージング単位)。
//!
//! 大域定数や他オブジェクトへの作用は名前つきシーム (引数/クロージャ)
//! として明示し、制御フローと計算順序は台帳トレース通り写す。

/// 4 成分 AABB。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb4 {
    /// 最小点。
    pub min: [f32; 4],
    /// 最大点。
    pub max: [f32; 4],
}

/// 生成されるアイテム (フォーム ID と参照先フィールド)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnedItem {
    /// フォーム ID。
    pub form_id: u32,
    /// 元オブジェクトのフィールド値 (無ければ 0)。
    pub source_field: u32,
    /// 同一性設定シームが呼ばれたか。
    pub identity_set: bool,
}

/// ID カウンタが 0 へ回り込んだ時にだけ、ID ペアのアイテムを 2 つ作る。
///
/// 順序: 最初の ID = (n << 16) | 0x23 を組み立て、カウンタを
/// (現在値 + 1) & 0xffff で進めて書き戻す。進めた値が 0 の場合のみ
/// ID を 10 に差し替えて書き戻し、第 2 ID = (10 << 16) | 0x23 で
/// 2 つのアイテムを作る (各アイテムは同一性設定シームを通す)。
pub fn spawn_items_on_counter_wrap(
    n: u32,
    counter: &mut u16,
    source_field: u32,
    mut set_identity: impl FnMut(&mut SpawnedItem),
) -> Option<(SpawnedItem, SpawnedItem)> {
    let _first_id = ((n << 16) | 0x23) as u32;
    let mut id = ((*counter as u32 + 1) & 0xffff) as u16;
    *counter = id;
    if id != 0 {
        return None;
    }
    id = 10;
    *counter = id;
    let second_id = ((id as u32) << 16) | 0x23;
    let first_id = _first_id;
    let mut a = SpawnedItem { form_id: first_id, source_field, identity_set: false };
    set_identity(&mut a);
    let mut b = SpawnedItem { form_id: second_id, source_field, identity_set: false };
    set_identity(&mut b);
    Some((a, b))
}

/// 6 子の AABB を合成する: 初期値は最大 = 負側センチネル、最小 = 正側
/// センチネルとし、子ごとに最大は成分最大、最小は成分最小で更新する。
/// 合成後、各子について変換適用シームを順に呼ぶ。
pub fn combine_child_aabbs(
    negative_sentinel: f32,
    positive_sentinel: f32,
    mut child_aabb: impl FnMut(usize) -> Aabb4,
    mut apply_transform: impl FnMut(&mut Aabb4, usize),
) -> Aabb4 {
    let mut cur = Aabb4 {
        max: [negative_sentinel; 4],
        min: [positive_sentinel; 4],
    };
    for i in 0..6 {
        let b = child_aabb(i);
        for k in 0..4 {
            cur.max[k] = cur.max[k].max(b.max[k]);
            cur.min[k] = cur.min[k].min(b.min[k]);
        }
        let mut boxed = cur;
        apply_transform(&mut boxed, i);
        cur = boxed;
    }
    cur
}

/// ロード済みエリア境界のセル切替 (部分着地: セル切替の中核制御は
/// トレース通り、ファントムのワープ処理一式は名前つきシーム)。
///
/// 順序: セルが現在と異なり非 null なら、AABB 計算シームが失敗すれば
/// 何もせず戻り、成功すれば登録シーム→現在セル更新→再合成シームの
/// 順に呼ぶ。セルが null なら現在セルを null にして消去シームを呼び
/// 戻る。セルが有効な場合は最後にワープ処理シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn update_loaded_area_cell(
    current_cell: &mut Option<u32>,
    new_cell: Option<u32>,
    mut compute_aabb: impl FnMut(u32) -> bool,
    mut register_area: impl FnMut(u32),
    mut recompute: impl FnMut(),
    mut clear_area: impl FnMut(),
    mut warp_overlaps: impl FnMut(),
) {
    if new_cell != *current_cell && new_cell.is_some() {
        let cell = new_cell.unwrap();
        if !compute_aabb(cell) {
            return;
        }
        register_area(cell);
        *current_cell = new_cell;
        recompute();
    }
    if new_cell.is_none() {
        *current_cell = None;
        clear_area();
        return;
    }
    warp_overlaps();
}

/// 種別ごとのスケール定数群 (大域定数の差し込み点)。
#[derive(Debug, Clone, Copy)]
pub struct TypeScaleConstants {
    /// 種別 14 の値。
    pub case14: f32,
    /// 種別 8 / 29 の値。
    pub case8_29: f32,
    /// 種別 10 の値。
    pub case10: f32,
    /// 種別 20 の値。
    pub case20: f32,
    /// 既定値。
    pub default_value: f32,
    /// メトリクス閾値。
    pub metric_threshold: f32,
    /// 全体乗数。
    pub global_multiplier: f32,
}

/// 種別コード (下位 7 ビット) で基礎値を選び、調整ありならメトリクスが
/// 閾値未満の時に比率で縮小し、最後に全体乗数と scale を掛ける。
/// 入力が無ければ scale をそのまま返す。
pub fn scaled_value_by_type(
    scale: f32,
    input: Option<(u32, Option<f32>)>,
    adjust: bool,
    constants: &TypeScaleConstants,
) -> f32 {
    let Some((type_code, metric)) = input else {
        return scale;
    };
    let mut value = match type_code & 0x7f {
        14 => constants.case14,
        8 | 29 => constants.case8_29,
        10 => constants.case10,
        20 => constants.case20,
        _ => constants.default_value,
    };
    if adjust {
        let metric = metric.unwrap_or(0.0);
        if metric < constants.metric_threshold {
            value = value * (metric / constants.metric_threshold);
        }
    }
    value = constants.global_multiplier * value;
    value = value * scale;
    value
}

/// 水リスナー: スケール 1.0 で初期化し、辺の長さ (大域値シーム) の
/// 二乗個のスカラー領域を確保する。
#[derive(Debug)]
pub struct WaterListener {
    /// スケール (初期値 1.0)。
    pub scale: f32,
    /// 辺の長さ。
    pub side: i32,
    /// スカラー領域 (side * side 個)。
    pub data: Vec<f32>,
}

impl WaterListener {
    /// 辺の長さを受けて生成する。
    pub fn new(side: i32) -> WaterListener {
        WaterListener {
            scale: 1.0,
            side,
            data: vec![0.0; (side * side) as usize],
        }
    }
}

/// 汎用ステート: 全フィールド 0、種別だけ 2 で生成する。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GenericState {
    /// フィールド 0x00。
    pub field_00: u32,
    /// フィールド 0x04。
    pub field_04: u32,
    /// フィールド 0x08。
    pub field_08: u32,
    /// フィールド 0x0c。
    pub field_0c: u32,
    /// フィールド 0x10。
    pub field_10: u32,
    /// フィールド 0x14。
    pub field_14: u32,
    /// 種別 (生成時 2)。
    pub kind: u32,
}

impl GenericState {
    /// 生成する。
    pub fn new() -> GenericState {
        GenericState { kind: 2, ..Default::default() }
    }
}

/// 毎フレーム更新の入力スナップショット。
#[derive(Debug, Clone, Copy, Default)]
pub struct FrameUpdateInput {
    /// 大域オブジェクトが存在するか。
    pub has_global: bool,
    /// 大域フラグ (0x3c) が立っているか。
    pub global_flag: bool,
    /// 閾値チェック結果。
    pub threshold_ok: bool,
    /// モード (1 か否か)。
    pub mode: i32,
    /// マネージャがアクティブか。
    pub manager_active: bool,
    /// 時刻 (ミリ秒相当)。
    pub now_ms: f64,
    /// フェード開始時刻。
    pub fade_start_ms: f64,
    /// フェード係数の分母定数。
    pub fade_divisor: f64,
}

/// 毎フレーム更新の状態。
#[derive(Debug, Clone, Copy, Default)]
pub struct FrameUpdateState {
    /// フラグ群。
    pub flags: u32,
    /// 刻印時刻。
    pub stamp: f64,
    /// 時刻。
    pub time: f64,
    /// フェード値。
    pub fade: f32,
}

/// 毎フレーム更新 (部分着地: 外側の制御フローとフラグ/フェード計算は
/// トレース通り、内部の各サブステップは名前つきシームとして
/// 呼び出し順を effects ログに残す)。
///
/// 順序: 大域フラグがあれば時刻を取得し、閾値 OK なら flags |= 4、
/// そうでなければ flags &= !4。モード 1 かつ非アクティブなら単独
/// ステップ、そうでなければ通常ステップ群 (有効化時は flags |= 1 と
/// 一連のサブステップ、部品更新、刻印更新、フェード再計算) を行う。
/// フェードが 0 を下回ったら 0 に丸め、後片付けシームを呼んで
/// flags の下位 2 ビットを落とす。
pub fn frame_update(
    state: &mut FrameUpdateState,
    input: &FrameUpdateInput,
    current_stamp: f64,
    mut effect: impl FnMut(&'static str),
) {
    effect("context33");
    if !input.has_global || !input.global_flag {
        return;
    }
    state.time = input.now_ms;
    if input.has_global && input.global_flag && input.threshold_ok {
        state.flags |= 4;
    } else {
        state.flags &= !4;
        if input.mode == 1 && !input.manager_active {
            effect("step_single");
            return;
        }
        effect("step_main");
        if input.manager_active {
            state.flags |= 1;
            for name in ["s1", "s2", "s3", "s4", "s5"] {
                effect(name);
            }
            for name in ["c20", "c24", "c2c", "c28"] {
                effect(name);
            }
            if ((state.flags & 0x20) != 0 && state.stamp < current_stamp) || input.manager_active {
                effect("evaluate");
                for name in ["c30", "c34"] {
                    effect(name);
                }
                state.stamp = current_stamp;
            }
            for name in ["c30u", "c34u", "c38u"] {
                effect(name);
            }
            if state.fade > 0.0 {
                let mut fade = 1.0 - (input.now_ms - input.fade_start_ms) / (input.fade_divisor * 1000.0);
                if fade < 0.0 {
                    fade = 0.0;
                }
                state.fade = fade as f32;
                effect("cleanup");
                state.flags &= !3;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_only_on_wrap() {
        let mut counter: u16 = 5;
        let none = spawn_items_on_counter_wrap(2, &mut counter, 9, |_| {});
        assert!(none.is_none());
        assert_eq!(counter, 6);
        let mut counter: u16 = 0xffff;
        let some = spawn_items_on_counter_wrap(2, &mut counter, 9, |item| item.identity_set = true);
        let (a, b) = some.expect("wrap spawns");
        assert_eq!(counter, 10);
        assert_eq!(a.form_id, (2 << 16) | 0x23);
        assert_eq!(b.form_id, (10 << 16) | 0x23);
        assert!(a.identity_set && b.identity_set);
        assert_eq!(a.source_field, 9);
    }

    #[test]
    fn scaled_value_cases() {
        let c = TypeScaleConstants {
            case14: 14.0,
            case8_29: 8.0,
            case10: 10.0,
            case20: 20.0,
            default_value: 1.0,
            metric_threshold: 100.0,
            global_multiplier: 2.0,
        };
        // 入力なしは scale そのまま。
        assert_eq!(scaled_value_by_type(3.0, None, true, &c), 3.0);
        // 種別 14、調整なし: 14 * 2 * 3 = 84。
        assert_eq!(scaled_value_by_type(3.0, Some((14, None)), false, &c), 84.0);
        // 種別 8、メトリクス 50 < 100: 8 * 0.5 * 2 * 1 = 8。
        assert_eq!(scaled_value_by_type(1.0, Some((8, Some(50.0))), true, &c), 8.0);
        // 種別は下位 7 ビットで見る: 0x80|20 → 20。
        assert_eq!(scaled_value_by_type(1.0, Some((0x80 | 20, None)), false, &c), 40.0);
    }

    #[test]
    fn water_listener_allocates_side_squared() {
        let w = WaterListener::new(4);
        assert_eq!(w.scale, 1.0);
        assert_eq!(w.data.len(), 16);
    }

    #[test]
    fn generic_state_kind_is_two() {
        assert_eq!(GenericState::new().kind, 2);
    }

    #[test]
    fn combine_aabbs_merges_six_children() {
        let out = combine_child_aabbs(-1.0e30, 1.0e30, |i| Aabb4 {
            min: [-(i as f32), 0.0, 0.0, 0.0],
            max: [i as f32, 1.0, 0.0, 0.0],
        }, |_, _| {});
        assert_eq!(out.max[0], 5.0);
        assert_eq!(out.min[0], -5.0);
        assert_eq!(out.max[1], 1.0);
    }
}
