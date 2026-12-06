//! フィルタ差し替え・ワールド情報定数・参照解決の下書き群。
//!
//! 根拠: 台帳 G025 行 80〜131 のトレースと正典本体。生成・破棄などの
//! 未モデル化処理はシームに分離し、定数・条件・代入順序を写す。

/// 参照カウントの Add 要素 (VA 00908780 のインライン):
/// size が非 0 のときだけ refs を増やす。
pub fn ref_add(size: u32, refs: &mut i32) {
    if size != 0 {
        *refs += 1;
    }
}

/// 参照カウントの Release 要素 (VA 00908780 のインライン):
/// size が非 0 のときだけ refs を減らし、0 になったら破棄シームを呼ぶ。
pub fn ref_release(size: u32, refs: &mut i32, destroy: impl Fn()) {
    if size != 0 {
        *refs -= 1;
        if *refs == 0 {
            destroy();
        }
    }
}

/// VA 00908780 本体: value が無ければ既定フィルタ生成シームで作り、
/// あれば Add する。次に旧 object を Release し、object = value、
/// state.context = value の Context (同一オブジェクト) を格納し、
/// notify が真なら通知シーム (a, b) を呼ぶ。
pub fn va_00908780_set_filter(
    value: Option<u64>,
    create_default: impl Fn() -> u64,
    add_ref: impl Fn(u64),
    release_old: impl Fn(u64),
    old_object: u64,
    object: &mut u64,
    context: &mut u64,
    notify: bool,
    a: i32,
    b: i32,
    notify_call: impl Fn(i32, i32),
) {
    let value = match value {
        None => create_default(),
        Some(v) => {
            add_ref(v);
            v
        }
    };
    release_old(old_object);
    *object = value;
    *context = value;
    if notify {
        notify_call(a, b);
    }
}

/// VA 0090a700: 保持者があり、その obj があり、種別が一致し、
/// (obj.mask & flags) が非 0 のときだけ obj を返す。それ以外は 0。
pub fn va_0090a700_filter(holder: Option<(u64, bool, u32)>, flags: u32) -> u64 {
    if let Some((obj, is_kind, mask)) = holder {
        if is_kind && (mask & flags) != 0 {
            return obj;
        }
    }
    0
}

/// VA 0090a800 / 0090a890: リストへの追加。
/// 追加要素が有効な場合のみ動く。既存の先頭があれば、先頭を保持する
/// ノードを作って現在の next の位置へ差し込み (node->next = 旧 next)、
/// 先頭を要素で置き換える。結果の並びは [要素, 旧先頭, 旧 next, ...]
/// であり、モデルでは列の先頭への挿入として表す。
pub fn va_0090a800_push(list: &mut Vec<u64>, item: Option<u64>) {
    if let Some(item) = item {
        if !list.is_empty() {
            // node = new List(head); node->next = next; next = node;
            // head = item → 結果: [item, old_head, old_next, ...]
            list.insert(0, item);
        } else {
            list.push(item);
        }
    }
}

/// VA 0090a890 本体: Get(a) の結果を 0090a800 で追加する。
pub fn va_0090a890_push_by_key(list: &mut Vec<u64>, get: impl Fn(i32) -> Option<u64>, a: i32) {
    let item = get(a);
    va_0090a800_push(list, item);
}

/// ワールド生成情報 (VA 0090a9b0 のコンストラクタの定数群)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldCinfo {
    pub gravity: [f32; 4],
    pub enable_simulation_islands: u8,
    pub broad_phase_query_size: i32,
    pub minimum: [f32; 4],
    pub maximum: [f32; 4],
    pub collision_filter: u64,
    pub convex_list_filter: u64,
    pub solver_tau: f32,
    pub broad_phase_markers: u8,
    pub size_of_toi_event_queue: i32,
    pub solver_damp: f32,
    pub solver_iterations: i32,
    pub maximum_constraint_violation: f32,
    pub solver_microsteps: i32,
    pub coherent_constraint_ordering: u8,
    pub snap_to_convex_edge_threshold: f32,
    pub snap_to_concave_edge_threshold: f32,
    pub enable_toi_weld_rejection: u8,
    pub collision_tolerance: f32,
    pub broad_phase_border_behaviour: i32,
    pub toi_collision_response_rotate_normal: f32,
    pub process_tois_multithreaded: u8,
    pub toi_penetration_threshold: f32,
    pub maximum_sectors_per_midphase_task: i32,
    pub expected_maximum_linear_velocity: f32,
    pub maximum_entries_per_midphase_toi_task: i32,
    pub expected_minimum_psi_delta_time: f32,
    pub deactivation_reference_distance: f32,
    pub enable_deprecated_welding: u8,
    pub solver_deactivation_class: i32,
    pub rigid_body_flag: u8,
    pub activate_on_transform_change: u8,
    pub frame_marker_psi_snap: f32,
    pub minimum_desired_island_size: i32,
    pub deactivation_flag0: u8,
    pub deactivation_flag1: u8,
    pub deactivation_integrate_counter: i32,
    pub contact_point_generation: i32,
    pub maximum_entries_per_narrowphase_toi_task: i32,
    pub memory_watch_dog: u64,
    pub process_actions_in_single_thread: u8,
}

/// VA 0090a9b0 本体: トレースの代入順序どおりに既定値を格納する。
pub fn va_0090a9b0_world_cinfo() -> WorldCinfo {
    WorldCinfo {
        gravity: [0.0, -9.8, 0.0, 0.0],
        enable_simulation_islands: 1,
        broad_phase_query_size: 0x400,
        minimum: [-500.0, -500.0, -500.0, 0.0],
        maximum: [500.0, 500.0, 500.0, 0.0],
        collision_filter: 0,
        convex_list_filter: 0,
        solver_tau: 0.6,
        broad_phase_markers: 0,
        size_of_toi_event_queue: 250,
        solver_damp: 1.0,
        solver_iterations: 4,
        maximum_constraint_violation: 3.40282e38,
        solver_microsteps: 1,
        coherent_constraint_ordering: 0,
        snap_to_convex_edge_threshold: 0.524,
        snap_to_concave_edge_threshold: 0.698,
        enable_toi_weld_rejection: 0,
        collision_tolerance: 0.1,
        broad_phase_border_behaviour: 0,
        toi_collision_response_rotate_normal: 0.2,
        process_tois_multithreaded: 1,
        toi_penetration_threshold: 0.02,
        maximum_sectors_per_midphase_task: 4,
        expected_maximum_linear_velocity: 200.0,
        maximum_entries_per_midphase_toi_task: 1,
        expected_minimum_psi_delta_time: 0.033_333_335,
        deactivation_reference_distance: 0.01,
        enable_deprecated_welding: 0,
        solver_deactivation_class: 20,
        rigid_body_flag: 1,
        activate_on_transform_change: 1,
        frame_marker_psi_snap: 0.0001,
        minimum_desired_island_size: 64,
        deactivation_flag0: 0,
        deactivation_flag1: 0,
        deactivation_integrate_counter: 0,
        contact_point_generation: 2,
        maximum_entries_per_narrowphase_toi_task: 2,
        memory_watch_dog: 0,
        process_actions_in_single_thread: 1,
    }
}

/// VA 0090ad80: 結果は false で始める。リンク解決シームの結果が
/// あればそのアクションを取り、アクションがあれば
/// result = action 判定シーム (handle) とし、result を返す。
pub fn va_0090ad80_check(linked_action: Option<u64>, action_test: impl Fn(u64) -> bool) -> bool {
    let mut result = false;
    if let Some(action) = linked_action {
        result = action_test(action);
    }
    result
}

/// VA 0090b080: 表を先頭から走査し、キーの identity と同一の
/// identity を持つエントリがあればその value の payload を返す。
/// 無ければ 0。identity は同一性 (アドレス相当の識別子) で比べる。
pub fn va_0090b080_lookup(entries: &[(u64, u64)], key_identity: u64) -> u64 {
    for &(identity, payload) in entries.iter() {
        if identity == key_identity {
            return payload;
        }
    }
    0
}

/// VA 0090b210 (HELD・HAND): lo + hi を返す自明な加算。
/// 正典本体が 1 命令で完全に決まるため下書きに含める (STATUS 参照)。
/// 加算は 32 ビット符号付きの回り込みとして写す。
pub fn va_0090b210_sum(lo: i32, hi: i32) -> i32 {
    lo.wrapping_add(hi)
}

/// VA 0090b250: i < n なら arrA[i].first、そうでなければ arrB[i - n]。
pub fn va_0090b250_at(arr_a_firsts: &[i32], arr_b: &[i32], n: i32, i: i32) -> i32 {
    if i < n {
        arr_a_firsts[i as usize]
    } else {
        arr_b[(i - n) as usize]
    }
}

/// VA 0090b570: ワールドがありロック中なら {entity = this} の操作を
/// キューへ入れて戻り、そうでなければ本体処理シームを呼ぶ。
pub fn va_0090b570_remove(world_locked: Option<bool>, queue_op: impl Fn(), body: impl Fn()) {
    if let Some(true) = world_locked {
        queue_op();
        return;
    }
    body();
}

/// VA 0090b5b0: コンストラクタの初期化列。
/// simulationIsland = 0、extendedListeners = 0、breakOffPartsUtil = 0、
/// solverData = 0、numUserDatas = 0、storageIndex = 0xffff、
/// uid = 0xffff_ffff の順 (shape 引数は本体で使われない)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityInit {
    pub simulation_island: u64,
    pub extended_listeners: u64,
    pub break_off_parts_util: u64,
    pub solver_data: u64,
    pub num_user_datas: i32,
    pub storage_index: u16,
    pub uid: u32,
}

/// VA 0090b5b0 本体。
pub fn va_0090b5b0_entity_init() -> EntityInit {
    EntityInit {
        simulation_island: 0,
        extended_listeners: 0,
        break_off_parts_util: 0,
        solver_data: 0,
        num_user_datas: 0,
        storage_index: 0xffff,
        uid: 0xffff_ffff,
    }
}

/// モーション種別 (VA 0090b6c0 の switch 対象、値 2〜9)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionKind {
    Sphere,
    StabilizedSphere,
    Box,
    StabilizedBox,
    KeyframedRigid,
    FixedRigid,
    ThinBox,
    Character,
}

/// VA 0090b6c0: finishing フラグが立っている場合のみ、モーション
/// 種別 2〜9 に応じて対応するモーション生成シームを選ぶ。
/// 対応: 2 Sphere、3 StabilizedSphere、4 Box、5 StabilizedBox、
/// 6 KeyframedRigid、7 FixedRigid、8 ThinBox、9 Character。
/// それ以外 (および finishing でない場合) は何もしない。
pub fn va_0090b6c0_finish_motion(finishing: bool, motion_type: i32) -> Option<MotionKind> {
    if !finishing {
        return None;
    }
    match motion_type {
        2 => Some(MotionKind::Sphere),
        3 => Some(MotionKind::StabilizedSphere),
        4 => Some(MotionKind::Box),
        5 => Some(MotionKind::StabilizedBox),
        6 => Some(MotionKind::KeyframedRigid),
        7 => Some(MotionKind::FixedRigid),
        8 => Some(MotionKind::ThinBox),
        9 => Some(MotionKind::Character),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn ref_count_semantics() {
        let mut refs = 1;
        ref_add(0, &mut refs);
        assert_eq!(refs, 1);
        ref_add(0x30, &mut refs);
        assert_eq!(refs, 2);
        let destroyed = RefCell::new(false);
        ref_release(0, &mut refs, || *destroyed.borrow_mut() = true);
        assert_eq!(refs, 2);
        ref_release(0x30, &mut refs, || *destroyed.borrow_mut() = true);
        assert_eq!(refs, 1);
        assert!(!*destroyed.borrow());
        ref_release(0x30, &mut refs, || *destroyed.borrow_mut() = true);
        assert_eq!(refs, 0);
        assert!(*destroyed.borrow());
    }

    #[test]
    fn set_filter_paths() {
        let mut object = 111u64;
        let mut context = 0u64;
        let log = RefCell::new(Vec::new());
        va_00908780_set_filter(
            None,
            || 999,
            |_| log.borrow_mut().push("add"),
            |old| log.borrow_mut().push(if old == 111 { "rel111" } else { "rel?" }),
            object,
            &mut object,
            &mut context,
            true,
            5,
            6,
            |a, b| log.borrow_mut().push(if (a, b) == (5, 6) { "notify" } else { "?" }),
        );
        assert_eq!(object, 999);
        assert_eq!(context, 999);
        assert_eq!(*log.borrow(), vec!["rel111", "notify"]);
    }

    #[test]
    fn filter_0090a700() {
        assert_eq!(va_0090a700_filter(None, 0xff), 0);
        assert_eq!(va_0090a700_filter(Some((42, true, 0b1010)), 0b0010), 42);
        assert_eq!(va_0090a700_filter(Some((42, true, 0b1010)), 0b0100), 0);
        assert_eq!(va_0090a700_filter(Some((42, false, 0xff)), 0xff), 0);
    }

    #[test]
    fn push_0090a800() {
        let mut list = Vec::new();
        va_0090a800_push(&mut list, None);
        assert!(list.is_empty());
        va_0090a800_push(&mut list, Some(1));
        assert_eq!(list, vec![1]);
        va_0090a800_push(&mut list, Some(2));
        assert_eq!(list, vec![2, 1]);
        va_0090a890_push_by_key(&mut list, |a| if a == 7 { Some(70) } else { None }, 7);
        assert_eq!(list, vec![70, 2, 1]);
    }

    #[test]
    fn cinfo_defaults() {
        let c = va_0090a9b0_world_cinfo();
        assert_eq!(c.gravity, [0.0, -9.8, 0.0, 0.0]);
        assert_eq!(c.broad_phase_query_size, 0x400);
        assert_eq!(c.minimum, [-500.0, -500.0, -500.0, 0.0]);
        assert_eq!(c.maximum, [500.0, 500.0, 500.0, 0.0]);
        assert_eq!(c.solver_tau, 0.6);
        assert_eq!(c.solver_iterations, 4);
        assert_eq!(c.maximum_constraint_violation, 3.40282e38f32);
        assert_eq!(c.snap_to_convex_edge_threshold, 0.524);
        assert_eq!(c.snap_to_concave_edge_threshold, 0.698);
        assert_eq!(c.collision_tolerance, 0.1);
        assert_eq!(c.expected_minimum_psi_delta_time, 0.033_333_335f32);
        assert_eq!(c.solver_deactivation_class, 20);
        assert_eq!(c.minimum_desired_island_size, 64);
        assert_eq!(c.contact_point_generation, 2);
        assert_eq!(c.frame_marker_psi_snap, 0.0001);
        assert_eq!(c.process_actions_in_single_thread, 1);
    }

    #[test]
    fn check_0090ad80() {
        assert!(!va_0090ad80_check(None, |_| true));
        assert!(va_0090ad80_check(Some(5), |a| a == 5));
        assert!(!va_0090ad80_check(Some(5), |a| a == 6));
    }

    #[test]
    fn lookup_0090b080() {
        let entries = [(10, 100), (20, 200), (10, 300)];
        assert_eq!(va_0090b080_lookup(&entries, 20), 200);
        assert_eq!(va_0090b080_lookup(&entries, 10), 100);
        assert_eq!(va_0090b080_lookup(&entries, 99), 0);
    }

    #[test]
    fn sum_and_at() {
        assert_eq!(va_0090b210_sum(3, 4), 7);
        assert_eq!(va_0090b210_sum(i32::MAX, 1), i32::MIN);
        assert_eq!(va_0090b250_at(&[10, 20], &[30, 40], 2, 1), 20);
        assert_eq!(va_0090b250_at(&[10, 20], &[30, 40], 2, 2), 30);
        assert_eq!(va_0090b250_at(&[10, 20], &[30, 40], 2, 3), 40);
    }

    #[test]
    fn entity_init_and_motion() {
        let e = va_0090b5b0_entity_init();
        assert_eq!(e.storage_index, 0xffff);
        assert_eq!(e.uid, 0xffff_ffff);
        assert_eq!(va_0090b6c0_finish_motion(true, 7), Some(MotionKind::FixedRigid));
        assert_eq!(va_0090b6c0_finish_motion(true, 2), Some(MotionKind::Sphere));
        assert_eq!(va_0090b6c0_finish_motion(true, 1), None);
        assert_eq!(va_0090b6c0_finish_motion(false, 7), None);
    }

    #[test]
    fn remove_0090b570() {
        let log = RefCell::new(Vec::new());
        va_0090b570_remove(Some(true), || log.borrow_mut().push("q"), || log.borrow_mut().push("b"));
        va_0090b570_remove(Some(false), || log.borrow_mut().push("q"), || log.borrow_mut().push("b"));
        va_0090b570_remove(None, || log.borrow_mut().push("q"), || log.borrow_mut().push("b"));
        assert_eq!(*log.borrow(), vec!["q", "b", "b"]);
    }
}
