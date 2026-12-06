//! セル参照・モデル着脱系の下書き群 (0x004e08xx-0x004e50xx)。
use super::Log;

/// 0x004e0830 の支払いレコード。フィールド代入順は原典どおり
/// (unk00, ref_id, unk0c=6, unk04=0, unk10=0)。
#[derive(Debug, PartialEq)]
pub struct Pay {
    pub unk00: i32,
    pub ref_id: u32,
    pub unk0c: i32,
    pub unk04: i32,
    pub unk10: i32,
}

/// 0x004e0830: 仮想スロット呼び出し→登録→支払い提出→後続呼び出しの順で進み true。
/// 大域名は seam 解決済みの値で受領する。
pub fn submit_ref(global_val: i32, ref_id: u32, log: &mut Log) -> (bool, Pay) {
    log.push("vf02c");
    log.push("register");
    let pay = Pay { unk00: global_val, ref_id, unk0c: 6, unk04: 0, unk10: 0 };
    log.push("submit");
    log.push("follow");
    (true, pay)
}

#[derive(Clone, Copy)]
pub struct RefInfo {
    pub present: bool,
    pub flag800: bool,
    pub flag20: bool,
    pub base_type: Option<u8>,
    pub base_excluded: bool,
    pub check_ok: bool,
}

/// 0x004e1b30: ロック下でリンク列を走査し、flag800/flag20 がなく、
/// base の type が 0x1c で除外大域でなく、個別チェックを通る参照だけを集める。
pub fn collect_cell_refs(refs: &[RefInfo], log: &mut Log) -> Vec<usize> {
    log.push("lock_enter");
    let mut out = Vec::new();
    for (i, r) in refs.iter().enumerate() {
        if r.present
            && !r.flag800
            && !r.flag20
            && r.base_type == Some(0x1c)
            && !r.base_excluded
            && r.check_ok
        {
            out.push(i);
        }
    }
    log.push("unlock");
    out
}

#[derive(Clone, Copy)]
pub struct DrainNode {
    pub slot_ok: bool,
    pub flag22: bool,
    pub form_target: Option<bool>,
}
#[derive(Clone, Copy)]
pub struct DrainStep {
    pub pending: i32,
    pub node: Option<DrainNode>,
}

/// 0x004e1ce0: ロック下で、pending が 0 かつノードなしになるまで繰り返す。
/// 各反復で advance→process を呼び、ノードのスロットが真で flag22 が立てば
/// フォーム対象へ通知し flag22 を落とす。ステップ列は各反復冒頭の状態 (seam)。
pub fn drain_steps(steps: &[DrainStep], log: &mut Log) -> (usize, usize) {
    let (mut processed, mut cleared) = (0usize, 0usize);
    for step in steps {
        if step.pending == 0 && step.node.is_none() {
            break;
        }
        processed += 1;
        log.push("advance");
        log.push("process");
        if let Some(n) = &step.node {
            if n.slot_ok && n.flag22 {
                if let Some(has_target) = n.form_target {
                    if has_target {
                        log.push("notify_form");
                        log.push("clear_flag22");
                        cleared += 1;
                    }
                }
            }
        }
    }
    log.push("unlock");
    (processed, cleared)
}

#[derive(Clone, Copy)]
pub struct NodeInfo {
    pub has_parent: bool,
}
#[derive(Clone, Copy)]
pub struct ModelInfo {
    pub is_current: bool,
    pub is_shared: bool,
}

/// 0x004e23c0: ref とその 3D ノードがあるときだけロックし、
/// モデルがあれば attach、なければ親から detach。
/// モデルなし、または (現行でなく共有でもない) とき通知し、最後にスロット0を解放。
pub fn attach_or_detach(
    ref_present: bool,
    node: Option<NodeInfo>,
    model: Option<ModelInfo>,
    log: &mut Log,
) {
    if ref_present {
        if let Some(n) = node {
            log.push("lock_enter");
            match &model {
                Some(_) => log.push("attach"),
                None => {
                    if n.has_parent {
                        log.push("detach");
                    }
                }
            }
            let notify = match &model {
                None => true,
                Some(m) => !m.is_current && !m.is_shared,
            };
            if notify {
                log.push("notify");
            }
            log.push("release_slot0");
            log.push("unlock");
        }
    }
}

#[derive(Clone, Copy)]
pub struct SweepEntry {
    pub has_node: bool,
    pub parent_is_model: bool,
    pub ref_has_cell: bool,
}

/// 0x004e24e0: マップ全エントリを走査し、ノードの親がモデルでなく
/// 参照にセルがあるものだけセル経由で着脱処理し、最後にマップを消去する。
pub fn sweep_pending(entries: &[SweepEntry], log: &mut Log) -> usize {
    let mut count = 0;
    for e in entries {
        if e.has_node && !e.parent_is_model && e.ref_has_cell {
            log.push("attach_via_cell");
            count += 1;
        }
    }
    log.push("clear_map");
    count
}

/// 0x004e50d0: 状態が 6 か 5 のときだけ遷移シーケンスを実行し、状態は 4→3 と進む。
/// `id_check` は seam 解決済みの照会結果。
pub fn cell_transition(state: i32, unk24: i32, flag: u8, id_check: bool, log: &mut Log) -> i32 {
    let st = state;
    if st == 6 || st == 5 {
        log.push("state4");
        log.push("pre_a");
        log.push("world_flag1");
        log.push("pre_b");
        if unk24 & 1 != 0 {
            log.push("world_alt570");
        } else {
            log.push("world_alt790");
        }
        if flag != 0 {
            log.push("flag_call");
        }
        log.push("pre_c");
        log.push("measure");
        log.push("world_apply");
        log.push("pre_d");
        log.push("pre_e");
        log.push("state3");
        log.push("byte_d1");
        log.push("lock_enter");
        log.push("lock_apply");
        log.push("unlock");
        log.push("measure2");
        log.push("apply_t");
        log.push("pre_f");
        log.push("sink_self");
        if id_check {
            log.push("id_hit_call");
        }
        log.push("world_flag1");
        log.push("sink_c");
        log.push("sink_0");
        log.push("sink_8");
        log.push("sink4");
        return 3;
    }
    state
}
