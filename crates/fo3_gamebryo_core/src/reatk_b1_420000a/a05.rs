//! a05: 位置からのセル取得・エントリ消費・LOD・要素パージ・
//! エントリ取得・セル検証・アイテム更新の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a05.rs

#[cfg(test)]
#[path = "a05_tests.rs"]
mod tests;

// ================= 0x00434880 =================
/// 位置からのセル取得（0x00434880）: キャッシュがあればそれを返し、
/// 無ければ (int)x>>12, (int)y>>12 で取得（シーム）し、型が 5,6 の
/// ときだけセルを返し、2,3,4 やその他は 0。
pub fn cell_by_pos(
    cached: Option<u32>,
    x: f32,
    y: f32,
    get: &mut dyn FnMut(i32, i32) -> Option<(u32, u8)>,
) -> u32 {
    if let Some(c) = cached {
        return c;
    }
    if let Some((cell, t)) = get((x as i32) >> 12, (y as i32) >> 12) {
        match t {
            2 | 3 | 4 => return 0,
            5 | 6 => return cell,
            _ => {}
        }
    }
    0
}

// ================= 0x00429980 =================
/// 消費対象エントリノード。
#[derive(Clone, Debug, PartialEq)]
pub struct EntryNode {
    /// 名前。
    pub name: Option<String>,
    /// 次ノードの添字。
    pub next: Option<usize>,
}

/// エントリ消費（0x00429980）: ノードを辿り、名前があればパスを
/// （ディレクトリがあれば連結して）作って呼び（シーム）、名前を
/// 解放し、次のノードがあればその中身を現在へ移して次を破棄・
/// 解放し、無ければ名前を空にする。名前が無ければ次へ進む。
/// 解放・破棄はイベント（シーム）で表す。
pub fn consume_entries(
    arena: &mut Vec<EntryNode>,
    head: usize,
    dir: Option<&str>,
    call: &mut dyn FnMut(&str),
    event: &mut dyn FnMut(&str),
) {
    let mut node = head;
    loop {
        if node >= arena.len() {
            break;
        }
        let name = arena[node].name.clone();
        match name {
            Some(name) => {
                let path = match dir {
                    Some(d) => format!("{d}{name}"),
                    None => name,
                };
                call(&path);
                event("free-name");
                let next = arena[node].next;
                match next {
                    Some(n) => {
                        let next_next = arena[n].next;
                        let next_name = arena[n].name.take();
                        arena[node].next = next_next;
                        arena[node].name = next_name;
                        arena[n].next = None;
                        event("destroy-next");
                        event("free-next");
                    }
                    None => {
                        arena[node].name = None;
                    }
                }
            }
            None => match arena[node].next {
                Some(n) => node = n,
                None => break,
            },
        }
    }
}

// ================= キュー読み込み (0x0042fb60) =================
/// キュー読み込み（0x0042fb60）: スコープ文脈（呼び出し側シーム
/// 前提）の下で、結果を取得（シーム）し、無ければ管理者から生成
/// （シーム）する。結果があれば管理者読み込み・結果処理・大域生成
/// （シーム）を順に行う。その後常に対象キュー追加と後処理
/// （シーム）を行う。
#[allow(clippy::too_many_arguments)]
pub fn queued_load(
    obj: u32,
    mgr: u32,
    byte: u8,
    get_res: &mut dyn FnMut(u32) -> u32,
    create_res: &mut dyn FnMut(u32, u32) -> u32,
    mgr_load: &mut dyn FnMut(u32, u32),
    res_process: &mut dyn FnMut(u32, u8),
    global_create: &mut dyn FnMut(u32, u8),
    global_queue: &mut dyn FnMut(u32, u8, u32),
    finish: &mut dyn FnMut(),
) {
    let mut r = get_res(obj);
    if r == 0 {
        r = create_res(mgr, obj);
    }
    if r != 0 {
        mgr_load(obj, r);
        res_process(r, byte);
        global_create(mgr, byte);
    }
    global_queue(mgr, byte, obj);
    finish();
}

// ================= 0x00433c10 =================
/// LOD キャッシュ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LodCache {
    /// キャッシュ済みセル id。
    pub cell: u32,
    /// キャッシュ済み値。
    pub value: i32,
}

/// LOD レベル（0x00433c10）: 同じセルならキャッシュを返す。座標を
/// 求め（内部フラグなら中心、位置があれば位置換算、無ければ原点
/// 換算）、ずれの大きい方から距離を作り、段階表で値を決めて
/// キャッシュする。段階表に無い場合は前回値を保持する。
#[allow(clippy::too_many_arguments)]
pub fn lod_level(
    cache: &mut LodCache,
    cell: u32,
    interior: bool,
    cell_xy: (i32, i32),
    pos: Option<(f32, f32)>,
    origin: (i32, i32),
    dimension: u32,
) -> i32 {
    if cache.cell == cell {
        return cache.value;
    }
    let half = (dimension >> 1) as i32;
    let (x, y);
    if interior {
        x = half;
        y = half;
    } else if let Some(p) = pos {
        x = cell_xy.0 + (half - ((p.0 as i32) >> 12));
        y = cell_xy.1 + (half - ((p.1 as i32) >> 12));
    } else {
        x = cell_xy.0 + (half - origin.0);
        y = cell_xy.1 + (half - origin.1);
    }
    let dx = x - half;
    let dy = y - half;
    let dist: u8 = if dx > dy {
        ((dx.abs() + 1) * 10) as u8
    } else {
        ((dy.abs() + 1) * 10) as u8
    };
    let step: u8 = 20;
    let lod = if dist > step { step * 2 } else { step };
    match lod {
        10 => cache.value = 0,
        20 => cache.value = 1,
        30 => cache.value = 2,
        40 => cache.value = 3,
        50 => cache.value = 4,
        _ => {}
    }
    cache.cell = cell;
    cache.value
}

// ================= 0x00433630 =================
/// 要素パージ（0x00433630）: 全要素を走査し、保護対象（フラグあり
/// かつ中心要素と一致）を除き、述語（シーム）が偽の要素を管理者へ
/// 渡して（シーム）空にし、数を数える。
pub fn purge_elems(
    elems: &mut [u32],
    count: usize,
    flag: bool,
    center: u32,
    keep: &mut dyn FnMut(u32) -> bool,
    purge: &mut dyn FnMut(u32),
) -> i32 {
    let mut removed = 0i32;
    let mut i = 0usize;
    while i < count {
        if elems[i] != 0 {
            if !(flag && center != 0 && elems[i] == center) {
                if !keep(elems[i]) {
                    purge(elems[i]);
                    elems[i] = 0;
                    removed += 1;
                }
            }
        }
        i += 1;
    }
    removed
}

// ================= 0x00434470 =================
/// エントリ取得（0x00434470）: count 以下なら 0、そうでなければ要素。
pub fn get_entry(entries: &[u32], count: u16, index: u32) -> u32 {
    if (count as u32) <= index {
        return 0;
    }
    entries[index as usize]
}

// ================= 0x00434c20 =================
/// セル検証（0x00434c20）: ワールドが無ければ false。全スロットを
/// 走査し、スロットがあればセル（無ければワールドから取得し、
/// 得られなければ false）を配列内検索し、無ければ false。
/// 全て見つかれば true。
#[allow(clippy::too_many_arguments)]
pub fn verify_cells(
    has_world: bool,
    origin_x: i32,
    origin_y: i32,
    dimension: u32,
    cells: &[u32],
    cell_count: u32,
    slot: &mut dyn FnMut(u32, u32) -> Option<Option<u32>>,
    world_get: &mut dyn FnMut(i32, i32) -> u32,
) -> bool {
    if !has_world {
        return false;
    }
    let half = (dimension >> 1) as i32;
    let x0 = origin_x - half;
    let y0 = origin_y - half;
    for row in 0..dimension {
        for col in 0..dimension {
            if let Some(slot_value) = slot(row, col) {
                let mut cell = slot_value.unwrap_or(0);
                if cell == 0 {
                    cell = world_get(row as i32 + x0, col as i32 + y0);
                    if cell == 0 {
                        return false;
                    }
                }
                let mut index = 0u32;
                loop {
                    if index >= cell_count {
                        return false;
                    }
                    if cells[index as usize] == cell {
                        break;
                    }
                    index += 1;
                }
            }
        }
    }
    true
}

// ================= 0x00434190 =================
/// アイテム更新（0x00434190）: 全セルを走査し、セルがあればその
/// アイテム（シーム）を見て、次要素がありそのフィールドが非ゼロ
/// なら、アイテムを再取得して更新（シーム）する。
pub fn refresh_items(
    dimension: u32,
    lookup: &mut dyn FnMut(u32, u32) -> Option<u32>,
    item_of: &mut dyn FnMut(u32) -> Option<(u32, Option<u32>)>,
    next_field: &mut dyn FnMut(u32) -> Option<i32>,
    call: &mut dyn FnMut(u32),
) {
    for i in 0..dimension {
        for j in 0..dimension {
            if let Some(cell) = lookup(i, j) {
                if let Some((_, next)) = item_of(cell) {
                    if let Some(n) = next {
                        if let Some(f) = next_field(n) {
                            if f != 0 {
                                if let Some((item2, _)) = item_of(cell) {
                                    call(item2);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
