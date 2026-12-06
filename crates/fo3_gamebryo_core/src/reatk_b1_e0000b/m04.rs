//! シーケンス書出・保存・型判定系の下書き群 (0x004ea0xx-0x004ec9xx)。
use super::Log;

pub struct Seq {
    pub name: String,
    pub has_data: bool,
}

/// 0x004ea0a0: time が -1 なら大域時刻 (seam) を使う。件数領域を確保し、
/// マネージャがあり有効ビットが立てば、データのあるシーケンスごとに
/// 長さ・名前を書いて時刻を進め、最後に実件数を書き戻す。
pub fn write_sequences(
    manager: Option<(bool, &[Option<Seq>])>,
    time: f32,
    global_time: f32,
    log: &mut Log,
) -> (u32, f32) {
    let t = if time == -1.0 { global_time } else { time };
    let mut count = 0u32;
    log.push("reserve_count");
    if let Some((mask1, seqs)) = manager {
        if mask1 {
            for s in seqs.iter().flatten() {
                if s.has_data {
                    if s.name.len() == 2 {
                        log.push("write_len2");
                    } else {
                        log.push("write_len");
                    }
                    log.push("write_name");
                    log.push("seq_call");
                    count += 1;
                }
            }
        }
    }
    if count == 1 {
        log.push("store_count1");
    } else {
        log.push("store_count");
    }
    (count, t)
}

pub struct RootWrites {
    pub f58: i32,
    pub f5c: i32,
    pub f60: i32,
    pub blk: [i32; 9],
}

/// 0x004ea7f0: 解決済みレコード (seam) がなければ何もしない。
/// スロット63 が真で対象があれば自身の 3 ワードを適用し、
/// レコードへ 3 ワードとブロックを書き、更新と呼び出しを行う。
pub fn write_root_record(
    rec: Option<(i32, i32, i32)>,
    self_triple: (i32, i32, i32),
    slot63: bool,
    sub_present: bool,
    blk: [i32; 9],
    log: &mut Log,
) -> Option<RootWrites> {
    rec?;
    if slot63 && sub_present {
        log.push("apply_self");
    }
    log.push("write_fields");
    log.push("write_blk");
    log.push("update_rec");
    log.push("call_rec");
    Some(RootWrites { f58: self_triple.0, f5c: self_triple.1, f60: self_triple.2, blk })
}

pub struct LinkedIn {
    pub linked_flags: Option<u32>,
    pub linked_extra: bool,
    pub is_actor_v: bool,
    pub stream_flags: u32,
    pub base_bit6: bool,
    pub self_bit11: bool,
    pub world: bool,
}

/// 0x004ea8c0: 基底保存の後、リンク先があればその bit11 を
/// (追加フラグがあれば反転して) 設定する。マスク判定で追加保存し、
/// 条件が揃えばワールド経由の呼び出しを行う。
pub fn save_linked(i: LinkedIn, log: &mut Log) {
    log.push("base_save");
    if let Some(flags) = i.linked_flags {
        let bit11 = ((flags >> 11) & 1) != 0;
        let v = if i.linked_extra { !bit11 } else { bit11 };
        log.push(if v { "set_flag_true" } else { "set_flag_false" });
    }
    let mask: u32 = if i.is_actor_v { 0xa4061840 } else { 0xa4021c40 };
    if i.stream_flags & mask != 0 {
        log.push("extra_stream");
    }
    if i.stream_flags & 0x8000020 != 0 {
        log.push("inv_stream");
    }
    if i.linked_flags.is_some() && i.base_bit6 && i.self_bit11 && i.world {
        log.push("world_call");
        log.push("world_call2");
    }
}

pub struct SeqState {
    pub state: i32,
    pub name: String,
}

/// 0x004eae00: 追加フラグがあれば即 true。そうでなければ
/// マネージャの有効なシーケンスのうち、状態があり名前が
/// 2 つの大域名 (seam の仮置き "Open"/"Close") のどちらとも違うものがあれば true。
pub fn any_active_sequence(extra_flag: bool, has_data_root: bool, manager_active: bool, seqs: &[SeqState]) -> bool {
    if extra_flag {
        return true;
    }
    if !has_data_root || !manager_active {
        return false;
    }
    for s in seqs {
        if s.state != 0 && s.name != "Open" && s.name != "Close" {
            return true;
        }
    }
    false
}

pub struct OSeq {
    pub name: String,
    pub active: bool,
}

/// 0x004eb2e0: time が -1 なら大域時刻 (seam)。開始位置を取り、
/// 所有者が有効なら有効なシーケンスごとに名前書出と書出呼び出しを行い、
/// 最後に件数と開始位置で締める。
pub fn write_owner_sequences(
    owner: Option<(bool, &[Option<OSeq>])>,
    time: f32,
    global_time: f32,
    _start: i32,
    log: &mut Log,
) -> i32 {
    let _t = if time == -1.0 { global_time } else { time };
    let mut count = 0i32;
    log.push("begin");
    if let Some((active, seqs)) = owner {
        if active {
            for s in seqs.iter().flatten() {
                if s.active {
                    log.push("write_name");
                    log.push("seq_write");
                    count += 1;
                }
            }
        }
    }
    log.push("end_count");
    count
}

pub struct Pkg {
    pub name: String,
    pub state: i32,
    pub start: f32,
}

/// 0x004eb390: パッケージ名列を読み、ママネージャ内の同名パッケージへ読み込む。
/// ルートがあり判定を通れば開始時刻基準で細分更新を繰り返す。
/// 見つからなければ一時パッケージで読み込む。戻りは (一致数, 細分更新回数)。
pub fn load_packages(
    mgr: Option<&[Pkg]>,
    names: &[String],
    root_present: bool,
    root_check: bool,
    time: f32,
    global_time: f32,
    log: &mut Log,
) -> (usize, usize) {
    let time = if time == -1.0 { global_time } else { time };
    if let Some(m) = mgr {
        log.push("mgr_reset");
        if !names.is_empty() {
            log.push("mgr_flag");
        }
        let _ = m;
    }
    let mut found = 0usize;
    let mut updates = 0usize;
    let mut any = false;
    for name in names {
        let mut hit: Option<&Pkg> = None;
        if let Some(m) = mgr {
            for p in m {
                if p.name == *name {
                    hit = Some(p);
                    break;
                }
            }
        }
        match hit {
            Some(p) => {
                if p.state == 0 {
                    log.push("activate_pkg");
                }
                log.push("pkg_load");
                if root_present && root_check {
                    let list = p.start + time;
                    let mut num2 = time - list;
                    if num2 < 0.0 {
                        num2 = 0.0;
                    }
                    let mut idx = list / 20.0;
                    if idx < 0.0166666 {
                        idx = 0.0166666;
                    }
                    let mut dt = num2;
                    while dt < time {
                        log.push("root_update");
                        updates += 1;
                        dt += idx;
                    }
                }
                found += 1;
                any = true;
            }
            None => log.push("tmp_load"),
        }
    }
    if any && root_present {
        log.push("root_post");
        log.push("root_update2");
    }
    (found, updates)
}

#[derive(Clone, Copy)]
pub struct ObjB7 {
    pub unk0c: i32,
    pub unk04: i32,
    pub unk34: u32,
    pub a_zero: bool,
    pub b_call: bool,
    pub extra: bool,
}

/// 0x004eb7f0: 2 段スイッチによる型述語。
pub fn type_predicate(obj: Option<&ObjB7>) -> bool {
    let o = match obj {
        None => return false,
        Some(o) => o,
    };
    match o.unk0c {
        4 | 5 | 6 | 0x10 | 0x12 | 0x15 | 0x1f | 0x34 | 0x3b => return true,
        _ => {}
    }
    match o.unk04 {
        4 | 35 => true,
        22 => !o.a_zero,
        42 | 43 => (!((o.unk34 >> 9) as u8)) & 1 != 0,
        28 => o.b_call || o.extra,
        _ => false,
    }
}

pub enum FormKind {
    Plain,
    Scriptable(Option<u32>),
}

/// 0x004eb9f0: bit5 が立てば即戻る。ガード下で追加データが塞いでいれば戻る。
/// フォーム (取得できなければ base) がスクリプト可能ならそのスクリプトを設定し、
/// base にコンテナがあればインベントリを再表示する。
pub fn attach_script(
    flag5: bool,
    extra_block: bool,
    form: FormKind,
    base_has_container: bool,
    log: &mut Log,
) -> Option<u32> {
    if flag5 {
        return None;
    }
    log.push("guard");
    if extra_block {
        return None;
    }
    let script = match &form {
        FormKind::Scriptable(s) => *s,
        FormKind::Plain => None,
    };
    if matches!(form, FormKind::Scriptable(_)) {
        log.push("set_script");
    } else {
        log.push("set_script_none");
    }
    if base_has_container {
        log.push("inv_refresh");
    }
    script
}

/// 0x004ebd80: 順に候補を辿る取得。0 は無しとして扱う。
pub fn lookup_chain(
    a: Option<i32>,
    node_getter: Option<Option<i32>>,
    _target_a: Option<i32>,
    unk3c: Option<i32>,
) -> Option<i32> {
    if let Some(v) = a {
        if v != 0 {
            return Some(v);
        }
    }
    if let Some(sub) = node_getter {
        if let Some(v) = sub {
            if v != 0 {
                return Some(v);
            }
        }
    }
    if let Some(v) = unk3c {
        if v != 0 {
            return Some(v);
        }
    }
    None
}

