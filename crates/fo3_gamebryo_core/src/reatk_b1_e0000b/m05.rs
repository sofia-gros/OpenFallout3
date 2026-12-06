//! 境界・ペア値・再帰走査・有効化種別系の下書き群 (0x004ed1xx-0x004ef8xx)。
use super::Log;

/// 0x004ed160: 取得元とホルダがあれば全エントリを走査し、
/// ID が大域 (seam) と一致するエントリの unk18 を 0 にして取り除く。
/// 戻りは (除去数, 残った (id, unk18) 列)。
pub fn clear_matching(
    entries: Option<&[Option<(u32, i32)>]>,
    global_id: u32,
    log: &mut Log,
) -> (usize, Vec<(u32, i32)>) {
    let entries = match entries {
        None => return (0, Vec::new()),
        Some(e) => e,
    };
    let mut cleared = 0usize;
    let mut rest = Vec::new();
    for e in entries.iter().flatten() {
        if e.0 == global_id {
            cleared += 1;
            log.push("remove_at");
        } else {
            rest.push(*e);
        }
    }
    (cleared, rest)
}

/// 0x004ed2c0: 子と親があり、親が除外大域でなく、子が対象外でなく
/// ロックされてもいなければ、相互リンクとフラグ設定を行う。
pub fn link_child(
    child_present: bool,
    parent_present: bool,
    parent_is_global: bool,
    child_excluded: bool,
    child_locked: bool,
    log: &mut Log,
) {
    if child_present && parent_present && !parent_is_global && !child_excluded && !child_locked {
        log.push("parent_add");
        log.push("child_set");
        log.push("set_flags");
    }
}

/// 0x004ed620: ノードの境界があれば a-b を大域へ格納して返し、
/// なければ大域既定 (seam) を返す。
pub fn bound_diff(
    bound: Option<((f32, f32, f32), (f32, f32, f32))>,
    default: (f32, f32, f32),
) -> ((f32, f32, f32), bool) {
    match bound {
        Some((a, b)) => ((a.0 - b.0, a.1 - b.1, a.2 - b.2), true),
        None => (default, false),
    }
}

/// 0x004ed6e0: ノードの境界があれば b+a を大域へ格納して返し、
/// なければ大域既定 (seam) を返す。
pub fn bound_sum(
    bound: Option<((f32, f32, f32), (f32, f32, f32))>,
    default: (f32, f32, f32),
) -> ((f32, f32, f32), bool) {
    match bound {
        Some((a, b)) => ((b.0 + a.0, b.1 + a.1, b.2 + a.2), true),
        None => (default, false),
    }
}

#[derive(Clone, Copy)]
pub struct PInfo {
    pub flags: u32,
    /// (id, unk24, call value) of p.unk3c
    pub a: Option<(u32, i32, i32)>,
    pub p_call: i32,
    pub v125: i32,
}

/// 0x004edbf0: ペア値の一致判定で大域既定 (seam) か計算結果 (seam) かを返す。
/// b は自身側の対象 (id, unk24, call value)。
pub fn pair_value(
    p: Option<&PInfo>,
    a2: bool,
    a3: bool,
    b: Option<(u32, i32, i32)>,
    global_call: i32,
    computed: f32,
    default: f32,
) -> f32 {
    let p = match p {
        None => return default,
        Some(p) => p,
    };
    if ((p.flags >> 11) & 1) != 0 && !a2 {
        return default;
    }
    if ((p.flags >> 5) & 1) != 0 {
        return default;
    }
    if a3 {
        return computed;
    }
    let x: i32;
    match p.a {
        None => {
            x = global_call;
        }
        Some((aid, a24, acall)) => {
            match b {
                Some((bid, b24, _)) => {
                    if (a24 & 1) != 0 || (b24 & 1) != 0 {
                        if aid != bid {
                            return default;
                        }
                        return computed;
                    }
                    x = acall;
                }
                None => {
                    x = acall;
                }
            }
        }
    }
    let y = match b {
        None => p.p_call,
        Some((_, _, bcall)) => bcall,
    };
    if x != y || x == 0 {
        return default;
    }
    computed
}

#[derive(Debug, PartialEq)]
pub enum HolderOut {
    AllocFailed,
    Set { incremented: bool, value: f32 },
}

/// 0x004edca0: プールからホルダを取り (失敗時は原典では null 参照となり
/// 未定義動作のため一致対象外)、参照を差し替えて値 1.0 を設定しリストへ加える。
/// 旧参照は直前に 0 初期化されるため、差し替えは常に行われる。
pub fn set_holder_ref(alloc_ok: bool, new_ref: Option<u32>, log: &mut Log) -> HolderOut {
    if !alloc_ok {
        return HolderOut::AllocFailed;
    }
    log.push("alloc");
    log.push("assign");
    let incremented = new_ref.is_some();
    if incremented {
        log.push("inc");
    }
    log.push("add");
    HolderOut::Set { incremented, value: 1.0 }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ExtraCd {
    None,
    Some(bool),
}

pub struct Snd {
    pub flag5: bool,
    pub flag11: bool,
    pub alt: bool,
    pub sound: Option<u32>,
    pub extra: ExtraCd,
    pub base_type: u8,
    pub base_flag: bool,
}

/// 0x004edd10: flag5/flag11 が立てば何もしない。音があり、
/// 追加チェックが無いか通れば、base type 0x1e のときだけ base フラグを、
/// それ以外は true を渡して再生する。
pub fn play_sound(s: Snd, log: &mut Log) {
    if s.flag5 || s.flag11 {
        return;
    }
    if s.sound.is_none() {
        return;
    }
    let pass = match s.extra {
        ExtraCd::None => true,
        ExtraCd::Some(ok) => ok,
    };
    if pass {
        let flag = if s.base_type == 0x1e { s.base_flag } else { true };
        log.push(if flag { "play_flag_true" } else { "play_flag_false" });
    }
}

pub struct PosCell {
    pub pos: (f32, f32, f32),
    pub cell: Option<u32>,
}

/// 0x004eea80: 現在位置と親セルを組にして返す。
pub fn pos_and_cell(pos: (f32, f32, f32), cell: Option<u32>) -> PosCell {
    PosCell { pos, cell }
}

/// 0x004eeae0: 対象で読み込み済みならセルから外し、位置を設定し、
/// セルがあれば入り直す。最後にスロットへ 2 を渡す。
pub fn set_position_guarded(target_loaded: bool, check_ok: bool, cell_present: bool, log: &mut Log) {
    let cell = target_loaded && check_ok && cell_present;
    if cell {
        log.push("cell_leave");
    }
    log.push("set_pos");
    if cell {
        log.push("cell_enter");
    }
    log.push("slot2");
}

pub struct NodeF0 {
    pub chain: Vec<bool>,
    pub flag30: u32,
    /// (flags at 0x5a, id at 0x5c)
    pub entry: Option<(u8, u32)>,
    pub children: Vec<Option<NodeF0>>,
}

/// 0x004ef0a0: RTTI 鎖に対象があれば登録処理を行い bit0 を落とす。
/// flag30 の bit0 が 0 のときだけ子 (取得済み, seam) を再帰する。
pub fn walk_f0(n: &mut NodeF0, log: &mut Log) -> bool {
    let mut bl = false;
    let found = n.chain.iter().any(|&x| x);
    if found {
        if let Some((flags, id)) = n.entry {
            if flags & 1 != 0 {
                n.flag30 &= !1u32;
                log.push("register");
                let _ = id;
                bl = true;
            }
        }
    }
    if n.flag30 & 1 == 0 {
        for c in n.children.iter_mut().flatten() {
            if walk_f0(c, log) {
                bl = true;
            }
        }
    }
    bl
}

pub struct NodeF1 {
    pub kind: bool,
    pub flag30: u32,
    pub entry: Option<u8>,
    pub children: Vec<Option<NodeF1>>,
}

/// 0x004ef150: 対象種別ならエントリの bit で flag30 へ 1 を立て、
/// 子は無条件に再帰する (結果は OR される)。
pub fn walk_f1(n: &mut NodeF1, log: &mut Log) -> bool {
    let mut result = false;
    if n.kind {
        if let Some(f) = n.entry {
            if f & 1 != 0 {
                n.flag30 |= 1;
                log.push("set_bit0");
                result = true;
            }
        }
    }
    for c in n.children.iter_mut().flatten() {
        if walk_f1(c, log) {
            result = true;
        }
    }
    result
}

pub struct NodeF2 {
    pub flag17: bool,
    pub children: Vec<Option<NodeF2>>,
}

/// 0x004ef1f0: flag17 なら大域呼び出しをして true。
/// 子のうちノードであるものは再帰するが、その結果は捨てられる。
pub fn walk_f2(n: &NodeF2, log: &mut Log) -> bool {
    let mut result = false;
    if n.flag17 {
        log.push("global_call");
        result = true;
    }
    for c in n.children.iter().flatten() {
        log.push("child_call");
        let _ = walk_f2(c, log);
    }
    result
}

pub struct ObjF3 {
    pub flag: bool,
    pub chain: Vec<u32>,
    pub children: Vec<Option<Box<ObjF3>>>,
}

/// 0x004ef350: RTTI 鎖に対象 (seam) があれば flag を見て 1 か打ち切り、
/// なければ子 (取得済み, seam) を順に再帰して最初に 1 になった時点で返す。
pub fn search_f3(o: &ObjF3, target: u32) -> u8 {
    for &id in &o.chain {
        if id == target {
            if o.flag {
                return 1;
            }
            break;
        }
    }
    for c in o.children.iter().flatten() {
        if search_f3(c, target) != 0 {
            return 1;
        }
    }
    0
}

