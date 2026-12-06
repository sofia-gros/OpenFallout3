//! m05: 0x0046de00, 0x004710f0, 0x00479b50, 0x0047b5a0, 0x0047b650,
//! 0x0046b790, 0x00474b30, 0x0047b7b0 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

// ---------- 0x0046de00 ----------

/// 0x0046de00 の生成 seam 群。
pub trait ObjFactory {
    /// オブジェクト生成。
    fn create(&mut self) -> usize;
    /// 値の設定呼び出し。
    fn set_value(&mut self, id: usize, v: i32);
    /// 位置の設定呼び出し。
    fn set_pos(&mut self, id: usize, p: [f32; 3]);
    /// フィールド 04 の設定。
    fn set_field04(&mut self, id: usize, v: i32);
}

/// 0x0046de00: 生成→値設定→位置を係数倍（倍精度で掛けて単精度化）して設定→
/// フィールド 04 に 1 を書く。係数は未同定の倍精度グローバル定数の seam。
pub fn create_positioned<F: ObjFactory>(
    f: &mut F,
    pos: [f32; 3],
    value: i32,
    half_factor: f64,
) -> usize {
    let id = f.create();
    f.set_value(id, value);
    let half = [
        (pos[0] as f64 * half_factor) as f32,
        (pos[1] as f64 * half_factor) as f32,
        (pos[2] as f64 * half_factor) as f32,
    ];
    f.set_pos(id, half);
    f.set_field04(id, 1);
    id
}

// ---------- 0x004710f0 ----------

/// 0x004710f0: out が 0 のときだけ、スロットのハンドルが 0 でも -1 でも
/// なければ解決 seam を呼ぶ。
pub fn lookup_slot(
    handles: &[i32],
    out: &mut i32,
    index: usize,
    resolve: &mut dyn FnMut(&mut i32, usize),
) {
    if *out == 0 {
        let handle = handles[index];
        if handle != 0 && handle != -1 {
            resolve(out, index);
        }
    }
}

// ---------- 0x00479b50 ----------

/// 0x00479b50 のピック対象。カウンタブロックへの参照を持つ。
pub struct PickObj {
    /// カウンタブロック id。
    pub counter: Option<usize>,
}

/// 0x00479b50 の外部操作 seam 群。
pub trait PickOps {
    /// カウンタ（ブロック+1 の位置）を減らし、新しい値を返す。
    fn dec_counter(&mut self, id: usize) -> i64;
    /// カウント 0 での解放呼び出し。
    fn release_counter(&mut self, id: usize);
    /// 事前ピック呼び出し（原典は零点2つと false で呼ぶ）。
    fn perform_pick(&mut self);
    /// 本体のピック実装呼び出し。
    fn pick_impl(&mut self, a2: i32, a3: i32, a4: f32, a5: i32) -> i8;
}

/// 0x00479b50: 対象・a5・a4 が全て有効なときだけ処理する。a6 が 0 でなければ
/// カウンタを減らし（0 で解放、参照はクリア）、事前ピックを呼ぶ。
/// 最後に本体ピックの結果を返す。それ以外は 0。
pub fn do_pick<O: PickOps>(
    ops: &mut O,
    pick: Option<&mut PickObj>,
    a2: i32,
    a3: i32,
    a4: f32,
    a5: i32,
    a6: i8,
) -> i8 {
    let mut result = 0i8;
    if let Some(p) = pick {
        if a5 != 0 && a4 != 0.0 {
            if a6 != result {
                if let Some(v) = p.counter.take() {
                    if ops.dec_counter(v) == 0 {
                        ops.release_counter(v);
                    }
                }
                ops.perform_pick();
            }
            result = ops.pick_impl(a2, a3, a4, a5);
        }
    }
    result
}

// ---------- 0x0047b5a0 / 0x0047b650 共通の境界判定 ----------

/// 境界セルでの更新可否を原典の順序で計算する。
fn border_update(x: u32, y: u32, size: u32, flag: bool) -> bool {
    let mut update = true;
    let last = size - 1;
    if x == 0 || y == 0 || x == last || y == last {
        if (x ^ y) & 1 == 1 {
            update = false;
        }
        if flag {
            update = !update;
        }
    }
    update
}

// ---------- 0x0047b5a0 ----------

/// 0x0047b5a0 のセル seam。
pub trait GridCellU {
    /// 更新呼び出し（off は更新しない場合に真）。
    fn update(&mut self, t: f32, off: bool);
}

/// 0x0047b5a0: 事前呼び出しの後、グローバルフラグを反転し、全セルへ
/// （更新しない場合に off=true で）更新を呼ぶ。
pub fn update_grid_alternating<C: GridCellU>(
    cells: &mut [Option<C>],
    width: u32,
    t: f32,
    flag: &mut bool,
    pre: &mut dyn FnMut(f32),
) {
    pre(t);
    let size = width;
    *flag = !*flag;
    for x in 0..size {
        for y in 0..size {
            let update = border_update(x, y, size, *flag);
            let idx = (x * size + y) as usize;
            if let Some(cell) = cells[idx].as_mut() {
                cell.update(t, !update);
            }
        }
    }
}

// ---------- 0x0047b650 ----------

/// 0x0047b650 のセル seam。
pub trait GridCellV {
    /// 更新呼び出し。
    fn update(&mut self);
}

/// 0x0047b650: グローバルフラグを反転し、更新可のセルだけ更新を呼ぶ。
/// （0x0047b5a0 とは別グローバル・別 VA。）
pub fn update_grid_gated<C: GridCellV>(cells: &mut [Option<C>], width: u32, flag: &mut bool) {
    let size = width;
    *flag = !*flag;
    for x in 0..size {
        for y in 0..size {
            let update = border_update(x, y, size, *flag);
            if update {
                let idx = (x * size + y) as usize;
                if let Some(cell) = cells[idx].as_mut() {
                    cell.update();
                }
            }
        }
    }
}

// ---------- 0x0046b790 ----------

/// 0x0046b790 のリストノード。
pub struct ListNodeB {
    /// アイテム id。
    pub data: Option<usize>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// 0x0046b790 のテーブル操作 seam 群。
pub trait ResetOps {
    /// テーブル取得（原典は2回呼ばれる）。
    fn get_table(&mut self) -> usize;
    /// 文字列テーブルの再初期化呼び出し。
    fn reset_strings(&mut self, table: usize);
    /// リスト破棄呼び出し。
    fn destroy_list(&mut self, table: usize);
}

/// アイテム操作 seam 群。
pub trait ItemOps {
    /// アイテム処理呼び出し。
    fn process(&mut self, id: usize);
    /// アイテム解放呼び出し。
    fn free(&mut self, id: usize);
}

/// 0x0046b790: カウンタ4つを 0 にし、文字列テーブルを再初期化し、
/// リストを辿って（取得は要素読み取りと前進が一体）処理＋解放し、
/// 最後にリストを破棄する。
pub fn reset_all<G: ResetOps, I: ItemOps>(
    g: &mut G,
    items: &mut I,
    nodes: &[ListNodeB],
    head: Option<usize>,
    counters: &mut [i32; 4],
) {
    counters[0] = 0;
    counters[1] = 0;
    counters[2] = 0;
    counters[3] = 0;
    let t1 = g.get_table();
    g.reset_strings(t1);
    let t2 = g.get_table();
    let mut position = head;
    while let Some(n) = position {
        let item = nodes[n].data;
        position = nodes[n].next;
        if let Some(it) = item {
            items.process(it);
            items.free(it);
        }
    }
    g.destroy_list(t2);
}

// ---------- 0x00474b30 ----------

/// 0x00474b30: メモリ配列上の連鎖探索。ノードは [値添字, 次添字] の2ワード、
/// 0 が null。まずキー（mem[値] == key）に一致する値を探し、見つかれば
/// その次のワードから [値, 次] の組を辿って mem[値+1] == 1 の値を返す。
pub fn search_chain(mem: &[i32], start: usize, key: i32) -> Option<usize> {
    let mut found: Option<usize> = None;
    let mut current = Some(start);
    while let Some(cur) = current {
        if found.is_some() {
            break;
        }
        let next = mem[cur + 1];
        let value = mem[cur];
        if next == 0 && value == 0 {
            break;
        }
        if value != 0 && mem[value as usize] == key {
            found = Some(value as usize);
        }
        current = if next == 0 { None } else { Some(next as usize) };
    }
    let mut result = None;
    if let Some(f) = found {
        let mut entry = f + 1;
        loop {
            if entry == 0 {
                break;
            }
            let next = mem[entry + 1];
            let value = mem[entry];
            if next == 0 && value == 0 {
                break;
            }
            if value != 0 && mem[value as usize + 1] == 1 {
                result = Some(value as usize);
            }
            entry = next as usize;
            if result.is_some() {
                break;
            }
        }
    }
    result
}

// ---------- 0x0047b7b0 ----------

/// 0x0047b7b0: 所有者が無ければ空、あれば index 番目のエントリを返す。
pub fn get_entry(holder: Option<&[Option<usize>; 4]>, index: usize) -> Option<usize> {
    match holder {
        Some(h) => h[index],
        None => None,
    }
}
