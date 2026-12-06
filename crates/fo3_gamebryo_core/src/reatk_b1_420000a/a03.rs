//! a03: 地面データ・数リスト・ファイル走査・スロット並替・名前登録・
//! プロセス振分・遅延ディスパッチ・螺旋検索・グリッド圧縮の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a03.rs

#[cfg(test)]
#[path = "a03_tests.rs"]
mod tests;

// ================= 0x00435b30 =================
/// 地面データ取得（0x00435b30）: セル座標変換（a02 と共通トレース）
/// の後、セルがあり状態が 2..=6 なら地面データ（シーム）を返し、
/// 他は 0。
pub fn land_data(
    position: [f32; 3],
    get_cell: &mut dyn FnMut(i32, i32) -> Option<u8>,
    query: &mut dyn FnMut(&[f32; 3]) -> u32,
) -> u32 {
    let mut cx = position[0] as i32;
    let mut cy = position[1] as i32;
    if cx % 4096 == 0 && (position[0] as f64) < cx as f64 {
        cx -= 1;
    }
    if cy % 4096 == 0 && (position[1] as f64) < cy as f64 {
        cy -= 1;
    }
    if let Some(state) = get_cell(cx >> 12, cy >> 12) {
        if (2..=6).contains(&state) {
            return query(&position);
        }
    }
    0
}

// ================= 0x004375f0 =================
/// 数リストへの加算（0x004375f0）: 先頭から走査しキーが一致すれば
/// その数へ加算して戻る。無ければ新規エントリを先頭へ挿す
/// （共有リストの先頭挿入トレース）。
pub fn count_list_add(list: &mut Vec<(u32, i16)>, key: u32, count: i16) {
    for entry in list.iter_mut() {
        if entry.0 == key {
            entry.1 += count;
            return;
        }
    }
    list.insert(0, (key, count));
}

// ================= 0x0043c020 =================
/// ファイル走査（0x0043c020）: 開く（シーム、失敗なら何もしない）。
/// サイズが 0 でなければ読み（シーム）、読み切れてサイズが 15 より
/// 大きければ "NiRawImageData" の出現を先頭から探し、見つけたら
/// 報告（シーム）して止める。
pub fn scan_file(
    path: &str,
    open_read: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    report: &mut dyn FnMut(&str),
) {
    let data = match open_read(path) {
        Some(d) => d,
        None => return,
    };
    let size = data.len();
    if size > 15 {
        let marker = b"NiRawImageData";
        for index in 0..(size - 15) {
            if &data[index..index + marker.len()] == marker {
                report(path);
                break;
            }
        }
    }
}

// ================= 0x0043cd60 =================
/// リスト走査（0x0043cd60）: ノード順に、アイテムが 0 なら止め、
/// 述語（シーム）が真のアイテムへ引数つきで呼ぶ（シーム）。
pub fn list_for_each(
    items: &[u32],
    arg: u32,
    pred: &mut dyn FnMut(u32) -> bool,
    call: &mut dyn FnMut(u32, u32),
) {
    for &item in items {
        if item == 0 {
            break;
        }
        if pred(item) {
            call(item, arg);
        }
    }
}

// ================= 0x00430290 =================
/// TLS 呼び出し（0x00430290）: データを取得（無ければ生成）し、
/// 4 引数で呼んで結果を返す。a02::tls_forward の戻り値版トレース。
pub fn tls_call(
    get: &mut dyn FnMut() -> u32,
    create: &mut dyn FnMut() -> u32,
    call: &mut dyn FnMut(u32, i32, i32, i32, i32) -> i32,
    args: (i32, i32, i32, i32),
) -> i32 {
    let mut data = get();
    if data == 0 {
        data = create();
    }
    call(data, args.0, args.1, args.2, args.3)
}

// ================= 0x00433790 =================
/// スロット並替（0x00433790）: アイテムが無ければ戻る。先頭から
/// count-1 の範囲で探し、見つかれば後続の type 6（シーム判定）を
/// 詰めてその位置へアイテムを置く。途中で空スロットに当たれば戻る。
pub fn slot_reorder(slots: &mut [u32], count: i32, item: u32, type_of: &mut dyn FnMut(u32) -> u8) {
    if item == 0 {
        return;
    }
    let last = count - 1;
    let mut i = 0i32;
    while i < last {
        let current = slots[i as usize];
        if item == current {
            let mut j = i;
            while j < last {
                let next = slots[(j + 1) as usize];
                if next == 0 || type_of(next) != 6 {
                    break;
                }
                slots[j as usize] = next;
                j += 1;
            }
            slots[j as usize] = item;
            return;
        }
        if current == 0 {
            return;
        }
        i += 1;
    }
}

// ================= 0x00438420 =================
/// グリッド模様（0x00438420）: 大域寸法が 5 でなければ戻る。
/// count×count の各セルへ、フラグがあれば中央 (2,2) のみ 1 で他 0、
/// 無ければ表の値を設定（シーム）する。
pub fn grid_pattern(
    dimension: u32,
    count: u32,
    flag: bool,
    table: &[u8; 25],
    set: &mut dyn FnMut(u32, u32, u8),
) {
    if dimension != 5 {
        return;
    }
    for i in 0..count {
        for j in 0..count {
            let mut val = 0u8;
            if flag {
                if i == 2 && j == 2 {
                    val = 1;
                }
            } else {
                val = table[(i * 5 + j) as usize];
            }
            set(i, j, val);
        }
    }
}

// ================= 0x00439030 =================
/// 名前登録の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NameRegistry {
    /// 登録済みフラグ。
    pub done: bool,
}

/// 名前一括登録（0x00439030）: 済みなら戻る。スコープ文脈（呼び出し
/// 側シーム前提）の下で、最初の名前は空でも済みフラグを立て、空で
/// なければ検索（シーム）したエントリを登録（シーム）する。残り
/// 7 名前は空でないものだけ登録する。
pub fn register_names(
    st: &mut NameRegistry,
    names: [&str; 8],
    lookup: &mut dyn FnMut(&str) -> u32,
    add: &mut dyn FnMut(u32),
) {
    if st.done {
        return;
    }
    let first = names[0];
    if !first.is_empty() {
        st.done = true;
        let entry = lookup(first);
        add(entry);
    } else {
        st.done = true;
    }
    for name in &names[1..] {
        if !name.is_empty() {
            let entry = lookup(name);
            add(entry);
        }
    }
}

// ================= スコープハンドル (0x0042cb60) =================
/// 8 引数版スコープハンドル経由の呼び出し（0x0042cb60）。トレースは
/// a02 のスコープハンドルと同一（取得→終了時に減数→0 で破棄）。
pub fn scoped_handle8(
    args: (i32, i32, i32, i32, i32, i32, i32, i32),
    fill: &mut dyn FnMut((i32, i32, i32, i32, i32, i32, i32, i32)) -> u32,
    dec: &mut dyn FnMut(u32) -> i32,
    delete: &mut dyn FnMut(u32),
) {
    let obj = fill(args);
    if obj != 0 && dec(obj) == 0 {
        delete(obj);
    }
}

