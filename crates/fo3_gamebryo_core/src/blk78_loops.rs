//! B130 下書き: ループ・ハンドラ差し替え・リスト操作の本体群。
//! 呼び先はトレイト/クロージャのシームとして分離する。

/// チェック可能な要素のシーム。
pub trait Checkable { fn check(&self) -> bool; }

/// 0078c0b0: 非null かつ check() が真の要素数を数える。
pub fn count_checked_78c0b0<T: Checkable>(actors: &[Option<T>]) -> i32 {
    let mut n = 0i32;
    for a in actors { if let Some(a) = a { if a.check() { n += 1; } } }
    n
}
/// 0079eeb0: 非null 要素が全て述語を満たせば真（途中で偽なら即座に偽）。
pub fn all_pred_79eeb0<T>(items: &[Option<T>], mut pred: impl FnMut(&T, i32) -> bool, arg: i32) -> bool {
    for it in items {
        if let Some(o) = it { if !pred(o, arg) { return false; } }
    }
    true
}
/// 0079efc0: 全要素がチェックを通れば 1、1つでも失敗すれば即座に 0。0件なら 1。
pub fn all_check_79efc0<T>(items: &[T], mut chk: impl FnMut(&T) -> bool) -> i8 {
    for it in items { if !chk(it) { return 0; } }
    1
}

/// 型番号を持つ要素の線形探索シーム。
pub struct TypedEntry { pub ty: i32, pub value: i32 }
/// 00799e40: 型が一致する最初の要素、無ければ None。
pub fn find_by_type_799e40(entries: &[TypedEntry], ty: i32) -> Option<&TypedEntry> {
    for e in entries { if e.ty == ty { return Some(e); } }
    None
}

/// 対 (first, second) とフラグ群を持つ記録。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct PairRec { pub first: usize, pub second: usize, pub flag8: i32, pub flag9: bool, pub flag_a: bool }
fn find_pair(recs: &mut [PairRec], value: usize) -> Option<&mut PairRec> {
    for r in recs.iter_mut() { if r.first == value || r.second == value { return Some(r); } }
    None
}
/// 0079e9f0: 最初に一致した対の flag9 = true で停止。
pub fn pair_set_flag9_79e9f0(recs: &mut [PairRec], value: usize) {
    if let Some(r) = find_pair(recs, value) { r.flag9 = true; }
}
/// 0079eab0: 最初に一致した対の flagA = false で停止。
pub fn pair_clear_flaga_79eab0(recs: &mut [PairRec], value: usize) {
    if let Some(r) = find_pair(recs, value) { r.flag_a = false; }
}
/// 0079ea30: 最初に一致した対の flag8 += 1, flagA = 0 で停止。
pub fn pair_bump_79ea30(recs: &mut [PairRec], value: usize) {
    if let Some(r) = find_pair(recs, value) { r.flag8 += 1; r.flag_a = false; }
}
/// 0079ea70: a==p または b==p の最初の要素に flag=1 を立てて戻る。
pub fn mark_pair_79ea70(entries: &mut [(usize, usize, i32)], p: usize) {
    for e in entries.iter_mut() { if e.0 == p || e.1 == p { e.2 = 1; return; } }
}

/// 0079f080: now - threshold < limit なら out=value で真、そうでなければ偽。
pub fn fresh_value_79f080(now: f32, threshold: f32, rec_value: [f32; 3], limit: f32, out: &mut [f32; 3]) -> bool {
    let difference = now - threshold;
    if difference < limit { *out = rec_value; return true; }
    false
}

/// ハンドラ差し替えのシーム（007988e0 / 00798920 共通の形）。
pub trait Handler {
    fn detach(&mut self);
    fn destroy(&mut self, flag: i32);
    fn attach(&mut self, owner: usize);
}
/// 007988e0: 旧ハンドラ detach → (再確認) destroy(1) → 差し替え → 新ハンドラ attach。
pub fn swap_handler_7988e0<H: Handler>(slot: &mut Option<H>, next: Option<H>, owner: usize) {
    if let Some(h) = slot.as_mut() { h.detach(); }
    if let Some(mut h) = slot.take() { h.destroy(1); }
    *slot = next;
    if let Some(h) = slot.as_mut() { h.attach(owner); }
}
/// 00798920: 同じ形（Detach / Delete(1) / Attach の別綴りだが計算は同一）。
pub fn swap_handler_798920<H: Handler>(slot: &mut Option<H>, next: Option<H>, owner: usize) {
    swap_handler_7988e0(slot, next, owner)
}
/// 終了用ハンドラのシーム。
pub trait VHandler { fn vf0c(&mut self); fn vf00(&mut self, flag: i32); }
/// 00798960: first, second の順に vf0C → (再確認) vf00(1) → 0 代入。
pub fn clear_handlers_798960<H: VHandler>(first: &mut Option<H>, second: &mut Option<H>) {
    if let Some(h) = first.as_mut() { h.vf0c(); }
    if let Some(mut h) = first.take() { h.vf00(1); }
    if let Some(h) = second.as_mut() { h.vf0c(); }
    if let Some(mut h) = second.take() { h.vf00(1); }
}

/// 00794e80: flags = (flags & !0x12) | 0x21A9、シーム呼び出し、子があれば child.value = value。
pub fn flag_fix_794e80(flags: &mut u32, mut seam: impl FnMut(), child: Option<&mut i32>, value: i32) {
    *flags = (*flags & !0x12u32) | 0x21A9u32;
    seam();
    if let Some(c) = child { *c = value; }
}
/// 00799960: byted4 が偽なら何もしない。bytec7 != value のときだけ代入＋シーム。
pub fn byte_update_799960(byted4: bool, bytec7: &mut u8, value: u8, fieldc8: i32, mut seam: impl FnMut(i32)) {
    if !byted4 { return; }
    if *bytec7 != value { *bytec7 = value; seam(fieldc8); }
}
/// 007993c0: targets[index] = target; priorities[index] = priority
pub fn set_target_7993c0<T: Copy>(targets: &mut [T], priorities: &mut [u8], index: usize, target: T, priority: u8) {
    targets[index] = target;
    priorities[index] = priority;
}
/// 00798590: old=unkf4; value=seam(); unkf4=value; old が非null かつ old!=value なら
/// unk9c.unk6f=1, unkb8=-1.0。ポインタ同一性は id でモデル化する。
pub fn refresh_798590(unkf4: &mut usize, mut seam: impl FnMut() -> usize, unk6f: &mut i32, unkb8: &mut f32) {
    let old = *unkf4;
    let value = seam();
    *unkf4 = value;
    if old != 0 && old != value { *unk6f = 1; *unkb8 = -1.0; }
}
/// 0078f2d0: object が全局シームと同一なら全局を 0 にし、リストから除き、
/// object があれば flag7a=false。同一性は id でモデル化する。
pub fn remove_global_78f2d0(global: &mut usize, list: &mut Vec<usize>, object: usize, flag7a: &mut bool) {
    if object == *global { *global = 0; }
    list.retain(|&x| x != object);
    if object != 0 { *flag7a = false; }
}
/// 007984d0: m148>0 のとき、mbc チェックが真なら 2 呼び出し、その後 m148=0。
pub fn drain_7984d0(m148: &mut f32, check: impl Fn() -> bool, mut call_a: impl FnMut(f32), mut call_b: impl FnMut(f32, i32)) {
    if *m148 > 0.0 {
        if check() { call_a(*m148); call_b(*m148, 0); }
        *m148 = 0.0;
    }
}
/// 00799340: bc7 が真なら seam_a(0x400)、偽なら seam_b(0)。どちらも c8=0 を前後に置く。
pub fn branch_799340(bc7: bool, c8: &mut i32, mut seam_a: impl FnMut(i32), mut seam_b: impl FnMut(i32)) {
    *c8 = 0;
    if bc7 { seam_a(0x400); *c8 = 0; return; }
    seam_b(0);
    *c8 = 0;
}
/// 00798470: 4 つのシーム結果を順に格納する。
pub fn capture_798470(
    mut a: impl FnMut() -> i32, mut b: impl FnMut(i32) -> i32, mut alive: impl FnMut() -> bool,
    mut base_pred: impl FnMut() -> bool,
) -> (i32, i32, bool, bool) {
    let cc = a();
    let d0 = b(0);
    let al = alive();
    let not_base = !base_pred();
    (cc, d0, al, not_base)
}
/// 0078d810: query(item.value) が偽なら item.flag = 1。
pub struct QueryRec { pub value: i32, pub flag: i32 }
pub fn query_mark_78d810(rec: &mut QueryRec, mut query: impl FnMut(i32) -> bool) {
    if !query(rec.value) { rec.flag = 1; }
}
/// 0078bea0: 最初に一致した参照を左詰めで除き、末尾に 0、件数-1。ロックはシーム。
pub fn remove_ref_78bea0(refs: &mut Vec<usize>, count: &mut usize, target: usize, mut lock: impl FnMut(), mut unlock: impl FnMut()) {
    lock();
    for i in 0..*count {
        if refs[i] == target {
            let n = *count;
            for j in i..n - 1 { refs[j] = refs[j + 1]; }
            refs[n - 1] = 0;
            *count -= 1;
            break;
        }
    }
    unlock();
}
/// 0078bb50 プールコンストラクタ: 配列を 1000 件ゼロで確保し、12 スカラを 0 にする。
pub struct PoolDraft { pub arr: Vec<i32>, pub scalars: [i32; 12] }
/// 0078bb50 の本体
pub fn pool_new_78bb50() -> PoolDraft { PoolDraft { arr: vec![0; 1000], scalars: [0; 12] } }
/// 0079e5d0: count>0 のとき要素を順に破棄する（do-while で全件）。
pub fn destroy_all_79e5d0<T>(items: &[T], mut dtor: impl FnMut(&T)) {
    if !items.is_empty() { for it in items { dtor(it); } }
}
/// 0079fd10: 各要素 total/count の合計を件数で割る。シームは (total, count) を返す。
pub fn average_ratio_79fd10(entries: &[(f32, f32)]) -> f32 {
    let mut sum = 0.0f32;
    let n = entries.len();
    for e in entries { sum += e.0 / e.1; }
    sum / n as f32
}
/// 0078d220: スロット鎖を辿る。次が無く値も無いノードで停止、一致すれば走査位置、
/// 終端は 0。鎖は Vec でモデル化する（値 0 は空を表す）。
pub fn slot_find_78d220(chain: &[i32], key: i32) -> u16 {
    let mut found: u16 = 0;
    let mut i = 0usize;
    while i < chain.len() {
        let v = chain[i];
        let is_last = i + 1 == chain.len();
        if is_last && v == 0 { break; }
        if key == v { return found; }
        found += 1;
        i += 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    struct C(bool);
    impl Checkable for C { fn check(&self) -> bool { self.0 } }
    #[test]
    fn loops() {
        let v = vec![Some(C(true)), None, Some(C(false)), Some(C(true))];
        assert_eq!(count_checked_78c0b0(&v), 2);
        assert!(all_pred_79eeb0(&[Some(1), None, Some(2)], |x: &i32, _| *x > 0, 0));
        assert!(!all_pred_79eeb0(&[Some(1), Some(-1)], |x: &i32, _| *x > 0, 0));
        assert_eq!(all_check_79efc0(&[1, 2], |x: &i32| *x > 0), 1);
        assert_eq!(all_check_79efc0(&[1, 0], |x: &i32| *x > 0), 0);
        assert_eq!(all_check_79efc0::<i32>(&[], |_| false), 1);
        let es = [TypedEntry { ty: 3, value: 9 }, TypedEntry { ty: 5, value: 7 }];
        assert_eq!(find_by_type_799e40(&es, 5).unwrap().value, 7);
        assert!(find_by_type_799e40(&es, 4).is_none());
    }
    #[test]
    fn pairs() {
        let mut recs = [PairRec { first: 1, second: 2, ..Default::default() }, PairRec { first: 3, second: 2, ..Default::default() }];
        pair_set_flag9_79e9f0(&mut recs, 2);
        assert!(recs[0].flag9 && !recs[1].flag9);
        pair_bump_79ea30(&mut recs, 2);
        assert_eq!(recs[0].flag8, 1);
        let mut out = [0.0; 3];
        assert!(fresh_value_79f080(10.0, 4.0, [1.0, 2.0, 3.0], 7.0, &mut out));
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert!(!fresh_value_79f080(10.0, 4.0, [1.0, 2.0, 3.0], 6.0, &mut out));
    }
    #[test]
    fn handlers_and_misc() {
        #[derive(Default)]
        struct H { log: Vec<&'static str> }
        impl Handler for H {
            fn detach(&mut self) { self.log.push("detach"); }
            fn destroy(&mut self, f: i32) { assert_eq!(f, 1); self.log.push("destroy"); }
            fn attach(&mut self, _o: usize) { self.log.push("attach"); }
        }
        let mut slot = Some(H::default());
        swap_handler_7988e0(&mut slot, Some(H::default()), 42);
        assert_eq!(slot.as_ref().unwrap().log, vec!["attach"]);
        let mut refs = vec![10, 20, 30, 0, 0];
        let mut count = 3usize;
        let order = std::cell::RefCell::new(Vec::new());
        remove_ref_78bea0(&mut refs, &mut count, 20, || order.borrow_mut().push(1), || order.borrow_mut().push(2));
        assert_eq!(refs, vec![10, 30, 0, 0, 0]); assert_eq!(count, 2); assert_eq!(*order.borrow(), vec![1, 2]);
        let p = pool_new_78bb50();
        assert_eq!(p.arr.len(), 1000); assert!(p.arr.iter().all(|&x| x == 0));
        assert_eq!(average_ratio_79fd10(&[(10.0, 2.0), (9.0, 3.0)]), 4.0);
        assert_eq!(slot_find_78d220(&[5, 7, 0], 7), 1);
        assert_eq!(slot_find_78d220(&[5, 7, 0], 9), 0);
        let mut f = 0u32; flag_fix_794e80(&mut f, || {}, None, 0); assert_eq!(f, 0x21A9);
        let mut f2 = 0xffffu32; flag_fix_794e80(&mut f2, || {}, None, 0); assert_eq!(f2, (0xffff & !0x12) | 0x21A9);
    }
}
