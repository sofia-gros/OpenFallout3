//! B130 下書き: 単純な転送・条件付き転送の本体群。呼び先はシーム。

/// 0078ebe0 (FWD-CALL1): sub へ &x を渡して1回呼ぶ。
pub fn fwd_78ebe0(x: i32, mut sub: impl FnMut(&i32)) { sub(&x); }
/// 00781050: まず全局シーム(x)、次にリストシーム(&x) の順に呼ぶ。
pub fn calls_781050(x: usize, mut first: impl FnMut(usize), mut second: impl FnMut(&usize)) {
    first(x);
    second(&x);
}
/// 0078ba80: find(item, group) の結果を次のシームへ渡す。
pub fn calls_78ba80(item: usize, group: u32, mut find: impl FnMut(usize, u32) -> usize, mut next: impl FnMut(usize)) {
    next(find(item, group));
}
/// 0078bce0: c,d,e は使わず sub(a, b) の結果を返す。
pub fn fwd_78bce0(a: i32, b: i32, _c: i32, _d: i32, _e: i32, mut sub: impl FnMut(i32, i32) -> i32) -> i32 { sub(a, b) }
/// 0078e990: a->arr[i] のシーム呼び出し結果を返す。
pub fn fwd_78e990(arr: &[i32], i: usize, mut call: impl FnMut(i32) -> i32) -> i32 { call(arr[i]) }
/// 007986a0: p のシームを (a, f) で呼ぶ。
pub fn fwd_7986a0(a: i32, f: f32, mut call: impl FnMut(i32, f32)) { call(a, f); }
/// 00798820: p があれば p のシーム(x) を返し、無ければ 0。
pub fn cond_call_798820(p: Option<i32>, x: i32, mut call: impl FnMut(i32, i32) -> i8) -> i8 {
    match p { Some(id) => call(id, x), None => 0 }
}
/// 007995c0: p があれば p のシーム(x) を返し、無ければ 0。
pub fn cond_call_7995c0(p: Option<i32>, x: i32, mut call: impl FnMut(i32, i32) -> i8) -> i8 {
    cond_call_798820(p, x, &mut call)
}
/// 00798b10: p==0 なら 0、そうでなければ p のシーム(a, b)。
pub fn cond_call_798b10(p: usize, a: i32, b: i32, mut call: impl FnMut(i32, i32) -> i8) -> i8 {
    if p == 0 { return 0; }
    call(a, b)
}
/// 00796df0: 前段シームが偽なら偽、真なら data シーム(11) の結果。
pub fn cond_796df0(mut gate: impl FnMut() -> bool, mut data: impl FnMut(i32) -> bool) -> bool {
    if !gate() { return false; }
    data(11)
}
/// 00797eb0: result = 前段シーム; 偽なら result を返し、真なら target シーム(third)。
pub fn cond_797eb0(third: u32, mut gate: impl FnMut() -> bool, mut target: impl FnMut(u32) -> bool) -> bool {
    let result = gate();
    if !result { return result; }
    target(third)
}
/// 00798600: flag=0、子シームを呼び、target があれば target シーム(a)。
pub fn calls_798600(flag: &mut i32, a: i32, mut child: impl FnMut(), target: Option<i32>, mut run: impl FnMut(i32, i32)) {
    *flag = 0;
    child();
    if let Some(t) = target { run(t, a); }
}
/// 00798630: m9c シーム(arg)、m84 があれば処理シーム(arg)、m88 があれば処理シーム(arg) の順。
pub fn calls_798630(arg: usize, mut m9c: impl FnMut(usize), m84: Option<i32>, m88: Option<i32>, mut handle: impl FnMut(i32, usize)) {
    m9c(arg);
    if let Some(h) = m84 { handle(h, arg); }
    if let Some(h) = m88 { handle(h, arg); }
}
/// 0079d080: d=ctx.unkc0, actor=ctx.unkbc を先に読み、シーム(actor,d,a,b,c,ctx) を返す。
pub fn dispatch_79d080(unkc0: i32, unkbc: usize, a: u32, b: u32, c: u32, ctx: usize, mut seam: impl FnMut(usize, i32, u32, u32, u32, usize) -> bool) -> bool {
    let d = unkc0;
    let actor = unkbc;
    seam(actor, d, a, b, c, ctx)
}
/// 00790640: a が無ければ戻る。s=検索シーム(a.key); s があれば s へ &a を渡す。
pub fn calls_790640(a: Option<(i32, usize)>, mut get: impl FnMut(i32) -> Option<i32>, mut insert: impl FnMut(i32, &usize)) {
    let Some((key, id)) = a else { return; };
    if let Some(s) = get(key) { insert(s, &id); }
}
/// 0078c040: f = f - 定数シーム。
pub fn sub_const_78c040(f: &mut f32, k: f32) { *f = *f - k; }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calls() {
        let log = std::cell::RefCell::new(Vec::new());
        calls_781050(5, |x| log.borrow_mut().push(x as i32), |x| log.borrow_mut().push(*x as i32 + 100));
        assert_eq!(*log.borrow(), vec![5, 105]);
        assert_eq!(fwd_78bce0(1, 2, 3, 4, 5, |a, b| a * 10 + b), 12);
        assert_eq!(cond_call_798820(None, 1, |_, _| 9), 0);
        assert_eq!(cond_call_798820(Some(3), 1, |id, x| (id + x) as i8), 4);
        assert_eq!(cond_call_798b10(0, 1, 2, |_, _| 9), 0);
        assert!(!cond_796df0(|| false, |_| true));
        assert!(cond_796df0(|| true, |v| v == 11));
        assert!(!cond_797eb0(7, || false, |_| true));
        assert!(cond_797eb0(7, || true, |v| v == 7));
        let mut flag = 9; let mut ran = 0;
        calls_798600(&mut flag, 4, || {}, Some(2), |t, a| ran = t + a);
        assert_eq!(flag, 0); assert_eq!(ran, 6);
        let mut f = 10.0; sub_const_78c040(&mut f, 2.5); assert_eq!(f, 7.5);
    }
}
