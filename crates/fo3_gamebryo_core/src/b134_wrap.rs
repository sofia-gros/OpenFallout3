//! B134 バンドルのラッパー・生成・ディスパッチ系の下書き。
//! 呼び先は名前付きシーム（クロージャ引数）として分離し、呼び出し順序と
//! 条件評価順序を原典トレースに一致させる。

use std::sync::atomic::{AtomicI32, Ordering};

/// 00aa0a90: 自由関数→第 1 部材→第 2 部材の順に同じ引数で呼ぶ。
pub fn fanout3<T>(
    arg: &T,
    first: &mut dyn FnMut(&T),
    second: &mut dyn FnMut(&T),
    third: &mut dyn FnMut(&T),
) {
    first(arg);
    second(arg);
    third(arg);
}

/// 00aa2350: 基底呼び出しの後にスロット呼び出し。
pub fn base_then_slot(first: u32, second: u32, base: &mut dyn FnMut(u32, u32), slot: &mut dyn FnMut()) {
    base(first, second);
    slot();
}

/// 00aa2380: 基底呼び出しの後に finish。
pub fn base_then_finish(base: &mut dyn FnMut(), finish: &mut dyn FnMut()) {
    base();
    finish();
}

/// 00aa2820 / 00aa2840: プール系の呼び出しが true を返し、かつコールバックがあるときだけ呼ぶ。
pub fn pool_callback(pool_ok: bool, callback: Option<&mut dyn FnMut()>) {
    if pool_ok {
        if let Some(cb) = callback {
            cb();
        }
    }
}

/// 00aa9de0: 保持するコールバックをその文脈で起動する。
pub fn invoke_callback(context: u64, invoke: &mut dyn FnMut(u64)) {
    invoke(context);
}

/// 00aaa6c0: 対象へ値をディスパッチする。
pub fn dispatch_value<T>(value: &T, dispatch: &mut dyn FnMut(&T)) {
    dispatch(value);
}

/// 00aaa6d0 / 00aaa6f0: リンク先の対象へディスパッチし、戻り値をそのまま返す。
pub fn dispatch_via_link<T>(argument: &T, dispatch: &dyn Fn(&T) -> u32) -> u32 {
    dispatch(argument)
}

/// 00aad400: 引数なしディスパッチ。
pub fn dispatch_noarg(dispatch: &mut dyn FnMut()) {
    dispatch();
}

/// 00aad3f0: 対象ディスパッチの bool 戻り値をそのまま返す。
pub fn dispatch_bool<T>(object: &T, dispatch: &dyn Fn(&T) -> bool) -> bool {
    dispatch(object)
}

/// 00ab6db0: 引数の対象をディスパッチして 0 を返す（stdcall ワーカー形）。
pub fn dispatch_worker<T>(dispatch: &mut dyn FnMut(&T), argument: &T) -> i32 {
    dispatch(argument);
    0
}

/// 00aa2410: キーが 0 でないときだけリストから除去する。
pub fn remove_if_key(key: u32, remove: &mut dyn FnMut(u32)) {
    if key != 0 {
        remove(key);
    }
}

/// 00aa23b0 / 00ab40b0: 要素が null でなければノードを確保して末尾へ追加する。
pub fn add_node_tail<T: Copy>(
    elem: Option<T>,
    alloc: &mut dyn FnMut() -> usize,
    add_tail: &mut dyn FnMut(usize, T),
) {
    let elem = match elem {
        None => return,
        Some(e) => e,
    };
    let node = alloc();
    add_tail(node, elem);
}

/// 00ab0c70 / 00ab0cc0: 基底→第 1 部材→第 2 部材へ同じ値を流す（ロード／セーブ共通形）。
pub fn stream_fanout(
    value: i32,
    base: &mut dyn FnMut(i32),
    part_a: &mut dyn FnMut(i32),
    part_b: &mut dyn FnMut(i32),
) {
    base(value);
    part_a(value);
    part_b(value);
}

/// 00aae770: 参照スロットの解放。減算結果が 0 なら破棄し、スロットを空にする。
pub fn release_ref_slot(
    slot: &mut Option<i32>,
    decrement: &mut dyn FnMut(i32) -> i32,
    destroy: &mut dyn FnMut(i32),
) {
    if let Some(value) = *slot {
        if decrement(value) == 0 {
            destroy(value);
        }
        *slot = None;
    }
}

/// 00aad2d0: 保持ポインタがあれば Release を呼ぶ。
pub fn comptr_release(present: bool, release: &mut dyn FnMut()) {
    if present {
        release();
    }
}

/// 00aa9f80: 共有カウンタで添字を取り合いながら要素コールバックを回す。
pub fn parallel_for(counter: &AtomicI32, count: i32, arg: u64, body: &mut dyn FnMut(u64, i32)) {
    let mut index = 0;
    while index < count {
        index = counter.fetch_add(1, Ordering::SeqCst) + 1 - 1;
        if index < count {
            body(arg, index);
        }
    }
}

/// 文字列の所有バッファ（00ab9b90 / 00aa5120 の共通形）。
#[derive(Default)]
pub struct OwnedText {
    pub text: Option<String>,
}

impl OwnedText {
    /// 00ab9b90: 旧バッファを解放してから、src があれば長さ+1 を確保してコピーする。
    pub fn assign(&mut self, src: Option<&str>) {
        self.text = None;
        if let Some(src) = src {
            self.text = Some(src.to_string());
        }
    }
    /// 00aa5120: src があるときだけ長さ+1 でコピーする（無ければ何もしない）。
    pub fn copy_from(&mut self, src: Option<&str>) {
        if let Some(src) = src {
            self.text = Some(src.to_string());
        }
    }
}

/// 00aaa910 の粒子: 位置と基準時刻。
#[derive(Clone, Copy, Default)]
pub struct DriftParticle {
    pub pos: f32,
    pub u14: f32,
}

/// 00aaa910: 末尾から先頭へ走査し、各粒子の位置へ係数を加える。空なら即 return。
pub fn drift_step(particles: &mut [DriftParticle], d: f32, f18: f32, gain: f32) {
    let c = particles.len();
    if c == 0 {
        return;
    }
    let mut k = c;
    while k != 0 {
        k -= 1;
        let q = &mut particles[k];
        q.pos += gain * ((d - q.u14) * f18);
    }
}

/// 固定長 260 のパスバッファ操作（00aa5d90 系）。
#[derive(Default)]
pub struct PathBuffer {
    pub text: String,
}

impl PathBuffer {
    /// 00aa5d90: 接頭辞シームをコピーしてから text を連結する。
    pub fn set_prefix_then_append(&mut self, prefix: &str, text: &str) {
        self.text = prefix.to_string();
        self.text.push_str(text);
    }
    /// 00aa5df0: 接頭辞シームをコピーしてから arg を連結する。
    pub fn set_prefix_then_append_arg(&mut self, prefix: &str, arg: &str) {
        self.text = prefix.to_string();
        self.text.push_str(arg);
    }
    /// 00aa5e20: 接頭辞シームをコピーしてから suffix を連結し、連結結果コードを返す。
    pub fn set_prefix_then_append_code(&mut self, prefix: &str, suffix: &str) -> i32 {
        self.text = prefix.to_string();
        self.text.push_str(suffix);
        0
    }
    /// 00aa5dc0: 同じバッファへ 2 回続けて書く（2 回目が上書きする）。
    pub fn write_twice(&mut self, first: &str, second: &str) {
        self.text = first.to_string();
        self.text = second.to_string();
    }
}

/// 成長可能な文字列配列（00ab9e10 の追加形）。
#[derive(Default)]
pub struct GrowStrings {
    pub items: Vec<String>,
    pub capacity: usize,
    pub grow_by: usize,
}

impl GrowStrings {
    /// 空き位置が容量以上なら grow してから格納し、添字を返す。
    pub fn add(&mut self, value: String, grow: &mut dyn FnMut(&mut Self, usize)) -> usize {
        let index = self.items.len();
        if index >= self.capacity {
            grow(self, index + self.grow_by);
        }
        if self.items.len() == index {
            self.items.push(value);
        } else {
            self.items[index] = value;
        }
        index
    }
}

/// 00aa2480: フラグへ 0x800 を立て、補助フィールドを 0 にする。
#[derive(Default)]
pub struct FlagInit {
    pub flags: u32,
    pub cc: i32,
}

pub fn init_flag_cc(s: &mut FlagInit) {
    s.flags |= 0x800;
    s.cc = 0;
}

/// 00aa2560: 2 フィールドを 0 にする。
#[derive(Default)]
pub struct ZeroPair {
    pub f10: i32,
    pub f14: i32,
}

pub fn init_zero_pair(s: &mut ZeroPair) {
    s.f10 = 0;
    s.f14 = 0;
}

/// 00aa2f50: 2 つの整数と参照を保持する生成。
pub struct RefPair {
    pub a: u32,
    pub b: u32,
    pub ptr08: i32,
    pub unk0c: i32,
}

pub fn make_ref_pair(a: u32, b: u32, src: i32) -> RefPair {
    // 基底側の初期化（ptr08=0, unk0c=0）の後に本体の代入が続く。
    let mut r = RefPair { a: 0, b: 0, ptr08: 0, unk0c: 0 };
    r.a = a;
    r.b = b;
    r.ptr08 = src;
    r
}

/// 00ab8480: 種別 2 で初期化されるオブジェクト。
#[derive(Default)]
pub struct TypeTwo {
    pub kind: i32,
}

pub fn make_type_two() -> TypeTwo {
    TypeTwo { kind: 2 }
}

/// 00aa6bb0: 空のコンストラクタ（フィールド書き込みなし）。
#[derive(Default)]
pub struct EmptyObject;

/// `RET new X` だけのファクトリ行の共通形: 既定生成して返す。
pub fn fresh<T: Default>() -> T {
    T::default()
}

/// HELD 行の下書き: 00ab0320（自明な初期化子）。f0c=0, f0e=0xff。
#[derive(Default)]
pub struct HeldInit320 {
    pub f0c: u16,
    pub f0e: u16,
}

pub fn held_init_320() -> HeldInit320 {
    HeldInit320 { f0c: 0, f0e: 0xff }
}

/// HELD 行の下書き: 00ab3dc0（自明な getter）。
pub struct HeldGetter {
    pub m: i32,
}

impl HeldGetter {
    pub fn get_m(&self) -> i32 {
        self.m
    }
}

/// HELD 行の下書き: 00ab6b20（自明な getter, float）。
pub struct HeldGetterF {
    pub m: f32,
}

impl HeldGetterF {
    pub fn get_m(&self) -> f32 {
        self.m
    }
}

/// HELD 行の下書き: 00aaa330（スカラー削除デストラクタ形）。
/// 基底側の後始末シームを呼び、mode の bit0 が立っていれば削除シームを呼ぶ。
pub fn scalar_deleting_dispose(mode: u8, base: &mut dyn FnMut(), delete: &mut dyn FnMut()) -> bool {
    base();
    if mode & 1 != 0 {
        delete();
    }
    true
}

/// HELD 行の下書き: 00ab7a00（スカラー削除デストラクタ形、サイズ 0xe0）。
pub fn scalar_deleting_dispose_e0(flags: u32, base: &mut dyn FnMut(), delete: &mut dyn FnMut(usize)) -> bool {
    base();
    if flags & 1 != 0 {
        delete(0xe0);
    }
    true
}

/// 00aad2e0: 全域ガード（シーム構造体）が立っていれば false、無ければ立てて初期化を呼ぶ。
pub struct GateState {
    pub flag: bool,
}

pub fn gate_init(state: &mut GateState, init: &mut dyn FnMut()) -> bool {
    if state.flag {
        return false;
    }
    state.flag = true;
    init();
    true
}

/// 00aad310: ガードが立っていないければ何もしない。立っていれば落として仮想呼び出しシームを呼ぶ。
pub fn gate_teardown(state: &mut GateState, call: &mut dyn FnMut()) {
    if !state.flag {
        return;
    }
    state.flag = false;
    call();
}

/// 末尾追加リスト（00ab42a0）。原典の癖として、末尾が無い場合だけ確保カウンタが増える。
#[derive(Default)]
pub struct TailList {
    pub values: Vec<i32>,
    pub alloc_count: usize,
    pub has_tail: bool,
}

impl TailList {
    pub fn append(&mut self, value: Option<i32>) {
        let value = match value {
            None => return,
            Some(v) => v,
        };
        if !self.has_tail {
            self.alloc_count += 1;
        }
        self.values.push(value);
        self.has_tail = true;
    }
}
