//! B001 ドラフト: ステージング領域のモデル付きロジック行 (後半)。

/// 選択オブジェクトの解決: 種別 0/12/17/28 は選択中の値をそのまま返す。
/// 種別 2/3/8/16 は内部取得値があり、その種別判定が 7 の場合のみ
/// 選択値を返し、そうでなければ取得値を返す。
/// それ以外は 0 (None)。
pub fn codex_resolve_selection(kind: u32, selected: u32, inner: Option<(u32, u32)>) -> Option<u32> {
    match kind {
        0 | 12 | 17 | 28 => Some(selected),
        2 | 3 | 8 | 16 => match inner {
            Some((value, value_kind)) => {
                if value_kind == 7 {
                    Some(selected)
                } else {
                    Some(value)
                }
            }
            None => None,
        },
        _ => None,
    }
}

/// パッケージ位置情報のコピーイベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageCopyEvent {
    /// 種別を設定した
    SetType(i32),
    /// 値を設定した
    SetValue,
    /// 参照を設定した (種別固有の参照種別番号)
    SetRef(u8),
}

/// パッケージ位置のコピー: コピー元が null、または強制でなく
/// コピー元の種別が -1 なら何もしない。
/// 種別を設定した後、種別 0→値+参照, 1→種別1参照のみ,
/// 4→値+種別4参照, 5→値+種別5参照, 2/3/7→値のみ, 6→値のみ。
pub fn copy_package_location(source: Option<i32>, force: bool, events: &mut Vec<PackageCopyEvent>) {
    let kind = match source {
        Some(k) => k,
        None => return,
    };
    if !force && kind == -1 {
        return;
    }
    events.push(PackageCopyEvent::SetType(kind));
    match kind {
        0 => {
            events.push(PackageCopyEvent::SetValue);
            events.push(PackageCopyEvent::SetRef(0));
        }
        1 => events.push(PackageCopyEvent::SetRef(1)),
        4 => {
            events.push(PackageCopyEvent::SetValue);
            events.push(PackageCopyEvent::SetRef(4));
        }
        5 => {
            events.push(PackageCopyEvent::SetValue);
            events.push(PackageCopyEvent::SetRef(5));
        }
        2 | 3 | 7 | 6 => events.push(PackageCopyEvent::SetValue),
        _ => {}
    }
}

/// コンテキスト選択の解決: 種別 2 は即コンテキストを使う。
/// 種別 0 は値があればその値。種別 6 はコンテキストの解決結果があればそれ。
/// 種別 4/5 はコンテキストそのものを初期値とし、その所有者へ
/// アクションを適用した結果があればそれ、無ければコンテキスト。
/// 種別 3 はコンテキストがあればそれ。それ以外は None。
pub fn select_context(
    kind: u32,
    value: Option<u32>,
    context: Option<u32>,
    context_resolved: Option<u32>,
    owner_action_result: Option<u32>,
) -> Option<u32> {
    if kind == 2 {
        return context;
    }
    match kind {
        0 => {
            if value.is_some() {
                value
            } else {
                None
            }
        }
        6 => context_resolved,
        4 | 5 => match owner_action_result {
            Some(r) => Some(r),
            None => context,
        },
        3 => context,
        _ => None,
    }
}

/// 生成されるオブジェクトの種別 (ファクトリの戻りモデル)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatedObjectKind {
    /// 生成されない (種別 -1, 9, 17, 39)
    None,
    /// 種別 A (15, 28)
    KindA,
    /// 種別 B (18, 引数 0,0,0)
    KindB,
    /// 種別 C (21)
    KindC,
    /// 種別 D (22, 引数 0,0,0)
    KindD,
    /// 種別 E (23)
    KindE,
    /// 種別 F (24)
    KindF,
    /// 既定種別 (それ以外すべて)
    Default,
}

/// オブジェクト生成ファクトリ: 生成後、生成された場合のみ
/// 初期化シーム (種別を渡す) を呼ぶ。
pub fn create_object_by_type(kind: i32) -> (CreatedObjectKind, Option<i32>) {
    let created = match kind {
        -1 | 9 | 17 | 39 => CreatedObjectKind::None,
        15 | 28 => CreatedObjectKind::KindA,
        18 => CreatedObjectKind::KindB,
        21 => CreatedObjectKind::KindC,
        22 => CreatedObjectKind::KindD,
        23 => CreatedObjectKind::KindE,
        24 => CreatedObjectKind::KindF,
        _ => CreatedObjectKind::Default,
    };
    let init_arg = if created != CreatedObjectKind::None { Some(kind) } else { None };
    (created, init_arg)
}

/// グループ振り分けディスパッチのイベント。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GroupDispatchEvent {
    /// エントリへ (a, b, value) で呼び出した (グループ, インデックス)
    CallEntry(u32, usize, u32, u32, f32),
}

/// グループ振り分け: グループ 1→表3 (上限14), 2→表2 (上限16),
/// 0→表0 (上限15), 3→表1 (上限0)。
/// 表が無い、または上限超過なら即時復帰。エントリが無ければ復帰。
/// 表は「存在するインデックス集合」でモデル化する。
pub fn dispatch_by_group(
    group: u32,
    index: usize,
    a: u32,
    b: u32,
    value: f32,
    tables_present: [bool; 4],
    entry_present: impl Fn(usize) -> bool,
    events: &mut Vec<GroupDispatchEvent>,
) {
    let (table, limit) = match group {
        1 => (3, 14),
        2 => (2, 16),
        0 => (0, 15),
        3 => (1, 0),
        _ => return,
    };
    if !tables_present[table] || index > limit {
        return;
    }
    if !entry_present(index) {
        return;
    }
    events.push(GroupDispatchEvent::CallEntry(group, index, a, b, value));
}

/// アニメーション対象の確保と気分適用イベント。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoodEvent {
    /// 既存対象へ有効化を呼んだ
    ActivateExisting,
    /// 対象を新規作成した (引数 1, 15)
    CreateTarget,
    /// 作成直後の初期化シーム
    InitCreated,
    /// 気分値を適用した (気分+5, 1.0)
    ApplyMood(u32),
    /// 現在対象と一致しないため切替シームを呼んだ
    SwitchTarget,
}

/// 気分適用: 対象があれば有効化のみ。無ければ作成して初期化し、
/// blocked なら即時復帰。気分 0..7 は値 5..12 を 1.0 で適用する。
/// その後、現在対象と一致しなければ切替シームを呼ぶ。
pub fn apply_mood(
    has_target: bool,
    blocked: bool,
    mood: i32,
    current_matches: bool,
    events: &mut Vec<MoodEvent>,
) {
    if has_target {
        events.push(MoodEvent::ActivateExisting);
        return;
    }
    events.push(MoodEvent::CreateTarget);
    events.push(MoodEvent::InitCreated);
    if blocked {
        return;
    }
    if (0..=7).contains(&mood) {
        events.push(MoodEvent::ApplyMood((mood + 5) as u32));
    }
    if !current_matches {
        events.push(MoodEvent::SwitchTarget);
    }
}

/// メニュー遷移イベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuTransitionEvent {
    /// モード取得シーム (タイル値 ID 0x1771)
    QueryMode,
    /// 既定遷移シーム
    DefaultTransition,
    /// 遷移 A (引数 1, 0)
    TransitionA,
    /// 遷移 B (引数 1, 0, 1)
    TransitionB,
    /// 遷移 C (引数 1, 0)
    TransitionC,
}

/// メニュー遷移: 対象が存在し有効な場合のみ処理する。
/// モードが 0 なら既定遷移を呼び、モードを 1003 とする。
/// モード 1023→遷移A、1002/1035→遷移B、1003→遷移C。
pub fn menu_transition(present_and_enabled: bool, mode: i32, events: &mut Vec<MenuTransitionEvent>) {
    if !present_and_enabled {
        return;
    }
    events.push(MenuTransitionEvent::QueryMode);
    let mut mode = mode;
    if mode == 0 {
        events.push(MenuTransitionEvent::DefaultTransition);
        mode = 1003;
    }
    match mode {
        1023 => events.push(MenuTransitionEvent::TransitionA),
        1002 | 1035 => events.push(MenuTransitionEvent::TransitionB),
        1003 => events.push(MenuTransitionEvent::TransitionC),
        _ => {}
    }
}

/// 子セル判定付きの所有者判定イベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerCheckEvent {
    /// 子セル型への解決シーム
    ResolveChildCell,
    /// 参照型への解決シーム
    ResolveReference,
    /// 対象自身の述語シーム
    SelfPredicate,
    /// 解決オブジェクトの述語シーム
    ResolvedPredicate,
}

/// 所有者チェック (原典の分岐構造そのまま):
/// ゲート集合外なら自身の値のタグ照合 (Matches(tag)) 結果を返す。
/// 集合内では子セルへ解決し、その値が自身の値と一致した場合のみ
/// 種別で分岐する: 0x42/0x43 は自身の述語結果、
/// 0x3a..0x40 は参照オブジェクトへ解決し「自身の述語が真 かつ
/// 参照が存在 かつ 参照の述語が偽」の場合のみ true、それ以外は false。
/// 子セルの値が一致しなければ自身の値の解決値照合 (Matches(helperValue))。
/// matches_helper / matches_tag は照合シームの結果 (モデル入力)。
#[allow(clippy::too_many_arguments)]
pub fn owner_check(
    kind: u32,
    self_value: u32,
    child_cell_value: Option<u32>,
    reference_exists: bool,
    self_predicate: bool,
    resolved_predicate: bool,
    matches_helper: bool,
    matches_tag: bool,
) -> bool {
    let in_set = matches!(kind, 0x42 | 0x43 | 0x3a | 0x3b | 0x3c | 0x3d | 0x3e | 0x3f | 0x40);
    if !in_set {
        return matches_tag;
    }
    match child_cell_value {
        Some(child_value) if child_value == self_value => match kind {
            0x42 | 0x43 => self_predicate,
            0x3a..=0x40 => self_predicate && reference_exists && !resolved_predicate,
            _ => false,
        },
        Some(_) => matches_helper,
        None => matches_tag,
    }
}

/// アニメーション重み走査イベント。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnimWeightEvent {
    /// コンテキストを読み込んだ
    LoadContext,
    /// ディスパッチした (インデックス, 重み)
    Dispatch(usize, f32),
}

/// アニメーション重み走査: 17 要素を順に処理する。
/// 8/11 はペア (8,11) の補間結果の左/右、9/10 はペア (9,10) の左/右、
/// 14/15/16 は素通り、それ以外はアクターのアニメーション表から取得
/// (取得失敗で次へ)。重みが 0 < w <= 1 の場合のみ、
/// 未読込なら読込シームを1度だけ呼び、ディスパッチする。
#[allow(clippy::too_many_arguments)]
pub fn scan_animation_weights(
    pair_8_11: (f32, f32),
    pair_9_10: (f32, f32),
    table_weight: impl Fn(usize) -> Option<f32>,
    events: &mut Vec<AnimWeightEvent>,
) {
    let mut loaded = false;
    for i in 0..17usize {
        let weight = match i {
            8 => pair_8_11.0,
            11 => pair_8_11.1,
            9 => pair_9_10.0,
            10 => pair_9_10.1,
            14 | 15 | 16 => continue,
            _ => match table_weight(i) {
                Some(w) => w,
                None => continue,
            },
        };
        // ディスパッチは原典では IF(!loaded) ブロックの中にある:
        // 読込とディスパッチは同じステップで起き、最初の該当重みだけが送られる
        if weight > 0.0 && weight <= 1.0 && !loaded {
            events.push(AnimWeightEvent::LoadContext);
            loaded = true;
            events.push(AnimWeightEvent::Dispatch(i, weight));
        }
    }
}

#[cfg(test)]
#[path = "b001_staging_logic2_tests.rs"]
mod tests;
