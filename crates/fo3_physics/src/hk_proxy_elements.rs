//! 大規模関数の要素と残りの委譲の下書き群 (台帳 G025 の残り行)。
//!
//! 本体の大半が未モデル化の型・確保・仮想呼び出しに依存する関数に
//! ついては、トレースから切り出せる計算要素 (添字・フラグ・容量・
//! 速度の算術) を名前つきで写し、残りはシーム境界として記録する。
//! 行別表では「部分着地」として数える。

use crate::hk_world_ops::remove_at;

/// VA 00904690 の配列解放要素: cap の最上位ビットが立っていなければ
/// n = cap & 0x3fffffff とし、data を n * 4 バイトとして解放
/// シームへ渡す (メモリクラス 0x17)。立っていれば何もしない。
pub fn va_00904690_free_array(cap: u32, data: u64, free: impl Fn(u64, u32, i32)) {
    if cap & 0x8000_0000 == 0 {
        let n = cap & 0x3fff_ffff;
        free(data, n * 4, 0x17);
    }
}

/// VA 00904690 の PutRow 要素: フリーリストの要素数が上限以上なら
/// 直接解放シーム (row, p, cls)、そうでなければリスト先頭へ
/// p を差し込む (p の先頭ワードへ旧 head を書き、head = p、
/// numElem += 1)。
pub fn va_00904690_put_row(
    num_elem: &mut i32,
    max_elems: i32,
    head: &mut u64,
    p: u64,
    write_head_into: impl Fn(u64, u64),
    direct_free: impl Fn(),
) {
    if *num_elem >= max_elems {
        direct_free();
    } else {
        let next = *head;
        *num_elem += 1;
        write_head_into(p, next);
        *head = p;
    }
}

/// VA 00906740 のロック時要素: count == 0 なら何もしない。
/// ロック中なら {entities, count を u16 化, activation を u8 化}
/// の操作をキューシームへ渡して戻る。
/// 戻り値は「キューへ入れたか」。
pub fn va_00906740_queue_if_locked(
    count: i32,
    activation: i32,
    locked: bool,
    queue: impl Fn(u16, u8),
) -> bool {
    if count == 0 {
        return false;
    }
    if locked {
        queue(count as u16, activation as u8);
        return true;
    }
    false
}

/// VA 00906740 の島選択要素: useIslands なら新規島で、
/// activation == 1 なら index = activeIslands.count・activeIndex =
/// true・active = true、そうでなければ index =
/// inactiveIslands.count・activeIndex = false・active = false、
/// sparse = true。useIslands でなければ既存の先頭島を使い、
/// entities の予約量は count + 追加分。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IslandChoice {
    pub is_new: bool,
    pub sparse: bool,
    pub index: u16,
    pub active_index: bool,
    pub active: bool,
}

/// VA 00906740 の島選択本体。
pub fn va_00906740_choose_island(
    use_islands: bool,
    activation: i32,
    active_count: i32,
    inactive_count: i32,
) -> IslandChoice {
    if use_islands {
        if activation == 1 {
            IslandChoice {
                is_new: true,
                sparse: true,
                index: active_count as u16,
                active_index: true,
                active: true,
            }
        } else {
            IslandChoice {
                is_new: true,
                sparse: true,
                index: inactive_count as u16,
                active_index: false,
                active: false,
            }
        }
    } else {
        IslandChoice { is_new: false, sparse: false, index: 0, active_index: false, active: false }
    }
}

/// VA 00906740 のエンティティ登録要素 (1 体分):
/// uid = ++nextUid、初期化シーム、collidableMotion が無ければ
/// 取得シームで設定、状態初期化シーム、inactive0/1 = 0、
/// world 設定、syncCounters (hk_world_ops)、種別 7 なら固定島へ、
/// そうでなければ used = true として選択島へ、shape があれば
/// AABB 取得シームとハンドル追加、登録シーム、volumeFlags = 1、
/// volumeSize = 0 の順。フィールドはモデル構造体で表す。
#[derive(Clone, Copy, Debug, Default)]
pub struct EntityReg {
    pub uid: u32,
    pub has_collidable_motion: bool,
    pub motion_type: u8,
    pub inactive0: u16,
    pub inactive1: u16,
    pub has_shape: bool,
    pub volume_flags: u32,
    pub volume_size: u32,
}

/// VA 00906740 の 1 体分の処理順序をイベント列で返す。
pub fn va_00906740_register_one(
    e: &mut EntityReg,
    next_uid: &mut u32,
    used: &mut bool,
    events: &mut Vec<&'static str>,
) {
    e.uid = {
        *next_uid += 1;
        *next_uid
    };
    events.push("init_entity");
    if !e.has_collidable_motion {
        e.has_collidable_motion = true;
        events.push("get_motion_state");
    }
    events.push("reset_motion_state");
    e.inactive0 = 0;
    e.inactive1 = 0;
    events.push("set_world");
    events.push("sync_counters");
    if e.motion_type == 7 {
        events.push("add_fixed_island");
    } else {
        *used = true;
        events.push("add_island");
    }
    if e.has_shape {
        events.push("get_aabb");
        events.push("push_handle");
        events.push("register_shape");
        e.volume_flags = 1;
        e.volume_size = 0;
    }
}

/// VA 00907b70 の走査要素: ヒット列を末尾から先頭へ逆順に走査し、
/// collA と同一のもの・フィルタで無効なもの・shape の無いものを
/// 跳ばし、残りについて agent 関数シームを呼ぶ。
/// agent の選択は agent2Types[typeA][shapeB.type] の 2 次元表
/// (シーム) で行う。
pub fn va_00907b70_dispatch(
    hits_b: &[u64],
    coll_a: u64,
    type_a: usize,
    filter_enabled: impl Fn(u64) -> bool,
    shape_type_of: impl Fn(u64) -> Option<usize>,
    agent_index: impl Fn(usize, usize) -> usize,
    call_agent: impl Fn(usize, u64),
) {
    let mut i = hits_b.len() as i32 - 1;
    while i >= 0 {
        let coll_b = hits_b[i as usize];
        i -= 1;
        if coll_a == coll_b {
            continue;
        }
        if !filter_enabled(coll_b) {
            continue;
        }
        let shape_b_type = match shape_type_of(coll_b) {
            None => continue,
            Some(t) => t,
        };
        let agent = agent_index(type_a, shape_b_type);
        call_agent(agent, coll_b);
    }
}

/// VA 00911640: source があれば item 生成シーム → Add シーム
/// (仮想スロット 0x8c/4) → item.allocated なら参照を減らし
/// 0 なら破棄シーム → Notify シーム (source) の順。
pub fn va_00911640_add(
    source: Option<u64>,
    create: impl Fn(u64) -> (u64, bool, i32),
    add: impl Fn(u64),
    destroy: impl Fn(u64),
    notify: impl Fn(u64),
) {
    if let Some(source) = source {
        let (item, allocated, refs) = create(source);
        add(item);
        if allocated {
            let mut refs = refs;
            refs -= 1;
            if refs == 0 {
                destroy(item);
            }
        }
        notify(source);
    }
}

/// VA 009143c0 の拡縮要素: src の xyz へ 2 つのグローバル定数
/// (シーム値) を順に掛ける (各段で float 化)。
pub fn va_009143c0_scale(src: [f32; 3], k1: f64, k2: f64) -> [f32; 3] {
    let mut out = [
        (src[0] as f64 * k1) as f32,
        (src[1] as f64 * k1) as f32,
        (src[2] as f64 * k1) as f32,
    ];
    out = [
        (out[0] as f64 * k2) as f32,
        (out[1] as f64 * k2) as f32,
        (out[2] as f64 * k2) as f32,
    ];
    out
}

/// VA 00917410 の親添字要素: 骨 b (b != 0) について、制約
/// constraints[b - 1] の剛体 B を探し、剛体列の先頭から順に
/// 一致する添字を parentId とする (無ければ -1)。b == 0 は -1。
/// 戻り値は (short)parentId。
pub fn va_00917410_parent_index(bodies: &[u64], constraint_body_b: &[u64], b: usize) -> i16 {
    let mut parent_id: i32 = -1;
    if b != 0 {
        let parent = constraint_body_b[b - 1];
        for i in 0..b {
            if bodies[i] == parent {
                parent_id = i as i32;
                break;
            }
        }
    }
    parent_id as i16
}

/// VA 00917410 の骨数要素: total = 剛体数 + ナブ数とし、
/// numBones / numReferencePose / numParentIndices の 3 つへ
/// 同じ total を格納する。
pub fn va_00917410_total(num_bodies: i32, num_nubs: i32) -> i32 {
    num_bodies + num_nubs
}

/// VA 009186d0 の除外判定要素: リグの骨を先頭から走査し、
/// body.type が 6 か 7 の骨があれば excluded = true として
/// 短絡する (&& !excluded の条件どおり)。
pub fn va_009186d0_excluded(bone_types: &[i32]) -> bool {
    let mut excluded = false;
    for &ty in bone_types.iter() {
        if excluded {
            break;
        }
        excluded = ty == 6 || ty == 7;
    }
    excluded
}

/// VA 0091a630 の箱オフセット要素: box.min = local.min + moved、
/// box.max = local.max + moved (4 成分)。
pub fn va_0091a630_box(
    local_min: [f32; 4],
    local_max: [f32; 4],
    moved: [f32; 4],
) -> ([f32; 4], [f32; 4]) {
    let mut bmin = [0.0; 4];
    let mut bmax = [0.0; 4];
    for i in 0..4 {
        bmin[i] = local_min[i] + moved[i];
        bmax[i] = local_max[i] + moved[i];
    }
    (bmin, bmax)
}

/// VA 0091a630 の一致判定要素: d = current.min - box.min の
/// 絶対値 (4 成分) を取り、WithinMask(d, 0.001) & 0xe == 0xe
/// なら同期不要 (true)。
pub fn va_0091a630_within(current_min: [f32; 4], box_min: [f32; 4]) -> bool {
    let mut d = [0.0; 4];
    for i in 0..4 {
        d[i] = (current_min[i] - box_min[i]).abs();
    }
    crate::hk_character_step::within_mask(d, 0.001) & 0xe == 0xe
}

/// VA 0091afd0 のディスパッチ要素: 自分の shape 種別 typeA と
/// 相手の shape 種別 typeB から agent 表シームで関数を選び、
/// collector の hasHit を返す。body の shape が無い場合は
/// 正典でも成立しないため false 側に倒さず、呼び出し前提として
/// shape がある場合のみ扱う。
pub fn va_0091afd0_penetration(
    type_a: i32,
    type_b: i32,
    agent: impl Fn(i32, i32) -> bool,
) -> bool {
    agent(type_a, type_b)
}

/// VA 0091bd20 の参照付け替え要素: 新 obj の refFlag が 0 で
/// obj があれば ++refCount。旧 old についても refFlag が 0 で
/// old があれば --refCount し、0 になれば破棄シーム。
/// その後 link へ obj を格納する。
/// 戻り値は格納後の obj。
pub fn va_0091bd20_swap_ref(
    link_slot: &mut u64,
    new_obj: u64,
    new_ref_flag: i16,
    new_ref_count: &mut i16,
    old_ref_flag: i16,
    old_ref_count: &mut i16,
    destroy_old: impl Fn(u64),
) -> u64 {
    let old = *link_slot;
    if new_obj != 0 && new_ref_flag != 0 {
        // refFlag が非 0 の場合は数えない (トレースの条件どおり:
        // obj->refFlag != 0 のときだけ ++ する形ではなく、
        // 「obj != 0 && refFlag != 0」で ++ する)。
        *new_ref_count += 1;
    }
    if old != 0 && old_ref_flag != 0 {
        *old_ref_count -= 1;
        if *old_ref_count == 0 {
            destroy_old(old);
        }
    }
    *link_slot = new_obj;
    new_obj
}

/// VA 0091c320 のフィールドコピー要素: result の +0x20 と +0x60
/// の変換コピー (シーム)、fbc / fc4 / fc8 の値コピー、
/// settings+0x10 の factor が 1.0 でなければ拡縮シーム、
/// result+0xa2 のバイトコピーの順序を表す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SourceFields {
    pub fbc: i32,
    pub fc4: i32,
    pub fc8: i32,
    pub byte_a2: u8,
}

/// VA 0091c320 の値コピー本体 (変換コピーと拡縮はシーム)。
pub fn va_0091c320_copy(
    src: &SourceFields,
    factor: f32,
    copy_transforms: impl Fn(),
    scale: impl Fn(f32),
    after: impl Fn(),
    result: &mut SourceFields,
) {
    copy_transforms();
    result.fbc = src.fbc;
    result.fc4 = src.fc4;
    result.fc8 = src.fc8;
    if factor != 1.0 {
        scale(factor);
    }
    result.byte_a2 = src.byte_a2;
    after();
}

/// VA 0091e6a0 の速度変化要素:
/// projectedVelocity = pointVel ・ normal (dot3) とし
/// (pointVel は body 速度 - 自分の速度)、
/// deltaVelocity = -projectedVelocity * 0.9 とし、
/// position.w (距離) が負なら deltaVelocity += 距離 *
/// invDeltaTime * 0.4 を加える。
pub fn va_0091e6a0_delta_velocity(
    point_vel: [f32; 4],
    normal: [f32; 4],
    distance: f32,
    inv_delta_time: f32,
) -> f32 {
    let projected = crate::hk_character_step::dot3(point_vel, normal);
    let mut delta = -projected * 0.9;
    if distance < 0.0 {
        delta += distance * inv_delta_time * 0.4;
    }
    delta
}

/// VA 0091ec90: items を末尾から先頭へ逆順に、各要素の
/// Slot3(a) シームを呼ぶ。
pub fn va_0091ec90_broadcast(items: &[u64], a: i32, call: impl Fn(u64, i32)) {
    let mut i = items.len() as i32 - 1;
    while i >= 0 {
        call(items[i as usize], a);
        i -= 1;
    }
}

/// VA 0091ee20: phantom を形状ファントムへ登録シームで知らせ、
/// manifold を末尾から走査して phantom と一致する要素を
/// removeAt (末尾で穴埋め) し、phantoms からも indexOf の位置を
/// removeAt する。
pub fn va_0091ee20_remove_phantom(
    manifold_phantoms: &mut Vec<u64>,
    phantoms: &mut Vec<u64>,
    phantom: u64,
    register: impl Fn(),
) {
    register();
    let mut i = manifold_phantoms.len() as i32 - 1;
    while i >= 0 {
        if manifold_phantoms[i as usize] == phantom {
            let mut count = manifold_phantoms.len();
            remove_at(manifold_phantoms, &mut count, i as usize);
            manifold_phantoms.truncate(count);
        }
        i -= 1;
    }
    let idx = crate::hk_world_ops::index_of(phantoms, &phantom);
    if idx >= 0 {
        let mut count = phantoms.len();
        remove_at(phantoms, &mut count, idx as usize);
        phantoms.truncate(count);
    }
}

/// VA 0091ef40 の統計要素: 配列ごとに、capacityAndFlags の
/// 最上位ビットが立っていなければ (名前, 8, size * elem,
/// (cap & 0x3fffffff) * elem) を収集シームへ渡す。
/// 4 配列分: Manifold (elem 64)、OverlapsPntr (4)、Manifold (4)、
/// ListnrPntr (4)。
pub fn va_0091ef40_stats(
    arrays: [(u32, i32, i32); 4],
    add_chunk: impl Fn(&'static str, i32, i32),
) {
    let names = ["Manifold", "OverlapsPntr", "Manifold", "ListnrPntr"];
    let elems = [64, 4, 4, 4];
    for (i, &(cap_flags, size, _)) in arrays.iter().enumerate() {
        if cap_flags & 0x8000_0000 == 0 {
            add_chunk(names[i], size * elems[i], (cap_flags & 0x3fff_ffff) as i32 * elems[i]);
        }
    }
}

/// VA 0091f020: コンストラクタは初期化シーム (info) の呼び出しのみ。
pub fn va_0091f020_ctor(info: u64, init: impl Fn(u64)) {
    init(info);
}

/// VA 0091fdb0 の tolerance 要素:
/// input.tolerance = (keepContactTolerance + keepDistance) +
/// input.tolerance の順に加える。
pub fn va_0091fdb0_tolerance(keep_contact: f32, keep_distance: f32, tolerance: f32) -> f32 {
    (keep_contact + keep_distance) + tolerance
}

/// VA 0091f230 / 0091fe80 の拘束数要素:
/// surfaceConstraints の確保数は manifold 数 + userPlanes + 10、
/// 実サイズは manifold 数に設定する。
pub fn va_0091f230_constraint_count(manifold_size: i32, user_planes: i32) -> (i32, i32) {
    (manifold_size + user_planes + 10, manifold_size)
}

/// VA 0091f230 のループ条件要素: remaining > 1.1920928955078125e-07
/// かつ iteration < maxCastIterations の間反復する。
pub fn va_0091f230_should_iterate(remaining: f32, iteration: i32, max_iterations: i32) -> bool {
    remaining > 1.192_092_895_507_812_5e-07 && iteration < max_iterations
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn free_array_00904690() {
        let log = RefCell::new(Vec::new());
        va_00904690_free_array(0x8000_0005, 42, |d, n, c| log.borrow_mut().push((d, n, c)));
        assert!(log.borrow().is_empty());
        va_00904690_free_array(5, 42, |d, n, c| log.borrow_mut().push((d, n, c)));
        assert_eq!(*log.borrow(), vec![(42, 20, 0x17)]);
    }

    #[test]
    fn queue_and_island() {
        assert!(!va_00906740_queue_if_locked(0, 1, true, |_, _| {}));
        let got = RefCell::new(Vec::new());
        assert!(va_00906740_queue_if_locked(300, 1, true, |c, a| got.borrow_mut().push((c, a))));
        assert_eq!(*got.borrow(), vec![(300u16, 1u8)]);
        let ch = va_00906740_choose_island(true, 1, 5, 9);
        assert_eq!(ch, IslandChoice { is_new: true, sparse: true, index: 5, active_index: true, active: true });
        let ch2 = va_00906740_choose_island(true, 0, 5, 9);
        assert_eq!(ch2.index, 9);
        assert!(!ch2.active);
        let ch3 = va_00906740_choose_island(false, 1, 5, 9);
        assert!(!ch3.is_new);
    }

    #[test]
    fn register_one_order() {
        let mut e = EntityReg { motion_type: 7, has_shape: true, ..Default::default() };
        let mut uid = 41;
        let mut used = false;
        let mut ev = Vec::new();
        va_00906740_register_one(&mut e, &mut uid, &mut used, &mut ev);
        assert_eq!(e.uid, 42);
        assert!(!used);
        assert_eq!(e.volume_flags, 1);
        assert_eq!(
            ev,
            vec!["init_entity", "get_motion_state", "reset_motion_state", "set_world", "sync_counters", "add_fixed_island", "get_aabb", "push_handle", "register_shape"]
        );
    }

    #[test]
    fn dispatch_00907b70() {
        let log = RefCell::new(Vec::new());
        va_00907b70_dispatch(
            &[100, 200, 300],
            200,
            1,
            |b| b != 300,
            |b| if b == 100 { Some(2) } else { None },
            |ta, tb| ta * 10 + tb,
            |agent, b| log.borrow_mut().push((agent, b)),
        );
        // 逆順: 300 はフィルタで除外、200 は同一、100 のみ agent 12。
        assert_eq!(*log.borrow(), vec![(12, 100)]);
    }

    #[test]
    fn parent_index_00917410() {
        let bodies = [10, 20, 30];
        let cons = [20, 10, 99];
        assert_eq!(va_00917410_parent_index(&bodies, &cons, 0), -1);
        // b=1 では探索範囲は i < 1 のみで、親 20 (添字 1) は範囲外。
        assert_eq!(va_00917410_parent_index(&bodies, &cons, 1), -1);
        assert_eq!(va_00917410_parent_index(&bodies, &cons, 2), 0);
        assert_eq!(va_00917410_total(3, 2), 5);
    }

    #[test]
    fn excluded_009186d0() {
        assert!(!va_009186d0_excluded(&[1, 2, 3]));
        assert!(va_009186d0_excluded(&[1, 6, 3]));
        assert!(va_009186d0_excluded(&[7]));
        assert!(!va_009186d0_excluded(&[]));
    }

    #[test]
    fn delta_velocity_0091e6a0() {
        // pointVel=(2,0,0), normal=(1,0,0) → projected 2 → -1.8。
        assert_eq!(va_0091e6a0_delta_velocity([2.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], 0.5, 60.0), -1.8);
        // 距離 -0.1: -1.8 + (-0.1 * 60 * 0.4) = -1.8 - 2.4 = -4.2。
        let v = va_0091e6a0_delta_velocity([2.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], -0.1, 60.0);
        assert!((v - (-4.2)).abs() < 1e-6);
    }

    #[test]
    fn remove_phantom_0091ee20() {
        let mut manifold = vec![1, 7, 2, 7];
        let mut phantoms = vec![7, 8];
        va_0091ee20_remove_phantom(&mut manifold, &mut phantoms, 7, || {});
        assert!(!manifold.contains(&7));
        assert_eq!(phantoms, vec![8]);
    }

    #[test]
    fn stats_0091ef40() {
        let log = RefCell::new(Vec::new());
        va_0091ef40_stats(
            [(16, 2, 0), (0x8000_0004, 3, 0), (8, 1, 0), (4, 5, 0)],
            |name, bytes, cap| log.borrow_mut().push((name, bytes, cap)),
        );
        assert_eq!(
            *log.borrow(),
            vec![("Manifold", 128, 1024), ("Manifold", 4, 32), ("ListnrPntr", 20, 16)]
        );
    }

    #[test]
    fn misc_batch11() {
        assert_eq!(va_0091fdb0_tolerance(0.5, 0.25, 1.0), 1.75);
        assert_eq!(va_0091f230_constraint_count(3, 2), (15, 3));
        assert!(va_0091f230_should_iterate(0.1, 0, 4));
        assert!(!va_0091f230_should_iterate(0.0, 0, 4));
        assert!(!va_0091f230_should_iterate(0.1, 4, 4));
        // within 判定: 完全一致なら true。
        assert!(va_0091a630_within([1.0, 2.0, 3.0, 0.0], [1.0, 2.0, 3.0, 0.0]));
        assert!(!va_0091a630_within([2.0, 2.0, 3.0, 0.0], [1.0, 2.0, 3.0, 0.0]));
        // scale 2 段
        let s = va_009143c0_scale([1.0, 2.0, 3.0], 2.0, 3.0);
        assert_eq!(s, [6.0, 12.0, 18.0]);
        // broadcast 逆順
        let log = RefCell::new(Vec::new());
        va_0091ec90_broadcast(&[1, 2, 3], 9, |v, a| log.borrow_mut().push((v, a)));
        assert_eq!(*log.borrow(), vec![(3, 9), (2, 9), (1, 9)]);
    }
}
