//! B101: パックファイル読み込み補助群 (台帳 G031、VA 00a46xxx 帯)。
//! 未モデル化 callee は名前つきシーム (クロージャ引数) として分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::{str_eq, HkArr};

/// VA 00a46000: 要素配列の index 番目への参照位置を返す (モデルでは添字を返す)。
pub fn elem_at(index: i32) -> i32 {
    index
}

/// VA 00a46010: レコード表を先頭から文字列比較し、一致した添字、なければ -1。
pub fn search_record(records: &[&str], key: &str) -> i32 {
    for (index, rec) in records.iter().enumerate() {
        if str_eq(rec, key) {
            return index as i32;
        }
    }
    -1
}

/// 範囲モデル (VA 00a46060)。
#[derive(Clone, Copy, Debug, Default)]
pub struct RangePair {
    pub low: i32,
    pub high: i32,
}

/// VA 00a46060: low/high 両方が非負なら set_bounds を呼び、そうでなければ
/// report_error の戻り値を set_error_code (set_bounds スロット流用) へ渡す。
pub fn apply_range(
    range: &RangePair,
    set_bounds: &mut dyn FnMut(i32, i32),
    report_error: &mut dyn FnMut() -> i32,
    set_error_code: &mut dyn FnMut(i32),
) {
    if range.low >= 0 && range.high >= 0 {
        set_bounds(range.low, range.high);
        return;
    }
    let code = report_error();
    set_error_code(code);
}

/// VA 00a460a0: セル座標が両方非負なら get_at の結果、そうでなければ None。
pub fn grid_get<T: Copy>(
    cell_x: i32,
    cell_y: i32,
    get_at: &mut dyn FnMut(i32, i32) -> Option<T>,
) -> Option<T> {
    if cell_x >= 0 && cell_y >= 0 {
        return get_at(cell_x, cell_y);
    }
    None
}

/// ペア配列の要素 (VA 00a460c0)。
#[derive(Clone, Copy, Debug, Default)]
pub struct PairItem {
    pub ptr_key: i32,
    pub klass: i32,
}

/// VA 00a460c0: 各要素について sub 仮想呼び出しで key を更新し、key==0 なら
/// 要素を詰めて削除、そうでなければ型登録シームを呼び、条件成立時は
/// ハッシュ引き→target 解決で klass を差し替えて再登録する。戻り値は常に 0。
#[allow(clippy::too_many_arguments)]
pub fn process_pairs(
    arr: &mut HkArr<PairItem>,
    sub_update: &mut dyn FnMut(&mut PairItem),
    register: &mut dyn FnMut(i32),
    has_bool: &mut dyn FnMut(i32) -> bool,
    hash_lookup: &mut dyn FnMut(i32) -> i32,
    target_resolve: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let mut i = 0i32;
    if arr.size() > 0 {
        loop {
            let mut item = arr.data[i as usize];
            sub_update(&mut item);
            arr.data[i as usize] = item;
            let key = item.ptr_key;
            if key != 0 {
                register(item.klass);
                if has_bool(item.klass) {
                    let k = hash_lookup(key);
                    let new_klass = target_resolve(k);
                    arr.data[i as usize].klass = new_klass;
                    register(new_klass);
                }
                i += 1;
            } else {
                arr.data.remove(i as usize);
            }
            if i >= arr.size() {
                break;
            }
        }
    }
    0
}

/// VA 00a461a0: テーブル要素が非ゼロなら +offset、ゼロなら None。
pub fn table_offset(table: &[i32], index: i32, offset: i32) -> Option<i32> {
    let v = table[index as usize];
    if v != 0 {
        return Some(v + offset);
    }
    None
}

/// VA 00a461c0: sub があればそのハッシュ引き結果、なければ grid_get へ委譲する。
pub fn sub_or_grid(
    sub: Option<(i32, &mut dyn FnMut(i32) -> i32)>,
    grid: &mut dyn FnMut() -> i32,
) -> i32 {
    match sub {
        Some((key, lookup)) => lookup(key),
        None => grid(),
    }
}

/// 修正候補 (section, offset) の組 (VA 00a461e0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixupSlot {
    pub object: i32,
    pub section: i32,
    pub offset: i32,
}

/// VA 00a461e0 (旧版経路): (section, offset) ワード列を 2 ワードずつ読み、
/// section==-1 で終了、解決できたものだけを output へ追加する。
pub fn collect_local_fixups(
    words: &[i32],
    resolve: &mut dyn FnMut(i32, i32) -> Option<i32>,
    output: &mut Vec<FixupSlot>,
) {
    let count = words.len() as i32;
    let mut i = 0;
    while i < count {
        let section = words[i as usize];
        if section == -1 {
            return;
        }
        let offset = words[(i + 1) as usize];
        if let Some(object) = resolve(section, offset) {
            output.push(FixupSlot { object, section, offset });
        }
        i += 2;
    }
}

/// VA 00a461e0 (新版経路の 1 セクション分): 仮想 fixup を 3 ワードずつ読み、
/// 名前が対象名と一致するものだけを output へ追加する。
pub fn collect_virtual_fixups(
    data_base: i32,
    fixups: &[i32],
    target_name: &str,
    resolve_name: &mut dyn FnMut(i32, i32) -> String,
    output: &mut Vec<FixupSlot>,
) {
    let mut i = 0;
    while i < fixups.len() {
        let source_offset = fixups[i];
        if source_offset != -1 {
            let destination_section = fixups[i + 1];
            let destination_offset = fixups[i + 2];
            let name = resolve_name(destination_section, destination_offset);
            if str_eq(&name, target_name) {
                output.push(FixupSlot {
                    object: data_base + source_offset,
                    section: destination_section,
                    offset: destination_offset,
                });
            }
        }
        i += 3;
    }
}

/// ストリームモデル (VA 00a46420)。
pub struct StreamModel {
    pub ok: bool,
    pub pos: i32,
    pub read_ok: bool,
}

/// VA 00a46420: ヘッダ読み込み。stream が ok なら位置を記録し、
/// 0x40 バイト読めてマジックが一致すれば 0、そうでなければ 1。
/// 期待マジックはシーム値で受ける (実バイト列はバイナリ側の定数)。
pub fn read_header(
    stream: &StreamModel,
    header_magic: Option<[u8; 2]>,
    expected_magic: [u8; 2],
    stream_offset: &mut i32,
    has_header: &mut bool,
) -> i32 {
    *stream_offset = if stream.ok { stream.pos } else { 0 };
    if stream.read_ok {
        if let Some(magic) = header_magic {
            if magic[0] == expected_magic[0] && magic[1] == expected_magic[1] {
                *has_header = true;
                return 0;
            }
        }
    }
    *has_header = false;
    1
}

/// VA 00a46520 の所有者モデル。
#[derive(Default)]
pub struct SectionLoader {
    pub count: i32,
    pub kind_flag: i32,
    pub buf: i32,
    pub offsets: HkArr<i32>,
}

/// VA 00a46520: バッファを確保 (確保自体はシーム) し、count*48 バイト読めたら
/// offsets を count まで伸ばして不足分を 0 で埋め、kind<4 なら区間修正を呼ぶ。
pub fn load_section_data(
    o: &mut SectionLoader,
    read: &mut dyn FnMut(i32) -> bool,
    fix_offsets: &mut dyn FnMut(i32, i32),
) -> i32 {
    let n = o.count * 48;
    if read(n) {
        let c = o.count;
        let old = o.offsets.size();
        if c > old {
            o.offsets.grow_for(c);
            for _ in old..c {
                o.offsets.data.push(0);
            }
        }
        o.offsets.truncate_to(c);
        if o.kind_flag < 4 {
            fix_offsets(o.buf, o.count);
        }
        return 0;
    }
    1
}

/// VA 00a46620: 値と一致する要素を末尾要素で置換して削除し、解放シームを呼ぶ。
pub fn remove_value(data: &mut Vec<i32>, value: i32, free: &mut dyn FnMut(i32)) {
    let count = data.len();
    let mut i = 0usize;
    if i < count {
        loop {
            if data[i] == value {
                let last = data.len() - 1;
                data[i] = data[last];
                data.truncate(last);
                free(value);
                return;
            }
            i += 1;
            if i >= count {
                break;
            }
        }
    }
}

/// VA 00a46670: ハッシュ添字からエントリを引き、コールバックがあれば呼ぶ。
/// エントリ配列は (値, コールバック有無) のモデルで受ける。
pub fn dispatch_entry(
    entries: &[(i32, bool)],
    base_index: i32,
    n: i32,
    param: i32,
    callback: &mut dyn FnMut(i32),
    cleanup: &mut dyn FnMut(i32),
) {
    let index = base_index + n;
    let (_, has_cb) = entries[(index + 1) as usize];
    if has_cb {
        callback(param);
    }
    cleanup(n);
}

/// VA 00a46850: 先頭ペアを登録し、未訪問の key を持つ要素は解決して訪問済みに、
/// そうでない要素は詰めて削除する。戻り値は常に 0。
pub fn process_visited_pairs(
    list: &mut Vec<(i32, i32)>,
    first: i32,
    second: i32,
    push_pair: &mut dyn FnMut(i32, i32),
    visited: &mut Vec<i32>,
    is_visited: &mut dyn FnMut(i32) -> bool,
    resolve: &mut dyn FnMut(i32, i32) -> i32,
    register: &mut dyn FnMut(i32),
) -> i32 {
    push_pair(first, second);
    visited.push(first);
    let mut i = 0usize;
    while i < list.len() {
        let (key, second_v) = list[i];
        if key != 0 && !is_visited(key) {
            let resolved = resolve(key, second_v);
            list[i].1 = resolved;
            visited.push(key);
            register(resolved);
            i += 1;
        } else {
            list.remove(i);
        }
    }
    0
}
