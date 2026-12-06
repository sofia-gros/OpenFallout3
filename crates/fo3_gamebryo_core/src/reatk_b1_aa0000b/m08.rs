//! 70-77行帯の後半: 適用・完了通知・選択・複写・対応づけ。
use super::{ev, Log};

/// 適用側（0x00aad4e0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ApplySelf {
    pub target_field: Option<u32>,
    pub member: Option<u32>,
}
impl ApplySelf {
    /// 0x00aad4e0: 対象か相手が無ければ即帰り。対象を保持し調整 seam を呼ぶ。
    /// 上書きがあれば要素を差し替え、要素が無い時だけ保持値か既定値（seam）を
    /// 適用する。相手側を呼んだあと上書きを元に戻す。
    pub fn apply(
        &mut self,
        target: Option<u32>,
        other_present: bool,
        override_: Option<u32>,
        saved_ptr: Option<u32>,
        fallback: Option<u32>,
        log: &mut Log,
    ) {
        if target.is_none() || !other_present {
            return;
        }
        self.target_field = target;
        ev(log, "adjust");
        let mut saved = None;
        let has_override = override_.is_some();
        if has_override {
            saved = self.member;
            self.member = override_;
        }
        if self.member.is_none() {
            let mut p = saved_ptr;
            if p.is_none() {
                p = fallback;
            }
            if p.is_some() {
                ev(log, "apply_value");
            }
        }
        ev(log, "other_call");
        if has_override {
            self.member = saved;
        }
    }
}

/// 0x00aae1f0: 保持フィールドの値で生成する（引数は使わない）。
pub fn create_from_field(new_id: u32, field: i32, log: &mut Log) -> (u32, i32) {
    ev(log, "create_field");
    (new_id, field)
}

/// 完了通知対象（0x00aa5240）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FinishTask {
    pub state: i32,
    pub listener: Option<u32>,
    pub listeners: Option<Vec<u32>>,
    pub progress: Option<(i32, i32)>,
}
impl FinishTask {
    /// 0x00aa5240: 通知先が両方無い/状態が4未満/未完了なら何もしない。
    /// 参照を増やし、単独→一覧の順に通知して消し、参照を戻す。
    pub fn finish(&mut self, log: &mut Log) {
        if self.listener.is_none() && self.listeners.is_none() {
            return;
        }
        if self.state < 4 {
            return;
        }
        let complete = self.progress.map(|(d, t)| d == t).unwrap_or(true);
        if !complete {
            return;
        }
        ev(log, "incref");
        if self.listener.take().is_some() {
            ev(log, "notify");
        }
        if let Some(list) = self.listeners.take() {
            for _ in list {
                ev(log, "notify");
            }
            ev(log, "delete_list");
        }
        ev(log, "decref");
    }
}

/// 選択対象（0x00aaf610）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selector {
    pub cur: u32,
    pub num: u32,
    pub arrs: Vec<Option<Vec<Option<u32>>>>,
}
impl Selector {
    /// 0x00aaf610: 件数があり現在と違う番号で、番号が -1 か範囲内の時だけ、
    /// 全配列を走査して選択中配列の要素へフラグを立てる（それ以外は消す）。
    pub fn select(
        &mut self,
        idx: i32,
        log: &mut Log,
        flag_sets: &mut Vec<(u32, bool)>,
    ) -> bool {
        if self.num > 0 && self.cur != idx as u32 {
            if idx == -1 || (idx > -1 && (idx as u32) < self.num) {
                let mut sel = false;
                for (i, arr) in self.arrs.iter().enumerate() {
                    if let Some(items) = arr {
                        if i as i32 == idx {
                            sel = true;
                        }
                        for it in items {
                            if let Some(id) = it {
                                flag_sets.push((*id, sel));
                                ev(log, "set_flag");
                            }
                        }
                    }
                }
                self.cur = idx as u32;
                return true;
            }
        }
        false
    }
}

/// 複写元（0x00aaa360）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CloneSrcS {
    pub sp: u32,
    pub b0: i32,
}
/// 複写先（0x00aaa360）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CloneDst {
    pub sp: u32,
    pub b0: i32,
}
impl CloneSrcS {
    /// 0x00aaa360: 基底コピー→保持要素を複製 seam 経由で先へ→末尾値を写す。
    pub fn copy_into(
        &self,
        dst: &mut CloneDst,
        arg: u32,
        log: &mut Log,
        clone_via: &mut dyn FnMut(u32, u32) -> u32,
    ) {
        ev(log, "base_copy");
        dst.sp = clone_via(self.sp, arg);
        ev(log, "clone_call");
        dst.b0 = self.b0;
    }
}

/// スカラ複製対象（0x00aada50）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalarClone {
    pub head: [i32; 3],
    pub f: f32,
}
impl ScalarClone {
    /// 0x00aada50: 生成→基底コピー→値設定 seam→小数字段を写す。
    pub fn clone_it(&self, new_id: u32, log: &mut Log) -> (u32, ScalarClone) {
        ev(log, "create");
        ev(log, "base_copy");
        ev(log, "set_value");
        (new_id, ScalarClone { head: self.head, f: self.f })
    }
}

/// 対応づけ配列（0x00ab88d0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemapArr {
    pub items: Vec<Option<u32>>,
}
/// 0x00ab88d0: 基底処理のあと対応表で複製を引き、末尾から各要素を引いて
/// 引ければ置換、引けなければ除去する。見つけた数が件数と違えば圧縮する。
pub fn remap_clone_array(
    arr: &mut RemapArr,
    self_id: u32,
    log: &mut Log,
    lookup: &mut dyn FnMut(u32) -> Option<u32>,
) {
    ev(log, "base");
    if lookup(self_id).is_none() {
        return;
    }
    let mut found = 0usize;
    let mut i = arr.items.len();
    if i > 0 {
        loop {
            i -= 1;
            let mapped = match arr.items[i] {
                Some(id) => lookup(id),
                None => None,
            };
            match mapped {
                Some(obj) => {
                    found += 1;
                    arr.items[i] = Some(obj);
                    ev(log, "set_at");
                }
                None => {
                    arr.items[i] = None;
                    ev(log, "remove_at");
                }
            }
            if i == 0 {
                break;
            }
        }
    }
    if found != arr.items.len() {
        ev(log, "compact");
        arr.items.retain(|x| x.is_some());
    }
}
