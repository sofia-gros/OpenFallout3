//! ワールド操作の委譲・島移動・ステップ情報・境界ラップの下書き群。
//!
//! 根拠: 台帳 G025 行 75〜126 のトレースと正典本体。計時 (rdtsc) や
//! TLS 取得のような観測できない周辺はシームに分離し、条件・順序・
//! 算術はトレースどおりに写す。

/// VA 00908850: StepInfo の初期化。start = a、end = b、
/// delta = b - a、inverse = delta == 0.0 なら 0.0、そうでなければ
/// 1.0 / delta の順に格納し、自身を返す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepInfo {
    pub start: f32,
    pub end: f32,
    pub delta: f32,
    pub inverse: f32,
}

/// VA 00908850 本体。
pub fn va_00908850_step_info(a: f32, b: f32) -> StepInfo {
    let mut s = StepInfo { start: 0.0, end: 0.0, delta: 0.0, inverse: 0.0 };
    s.start = a;
    s.end = b;
    s.delta = b - a;
    s.inverse = if s.delta == 0.0 { 0.0 } else { 1.0 / s.delta };
    s
}

/// VA 00908b80: bhk ワールドのコンストラクタの一部。
/// minimum は info からそのままコピーし、info が存在すれば
/// origin の各成分 = minimum 成分 - 585.2230834960938 (float 演算)。
/// 注目点: minimum のコピーは info の有無を調べる前に行われる
/// (正典トレースの順序どおり)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BhkWorldOrigin {
    pub minimum: [f32; 4],
    pub origin: [f32; 3],
}

/// VA 00908b80 本体。info_minimum は info の minimum (info 自体は
/// 呼び出し側で解参照される前提のため、存在フラグを別に受ける)。
pub fn va_00908b80_origin(info_minimum: [f32; 4], info_present: bool) -> BhkWorldOrigin {
    let mut w = BhkWorldOrigin { minimum: [0.0; 4], origin: [0.0; 3] };
    w.minimum = info_minimum;
    if info_present {
        w.origin[0] = info_minimum[0] - 585.223_083_496_093_8f32;
        w.origin[1] = info_minimum[1] - 585.223_083_496_093_8f32;
        w.origin[2] = info_minimum[2] - 585.223_083_496_093_8f32;
    }
    w
}

/// 座標ラップ 1 成分の計算 (VA 00908dc0 のインライン要素)。
/// delta = p 成分。delta < 0 なら delta = delta - border + offset し、
/// それでも delta < 0 なら p -= delta。そうでなければ
/// delta = delta + border - offset し、delta > 0 なら p -= delta。
pub fn wrap_component(p: f32, border: f32, offset: f32) -> f32 {
    let mut delta = p;
    if delta < 0.0 {
        delta = delta - border;
        delta = delta + offset;
        if delta < 0.0 {
            return p - delta;
        }
    } else {
        delta = delta + border;
        delta = delta - offset;
        if delta > 0.0 {
            return p - delta;
        }
    }
    p
}

/// VA 00908dc0 のモデル: 中心・範囲・ラップ境界を持つワールド。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WrapWorld {
    pub center: [f32; 4],
    pub extent: [f32; 3],
    pub wrap: [f32; 3],
    pub offset0: [f32; 3],
}

impl WrapWorld {
    /// ラップ処理 (x, y, z の順)。
    pub fn wrap_point(&self, p: &mut [f32; 4]) {
        p[0] = wrap_component(p[0], self.wrap[0], self.offset0[0]);
        p[1] = wrap_component(p[1], self.wrap[1], self.offset0[1]);
        p[2] = wrap_component(p[2], self.wrap[2], self.offset0[2]);
    }

    /// VA 00908dc0 本体: pos が中心から範囲以上離れた成分があれば
    /// ラップして中心を引き直し、絶対値マスクで判定する。
    /// normalize は未モデル化シーム (マスクが不完全な場合に呼ばれる)。
    pub fn va_00908dc0_contains(&self, pos: [f32; 4], normalize: impl Fn(&mut [f32; 4])) -> bool {
        let mut d = [
            pos[0] - self.center[0],
            pos[1] - self.center[1],
            pos[2] - self.center[2],
            pos[3] - self.center[3],
        ];
        let mut changed = false;
        let mut np = pos;
        for i in 0..3 {
            if d[i].abs() >= self.extent[i] {
                np = pos;
                changed = true;
                self.wrap_point(&mut np);
                d = [
                    np[0] - self.center[0],
                    np[1] - self.center[1],
                    np[2] - self.center[2],
                    np[3] - self.center[3],
                ];
                d = [d[0].abs(), d[1].abs(), d[2].abs(), d[3].abs()];
                let mask: u32 = (if d[0] <= 0.5 { 8 } else { 0 })
                    | (if d[1] <= 0.5 { 4 } else { 0 })
                    | (if d[2] <= 0.5 { 2 } else { 0 })
                    | (if d[3] <= 0.5 { 1 } else { 0 });
                if (mask & 0xe) == 0xe {
                    return false;
                }
                normalize(&mut np);
                break;
            }
        }
        changed
    }
}

/// 配列の IndexOf (VA 00907450 のインライン要素):
/// 先頭から順に比べ、一致した添字を返す。無ければ -1。
pub fn index_of<T: PartialEq>(data: &[T], needle: &T) -> i32 {
    let limit = data.len();
    for i in 0..limit {
        if &data[i] == needle {
            return i as i32;
        }
    }
    -1
}

/// 配列の RemoveAt (VA 00907450 のインライン要素):
/// count を 1 減らし、data[index] へ data[(u16)count] を代入する
/// (末尾要素で穴を埋める。index が末尾なら自己代入)。
pub fn remove_at<T: Copy>(data: &mut [T], count: &mut usize, index: usize) {
    *count -= 1;
    let tail = (*count) as u16 as usize;
    data[index] = data[tail];
}

/// VA 00907450 本体: アクションをエンティティのアクション列から
/// RemoveAt(IndexOf(action)) で外し、島フラグを (flags & ~2) | 1 に
/// 書き換え、アクションの他エンティティの島を走査して
/// index != 0xffff の最初の島を移動先とし、移動先がアクションの
/// 島と異なれば旧島から外して新島へ入れる。
/// 島は識別子、フラグ操作と移動はシームで受ける。
pub fn va_00907450_move_action(
    actions: &mut Vec<u64>,
    action: u64,
    entity: u64,
    entity_island: u64,
    action_island: u64,
    action_entities: &[u64],
    island_of: impl Fn(u64) -> u64,
    island_index: impl Fn(u64) -> u16,
    set_island_flags: impl Fn(u64),
    remove_from_island: impl Fn(u64, u64),
    add_to_island: impl Fn(u64, u64),
) {
    let idx = index_of(actions, &action);
    let mut count = actions.len();
    if idx >= 0 {
        remove_at(actions, &mut count, idx as usize);
        actions.truncate(count);
    }
    set_island_flags(entity_island);
    let mut destination: u64 = 0;
    for &e in action_entities.iter() {
        if e != entity {
            destination = island_of(e);
            if island_index(destination) != 0xffff {
                break;
            }
        }
    }
    if destination != action_island {
        remove_from_island(action_island, action);
        add_to_island(destination, action);
    }
}

/// VA 00907450 の島フラグ書き換え要素: (flags & ~2) | 1。
pub fn island_flags_after_move(flags: u32) -> u32 {
    (flags & !2) | 1
}

/// VA 00908400: ロック中なら操作をキュー (種別 9) に入れて false。
/// そうでなければロック数を 1 にし、参照数が 1 で所有者のワールドが
/// 自分なら所有者除去・アクション更新・切り離しを行い、ロックを
/// 戻した結果 0 かつ保留実行がブロックされておらず保留があれば
/// 保留を実行する。最後に true を返す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ev908400 {
    QueueOp,
    RemoveOwner,
    UpdateAction,
    Detach,
    ExecutePending,
}

/// VA 00908400 本体。状態は (ロック数, ブロック中か, 保留数) で受け、
/// ロック数は関数内でトレースどおりに増減する。
pub fn va_00908400_remove_action(
    lock_count: &mut i32,
    block_pending: bool,
    pending_count: i32,
    ref_count: i32,
    owner_world_is_self: bool,
    events: &mut Vec<Ev908400>,
) -> bool {
    if *lock_count != 0 {
        events.push(Ev908400::QueueOp);
        return false;
    }
    *lock_count = 1;
    if ref_count == 1 && owner_world_is_self {
        events.push(Ev908400::RemoveOwner);
        events.push(Ev908400::UpdateAction);
        events.push(Ev908400::Detach);
    }
    *lock_count -= 1;
    if *lock_count == 0 && !block_pending && pending_count != 0 {
        events.push(Ev908400::ExecutePending);
    }
    true
}

/// VA 00904da0: ロック中なら AABB をコピーした操作をキューへ入れて
/// 戻る。そうでなければ広域フェーズへ問い合わせ、得たペア列を順に
/// 走査して b 側ハンドルの所有者から剛体を取り (種別 1 のときだけ)、
/// 剛体があればその処理シームを呼ぶ。最後にペア列のメモリを解放する。
/// pairs は (a, b ハンドル識別子) の列、rigid_body_of は所有者 →
/// 剛体識別子 (種別判定込み、無ければ None) のシーム。
pub fn va_00904da0_query_aabb(
    locked: bool,
    pairs: &[(u64, u64)],
    queue_op: impl Fn(),
    rigid_body_of: impl Fn(u64) -> Option<u64>,
    touch_body: impl Fn(u64),
    release_pairs: impl Fn(),
) {
    if locked {
        queue_op();
        return;
    }
    for &(_a, b) in pairs.iter() {
        if let Some(body) = rigid_body_of(b) {
            touch_body(body);
        }
    }
    release_pairs();
}

/// syncCounters (VA 00906740 のインライン要素):
/// ワールドのカウンタ・フラグでモーションの非活性カウンタを同期する。
/// f0 は (worldCounter % 4) < (motionCounter % 4) なら (~f0) << 14、
/// そうでなければ f0 << 14。f1 は worldCounter < motionCounter なら
/// (~f1) << 14、そうでなければ f1 << 14。いずれも i32 演算で、
/// 結果は inactive の上位ビットへ (下位 0x3fff を保存して) 合成する。
pub fn sync_counters(
    world_counter: u8,
    world_flag0: u8,
    world_flag1: u8,
    motion_counter: u8,
    inactive0: &mut u16,
    inactive1: &mut u16,
) {
    let c = world_counter as i32;
    let d = motion_counter as i32;
    let mut f0 = world_flag0 as i32;
    let mut f1 = world_flag1 as i32;
    if ((world_counter as u32) % 4) < ((d as u32) % 4) {
        f0 = (!f0) << 14;
    } else {
        f0 <<= 14;
    }
    if c < d {
        f1 = (!f1) << 14;
    } else {
        f1 <<= 14;
    }
    *inactive0 = ((*inactive0 & 0x3fff) as i32 | f0) as u16;
    *inactive1 = ((*inactive1 & 0x3fff) as i32 | f1) as u16;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn step_info_values() {
        let s = va_00908850_step_info(2.0, 5.0);
        assert_eq!(s, StepInfo { start: 2.0, end: 5.0, delta: 3.0, inverse: 1.0 / 3.0 });
        let z = va_00908850_step_info(1.0, 1.0);
        assert_eq!(z.inverse, 0.0);
        assert_eq!(z.delta, 0.0);
    }

    #[test]
    fn origin_offset() {
        let w = va_00908b80_origin([1000.0, 2000.0, 3000.0, 0.0], true);
        assert_eq!(w.minimum, [1000.0, 2000.0, 3000.0, 0.0]);
        assert_eq!(w.origin[0], 1000.0f32 - 585.223_083_496_093_8f32);
        assert_eq!(w.origin[2], 3000.0f32 - 585.223_083_496_093_8f32);
        let w2 = va_00908b80_origin([1.0, 2.0, 3.0, 4.0], false);
        assert_eq!(w2.origin, [0.0; 3]);
        assert_eq!(w2.minimum, [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn wrap_component_cases() {
        // delta<0 で border を引いても負なら p - delta。
        assert_eq!(wrap_component(-10.0, 100.0, 5.0), -10.0 - (-105.0));
        // delta>=0 で border を足して正なら p - delta。
        assert_eq!(wrap_component(10.0, 100.0, 5.0), 10.0 - 105.0);
        // delta<0 で範囲内に戻れば不変。
        assert_eq!(wrap_component(-3.0, 100.0, 105.0), -3.0);
        // delta>=0 で offset が大きく delta<=0 なら不変。
        assert_eq!(wrap_component(3.0, 100.0, 200.0), 3.0);
    }

    #[test]
    fn contains_no_wrap_when_inside() {
        let w = WrapWorld { center: [0.0; 4], extent: [10.0; 3], wrap: [100.0; 3], offset0: [0.0; 3] };
        assert!(!w.va_00908dc0_contains([1.0, 2.0, 3.0, 0.0], |_| {}));
    }

    #[test]
    fn contains_wraps_and_reports_changed() {
        let w = WrapWorld { center: [0.0; 4], extent: [10.0; 3], wrap: [100.0; 3], offset0: [0.0; 3] };
        let called = RefCell::new(false);
        // x=50: wrap で 50-(50+100) = -100 → d=(-100,...) 絶対値 100 > 0.5
        // なのでマスクは x ビット無し → (mask & 0xe) は y,z で 0x6 != 0xe
        // → normalize が呼ばれ changed=true。
        let r = w.va_00908dc0_contains([50.0, 0.0, 0.0, 0.0], |_| *called.borrow_mut() = true);
        assert!(r);
        assert!(*called.borrow());
    }

    #[test]
    fn index_and_remove_at() {
        let data = [10, 20, 30, 40];
        assert_eq!(index_of(&data, &30), 2);
        assert_eq!(index_of(&data, &99), -1);
        let mut d = [10, 20, 30, 40];
        let mut count = 4;
        remove_at(&mut d, &mut count, 1);
        assert_eq!(count, 3);
        assert_eq!(d[1], 40);
    }

    #[test]
    fn island_flags() {
        assert_eq!(island_flags_after_move(0b1111), 0b1101);
        assert_eq!(island_flags_after_move(0), 1);
    }

    #[test]
    fn remove_action_00908400_paths() {
        let mut lock = 3;
        let mut ev = Vec::new();
        assert!(!va_00908400_remove_action(&mut lock, false, 0, 1, true, &mut ev));
        assert_eq!(ev, vec![Ev908400::QueueOp]);
        assert_eq!(lock, 3);
        let mut lock = 0;
        let mut ev = Vec::new();
        assert!(va_00908400_remove_action(&mut lock, false, 2, 1, true, &mut ev));
        assert_eq!(
            ev,
            vec![Ev908400::RemoveOwner, Ev908400::UpdateAction, Ev908400::Detach, Ev908400::ExecutePending]
        );
        assert_eq!(lock, 0);
        let mut lock = 0;
        let mut ev = Vec::new();
        assert!(va_00908400_remove_action(&mut lock, true, 2, 5, false, &mut ev));
        assert!(ev.is_empty());
    }

    #[test]
    fn query_aabb_00904da0() {
        let log = RefCell::new(Vec::new());
        va_00904da0_query_aabb(
            false,
            &[(1, 100), (2, 200), (3, 300)],
            || log.borrow_mut().push("queue"),
            |b| if b == 200 { None } else { Some(b + 1) },
            |body| log.borrow_mut().push(if body == 101 { "touch101" } else { "touch301" }),
            || log.borrow_mut().push("release"),
        );
        assert_eq!(*log.borrow(), vec!["touch101", "touch301", "release"]);
        let log2 = RefCell::new(Vec::new());
        va_00904da0_query_aabb(true, &[(1, 100)], || log2.borrow_mut().push("queue"), |_| None, |_| {}, || {});
        assert_eq!(*log2.borrow(), vec!["queue"]);
    }

    #[test]
    fn sync_counters_cases() {
        // worldCounter%4 (1) < motionCounter%4 (2) → f0 = (~0)<<14 = ...1100000000000000
        let mut i0 = 0x0005u16;
        let mut i1 = 0x0007u16;
        sync_counters(1, 0, 0, 2, &mut i0, &mut i1);
        assert_eq!(i0 & 0x3fff, 0x0005);
        assert_eq!(i0, (0x0005i32 | ((!0i32) << 14)) as u16);
        // c(1) < d(2) → f1 も反転側。
        assert_eq!(i1, (0x0007i32 | ((!0i32) << 14)) as u16);
        // 反対向き: f0 = 1<<14, f1 = 2<<14。
        let mut j0 = 0u16;
        let mut j1 = 0u16;
        sync_counters(3, 1, 2, 1, &mut j0, &mut j1);
        assert_eq!(j0, (1i32 << 14) as u16);
        assert_eq!(j1, (2i32 << 14) as u16);
    }
}
