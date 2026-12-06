//! B020: パーティクル更新コントローラと更新タスクの下書き。

use crate::b020_shared::StringArrayModel;

// ---------------------------------------------------------------------------
// 時間コントローラの初期値
// ---------------------------------------------------------------------------

/// 時間コントローラの初期状態。
#[derive(Debug, Clone, PartialEq)]
pub struct TimeControllerState {
    /// オブジェクトフラグ。
    pub object_flags: u32,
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
    /// 前回時刻。
    pub last_time: f32,
    /// 重み調整済み前回時刻。
    pub weight_adjusted_last_time: f32,
    /// コントローラ時刻。
    pub controller_time: f32,
    /// 対象（識別トークン、無ければ空）。
    pub target: Option<u32>,
}

/// 時間コントローラの既定構築。
///
/// 各時刻フィールドは単精度の最大値／最小値で初期化され、周波数は
/// 1.0、位相と重み調整済み前回時刻は 0.0、対象は空。最後にフラグへ
/// (フラグ & 0xff6c) | 0x4c を適用する。
pub fn time_controller_default() -> TimeControllerState {
    let mut state = TimeControllerState {
        object_flags: 0,
        frequency: 1.0,
        phase: 0.0,
        lo_key_time: f32::MAX,
        hi_key_time: f32::MIN,
        start_time: f32::MIN,
        last_time: f32::MIN,
        weight_adjusted_last_time: 0.0,
        controller_time: f32::MIN,
        target: None,
    };
    state.object_flags = (state.object_flags & 0xff6c) | 0x4c;
    state
}

/// 更新コントローラの複製生成。
///
/// 確保シーム（サイズ 0x34）が成功すれば基底構築シーム、2 つの
/// 単精度フィールドの 0.0 設定、仮想関数テーブル識別子設定を行う。
/// 成功・失敗いずれの場合も複製処理シームを呼んでから結果を返す。
pub fn create_update_controller_clone(
    process_clone_arg: u32,
    allocate: &dyn Fn() -> Option<u32>,
    base_construct: &dyn Fn(u32),
    set_fields_zero: &dyn Fn(u32),
    set_vtable: &dyn Fn(u32, u32),
    process_clone: &dyn Fn(Option<u32>, u32),
) -> Option<u32> {
    let object = allocate();
    if let Some(id) = object {
        base_construct(id);
        set_fields_zero(id);
        set_vtable(id, 0x010be6b4);
    }
    process_clone(object, process_clone_arg);
    object
}

// ---------------------------------------------------------------------------
// 生成済みコントローラの更新
// ---------------------------------------------------------------------------

/// リンクリスト項目のモデル。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpawnListItem {
    /// 種別判定シームの結果。
    pub matches_kind: bool,
    /// 項目フラグ。
    pub item_flags: u16,
    /// 項目対象の閾値。
    pub target_threshold: f32,
}

/// 生成済みコントローラの状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnedControllerState {
    /// フラグ（16 ビット）。
    pub flags: u16,
    /// 前回時刻フィールド。
    pub last_time: f32,
    /// 補助フィールド（初期化トークン値が入り、後に 0.0 へ戻る）。
    pub aux_field: f32,
    /// 現在位置フィールド。
    pub current_position: f32,
    /// 所有者の有無。
    pub has_owner: bool,
    /// 所有者へ渡す値。
    pub owner_argument: u32,
}

/// 生成済みコントローラの更新。
///
/// フラグへ (フラグ & 0xfffd) | 4 を適用し、前回時刻を最小値へ、
/// 補助フィールドへ初期値（引数）を入れる。リンクリストを走査して
/// 種別一致する最初の項目を探す。現在位置フィールドが最小値で
/// なければ、一致項目があり、そのフラグの下位 2 ビット群（マスク 6）
/// が 0 で、位置引数との差が対象閾値より大きい場合に現在位置を
/// 位置引数へ更新する。基底更新シームを呼び、補助フィールドと
/// 前回時刻を 0.0 へ戻し、所有者があり基底更新が未処理なら
/// 所有者シームを所有者引数で呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn update_spawned_controller(
    state: &mut SpawnedControllerState,
    position: f32,
    aux_initial: f32,
    items: &[SpawnListItem],
    base_update: &dyn Fn(f32) -> bool,
    owner_call: &dyn Fn(u32),
) {
    let flags = state.flags;
    state.last_time = f32::MIN;
    state.aux_field = aux_initial;
    state.flags = (flags & 0xfffd) | 4;
    let mut hit: Option<&SpawnListItem> = None;
    for item in items {
        if item.matches_kind {
            hit = Some(item);
            break;
        }
    }
    if state.current_position != f32::MIN {
        if let Some(item) = hit {
            if (item.item_flags & 6) == 0 && position - state.current_position > item.target_threshold {
                state.current_position = position;
            }
        }
    }
    let handled = base_update(position);
    state.aux_field = 0.0;
    state.last_time = 0.0;
    if state.has_owner && !handled {
        owner_call(state.owner_argument);
    }
}

// ---------------------------------------------------------------------------
// 対象リンクの設定
// ---------------------------------------------------------------------------

/// リンクノードのモデル（次のノードへの添字リンク）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LinkNode {
    /// 次ノードの添字。
    pub next: Option<usize>,
    /// 参照カウント。
    pub ref_count: i32,
    /// 解放済みかどうか。
    pub released: bool,
}

/// 対象の設定と末尾リンク付け。
///
/// 対象設定シームの後、対象が無ければ戻る。対象の先頭ノードから
/// 次リンクをたどって末尾を求め、末尾が自分自身なら戻る。
/// 末尾へ自分のリンク設定シーム、対象へ自分の保持リンク設定
/// シームを呼び、自分の保持リンクがあれば参照カウントを減らして
/// 0 なら解放し、保持リンクを空へ戻す。
#[allow(clippy::too_many_arguments)]
pub fn set_target_and_link(
    nodes: &mut [LinkNode],
    self_index: usize,
    target_first: Option<usize>,
    self_link: &mut Option<usize>,
    set_target: &dyn Fn(Option<usize>),
    set_tail_link: &dyn Fn(usize, usize),
    set_owner_link: &dyn Fn(usize),
) {
    set_target(target_first);
    let first = match target_first {
        None => return,
        Some(f) => f,
    };
    let mut tail = first;
    while let Some(next) = nodes[tail].next {
        tail = next;
    }
    if tail == self_index {
        return;
    }
    set_tail_link(tail, self_index);
    if let Some(link) = *self_link {
        set_owner_link(link);
    }
    if let Some(link) = *self_link {
        nodes[link].ref_count -= 1;
        if nodes[link].ref_count == 0 {
            nodes[link].released = true;
        }
        *self_link = None;
    }
}

/// 更新コントローラの名前テーブルの識別トークン。
pub const UPDATE_CTLR_NAME_TOKEN: u32 = 0x01202690;

/// 更新コントローラのビューア文字列追加。
///
/// 基底追加シームの後、名前フィールドから作る文字列を、件数が
/// 容量以上なら件数＋成長量へ容量を広げてから件数位置へ配置する。
pub fn append_update_ctlr_strings(
    out: &mut StringArrayModel,
    base_append: &dyn Fn(&mut StringArrayModel),
    make_name: &dyn Fn() -> String,
) {
    base_append(out);
    let text = make_name();
    let size = out.size;
    if size >= out.alloc {
        out.set_size(size + out.grow_by);
    }
    out.set_at(size, text);
    out.size += 1;
}

// ---------------------------------------------------------------------------
// 更新タスク
// ---------------------------------------------------------------------------

/// 参照と値の同時代入。
///
/// 現在の参照と新しい参照が異なれば、旧の参照カウントを減らし、
/// 差し替えて、新の参照カウントを増やす。値は常に対象へ書く。
pub fn assign_ref_and_value(
    slot: &mut Option<crate::b020_shared::RefCountedModel>,
    new_ref: Option<crate::b020_shared::RefCountedModel>,
    value_slot: &mut f32,
    value: f32,
) {
    let same = match (&*slot, &new_ref) {
        (Some(old), Some(n)) => old.id == n.id,
        (None, None) => true,
        _ => false,
    };
    if !same {
        if let Some(old) = slot.as_mut() {
            old.ref_count -= 1;
        }
        *slot = new_ref;
        if let Some(n) = slot.as_mut() {
            n.ref_count += 1;
        }
    }
    *value_slot = value;
}

/// システム解放とディスパッチ。
///
/// システムがあり全体無効フラグが立っていなければ、タスク時刻で
/// システム更新シームを呼び、システム参照のカウントを減らして
/// 0 なら解放シームを呼び、システムを空へ戻す。最後に必ず
/// ディスパッチシームを呼ぶ。
pub fn release_system_and_dispatch(
    system: &mut Option<crate::b020_shared::RefCountedModel>,
    globally_disabled: bool,
    task_time: f32,
    system_update: &dyn Fn(u32, f32),
    system_release: &dyn Fn(u32),
    dispatch: &dyn Fn(),
) {
    if let Some(sys) = system.as_ref() {
        if !globally_disabled {
            let id = sys.id;
            system_update(id, task_time);
            let mut release = false;
            if let Some(sys_mut) = system.as_mut() {
                sys_mut.ref_count -= 1;
                release = sys_mut.ref_count == 0;
            }
            if release {
                system_release(id);
            }
            *system = None;
        }
    }
    dispatch();
}

/// マネージャ全体状態のモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct ManagerGlobals<T: Clone> {
    /// 現在のインスタンス。
    pub instance: Option<T>,
    /// 個数カウンタ。
    pub count: u32,
    /// 現在値。
    pub current: T,
    /// 既定値。
    pub default_value: T,
}

/// マネージャの破棄。
///
/// 個数を 0 へ戻し、インスタンスを破棄シームへ渡して空にし、
/// 現在値を既定値へ戻す。
pub fn destroy_manager<T: Clone>(
    globals: &mut ManagerGlobals<T>,
    delete_instance: &dyn Fn(T),
) {
    let instance = globals.instance.take();
    globals.count = 0;
    if let Some(instance) = instance {
        delete_instance(instance);
    }
    globals.current = globals.default_value.clone();
}

/// タスクのプール返却。
///
/// 保持オブジェクトがあれば参照カウントを減らし、0 なら解放
/// シームを呼び、保持を空へ戻す。排他区間へ入り、プール追加
/// シームで自分を登録し、排他区間を出る。常に戻り値は真。
pub fn return_task_to_pool(
    held: &mut Option<crate::b020_shared::RefCountedModel>,
    self_token: u32,
    enter_critical: &dyn Fn(),
    leave_critical: &dyn Fn(),
    pool_add: &dyn Fn(u32),
    release: &dyn Fn(u32),
) -> bool {
    if let Some(obj) = held.as_mut() {
        obj.ref_count -= 1;
        if obj.ref_count == 0 {
            let id = obj.id;
            release(id);
        }
    }
    *held = None;
    enter_critical();
    pool_add(self_token);
    leave_critical();
    true
}

/// タスクプールからの取り出し。
///
/// 排他区間へ入り、残数が 0 なら記録追加シームを呼んで容量値を
/// 2 倍にする。先頭要素を取り出し、残数を減らし、先頭へ旧末尾
/// 要素を移す（スワップ除去）。排他区間を出て要素を返す。
pub fn pop_task<T: Clone>(
    pool: &mut Vec<T>,
    count: &mut u32,
    capacity_value: &mut u32,
    enter_critical: &dyn Fn(),
    leave_critical: &dyn Fn(),
    append_records: &dyn Fn(u32),
) -> T {
    enter_critical();
    if *count == 0 {
        append_records(*capacity_value);
        *capacity_value *= 2;
        // 記録追加シームはプールへ新しい要素を補充し、残数は補充後の
        // 要素数になる（原典では追加処理側の副作用として数え直される）。
        *count = pool.len() as u32;
    }
    let task = pool[0].clone();
    *count -= 1;
    let last_index = *count as usize;
    pool[0] = pool[last_index].clone();
    leave_critical();
    task
}
