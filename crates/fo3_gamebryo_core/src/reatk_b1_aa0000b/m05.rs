//! 79-87行帯: データ取得・接合・読み込み待ち・基底行列・累積など。
use super::{ev, Log};

/// 0x00aabd00: 対象が無ければ無し。型の系譜（seam で与えるタグ列）に
/// 対象タグがあればデータを返す。
pub fn get_data(obj: Option<(Vec<u32>, u32)>, tag: u32) -> Option<u32> {
    let (chain, data) = obj?;
    if chain.contains(&tag) {
        Some(data)
    } else {
        None
    }
}

/// 0x00ab41f0: 対象があれば保持し、集合への登録 seam を呼ぶ（結果は捨てる）。
pub fn retain_in_set(obj: Option<u32>, log: &mut Log) {
    if obj.is_some() {
        ev(log, "retain");
        ev(log, "intern");
    }
}

/// 接合試行の状態（0x00aa3c20）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpliceB {
    pub left_next: u32,
    pub prev_next_cell: u32,
    pub outs: [Option<u32>; 3],
}
impl SpliceB {
    /// 0x00aa3c20: 0x00aa3d10 と同型だが、成功時に補助スロット呼び出しが
    /// 退役処理のあとへ1つ増える。
    pub fn attempt(
        &mut self,
        left: u32,
        right: u32,
        search: &mut dyn FnMut() -> bool,
        cas: &mut dyn FnMut(u32, u32, u32) -> u32,
        log: &mut Log,
    ) -> bool {
        let ok;
        loop {
            if !search() {
                ok = false;
            } else {
                let old_next = right & !1u32;
                let new_next = right | 1u32;
                let prev = cas(0, new_next, old_next);
                if prev != old_next {
                    continue;
                }
                let cmp = left & !1u32;
                if cas(1, old_next, cmp) == cmp {
                    ev(log, "retire");
                } else {
                    search();
                    ev(log, "research");
                }
                ev(log, "slot3c");
                ok = true;
            }
            break;
        }
        self.outs = [None, None, None];
        ok
    }
}

/// 読み込み側（0x00aa4b30）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Loader {
    pub state: i32,
    pub waiting: u32,
}
fn pending_of(
    extra: &mut dyn FnMut() -> Option<u32>,
    sum: &mut dyn FnMut(i32) -> u32,
    queued: &mut dyn FnMut() -> u32,
    state: i32,
) -> u32 {
    extra().unwrap_or(0) + sum(state) + queued()
}

impl Loader {
    /// 0x00aa4b30: 状態が7なら即帰り。大域フラグを消し、全て空なら状態6で
    /// 完了。それ以外は開始 seam のあと、進捗を出しながら待ちループを回し、
    /// 状態6・進捗100・大域フラグ立てで終える。
    pub fn load_wait(
        &mut self,
        new_state: i32,
        global_flag: &mut bool,
        log: &mut Log,
        queued: &mut dyn FnMut() -> u32,
        pending_extra: Option<&mut dyn FnMut() -> u32>,
        sum: &mut dyn FnMut(i32) -> u32,
        poll: &mut dyn FnMut() -> bool,
        progress: &mut Vec<f32>,
    ) {
        if self.state == 7 {
            return;
        }
        *global_flag = false;
        ev(log, "flag_false");
        let mut extra_fn: Box<dyn FnMut() -> Option<u32>> = match pending_extra {
            Some(f) => Box::new(move || Some(f())),
            None => Box::new(|| None),
        };
        let extra_zero = match extra_fn() {
            None => true,
            Some(v) => v == 0,
        };
        if self.waiting == 0 && queued() == 0 && extra_zero {
            self.state = 6;
            *global_flag = true;
            ev(log, "flag_true");
            return;
        }
        self.state = new_state;
        ev(log, "start");
        let total = pending_of(&mut extra_fn, sum, queued, new_state);
        let mut left = total;
        let mut done = false;
        while left != 0 || !done {
            progress.push((total - left) as f32 / total as f32 * 100.0);
            if self.waiting > queued() {
                ev(log, "sleep50");
            }
            done = poll();
            left = pending_of(&mut extra_fn, sum, queued, new_state);
        }
        self.state = 6;
        progress.push(100.0);
        *global_flag = true;
        ev(log, "flag_true");
    }
}

/// 地図の消去対象（0x00aa44f0）。buckets は (鍵1, 鍵2, データ) の鎖。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapClear {
    pub manager_threads: Option<u32>,
    pub buckets: Vec<Vec<(i32, i32, u32)>>,
    pub updates: u32,
}
impl MapClear {
    /// 0x00aa44f0: 記憶文脈（seam）の中で、管理者が無ければ即帰り。
    /// 管理者を削除し更新件数を0にし、全バケットの鎖を順に解放する。
    /// keep_pool でなければ管理者を再生成する。
    pub fn clear(&mut self, keep_pool: bool, log: &mut Log) {
        ev(log, "ctx_enter");
        if self.manager_threads.is_none() {
            ev(log, "ctx_exit");
            return;
        }
        let threads = self.manager_threads.take().unwrap();
        ev(log, "delete_manager");
        self.updates = 0;
        let buckets = std::mem::take(&mut self.buckets);
        for bucket in buckets {
            ev(log, "clear_bucket");
            for _node in bucket {
                ev(log, "release_data");
                ev(log, "release_key");
                ev(log, "delete_node");
            }
        }
        if !keep_pool {
            self.manager_threads = Some(threads);
            ev(log, "create_manager");
        }
        ev(log, "ctx_exit");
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
/// 0x00aab4a0: 入力方向から基底行列を作る（行形式で返す）。
/// 外積は自分×相手の向きで、右→上→右の順に作り直す。
pub fn basis_matrix_rows(input: [f32; 3]) -> [[f32; 3]; 3] {
    let at = normalize3(input);
    let abs = [at[0].abs(), at[1].abs(), at[2].abs()];
    let mut right = if abs[0] <= abs[1] && abs[0] <= abs[2] {
        [0.0, -at[2], at[1]]
    } else if abs[1] <= abs[0] && abs[1] <= abs[2] {
        [-at[2], 0.0, at[0]]
    } else {
        [-at[1], at[0], 0.0]
    };
    right = normalize3(right);
    let mut up = cross3(right, at);
    up = normalize3(up);
    right = cross3(up, at);
    right = normalize3(right);
    [right, up, at]
}

/// 鍵の状態（0x00ab5a70）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyState {
    pub key: Option<u32>,
}
impl KeyState {
    /// 0x00ab5a70: 鍵があれば閉じて（結果は seam の成否）空にする。無ければ真。
    pub fn close(&mut self, close_seam: &mut dyn FnMut(u32) -> i32) -> bool {
        let mut result = true;
        if let Some(k) = self.key.take() {
            result = close_seam(k) == 0;
        }
        result
    }
}

/// 累積対象（0x00ab7870 / 0x00ab78d0 で同型・適用先違い）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Accum {
    pub count: u16,
    pub accum: f32,
}
impl Accum {
    fn accumulate_impl(
        &mut self,
        value: &mut f32,
        b: i32,
        check: &mut dyn FnMut() -> bool,
        apply: &mut dyn FnMut(f32, i32),
        log: &mut Log,
    ) {
        ev(log, "prep");
        if self.count > 0 || check() {
            self.accum += *value;
            let saved = *value;
            *value = self.accum;
            apply(*value, b);
            *value = saved;
        }
    }
    /// 0x00ab7870: 準備 seam のあと、件数>0 か検査 seam が真の時だけ
    /// 累積値を適用先Aへ渡し、元の値へ戻す。
    pub fn accumulate_a(
        &mut self,
        value: &mut f32,
        b: i32,
        check: &mut dyn FnMut() -> bool,
        apply: &mut dyn FnMut(f32, i32),
        log: &mut Log,
    ) {
        self.accumulate_impl(value, b, check, apply, log);
    }
    /// 0x00ab78d0: 0x00ab7870 と同型で適用先Bへ渡す。
    pub fn accumulate_b(
        &mut self,
        value: &mut f32,
        b: i32,
        check: &mut dyn FnMut() -> bool,
        apply: &mut dyn FnMut(f32, i32),
        log: &mut Log,
    ) {
        self.accumulate_impl(value, b, check, apply, log);
    }
}

/// 視錐台の所有者（0x00aa7c50）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrustumOwner {
    pub triple: [i32; 3],
    pub f24: i32,
    pub f28: i32,
    pub f00: u8,
    pub f2c: i32,
    pub fa0: u8,
}
/// 視錐台の相手（0x00aa7c50）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrustumOther {
    pub triple: [i32; 3],
}
impl FrustumOwner {
    /// 0x00aa7c50: 相手があれば視錐台設定 seam と三つ組コピーを行い、
    /// その後（相手の有無によらず）5フィールドを順に0にする。
    pub fn copy_from(&mut self, other: Option<&FrustumOther>, log: &mut Log) {
        if let Some(o) = other {
            ev(log, "set_frustum");
            self.triple = o.triple;
        }
        self.f24 = 0;
        self.f28 = 0;
        self.f00 = 0;
        self.f2c = 0;
        self.fa0 = 0;
    }
}

/// 0x00ab70d0: 要素を順に見て、フラグ値が正のものがあれば真。
pub fn any_flagged(items: &[Option<i16>]) -> bool {
    for it in items {
        if let Some(f) = it {
            if *f > 0 {
                return true;
            }
        }
    }
    false
}

/// 間引き対象の要素（0x00ab76f0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PruneNode {
    pub id: u32,
    pub refs: i32,
    pub flags: u32,
}
/// 間引き側（0x00ab76f0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pruner {
    pub nodes: Vec<PruneNode>,
    pub cursor: Option<usize>,
    pub accepted: u16,
    pub limit: u16,
}
impl Pruner {
    /// 0x00ab76f0: 受理数を0にし、カーソルから循環走査する。参照1か
    /// フラグ付きは除去し、それ以外は受理して進む（上限到達時の要素を
    /// 選択として覚える）。残り件数が尽きるまで回し、受理数を上限で丸め、
    /// 0ならカーソルを消す。
    pub fn prune(&mut self, log: &mut Log) {
        self.accepted = 0;
        if self.cursor.is_none() && !self.nodes.is_empty() {
            self.cursor = Some(0);
        }
        let mut remaining = self.nodes.len() as i32;
        let mut selected: Option<usize> = None;
        if let Some(mut cur) = self.cursor {
            loop {
                if remaining <= 0 {
                    break;
                }
                remaining -= 1;
                let node = self.nodes[cur];
                if node.refs == 1 || node.flags & 1 != 0 {
                    ev(log, "erase");
                    self.nodes.remove(cur);
                    if cur >= self.nodes.len() {
                        self.cursor = None;
                    } else {
                        self.cursor = Some(cur);
                    }
                } else {
                    if self.accepted == self.limit {
                        selected = Some(cur);
                    }
                    self.accepted += 1;
                    cur += 1;
                    if cur >= self.nodes.len() {
                        self.cursor = None;
                    } else {
                        self.cursor = Some(cur);
                    }
                }
                if self.cursor.is_none() {
                    if self.nodes.is_empty() {
                        break;
                    }
                    self.cursor = Some(0);
                    cur = 0;
                } else {
                    cur = self.cursor.unwrap();
                }
            }
            if let Some(s) = selected {
                self.cursor = Some(s);
            }
        }
        let count = std::cmp::min(self.accepted, self.limit);
        self.accepted = count;
        if count == 0 {
            self.cursor = None;
        }
    }
}
