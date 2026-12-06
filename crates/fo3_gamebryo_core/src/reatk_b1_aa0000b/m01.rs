//! 50-56行帯: 複製・読み込み・ナビ複写・親追加・プール解放など。
use crate::{ev, Log};

/// 整数6つと小数1つを持つ複製対象（0x00ab6c60）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CloneFields {
    pub ints: [i32; 6],
    pub f: f32,
}
impl CloneFields {
    /// 0x00ab6c60: 生成し、基底コピーを呼んでから各フィールドを順に写す。
    pub fn clone_object(&self, log: &mut Log) -> CloneFields {
        ev(log, "base_copy");
        CloneFields { ints: self.ints, f: self.f }
    }
}

/// 対で読み込む対象（0x00ab6d60）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LoadPair {
    pub target_extra: i32,
    pub unk24: i32,
}
impl LoadPair {
    /// 0x00ab6d60: 基底処理→2つの子へ同じ引数→読み取り結果を相手側へ加算。
    pub fn run(&mut self, argument: i32, log: &mut Log, read: &mut dyn FnMut(&mut i32) -> i32) {
        let _ = argument;
        ev(log, "base");
        ev(log, "first");
        ev(log, "second");
        let got = read(&mut self.unk24);
        self.target_extra += got;
    }
}

/// ナビデータ（0x00aa9020）。entries/entry_flag はコード値で引く配列。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavData {
    pub codes: Vec<i32>,
    pub entries: Vec<i32>,
    pub entry_flag: Vec<i32>,
    pub count_field: i32,
    pub next_free: i32,
}
/// 0x00aa9020: 元の件数だけ複写。種別7/8は次の要素も消費し、相手コードを
/// 自側の空き番号へ差し替え、検査合格かつ空きマスクが全て立てばフラグを0にする。
pub fn copy_nav(
    src: &NavData,
    ctx_check: &mut dyn FnMut(i32) -> bool,
    empty_mask: u32,
    log: &mut Log,
) -> NavData {
    let n = src.count_field;
    let mut dst = NavData {
        codes: vec![0; src.codes.len()],
        entries: vec![0; src.entries.len()],
        entry_flag: src.entry_flag.clone(),
        count_field: 0,
        next_free: 0,
    };
    ev(log, "set_size");
    ev(log, "init_from");
    let mut i: i32 = 0;
    while i < n {
        let ty = src.codes[i as usize];
        if (ty.wrapping_sub(7)) as u32 <= 1 {
            let src_code = src.codes[(i + 1) as usize];
            let ok = ctx_check(src.entries[src_code as usize]);
            dst.codes[i as usize] = src.codes[i as usize];
            dst.count_field += 1;
            dst.codes[(i + 1) as usize] = dst.next_free;
            dst.count_field += 1;
            dst.entries[src_code as usize] = src.entries[src_code as usize];
            dst.next_free += 1;
            if ok && empty_mask == 0xf {
                dst.entry_flag[src_code as usize] = 0;
            }
            i += 1;
        } else {
            dst.codes[i as usize] = ty;
            dst.count_field += 1;
        }
        i += 1;
    }
    dst.count_field = n;
    ev(log, "finalize");
    dst
}

/// 親リストを持つ対象（0x00aa5870）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parents {
    pub list: Option<Vec<u32>>,
}
impl Parents {
    /// 0x00aa5870: リストが無ければ作ってから所有者を挿入する。
    pub fn add_parent(&mut self, owner: u32, log: &mut Log) {
        if self.list.is_none() {
            ev(log, "create_list");
            self.list = Some(Vec::new());
        }
        ev(log, "insert");
        self.list.as_mut().unwrap().push(owner);
    }
}

/// 制御開始対象（0x00aa6cd0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ControllerStart {
    pub enabled: bool,
    pub controller: Option<u32>,
    pub next_id: u32,
}
impl ControllerStart {
    /// 0x00aa6cd0: 有効時のみ生成・接続し、問い合わせ結果を返し、解放は常に行う。
    pub fn run(&mut self, log: &mut Log, query: &mut dyn FnMut() -> bool) -> bool {
        if self.enabled {
            self.controller = Some(self.next_id);
            ev(log, "create_controller");
            ev(log, "attach");
        }
        let r = query();
        if self.controller.is_some() {
            ev(log, "release_controller");
            self.controller = None;
        }
        r
    }
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if n > 1e-6 {
        let r = 1.0 / n;
        [v[0] * r, v[1] * r, v[2] * r]
    } else {
        [0.0, 0.0, 0.0]
    }
}
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
/// 0x00aab6b0: 入力方向から基底行列を作る（列形式で返す）。
pub fn basis_matrix_columns(input: [f32; 3]) -> [[f32; 3]; 3] {
    let v = normalize3(input);
    let abs = [v[0].abs(), v[1].abs(), v[2].abs()];
    let mut c = abs;
    if abs[0] <= abs[1] && abs[0] <= abs[2] {
        c = [0.0, -v[2], v[1]];
    } else if abs[1] <= abs[0] && abs[1] <= abs[2] {
        c = [-v[2], 0.0, v[0]];
    } else {
        c = [-v[1], v[0], 0.0];
    }
    let mut p = normalize3(c);
    let mut cross = cross3(p, v);
    c = normalize3(cross);
    cross = cross3(c, v);
    p = normalize3(cross);
    [p, c, v]
}

/// 色つき等価対象（0x00ab6b30）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorEq {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub f: f32,
}
impl ColorEq {
    /// 0x00ab6b30: 基底が真の時だけ、2つの三つ組と小数を順に比べる。
    pub fn matches(&self, other: &ColorEq, base: &mut dyn FnMut() -> bool) -> bool {
        let mut r = base();
        if r {
            r = self.a == other.a;
            r &= self.b == other.b;
            r &= self.f == other.f;
        }
        r
    }
}

/// 0x00aa41f0: 変化がある間、走査（seam）を繰り返す。戻り値は接触回数。
pub fn sweep_passes(next_pass: &mut dyn FnMut() -> Vec<bool>, log: &mut Log) -> u32 {
    let mut touches = 0;
    let mut changed = true;
    while changed {
        changed = false;
        for ok in next_pass() {
            if ok {
                ev(log, "touch");
                touches += 1;
                changed = true;
            }
        }
    }
    touches
}

/// 0x00ab9d10: 基底処理のあと件数を取得し、半分に割った回数だけ組を呼び、
/// 両方が存在する時だけ組の処理を行う。
pub fn pair_up(log: &mut Log, count: u32, fetch: &mut dyn FnMut() -> (Option<u32>, Option<u32>)) {
    ev(log, "base");
    if count == 0 {
        return;
    }
    ev(log, "resize");
    let half = count >> 1;
    if half == 0 {
        return;
    }
    for _ in 0..half {
        let (a, b) = fetch();
        if a.is_some() && b.is_some() {
            ev(log, "pair");
        }
    }
}

/// プールの解放対象（0x00aa2650）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PoolDrain {
    pub refs: i32,
    pub count: i32,
    pub elems: Vec<[i32; 2]>,
}
impl PoolDrain {
    /// 0x00aa2650: 参照を減らして0になった時だけ、件数が揃うまで待ち、
    /// 各要素の a（0の時だけ）と b（常時）を解放して件数を減らす。
    pub fn drain(&mut self, log: &mut Log, sleep: &mut dyn FnMut(&mut i32)) -> bool {
        if self.refs == 0 {
            return false;
        }
        self.refs -= 1;
        if self.refs != 0 {
            return false;
        }
        let n = self.elems.len() as i32;
        if self.count != n {
            loop {
                sleep(&mut self.count);
                ev(log, "sleep");
                if self.count == n {
                    break;
                }
            }
        }
        for e in self.elems.iter_mut() {
            if e[0] == 0 {
                ev(log, "release_a");
                e[0] += 1;
            }
            ev(log, "release_b");
            e[1] += 1;
            self.count -= 1;
        }
        true
    }
}

/// 停止対象の内側（0x00aa9f10）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StopInner {
    pub stopped: bool,
    pub a_count: i32,
    pub b_count: i32,
}
/// 停止対象の外側（0x00aa9f10）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StopOwner {
    pub inner: Option<StopInner>,
    pub outer_freed: bool,
}
impl StopOwner {
    /// 0x00aa9f10: 停止→b側の待ち→内側の削除→外側の解放の順。
    pub fn shutdown(&mut self, log: &mut Log) -> Option<StopInner> {
        let mut inner = self.inner.take();
        if let Some(i) = inner.as_mut() {
            i.stopped = true;
            ev(log, "stop");
            ev(log, "signal_a");
            i.a_count += 1;
            ev(log, "wait_b");
            i.b_count -= 1;
        }
        ev(log, "delete_inner");
        ev(log, "free_outer");
        self.outer_freed = true;
        inner
    }
}

/// 0x00aae090: 2本の三段鎖について、末端の種別が1なら真とし、ORを返す。
/// 鎖の欠けはその段で0になる。
pub fn kind_or(
    chain_a: Option<Option<Option<i32>>>,
    chain_b: Option<Option<Option<i32>>>,
) -> i32 {
    let mut result: i32 = 0;
    if let Some(head) = chain_a {
        let value = match head {
            Some(Some(kind)) => kind,
            _ => 0,
        };
        result = (value == 1) as i32;
    }
    if let Some(head) = chain_b {
        let value = match head {
            Some(Some(kind)) => kind,
            _ => 0,
        };
        result |= (value == 1) as i32;
    }
    result
}
