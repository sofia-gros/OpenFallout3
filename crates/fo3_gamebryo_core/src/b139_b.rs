//! B139 バンドル下書き (その2)。原典 f3blk_00600000_o2.cpp の本体に基づく。
//! 同定できない呼び先・大域値・書式文字列は名前付きシームとして分離した。

/// VA 00611940 の対象。
#[derive(Debug)]
pub struct CleanupObject {
    pub table: usize,
    pub storage: usize,
}

/// VA 00611940: table を差し替え、storage が非0なら解放シームを呼ぶ。
pub fn cleanup_00611940(obj: &mut CleanupObject, vtable: usize, free: impl FnOnce(usize)) {
    obj.table = vtable;
    if obj.storage != 0 {
        free(obj.storage);
    }
}

/// VA 006102c0 の対象。
#[derive(Debug)]
pub struct FlagsObject {
    pub flags: u32,
}

/// VA 006102c0: bit0 が落ちていて検査シーム (引数 0) が真なら bit0 を立てる。
pub fn flags_apply_006102c0(obj: &mut FlagsObject, check: impl FnOnce(i32) -> bool) {
    if (obj.flags as u8 & 1) == 0 && check(0) {
        obj.flags |= 1;
    }
}

/// VA 00605ce0 の対象: 6 int の組を 2 つ保持する。
#[derive(Debug)]
pub struct PairOwner {
    pub first: [i32; 6],
    pub second: [i32; 6],
}

/// VA 00605ce0: first/second へコピーしてから計算シームを呼び output を返す。
pub fn copy_pair_00605ce0(
    owner: &mut PairOwner,
    output: usize,
    a: &[i32; 6],
    b: &[i32; 6],
    compute: impl FnOnce(usize, &[i32; 6], &[i32; 6]),
) -> usize {
    owner.first = *a;
    owner.second = *b;
    compute(output, a, b);
    output
}

/// VA 006121c0 の参照オブジェクト (参照数と識別子)。
#[derive(Debug)]
pub struct RefObj {
    pub id: i32,
    pub references: i32,
}

/// VA 006121c0: レコード列を順に辿り、各参照を 1 減らし 0 になったら破棄シームを呼ぶ。
/// レコードの stride と object フィールド位置は列の表現に吸収した (シーム)。
pub fn release_records_006121c0(
    records: &mut [Option<&mut RefObj>],
    mut destroy: impl FnMut(&mut RefObj),
) {
    for rec in records.iter_mut() {
        if let Some(obj) = rec.as_deref_mut() {
            obj.references -= 1;
            if obj.references == 0 {
                destroy(obj);
            }
        }
    }
}

/// VA 006138b0 / 00611910 の対象フィールド群。
#[derive(Debug)]
pub struct DescribeOwner {
    pub f34: i32,
    pub f38: i32,
    pub f3c: i32,
    pub f40: i32,
}

/// VA 006138b0: 書式化シームへ (f34, f38, f3c) を渡し常に true。書式文字列はシーム側。
pub fn describe_006138b0(owner: &DescribeOwner, format: impl FnOnce(i32, i32, i32)) -> bool {
    format(owner.f34, owner.f38, owner.f3c);
    true
}

/// VA 00611910: 書式化シームへ (f38, f3c, f40) を渡し常に true。書式文字列はシーム側。
pub fn describe_00611910(owner: &DescribeOwner, format: impl FnOnce(i32, i32, i32)) -> bool {
    format(owner.f38, owner.f3c, owner.f40);
    true
}

/// VA 00610450 の対象。
#[derive(Debug)]
pub struct LodTask {
    pub block_x: i32,
    pub block_y: i32,
    pub level: i32,
}

/// VA 00610450: 書式化シームへ (block_x, block_y, level) を渡し常に true。
pub fn describe_00610450(task: &LodTask, format: impl FnOnce(i32, i32, i32)) -> bool {
    format(task.block_x, task.block_y, task.level);
    true
}

/// VA 00611ec0 のアイテム。
#[derive(Debug)]
pub struct Item00611ec0 {
    pub index: i32,
    pub selected: bool,
}

/// VA 00611ec0: マップ検索シームがヒットしたら、その item の selected を落とし、
/// 続けて items[item.index] の selected も落とす。
pub fn unselect_00611ec0(
    items: &mut [Item00611ec0],
    key: u32,
    lookup: impl FnOnce(u32) -> Option<usize>,
) {
    if let Some(found) = lookup(key) {
        items[found].selected = false;
        let index = items[found].index as usize;
        items[index].selected = false;
    }
}

/// VA 00610520 のリスト要素が指すアイテム (リンク辿りは列順で表現するシーム)。
pub struct ClearItem<'a> {
    pub skipped: bool,
    pub target: Option<&'a mut u32>,
}

/// VA 00610520: リストを辿り、item があり skipped でなく object があれば値を 0 にする。
/// 原典の object->link->value->value の 3 段辿りは target シームに吸収した。
pub fn clear_global_entries_00610520(nodes: &mut [Option<ClearItem>]) {
    for node in nodes.iter_mut() {
        if let Some(item) = node {
            if !item.skipped {
                if let Some(v) = item.target.as_deref_mut() {
                    *v = 0;
                }
            }
        }
    }
}

/// VA 00611370 の対象: 4 つのスマートポインタ (トークンで表現) と active。
#[derive(Debug)]
pub struct ClearOwner {
    pub first: Option<i32>,
    pub second: Option<i32>,
    pub third: Option<i32>,
    pub fourth: Option<i32>,
    pub active: bool,
}

/// VA 00611370: second か first があるときだけ登録/減数/分離/リセットを行い、
/// 分離は second, first, third の順、リセットは second, first, third, fourth の順。
/// 最後に必ず active=false。登録・大域減数・分離・参照減数はシーム。
pub fn owner_clear_00611370(
    owner: &mut ClearOwner,
    mut hook: impl FnMut(&'static str, i32),
    mut reset: impl FnMut(i32),
) {
    if owner.second.is_some() || owner.first.is_some() {
        hook("register", 0);
        hook("counter_dec", 0);
        hook("detach", owner.second.unwrap_or(-1));
        hook("detach", owner.first.unwrap_or(-1));
        hook("detach", owner.third.unwrap_or(-1));
        if let Some(v) = owner.second {
            reset(v);
        }
        owner.second = None;
        if let Some(v) = owner.first {
            reset(v);
        }
        owner.first = None;
        if let Some(v) = owner.third {
            reset(v);
        }
        owner.third = None;
        if let Some(v) = owner.fourth {
            reset(v);
        }
        owner.fourth = None;
    }
    owner.active = false;
}
