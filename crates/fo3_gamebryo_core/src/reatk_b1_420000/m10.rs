//! m10: カレント設定・取得か生成（タスク／エントリ／オブジェクト）などの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m10.rs

#[cfg(test)]
#[path = "m10_tests.rs"]
mod tests;

// ================= 0x00428410 =================

/// カレント所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CurrentOwner {
    /// +0x18（文脈 id）。
    pub f18: u32,
    /// +0x28 のオブジェクト id。
    pub f28: u32,
    /// +0x34。
    pub f34: u32,
    /// +0x40 の結合先 id。
    pub f40: u32,
    /// +0x44 の転送先 id。
    pub f44: u32,
}

/// カレントを設定して結合する（0x00428410）。
///
/// トレース: 文脈（シーム）を張り、読み込み保証（シーム、0x00426a00
/// 相当）を呼ぶ。結果が真で +0x34 があれば、カレント設定（シーム、
/// +0x28 と +0x34）、値取得（シーム）、+0x40 があれば結合（シーム、
/// 値）、+0x44 があれば転送（シーム）を順に行い、カレントを (0,0)
/// へ戻す。結果をそのまま返す。
pub fn run_with_current(
    owner: &CurrentOwner,
    event: &mut dyn FnMut(&'static str, u32),
    ensure: &mut dyn FnMut() -> bool,
    get_value: &mut dyn FnMut(u32) -> i32,
) -> bool {
    event("ctx", owner.f18);
    let result = ensure();
    if result && owner.f34 != 0 {
        event("set_current", owner.f28);
        event("set_current_arg", owner.f34);
        let value = get_value(owner.f28);
        if owner.f40 != 0 {
            event("bind", value as u32);
        }
        if owner.f44 != 0 {
            event("forward", owner.f44);
        }
        event("set_current", 0);
    }
    result
}

// ================= 0x004284e0 =================

/// 結合所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BindOwner {
    /// 割り当てタグ。
    pub tag: u32,
    /// +0x34。
    pub f34: u32,
    /// 結合先 A の id。
    pub pa: u32,
    /// 転送先 B の id。
    pub pb: u32,
    /// 参照 id。
    pub pref: u32,
    /// 参照の値（+0x1A0 相当、シームで得た値）。
    pub pref_value: u32,
}

/// フラグが無いときの結合（0x004284e0）。
///
/// トレース: タグ範囲（シーム）を張る。+0x34 が無ければ、A があれば
/// 結合（シーム、参照と参照の値）を呼び、B があれば転送（シーム）を呼ぶ。
pub fn run_binds_when_no_flag(owner: &BindOwner, event: &mut dyn FnMut(&'static str, u32)) {
    event("scope", owner.tag);
    if owner.f34 == 0 {
        if owner.pa != 0 {
            event("bind", owner.pref_value);
        }
        if owner.pb != 0 {
            event("forward", owner.pb);
        }
    }
}

// ================= 取得か生成の共通部品 =================

/// 生成されたタスク／エントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CreatedTask {
    /// +0x3C のフラグ群。
    pub flags3c: u32,
}

fn create(arena: &mut Vec<CreatedTask>) -> u32 {
    arena.push(CreatedTask::default());
    arena.len() as u32
}

// ================= 0x00428630 =================

/// タスクの取得か生成（0x00428630）。
///
/// トレース: キーの照会値（シーム済み）で表引き（シーム）する。
/// 見つかれば、a7 で参照数を増やし（シーム）、a4 があれば複写生成
/// （シーム相当の新規）→初期化（シーム、a4）→v28（シーム）して
/// out へ入れ、無ければ out を 0 にする。見つからなければ新規生成
/// →初期化（シーム、a4）→a8 でフラグ 0x20 を立て／消し→v20
/// （シーム）して out へ入れる。
#[allow(clippy::too_many_arguments)]
pub fn get_or_create_task(
    lookup_key: i32,
    a3: i32,
    a4: u32,
    _a5: i32,
    _a6: i32,
    a7: bool,
    a8: bool,
    tasks: &mut Vec<CreatedTask>,
    lookup: &mut dyn FnMut(i32) -> u32,
    event: &mut dyn FnMut(&'static str, u32),
) -> u32 {
    let found = lookup(lookup_key);
    if found != 0 {
        if a7 {
            event("inc", found);
        }
        if a4 != 0 {
            let obj = create(tasks);
            event("new_found", a3 as u32);
            event("init", a4);
            event("v28", obj);
            return obj;
        }
        return 0;
    }
    let obj = create(tasks);
    event("new_key", a3 as u32);
    event("init", a4);
    if a8 {
        tasks[(obj - 1) as usize].flags3c |= 0x20;
    } else {
        tasks[(obj - 1) as usize].flags3c &= !0x20;
    }
    event("v20", obj);
    obj
}

// ================= 0x00428810 =================

/// エントリの取得か生成（0x00428810）。
///
/// トレース: 名前で表引き（シーム）する。見つかれば、a6 で参照数を
/// 増やし（シーム）、a3 があれば複写生成→初期化（シーム、a3）→
/// 初期化 28（シーム）して result へ入れ、無ければ result を消去
/// （0）する。見つからなければ新規生成→a7 でフラグ 0x20 を立て／
/// 消し→初期化（シーム、a3）→初期化 20（シーム）して result へ入れる。
#[allow(clippy::too_many_arguments)]
pub fn get_or_create_entry(
    name: &str,
    a2: i32,
    a3: u32,
    _a4: i32,
    _a5: bool,
    a6: bool,
    a7: bool,
    entries: &mut Vec<CreatedTask>,
    lookup: &mut dyn FnMut(&str) -> u32,
    event: &mut dyn FnMut(&'static str, u32),
) -> u32 {
    let found = lookup(name);
    if found != 0 {
        if a6 {
            event("inc", found);
        }
        if a3 != 0 {
            let obj = create(entries);
            event("new_found", a2 as u32);
            event("init", a3);
            event("init28", obj);
            return obj;
        }
        return 0;
    }
    let obj = create(entries);
    event("new_name", a2 as u32);
    if a7 {
        entries[(obj - 1) as usize].flags3c |= 0x20;
    } else {
        entries[(obj - 1) as usize].flags3c &= !0x20;
    }
    event("init", a3);
    event("init20", obj);
    obj
}

// ================= 0x00428a30 =================

/// オブジェクトの取得か生成（0x00428a30）。
///
/// トレース: a1 で表引き（シーム）する。見つかれば、a7 で参照数を
/// 増やし（シーム）、a4 があれば複写生成→初期化（シーム、a4）→
/// vf28（シーム）して out へ入れ、無ければ out を 0 にする。
/// 見つからなければ新規生成→a8 でフラグ 0x20 を立て／消し→
/// 初期化（シーム、a4）→vf30（シーム、a2）して out へ入れる。
#[allow(clippy::too_many_arguments)]
pub fn get_or_create_obj(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: u32,
    _a5: i32,
    _a6: bool,
    a7: bool,
    a8: bool,
    objs: &mut Vec<CreatedTask>,
    lookup: &mut dyn FnMut(i32) -> u32,
    event: &mut dyn FnMut(&'static str, u32),
) -> u32 {
    let found = lookup(a1);
    if found != 0 {
        if a7 {
            event("inc", found);
        }
        if a4 != 0 {
            let obj = create(objs);
            event("new_found", a3 as u32);
            event("init", a4);
            event("v28", obj);
            return obj;
        }
        return 0;
    }
    let obj = create(objs);
    event("new_name", a3 as u32);
    if a8 {
        objs[(obj - 1) as usize].flags3c |= 0x20;
    } else {
        objs[(obj - 1) as usize].flags3c &= !0x20;
    }
    event("init", a4);
    event("vf30", a2 as u32);
    obj
}

// ================= 0x00428c10 =================

/// タスクの単純生成（0x00428c10）。
///
/// トレース: タスクを生成（シーム、a1・所有者・a4・a6）し、初期化
/// （シーム、a5）、v20（シーム）の順に呼んで out へ入れる。
pub fn create_task_simple(
    a1: i32,
    owner: u32,
    a4: i32,
    a5: u32,
    a6: i32,
    event: &mut dyn FnMut(&'static str, u32),
    create_task: &mut dyn FnMut(i32, u32, i32, i32) -> u32,
) -> u32 {
    let task = create_task(a1, owner, a4, a6);
    event("init", a5);
    event("v20", task);
    task
}

// ================= 0x00428d30 =================

/// 取得か生成（真偽版、0x00428d30）。
///
/// トレース: a1 で表引き（シーム）する。見つかれば、a3 があれば
/// 複写生成→初期化（シーム、a3）→v28（シーム）して true、無ければ
/// false。見つからなければ新規生成→初期化（シーム、a3）→v20
/// （シーム）して true。
pub fn find_or_create_bool(
    a1: i32,
    a2: i32,
    a3: u32,
    tasks: &mut Vec<CreatedTask>,
    lookup: &mut dyn FnMut(i32) -> u32,
    event: &mut dyn FnMut(&'static str, u32),
) -> bool {
    let found = lookup(a1);
    if found != 0 {
        if a3 != 0 {
            let obj = create(tasks);
            event("new_found", a2 as u32);
            event("init", a3);
            event("v28", obj);
            return true;
        }
        return false;
    }
    let obj = create(tasks);
    event("new_key", a2 as u32);
    event("init", a3);
    event("v20", obj);
    true
}

// ================= 0x00429410 =================

/// キュー先頭の生成（0x00429410）。
///
/// トレース: 先頭を生成（シーム、データと所有者）し、設定（シーム、
/// 引数）、キュー投入（シーム）の順に呼んで out へ入れる。
pub fn create_queued_head(
    data: i32,
    owner: u32,
    param: i32,
    event: &mut dyn FnMut(&'static str, u32),
    create_head: &mut dyn FnMut(i32, u32) -> u32,
) -> u32 {
    let head = create_head(data, owner);
    event("setup", param as u32);
    event("queue", head);
    head
}

// ================= 0x00429510 =================

/// タスクの表追加（0x00429510）。
///
/// トレース: タスクを生成（シーム、a・p・b・c）し、表へ追加
/// （シーム、p とタスク）が成功すればタスクの仮想スロット（シーム）
/// を呼び、失敗すればタスクを 0 にする。戻り値は常に 0。
pub fn add_task_to_table(
    a: i32,
    p: u32,
    b: i32,
    c: i32,
    event: &mut dyn FnMut(&'static str, u32),
    create_task: &mut dyn FnMut(i32, u32, i32, i32) -> u32,
    add: &mut dyn FnMut(u32, u32) -> bool,
) -> i32 {
    let task = create_task(a, p, b, c);
    if add(p, task) {
        event("v8", task);
    }
    0
}

// ================= 0x00429750 =================

/// 検索して送出する（0x00429750）。
///
/// トレース: ソースへ検索（シーム、キー）し、見つかれば管理者へ
/// 送出（シーム、対象と 0）する。
pub fn find_and_dispatch(
    key: i32,
    event: &mut dyn FnMut(&'static str, u32),
    find: &mut dyn FnMut(i32) -> Option<u32>,
) {
    if let Some(obj) = find(key) {
        event("dispatch", obj);
    }
}
