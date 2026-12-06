//! B138 行グループ A（台帳 S015）: 生成ファクトリ行と単純な転送行。
//! 各関数は台帳トレースの文順どおりに書く。オブジェクト生成と
//! 未モデル化 callee はクロージャ引数（シーム）として分離し、
//! 本体は発明しない。引数の順序と個数、追加定数が計算トレースの本体。

/// 生成シームの型: 3つの i32 引数を受けて対象を構築する。
pub type Make3<T> = dyn FnMut(i32, i32, i32) -> T;
/// 生成シームの型: 3つの不透明ポインタ引数を受けて対象を構築する。
pub type Make3Ptr<T> = dyn FnMut(usize, usize, usize) -> T;

// ---- S015:331 — 3引数で新規オブジェクトを構築して返すだけの行。
pub fn s015_331_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:59 — 効果オブジェクト版の同型行。
pub fn s015_59_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:477 — ポインタ3引数の派生オブジェクト生成行。
pub fn s015_477_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:329 — cdecl 版の派生オブジェクト生成行。
pub fn s015_329_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:124 — ポインタ3引数のオブジェクト生成行。
pub fn s015_124_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:196 — ポインタ3引数の効果オブジェクト生成行。
pub fn s015_196_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:152 — ロック効果版の生成行。
pub fn s015_152_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:333 — (術者, アイテム, 効果) 3引数の生成行。
pub fn s015_333_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:478 — ベース型ポインタを返す生成行。
pub fn s015_478_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:73 — ベース型 (i32 3引数) の生成行。
pub fn s015_73_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:357 — 値効果版の生成行。
pub fn s015_357_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:358 — 値効果版の生成行（別アドレスの同型）。
pub fn s015_358_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:174 — 治癒効果版の生成行。
pub fn s015_174_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:336 — 値効果版で、4番目の引数に定数 1 が追加される行。
pub fn s015_336_create<T>(a: usize, b: usize, c: usize, make: &mut dyn FnMut(usize, usize, usize, i32) -> T) -> T {
    make(a, b, c, 1)
}

// ---- S015:210 — 派生型を構築してベース型として返す行。
pub fn s015_210_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:217 — ベース480型の生成行。
pub fn s015_217_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:366 — 効果ストレージ型の生成行。
pub fn s015_366_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:197 — スクリプト効果版の生成行。
pub fn s015_197_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:65 — 小ファクトリのオブジェクト生成行。
pub fn s015_65_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:116 — 夜目効果版の生成行。
pub fn s015_116_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:67 — カメレオン効果版の生成行。
pub fn s015_67_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:172 — アンデッド退散効果版の生成行。
pub fn s015_172_create<T>(a: usize, b: usize, c: usize, make: &mut Make3Ptr<T>) -> T {
    make(a, b, c)
}

// ---- S015:268 — 派生型 Q の生成行。
pub fn s015_268_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:221 — Q76a0 型の生成行。
pub fn s015_221_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:267 — Q アイテム型の生成行。
pub fn s015_267_create<T>(a: i32, b: i32, c: i32, make: &mut Make3<T>) -> T {
    make(a, b, c)
}

// ---- S015:311 — (i32, ポインタ, i32) 混在引数の派生型生成行。
pub fn s015_311_create<T>(a: i32, b: usize, c: i32, make: &mut dyn FnMut(i32, usize, i32) -> T) -> T {
    make(a, b, c)
}

// ---- S015:308 — 3つの順序付き i32 引数の生成行。
pub fn s015_308_create<T>(first: i32, second: i32, third: i32, make: &mut Make3<T>) -> T {
    make(first, second, third)
}

// ---- S015:274 — 生成したオブジェクトをそのまま返す行（追加呼び出しなし）。
pub fn s015_274_create<T>(first: i32, second: i32, third: i32, make: &mut Make3<T>) -> T {
    let p = make(first, second, third);
    p
}

// ---- S015:155 — float 値を内部更新へそのまま転送する行。
pub fn s015_155_forward(value: f32, inner_update: &mut dyn FnMut(f32)) {
    inner_update(value);
}

// ---- S015:291 — 内部関数へ引数を転送し、続けて仮想スロット50を呼ぶ行。
pub fn s015_291_forward(arg: i32, inner: &mut dyn FnMut(i32), slot50: &mut dyn FnMut()) {
    inner(arg);
    slot50();
}

// ---- S015:213 — this と3引数を内部関数へ転送する行。
pub fn s015_213_forward(this_id: usize, a: i32, b: i32, c: i32, inner: &mut dyn FnMut(usize, i32, i32, i32)) {
    inner(this_id, a, b, c);
}

// ---- S015:262 — グローバル更新を呼び、続けてサブオブジェクトを更新する行。
pub fn s015_262_update(a: i32, global_update: &mut dyn FnMut(), sub_update: &mut dyn FnMut(i32)) {
    global_update();
    sub_update(a);
}

// ---- S015:258 — 値で内部関数を呼び、続けて仮想スロット50を呼ぶ行。
pub fn s015_258_forward(value: u32, inner: &mut dyn FnMut(u32), slot50: &mut dyn FnMut()) {
    inner(value);
    slot50();
}

// ---- S015:234 — 転送行: 受けた7引数のうち this 相当と a5,a6,a7 だけを
// 対象の仮想関数へ渡す（a2,a3,a4 はトレース上 callee に渡らない）。
pub fn s015_234_forward(
    this_id: usize,
    target_vf: &mut dyn FnMut(usize, i32, i32, i32),
    a5: i32,
    a6: i32,
    a7: i32,
) {
    target_vf(this_id, a5, a6, a7);
}

// ---- S015:27 — コンストラクタ行: ベースへ定数 0x32 を渡し、
// 3つのメンバを 0 で初期化する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x27 {
    pub base_arg: i32,
    pub m20: i32,
    pub m18: i32,
    pub m1c: i32,
}
pub fn s015_27_ctor() -> S015x27 {
    S015x27 { base_arg: 0x32, m20: 0, m18: 0, m1c: 0 }
}

// ---- S015:295 — 持続時間とフラグを設定し、経過を 0 に戻す行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x295 {
    pub duration: f32,
    pub flag: bool,
    pub elapsed: f32,
}
pub fn s015_295_set(obj: &mut S015x295, f: bool, d: f32) {
    obj.duration = d;
    obj.flag = f;
    obj.elapsed = 0.0;
}

// ---- S015:113 — グローバル単体の遅延生成行: 無ければ作り、既存は保持。
pub fn s015_113_lazy<T>(slot: &mut Option<T>, make: &mut dyn FnMut() -> T) {
    if slot.is_none() {
        *slot = Some(make());
    }
}

// ---- S015:481 — 範囲ペアの遅延生成行: 無ければ作って保持し、常にそれを返す。
pub fn s015_481_lazy<'a, T>(slot: &'a mut Option<T>, make: &mut dyn FnMut() -> T) -> &'a T {
    if slot.is_none() {
        *slot = Some(make());
    }
    slot.as_ref().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_passes_args_in_order() {
        // トレース由来の期待値: 引数は (a, b, c) の順で構築へ渡る。
        use std::cell::RefCell;
        use std::rc::Rc;
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s1 = Rc::clone(&seen);
        let out = s015_331_create(7, 8, 9, &mut move |a, b, c| {
            s1.borrow_mut().push((a, b, c));
            a + b + c
        });
        assert_eq!(seen.borrow().as_slice(), [(7, 8, 9)]);
        assert_eq!(out, 24);
    }

    #[test]
    fn create_with_extra_const_one() {
        // S015:336 のトレースは4番目の引数に定数 1 を置く。
        let mut seen = Vec::new();
        s015_336_create(1usize, 2, 3, &mut |a, b, c, d| {
            seen.push((a, b, c, d));
            0
        });
        assert_eq!(seen, vec![(1, 2, 3, 1)]);
    }

    #[test]
    fn ctor27_base_arg_is_0x32_and_members_zero() {
        // トレース: ベースへ 0x32、メンバ3つは 0。
        let o = s015_27_ctor();
        assert_eq!(o.base_arg, 0x32);
        assert_eq!((o.m20, o.m18, o.m1c), (0, 0, 0));
    }

    #[test]
    fn set295_resets_elapsed() {
        // トレース: duration=d, flag=f, elapsed=0.0 の順。
        let mut o = S015x295 { duration: 9.0, flag: false, elapsed: 5.0 };
        s015_295_set(&mut o, true, 2.5);
        assert_eq!(o, S015x295 { duration: 2.5, flag: true, elapsed: 0.0 });
    }

    #[test]
    fn lazy113_creates_only_once() {
        let mut slot: Option<i32> = None;
        let mut calls = 0;
        s015_113_lazy(&mut slot, &mut || {
            calls += 1;
            42
        });
        s015_113_lazy(&mut slot, &mut || {
            calls += 1;
            43
        });
        assert_eq!(slot, Some(42));
        assert_eq!(calls, 1);
    }

    #[test]
    fn forward234_drops_middle_args() {
        // トレース: callee が受けるのは this 相当と a5,a6,a7 のみ。
        let mut seen = Vec::new();
        s015_234_forward(11, &mut |t, x, y, z| seen.push((t, x, y, z)), 5, 6, 7);
        assert_eq!(seen, vec![(11, 5, 6, 7)]);
    }
}
