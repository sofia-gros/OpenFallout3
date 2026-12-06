//! 88-98行帯: 状態遷移・反復探索・収集・大きさ変更・放出・優先実行など。
use super::{ev, Log};

/// 状態遷移対象（0x00aa5a60）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransTask {
    pub current: Option<u32>,
    pub pending: Option<Vec<u32>>,
    pub children: Option<Vec<Option<u32>>>,
    pub state: i32,
}
impl TransTask {
    /// 0x00aa5a60: 参照を増やし、対象の後始末をする（現在と一致すれば消す、
    /// 待ち行列にあれば除いて空なら破棄、対象が無ければ両方破棄）。
    /// 両方空なら子を順に投入し、そうでなければ状態1なら自分を投入、
    /// それ以外は状態を交換する。最後に参照を戻す。
    pub fn transition(&mut self, new_state: i32, p: Option<u32>, log: &mut Log) {
        ev(log, "incref");
        if let Some(pv) = p {
            if self.current == Some(pv) {
                self.current = None;
                ev(log, "clear_current");
            } else if let Some(pend) = &mut self.pending {
                if let Some(pos) = pend.iter().position(|&x| x == pv) {
                    pend.remove(pos);
                    ev(log, "remove_pending");
                }
                if pend.is_empty() {
                    self.pending = None;
                    ev(log, "delete_pending");
                }
            }
        } else {
            self.current = None;
            if self.pending.take().is_some() {
                ev(log, "delete_pending");
            }
        }
        if self.current.is_none() && self.pending.is_none() {
            if let Some(children) = &self.children {
                for c in children {
                    if c.is_some() {
                        ev(log, "queue_child");
                    }
                }
            }
        } else if new_state == 1 {
            ev(log, "queue_self");
        } else {
            self.state = new_state;
            ev(log, "cas_state");
        }
        ev(log, "decref");
    }
}

/// 反復探索の要素（0x00aa3850）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FindNode {
    pub flags: u32,
    pub key: (u32, u32),
    pub value: u32,
}
/// 0x00aa3850: 探索 seam の結果で右/左を選び、要素が無ければ失敗、
/// フラグ付きなら再試行、そうでなければキー通知 seam のあと値を返す。
/// 3つの出力は最後に全て消す（戻り値の第3要素は消去済みの印）。
pub fn iterate_find(
    left: Option<FindNode>,
    right: Option<FindNode>,
    key: (u32, u32),
    search: &mut dyn FnMut() -> bool,
    log: &mut Log,
) -> (bool, Option<u32>, [bool; 3]) {
    let mut result: Option<u32> = None;
    let found;
    loop {
        if search() {
            match &right {
                None => {
                    found = false;
                    break;
                }
                Some(r) => {
                    if r.flags & 1 != 0 {
                        continue;
                    }
                    ev(log, "slot_key");
                    let _ = key;
                    result = Some(r.value);
                    found = true;
                    break;
                }
            }
        } else {
            match &left {
                None => {
                    found = false;
                    break;
                }
                Some(l) => {
                    if l.flags & 1 != 0 {
                        continue;
                    }
                    ev(log, "slot_key");
                    result = Some(l.value);
                    found = true;
                    break;
                }
            }
        }
    }
    (found, result, [true, true, true])
}

/// 収集木（0x00ab7180）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeNode {
    pub id: u32,
    pub is_leaf_flag: bool,
    pub children: Option<Vec<Option<TreeNode>>>,
}
/// 収集先の配列（0x00ab7180）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollectArr {
    pub items: Vec<u32>,
    pub capacity: u32,
    pub grow: u32,
}
/// 0x00ab7180: 要素があれば、判定 seam 値が真なら配列へ追加し（満杯なら
/// 拡張）、偽なら子の要素を順に再帰する。
pub fn collect_tree(node: Option<&TreeNode>, arr: &mut CollectArr, log: &mut Log) {
    if let Some(n) = node {
        if n.is_leaf_flag {
            let c = arr.items.len() as u32;
            if c >= arr.capacity {
                ev(log, "grow");
                arr.capacity = c + arr.grow;
            }
            arr.items.push(n.id);
            ev(log, "set_item");
        } else if let Some(children) = &n.children {
            for child in children {
                collect_tree(child.as_ref(), arr, log);
            }
        }
    }
}

/// 大きさ変更配列（0x00aa8350）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResizeArr {
    pub size: u32,
    pub capacity: u32,
    pub has_buffer: bool,
}
impl ResizeArr {
    /// 0x00aa8350: 0なら解放分岐。容量超なら確保か移動して末尾を構築。
    /// 縮小なら末尾を破棄し、条件（解放可かつ容量の1/4以下）で縮小移動。
    /// それ以外は差分を構築する。
    pub fn resize(&mut self, new_size: u32, free: bool, log: &mut Log) {
        if new_size == 0 {
            if self.has_buffer {
                if free {
                    ev(log, "free_buffer");
                    self.has_buffer = false;
                    self.capacity = 0;
                }
                self.size = 0;
            }
            return;
        }
        if new_size > self.capacity {
            if self.capacity == 0 {
                ev(log, "allocate");
                self.has_buffer = true;
                self.capacity = new_size;
            } else {
                ev(log, "move_grow");
                self.capacity = new_size;
            }
            ev(log, "construct_new");
            self.size = new_size;
        } else if new_size < self.size {
            ev(log, "destruct_tail");
            self.size = new_size;
            if free && new_size <= self.capacity >> 2 {
                ev(log, "move_shrink");
                self.capacity = new_size;
            }
        } else {
            ev(log, "construct_new");
            self.size = new_size;
        }
    }
}

/// 放出対象（0x00ab7f60）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EmissionObj {
    pub parent_pos: Option<[f32; 3]>,
    pub pos: [f32; 3],
    pub target_scale: Option<f32>,
}
/// 0x00ab7f60: 対象が無ければ大域既定位置（seam）。親があり種別1でなければ
/// 差分を乱数 seam の割合で補間し、対象の拡縮が1でも0でもなければ
/// 拡縮 seam を適用する。それ以外は対象位置そのままで、種別1なら方向を回転する。
#[allow(clippy::too_many_arguments)]
pub fn emission_pos(
    obj: Option<&EmissionObj>,
    array_type: u32,
    default_pos: [f32; 3],
    rand_frac: &mut dyn FnMut() -> f32,
    log: &mut Log,
    pos: &mut [f32; 3],
    dir: &mut [f32; 3],
    rotate: &mut dyn FnMut([f32; 3]) -> [f32; 3],
    scale_apply: &mut dyn FnMut(&mut [f32; 3], f32),
) {
    match obj {
        None => {
            *pos = default_pos;
        }
        Some(o) => {
            if array_type != 1 {
                if let Some(parent) = o.parent_pos {
                    let mut d = [
                        o.pos[0] - parent[0],
                        o.pos[1] - parent[1],
                        o.pos[2] - parent[2],
                    ];
                    let r = rand_frac();
                    d = [d[0] * r, d[1] * r, d[2] * r];
                    *pos = [parent[0] + d[0], parent[1] + d[1], parent[2] + d[2]];
                    if let Some(scale) = o.target_scale {
                        if scale != 1.0 && scale != 0.0 {
                            ev(log, "scale_pos");
                            scale_apply(pos, 1.0 / scale);
                        }
                    }
                    return;
                }
            }
            *pos = o.pos;
            if array_type == 1 {
                *dir = rotate(*dir);
                ev(log, "rotate_dir");
            }
        }
    }
}

/// 表示パラメータ配列（0x00abcb40）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParamArr {
    pub size: u32,
    pub capacity: u32,
    pub grow_by: u32,
}
/// 0x00abcb40: 基底処理のあとラベルを追加し（満杯なら拡張してから）、
/// 対象があれば同じパラメータで委譲する。
pub fn viewer_param(
    param: &mut ParamArr,
    label: &str,
    target: Option<u32>,
    log: &mut Log,
    lines: &mut Vec<String>,
) {
    ev(log, "base");
    lines.push(label.to_string());
    if param.size >= param.capacity {
        ev(log, "grow");
        param.capacity = param.grow_by + param.size;
    }
    ev(log, "set_value");
    if target.is_some() {
        ev(log, "target_call");
    }
}

/// 0x00ab6f30: 基底の登録が真の時だけ、子の登録を順に行い真を返す。
pub fn register_streamables(
    children: &[Option<u32>],
    base: &mut dyn FnMut() -> bool,
    log: &mut Log,
) -> bool {
    if !base() {
        return false;
    }
    for c in children {
        if c.is_some() {
            ev(log, "register_child");
        }
    }
    true
}

/// 優先実行の仕事（0x00aa42d0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Job {
    pub start: i64,
    pub flags: u8,
    pub task: Option<u32>,
}
/// 0x00aa42d0: 上限が引数以下なら即帰り。錠 seam の中で仕事を開始し、
/// 取得 seam が印を立てるまで繰り返す。キーの上位バイトが上限を超えたら
/// 中断し、そうでなければ仕事を実行する。最後に錠を外す。
/// 取得 seam は仕事の印・キー・対象を設定して成否を返す。
pub fn run_priority(
    max_priority: i32,
    argument: i32,
    self_task: Option<u32>,
    log: &mut Log,
    fetch: &mut dyn FnMut(&mut Job, Option<u32>) -> bool,
) {
    if max_priority <= argument {
        return;
    }
    ev(log, "lock");
    let mut job = Job { start: 0, flags: 0, task: None };
    ev(log, "job_start");
    job.start = (argument * 4 + 4) as i64;
    job.flags &= 0xfc;
    while job.flags & 2 == 0 {
        if fetch(&mut job, self_task) {
            let key = job.start;
            if ((key >> 16) as u8) as i32 > max_priority {
                break;
            }
            ev(log, "run_task");
        }
    }
    ev(log, "unlock");
}
