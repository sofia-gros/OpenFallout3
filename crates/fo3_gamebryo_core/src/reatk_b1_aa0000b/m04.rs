//! 70-77行帯: 投入・包み込み・深い等価・完了通知・選択など。
use crate::{ev, Log};

/// 投入側（0x00aa2a00）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Submitter {
    pub total: i64,
}
impl Submitter {
    /// 0x00aa2a00: 状態を1にし、バケットと優先度を求め、保持したまま除去を
    /// 試す。除去できたらバケットと合計を増やし待ち行列を起こす。
    pub fn submit(
        &mut self,
        key: i64,
        log: &mut Log,
        bucket: &mut dyn FnMut(i64) -> u32,
        priority: &mut dyn FnMut() -> u32,
        remove: &mut dyn FnMut(i64) -> bool,
    ) -> bool {
        ev(log, "set_state1");
        let _b = bucket(key);
        let _p = priority();
        ev(log, "addref");
        let removed = remove(key);
        ev(log, "release");
        if removed {
            ev(log, "inc_bucket");
            self.total += 1;
            ev(log, "wake");
            return true;
        }
        false
    }
}

/// 包み込み配列（0x00aa8f50）。types は各要素の種別。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WrapArr {
    pub types: Vec<i32>,
    pub capacity: i32,
}
fn is_closed(types: &[i32]) -> Option<usize> {
    if types.is_empty() || types[0] != 5 {
        return None;
    }
    let n = types.len();
    let mut depth = 1i32;
    let mut i = 1usize;
    while depth > 0 {
        if i >= n {
            break;
        }
        match types[i] {
            4 | 5 => depth += 1,
            6 => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    if i == n && depth == 0 {
        Some(n)
    } else {
        None
    }
}
impl WrapArr {
    /// 0x00aa8f50: 閉じていなければ（容量確認を2回行い）全要素を後ろへずらして
    /// 先頭に種別5を入れる。閉じていれば件数を1減らす。
    pub fn toggle(&mut self, log: &mut Log, grow: &mut dyn FnMut(&mut i32)) {
        if let Some(n) = is_closed(&self.types) {
            self.types.truncate(n - 1);
            return;
        }
        if self.types.len() as i32 + 1 >= self.capacity {
            ev(log, "grow");
            grow(&mut self.capacity);
        }
        if self.types.len() as i32 + 1 >= self.capacity {
            ev(log, "grow");
            grow(&mut self.capacity);
        }
        let n = self.types.len();
        self.types.push(0);
        for j in (1..=n).rev() {
            self.types[j] = self.types[j - 1];
        }
        self.types[0] = 5;
    }
}

/// 0x00aaa260: 基底処理のあと、保持要素を流れへ適用する。
pub fn apply_stream(_member: u32, log: &mut Log) {
    ev(log, "base");
    ev(log, "apply");
}

/// 深い等価対象（0x00aaf730）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeepEq {
    pub i34: i32,
    pub i38: i32,
    pub lists: Vec<Option<Vec<u32>>>,
}
impl DeepEq {
    /// 0x00aaf730: 基底判定→数値2つと件数→各リストの有無・大きさ・要素を
    /// 順に比べ、最初の不一致で偽を返す。
    pub fn eq(
        &self,
        other: &DeepEq,
        base: &mut dyn FnMut() -> bool,
        elem_eq: &mut dyn FnMut(u32, u32) -> bool,
    ) -> bool {
        if !base() {
            return false;
        }
        if self.i34 != other.i34 || self.i38 != other.i38 || self.lists.len() != other.lists.len() {
            return false;
        }
        for (a, b) in self.lists.iter().zip(other.lists.iter()) {
            match (a, b) {
                (Some(x), Some(y)) => {
                    if x.len() != y.len() {
                        return false;
                    }
                    for (u, v) in x.iter().zip(y.iter()) {
                        if !elem_eq(*u, *v) {
                            return false;
                        }
                    }
                }
                (None, None) => {}
                _ => return false,
            }
        }
        true
    }
}

/// 群の配列（0x00aafeb0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Groups {
    pub groups: Vec<Option<u32>>,
    pub esize: u32,
}
impl Groups {
    /// 0x00aafeb0: 各群を順に削除してから全消去する。
    pub fn clear(&mut self, log: &mut Log) {
        for g in self.groups.iter() {
            if g.is_some() {
                ev(log, "delete_elem");
            }
        }
        self.groups.clear();
        self.esize = 0;
    }
}

/// 0x00aad360: 検査役が居ればその判定を使い、合格なら何もしない。
/// 不合格か不在なら、文（無ければ既定 seam）をラベル（seam）とともに報告する。
pub fn check_or_report(
    checker: Option<&mut dyn FnMut(u32) -> bool>,
    target: u32,
    msg: Option<u32>,
    default_msg: u32,
    label_id: u32,
    log: &mut Log,
) -> Option<(u32, u32)> {
    let mut ok = false;
    if let Some(c) = checker {
        ok = c(target);
    }
    if !ok {
        let used = msg.unwrap_or(default_msg);
        ev(log, "report");
        return Some((label_id, used));
    }
    None
}

/// 0x00aa5320: 配列の有効要素へ値を順に通知し、最後に大域側へも通知する。
pub fn broadcast_value(
    targets: &[Option<u32>],
    value: i32,
    log: &mut Log,
    global: &mut dyn FnMut(i32),
) {
    for t in targets {
        if t.is_some() {
            ev(log, "slot_call");
        }
    }
    global(value);
    ev(log, "global_call");
}

/// 0x00aba440: 基底の表示行のあとラベルと各要素の値を順に追加。
pub fn viewer_entries_lines(entries: &[i32], label: &str, log: &mut Log) -> Vec<String> {
    ev(log, "base");
    let mut lines = vec![label.to_string()];
    for e in entries {
        lines.push(format!("ObjectName {}", e));
    }
    lines
}

/// 0x00aae3a0: 配列の有効要素全てへ印つけ seam を呼ぶ。戻り値は呼び出し回数。
pub fn mark_all(nodes: &[Option<u32>], log: &mut Log) -> u32 {
    let mut count = 0;
    for n in nodes {
        if n.is_some() {
            ev(log, "mark");
            count += 1;
        }
    }
    count
}

/// 再構築する配列（0x00ab7400）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RebuildArr {
    pub values: Vec<u32>,
}
impl RebuildArr {
    /// 0x00ab7400: 全要素を0にして件数を消し、再構築 seam を呼ぶ。
    pub fn rebuild(&mut self, log: &mut Log) {
        for _ in self.values.iter() {
            ev(log, "zero");
        }
        self.values.clear();
        ev(log, "rebuild");
    }
}

/// フラグつき複製対象（0x00ab7a30）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagClone {
    pub flags: u16,
}
impl FlagClone {
    /// 0x00ab7a30: 生成→初期化 seam→自分のフラグを複製へ写す。
    pub fn clone_it(&self, new_id: u32, log: &mut Log) -> (u32, FlagClone) {
        ev(log, "create");
        ev(log, "init");
        (new_id, FlagClone { flags: self.flags })
    }
}

/// 0x00aab060: 生成して複写初期化 seam を呼ぶ。
pub fn factory_copy_create_b(new_id: u32, _argument: i32, log: &mut Log) -> u32 {
    ev(log, "create");
    ev(log, "copy_init");
    new_id
}

/// 0x00aaaef0: 生成して複写初期化 seam を呼ぶ（同型の別対象）。
pub fn factory_copy_create_c(new_id: u32, _argument: i32, log: &mut Log) -> u32 {
    ev(log, "create");
    ev(log, "copy_init");
    new_id
}

