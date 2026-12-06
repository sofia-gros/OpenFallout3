//! 時間コントローラまわりの下書き。
//!
//! フラグ変換、等価判定、文字列生成、再帰開始を台帳トレースの
//! 計算順序どおりに実装する。負の無限大は開始・最終時刻の番兵値。

/// 負の無限大（番兵値）。
pub const NEG_INF: f32 = f32::NEG_INFINITY;

/// 時間コントローラの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct TimeController {
    /// オブジェクトフラグ。
    pub flags: u32,
    /// 周波数。
    pub frequency: f32,
    /// 位相。
    pub phase: f32,
    /// キー時刻の下限。
    pub lo_key_time: f32,
    /// キー時刻の上限。
    pub hi_key_time: f32,
    /// 開始時刻。
    pub start_time: f32,
    /// 最終時刻。
    pub last_time: f32,
    /// 重み調整済み最終時刻。
    pub weight_adjusted_last_time: f32,
    /// 対象があるかどうか。
    pub has_target: bool,
    /// 次のコントローラがあるかどうか。
    pub has_next: bool,
}
impl Default for TimeController {
    fn default() -> Self {
        Self {
            flags: 0,
            frequency: 1.0,
            phase: 0.0,
            lo_key_time: 0.0,
            hi_key_time: 0.0,
            start_time: NEG_INF,
            last_time: NEG_INF,
            weight_adjusted_last_time: NEG_INF,
            has_target: false,
            has_next: false,
        }
    }
}

/// 等価判定。基本同一性と 5 フィールドが一致し、対象の有無も一致すれば真。
/// 引数は (自分, 相手の同一性, 相手)。
pub fn controller_is_equal(
    a: &TimeController,
    same_as: bool,
    b: &TimeController,
) -> bool {
    if !(same_as
        && a.flags == b.flags
        && a.frequency == b.frequency
        && a.phase == b.phase
        && a.lo_key_time == b.lo_key_time
        && a.hi_key_time == b.hi_key_time)
    {
        return false;
    }
    if (a.has_target && !b.has_target) || (!a.has_target && b.has_target) {
        return false;
    }
    true
}
/// 単方向リストの長さを数える。ノード列を真偽で表し、真の間だけ進む
/// のではなく、列の要素数がそのまま鎖の長さになる表現を使う。
pub fn chain_count(nodes: &[Option<i32>]) -> usize {
    let mut n = 0usize;
    let mut i = 0usize;
    while i < nodes.len() {
        // 各要素が次の要素へのリンクを持つ鎖として数える。
        n += 1;
        i = match nodes[i] {
            Some(next) if next >= 0 => next as usize,
            _ => break,
        };
        if i >= nodes.len() {
            break;
        }
    }
    n
}
/// 開始処理。アクティブビットを立て、最終時刻を番兵値にし、
/// アプリ時間ビットが立っていれば開始時刻を与えられた時刻にする。
pub fn init_start_time(c: &mut TimeController, time: f32) {
    c.flags |= 8;
    c.last_time = NEG_INF;
    if c.flags & 1 != 0 {
        c.start_time = time;
    }
}
/// 時刻リセット。アクティブビットを落とし、最終時刻を番兵値にし、
/// アプリ時間ビットが立っていれば開始時刻も番兵値にする。
pub fn reset_timing(c: &mut TimeController) {
    c.flags &= 0xfff7;
    c.last_time = NEG_INF;
    if c.flags & 1 != 0 {
        c.start_time = NEG_INF;
    }
}
/// メンバ複製。基本複製のあと 7 フィールドを写し、対象は複製表で見つかり
/// 型が一致した場合だけ写し、次コントローラは複製シームで作る。
/// 戻り値は (対象を写したか, 次を複製したか)。
pub fn copy_member_data(
    src: &TimeController,
    dest: &mut TimeController,
    clone_map: Option<(bool, bool)>,
    next_clone: Option<()>,
) -> (bool, bool) {
    dest.flags = src.flags;
    dest.frequency = src.frequency;
    dest.phase = src.phase;
    dest.lo_key_time = src.lo_key_time;
    dest.hi_key_time = src.hi_key_time;
    dest.start_time = src.start_time;
    dest.last_time = src.last_time;
    dest.weight_adjusted_last_time = src.weight_adjusted_last_time;
    let mut target_copied = false;
    if src.has_target {
        if let Some((found, rtti_match)) = clone_map {
            if found && rtti_match {
                dest.has_target = true;
                target_copied = true;
            } else {
                dest.has_target = false;
            }
        }
    }
    let mut next_cloned = false;
    if src.has_next && next_clone.is_some() {
        dest.has_next = true;
        next_cloned = true;
    }
    (target_copied, next_cloned)
}
/// 複製後処理の連鎖。自分を含め次々へたどった件数を返す。
pub fn process_clone_chain(has_next: &[bool]) -> usize {
    let mut count = 1usize;
    let mut i = 0usize;
    while i < has_next.len() && has_next[i] {
        count += 1;
        i += 1;
    }
    count
}
/// アプリ時間／初期化文字列を作る。確保長は接頭辞 + 12。
pub fn build_app_time_string(prefix: &str, kind: i32) -> (usize, String) {
    let len = prefix.len() + 12;
    let s = match kind {
        0 => format!("{prefix} = APP_TIME"),
        1 => format!("{prefix} = APP_INIT"),
        _ => String::new(),
    };
    (len, s)
}

/// サイクル種別文字列を作る。確保長は接頭辞 + 11。
pub fn build_cycle_string(prefix: &str, kind: i32) -> (usize, String) {
    let len = prefix.len() + 11;
    let s = match kind {
        0 => format!("{prefix} = LOOP"),
        1 => format!("{prefix} = REVERSE"),
        2 => format!("{prefix} = CLAMP"),
        _ => format!("{prefix} = UNKNOWN!!!"),
    };
    (len, s)
}

/// 時間ノード（再帰処理用のアリーナ表現）。
#[derive(Clone, Debug, Default)]
pub struct TimeNode {
    /// 子鎖（次要素への添字列）。
    pub child_chain: Vec<Option<usize>>,
    /// リスト種別に一致するかどうか。
    pub is_list_type: bool,
    /// エントリ列（子ノード添字）。
    pub entries: Vec<Option<usize>>,
    /// 項目列を持つかどうか。
    pub has_items: bool,
    /// 項目列（子ノード添字）。
    pub items: Vec<Option<usize>>,
    /// スロット処理が呼ばれた回数。
    pub slot_calls: u32,
}

/// 子孫へ開始前処理を再帰する。まず子鎖の各要素へ番兵時刻で処理し、
/// リスト種別ならエントリをたどって再帰し、項目列があれば各項目へ再帰する。
/// 処理したノード数を返す。
pub fn reset_time_recursive(nodes: &mut [TimeNode], root: usize) -> usize {
    let mut count = 1usize;
    // 子鎖
    let chain: Vec<usize> = {
        let mut v = Vec::new();
        let mut cur = nodes[root].child_chain.first().copied().flatten();
        while let Some(idx) = cur {
            v.push(idx);
            cur = nodes[root].child_chain.get(v.len()).copied().flatten();
            let _ = idx;
            if v.len() > nodes[root].child_chain.len() {
                break;
            }
        }
        v
    };
    for idx in chain {
        if idx < nodes.len() {
            nodes[idx].slot_calls += 1;
        }
    }
    if nodes[root].is_list_type {
        let entries = nodes[root].entries.clone();
        for e in entries.into_iter().flatten() {
            if e < nodes.len() && (nodes[e].child_chain.len() > 0 || nodes[e].has_items || nodes[e].is_list_type) {
                count += reset_time_recursive(nodes, e);
            }
        }
    }
    if nodes[root].has_items {
        let items = nodes[root].items.clone();
        for it in items.into_iter().flatten() {
            if it < nodes.len() {
                count += reset_time_recursive(nodes, it);
            }
        }
    }
    count
}

/// 対象オブジェクトノード（コントローラ再帰開始用）。
#[derive(Clone, Debug, Default)]
pub struct AvNode {
    /// コントローラ鎖の長さ。
    pub controller_count: usize,
    /// リスト種別かどうか（型階層をたどって一致するか）。
    pub is_list_type: bool,
    /// リスト項目（子ノード添字と、そのコントローラ有無）。
    pub list_items: Vec<Option<(usize, bool)>>,
    /// 子を持つかどうか。
    pub has_children: bool,
    /// 子列。
    pub children: Vec<Option<usize>>,
    /// 開始されたコントローラ総数（観測用）。
    pub started: usize,
}

/// コントローラを再帰的に開始する。自分の鎖を開始し、リスト種別なら
/// コントローラを持つリスト項目へ再帰し、子があれば各子へ再帰する。
/// 開始したコントローラ総数を返す。
pub fn start_controllers_recursive(nodes: &[AvNode], root: usize, time: f32, order: &mut Vec<usize>) -> usize {
    let _ = time;
    let node = &nodes[root];
    let mut started = node.controller_count;
    order.push(root);
    if node.is_list_type {
        for item in node.list_items.iter().flatten() {
            if item.1 && item.0 < nodes.len() {
                started += start_controllers_recursive(nodes, item.0, time, order);
            }
        }
    }
    if node.has_children {
        for child in node.children.iter().flatten() {
            if *child < nodes.len() {
                started += start_controllers_recursive(nodes, *child, time, order);
            }
        }
    }
    started
}

/// 対象設定の結果。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetTargetOutcome {
    /// 参照増減の差し引き（増えた分）。
    pub ref_delta: i32,
    /// 旧対象のコントローラ差し替えシーム回数。
    pub replace_calls: usize,
    /// 新対象へ追加されたかどうか。
    pub added: bool,
    /// 形状コントローラとして整合性を静的にした回数。
    pub static_calls: usize,
}

/// 対象を設定する。同じ対象なら何もしない。参照を増やしてから旧対象を
/// 差し替え、新対象の鎖に自分が無ければ追加し、最後に参照を戻す。
#[allow(clippy::too_many_arguments)]
pub fn set_target(
    current: Option<i32>,
    new: Option<i32>,
    self_id: i32,
    old_has_controllers: bool,
    new_chain: &[i32],
    is_geometry: bool,
) -> (Option<i32>, SetTargetOutcome) {
    let mut out = SetTargetOutcome::default();
    if current == new {
        return (current, out);
    }
    out.ref_delta += 1;
    if current.is_some() && old_has_controllers {
        out.replace_calls += 1;
    }
    let target = new;
    if let Some(_t) = target {
        for c in new_chain {
            if *c == self_id {
                out.ref_delta -= 1;
                return (target, out);
            }
        }
        out.added = true;
        if is_geometry {
            out.static_calls += 1;
        }
    }
    out.ref_delta -= 1;
    (target, out)
}

/// リンク処理の結果。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkOutcome {
    /// 次コントローラ。
    pub next: Option<i32>,
    /// 参照増減。
    pub ref_delta: i32,
    /// 整合性を静的にした回数。
    pub static_calls: usize,
}

/// 読み込んだ次コントローラと対象をリンクする。版数が古く形状
/// コントローラで対象があれば整合性を静的にする。
pub fn link_object(
    current_next: Option<i32>,
    loaded_next: Option<i32>,
    loaded_target: Option<i32>,
    version: u32,
    is_geometry: bool,
) -> LinkOutcome {
    let mut out = LinkOutcome::default();
    if current_next != loaded_next {
        if current_next.is_some() {
            out.ref_delta -= 1;
        }
        out.next = loaded_next;
        if loaded_next.is_some() {
            out.ref_delta += 1;
        }
    } else {
        out.next = current_next;
    }
    if version < 0x0a00_0110 && is_geometry && loaded_target.is_some() {
        out.static_calls += 1;
    }
    out
}

/// バイナリ読込後のフラグ変換。版数に応じて段階的に変換し、
/// 最後に有効ビットを立て直す。戻り値は (変換後フラグ, ストリーム側に控えたフラグ)。
pub fn load_binary_flags(raw_flags: u32, version: u32) -> (u32, Option<u32>) {
    let mut flags = raw_flags;
    let mut saved = None;
    if version < 0x0a00_0101 {
        let preserved = flags;
        flags &= 0xfff0;
        flags = flags.wrapping_mul(2);
        flags |= preserved & 0xf;
    }
    if version < 0x0a00_0103 {
        saved = Some(flags);
        flags &= 0x001f;
    }
    if version < 0x0a01_006d {
        flags &= 0xffdf;
    }
    flags = (flags & 0xff7f) | 0x40;
    (flags, saved)
}

/// 保存時の次コントローラ選択。形状コントローラでないものを飛ばして
/// 最初に見つかった形状コントローラを返す。
pub fn next_geometry_controller(chain: &[(i32, bool)]) -> Option<i32> {
    let mut i = 0usize;
    while i < chain.len() && !chain[i].1 {
        i += 1;
    }
    if i < chain.len() {
        Some(chain[i].0)
    } else {
        None
    }
}
