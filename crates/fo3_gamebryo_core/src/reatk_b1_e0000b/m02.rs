//! フラグ/追加データ/条件系の下書き群 (0x004e60xx-0x004e75xx)。
use super::Log;

/// 0x004e6030: 取得したベクトルの各成分に 6.999040126800537 を掛ける。
pub fn scaled_vec(p: (f32, f32, f32)) -> (f32, f32, f32) {
    const K: f64 = 6.999040126800537;
    (
        (p.0 as f64 * K) as f32,
        (p.1 as f64 * K) as f32,
        (p.2 as f64 * K) as f32,
    )
}

/// 0x004e6280: 自身と対象があるときだけ、ロック→本体呼び出し→引数付き呼び出し→ロック。
pub fn locked_dispatch(self_present: bool, obj_present: bool, _arg: i32, log: &mut Log) {
    if self_present && obj_present {
        log.push("lock");
        log.push("method");
        log.push("sub");
        log.push("lock");
    }
}

/// 0x004e6730: flag14 がなく引数が真なら、ノードがあれば Update(1)。
/// その後つねに基底呼び出しへ引数を渡す。
pub fn gated_update(flag14: bool, b: bool, node_present: bool, log: &mut Log) {
    if !flag14 && b && node_present {
        log.push("update1");
    }
    log.push("base");
}

#[derive(Debug, PartialEq)]
pub enum NameOut {
    Global,
    Name(Option<String>),
}

/// 0x004e6770: 再入ガード下で自名の長さがあれば大域名を返す。
/// そうでなければ base 名 (空なら別リストの名前で代替) を返し、
/// どちらもなければ大域名。名前文字列の大域実体は seam。
pub fn resolve_name(
    reentry: &mut bool,
    own_name: Option<&str>,
    base_present: bool,
    other_blocked: bool,
    base_name: Option<&str>,
    other_name: Option<&str>,
) -> NameOut {
    if !*reentry {
        *reentry = true;
        let length = own_name.map(|s| s.len()).unwrap_or(0);
        *reentry = false;
        if length != 0 {
            return NameOut::Global;
        }
    }
    if base_present && !other_blocked {
        let mut name = base_name;
        if name.is_none() || name == Some("") {
            if other_name.is_some() {
                name = other_name;
            }
        }
        return NameOut::Name(name.map(|s| s.to_string()));
    }
    NameOut::Global
}

/// 0x004e6a20: スロットが真なら 0、そうでなければ flags の 20 ビット目。
pub fn flag_bit20(slot_true: bool, flags: u32) -> u8 {
    if slot_true {
        return 0;
    }
    let mut r = (flags >> 20) as u8;
    r &= 1;
    r
}

/// 0x004e6a40: スロットが偽のときだけ 0x100000 を立てる/落とす。
pub fn apply_bit20(flags: u32, enabled: bool, slot_true: bool) -> u32 {
    if !slot_true {
        if enabled {
            return flags | 0x100000;
        }
        return flags & !0x100000u32;
    }
    flags
}

#[derive(Clone, Copy)]
pub struct C50 {
    pub flag5: bool,
    pub is_container_type: bool,
    pub npc_range_le1: bool,
    pub unk60_zero: bool,
    pub call_nonzero: bool,
    pub v1d0_nonzero: bool,
    pub has_container: bool,
    pub has_list: bool,
    pub list_ok: bool,
    pub extra_a: bool,
    pub extra_b: bool,
    pub call518_ok: bool,
    pub extra_flag: bool,
    pub vfc_ok: bool,
}

/// 0x004e6c50: コンテナ経路と追加データ経路の複合判定。seam 解決済み値で受領。
pub fn container_check(c: &C50, log: &mut Log) -> bool {
    let mut result = false;
    if c.flag5 {
        return false;
    }
    let mut to_container = false;
    if c.is_container_type {
        to_container = true;
    } else if !c.npc_range_le1 {
        // extraPart へ直行 (下のコンテナ節を飛ばす)
    } else if c.unk60_zero {
        to_container = true;
    } else if c.call_nonzero {
        to_container = true;
    } else if !c.v1d0_nonzero {
        return false;
    } else {
        to_container = true;
    }
    if to_container {
        if c.has_container && c.has_list && c.list_ok {
            result = true;
        }
    }
    // extraPart
    if c.extra_a {
        if c.call518_ok {
            result = true;
        } else if c.extra_b {
            log.push("mark80000000");
        }
        if c.extra_flag && !c.vfc_ok {
            log.push("v140");
        }
    }
    result
}

/// 0x004e6ea0: base type が 0x27 のときだけ変更マークし、
/// 記録があれば設定 (値が 0 になれば除去)、なければ enabled のときだけ新規作成。
pub fn set_key_record(
    base_type: u8,
    record_post_zero: Option<bool>,
    _key: u32,
    enabled: bool,
    log: &mut Log,
) {
    if base_type == 0x27 {
        log.push("mark");
        match record_post_zero {
            Some(post_zero) => {
                log.push("set");
                if post_zero {
                    log.push("remove");
                }
            }
            None => {
                if enabled {
                    log.push("create");
                    log.push("add");
                    log.push("set");
                }
            }
        }
    }
}

/// 0x004e6f90: 先に変更マーク。0x82 エントリがあれば設定し値 0 で除去して戻る。
/// なければ p2 の下位バイトが 0 でないときだけ新規作成して設定する。
pub fn set_entry_82(entry_zero: Option<bool>, _p1: i32, p2: i32, _node_present: bool, log: &mut Log) {
    log.push("mark");
    match entry_zero {
        Some(zero) => {
            log.push("set");
            if zero {
                log.push("remove");
            }
        }
        None => {
            if (p2 as i8) == 0 {
                return;
            }
            log.push("create");
            log.push("add");
            log.push("set");
        }
    }
}

/// 0x004e7070: 条件インデックス探索。a/b は 0x12/0x82 エントリの有無と判定 (seam)。
pub fn condition_index(
    base_type: u8,
    flag: bool,
    has: &dyn Fn(u32) -> bool,
    a: Option<&dyn Fn(u32) -> bool>,
    b: Option<&dyn Fn(u32) -> bool>,
) -> i32 {
    let result: i32 = -1;
    if base_type == 0x27 {
        if flag {
            for i in 0..0x1eu32 {
                if has(i) && !(a.map(|f| f(i)).unwrap_or(false)) {
                    return i as i32;
                }
            }
        } else {
            for i in 0..0x1eu32 {
                if has(i) && !(a.map(|f| f(i)).unwrap_or(false)) && !(b.map(|f| f(i)).unwrap_or(false)) {
                    return i as i32;
                }
            }
        }
        return result;
    }
    if flag {
        return 0;
    }
    if a.is_none() && b.is_none() {
        return 0;
    }
    for i in 0..1u32 {
        if !(a.map(|f| f(i)).unwrap_or(false)) && !(b.map(|f| f(i)).unwrap_or(false)) {
            return i as i32;
        }
    }
    result
}

/// 0x004e71a0: type が 0x27 のとき 30 回、キー解除 (0x004e6ea0 相当) と
/// 0x82 エントリの設定/除去を繰り返す。entries は各反復のエントリ状態 (seam)。
pub fn clear_all_keys(
    base_present: bool,
    base_type: u8,
    entries: &[Option<bool>],
    log: &mut Log,
) -> (usize, usize) {
    let mut removed = 0usize;
    if !(base_present && base_type == 0x27) {
        return (0, 0);
    }
    for i in 0..30usize {
        log.push("clear_key");
        log.push("mark");
        if let Some(Some(zero)) = entries.get(i) {
            log.push("set");
            if *zero {
                log.push("remove");
                removed += 1;
            }
        }
    }
    (30, removed)
}

#[derive(Debug, PartialEq)]
pub enum HealthOut {
    NoForm,
    Removed,
    Stored(f32),
    Created(f32),
    NoChange,
}

/// 0x004e7300: 体力フォームがなければ何もしない。追加データがあれば
/// 一致で除去・不一致で上書き、なければ不一致のときだけ新規作成。
pub fn set_health(health: f32, form_health: Option<f32>, extra: Option<f32>) -> HealthOut {
    let base = match form_health {
        None => return HealthOut::NoForm,
        Some(v) => v,
    };
    match extra {
        Some(_) => {
            if health == base {
                HealthOut::Removed
            } else {
                HealthOut::Stored(health)
            }
        }
        None => {
            if health != base {
                HealthOut::Created(health)
            } else {
                HealthOut::NoChange
            }
        }
    }
}

/// 0x004e74b0: 記録があればそのまま、なければ作成・追加・変更マーク。
pub fn get_or_create_record(existing: bool, log: &mut Log) -> bool {
    if !existing {
        log.push("create");
        log.push("add");
        log.push("mark20000");
        return true;
    }
    false
}

/// 0x004e7540: リスト消去→取得し、結果があれば子呼び出しと後始末。
/// 最後に必ず 0x20000 のマーク。
pub fn notify_owner(has_result: bool, has_child: bool, log: &mut Log) {
    log.push("clear");
    if has_result {
        if has_child {
            log.push("child_call");
        }
        log.push("cleanup");
    }
    log.push("mark20000");
}
