//! B061 staging系（G351）: 連結リスト走査、状態バイト列の書き換え、
//! 期限切れエントリ除去、二分探索、蓄積構造体、最大内積探索、
//! リンクノード解決、メッシュ複写の中核計算。

/// 連結リストのノード（次ノードは添字、無効は usize::MAX）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListNode {
    /// 次ノード添字。
    pub next: usize,
    /// キー。
    pub key: i32,
    /// 値。
    pub value: i16,
    /// 汎用数値フィールド（最大値探索などで使う）。
    pub field: i32,
    /// 浮動小数フィールド列（ノードごとの書込先）。
    pub floats: [f32; 4],
}

/// キーで連結リストを辿り値（short）を返す（G351:316）。無ければ0。
pub fn linked_list_lookup(nodes: &[ListNode], head: usize) -> impl Fn(i32) -> i16 + '_ {
    move |key| {
        let mut p = head;
        while p != usize::MAX {
            let n = &nodes[p];
            if n.key == key {
                return n.value;
            }
            p = n.next;
        }
        0
    }
}

/// 浮動小数の近似一致（G351:317）: |a-b| <= c なら 1、そうでなければ 0。
pub fn float_approx_equal(a: f32, b: f32, c: f32) -> i32 {
    if (a - b).abs() <= c {
        1
    } else {
        0
    }
}

/// キュー排出（G351:319 の中核）: 先頭を取り出すたびに flag を立て、
/// 次を取り出す、を空になるまで繰り返す。キュー操作はシーム closure。
pub fn drain_queue_setting_flags(
    next_entry: &mut dyn FnMut() -> Option<usize>,
    set_flag: &mut dyn FnMut(usize),
    advance: &mut dyn FnMut(),
) {
    let mut entry = next_entry();
    while let Some(e) = entry {
        set_flag(e);
        advance();
        entry = next_entry();
    }
}

/// バイト列の種別書き換え（G351:321）: offset 0xc/0xd が (0x14, 2) なら
/// (0x1d, 0) へ書き換える。
pub fn patch_type_bytes(data: &mut [u8]) {
    if data[0x0c] == 0x14 && data[0x0d] == 2 {
        data[0x0c] = 0x1d;
        data[0x0d] = 0;
    }
}

/// 状態フラグの更新（G351:322）。
/// data[0x0c]==0x13 なら値バイトを種別へ移しフラグ 0x0400 を立てる。
/// その後、種別が 0x18/0x1f のときはフラグビット 0x08/0x10/0x20 の
/// 順に調べ、立っているものを落として data[0x0d] へ 4/6/8 を書く
/// （後勝ちで上書きされる順序もトレースどおり）。
pub fn update_state_flags(data: &mut [u8]) {
    let flags_at = 0x10usize;
    let mut flags = u16::from_le_bytes([data[flags_at], data[flags_at + 1]]);
    if data[0x0c] == 0x13 {
        let value = data[0x0d];
        data[0x0c] = value;
        data[0x0d] = 0;
        flags |= 0x0400;
    }
    let state = data[0x0c];
    if state == 0x18 || state == 0x1f {
        if flags & 0x08 != 0 {
            data[0x0d] = 4;
            flags &= 0xfff7;
        }
        if flags & 0x10 != 0 {
            data[0x0d] = 6;
            flags &= 0xffef;
        }
        if flags & 0x20 != 0 {
            data[0x0d] = 8;
            flags &= 0xffdf;
        }
    }
    data[flags_at..flags_at + 2].copy_from_slice(&flags.to_le_bytes());
}

/// オブジェクト初期化（G351:325 の中核）: 非nullなら offset 6 の
/// u16 を 1 にし、先頭ポインタ欄へ与えられた表ポインタ値を書く。
/// 表ポインタ値そのものは名前つきシーム（引数）。
pub fn reset_object_header(obj: Option<&mut [u8]>, table_value: usize) {
    if let Some(bytes) = obj {
        bytes[6..8].copy_from_slice(&1u16.to_le_bytes());
        bytes[0..8].copy_from_slice(&(table_value as u64).to_le_bytes()[..8.min(8)]);
    }
}

/// 時刻つきエントリ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedEntry {
    /// 時刻。
    pub time: f32,
}

/// 期限切れエントリの末尾からの除去（G351:339）。
/// 末尾から、エントリが存在し time < limit の間だけ取り除き、
/// 最後に取り除いたものを記録する。途中で条件を満たさない
/// エントリか空欄に当たれば即座に止まる。
/// 戻り値: (残り件数, 最後に取り除いたエントリ)
pub fn remove_expired_entries(
    entries: &mut Vec<Option<TimedEntry>>,
    count: usize,
    limit: f32,
) -> (usize, Option<TimedEntry>) {
    let mut count = count;
    let mut last_removed = None;
    let mut index = count as i32 - 1;
    while index >= 0 {
        match entries[index as usize] {
            None => break,
            Some(e) => {
                if !(e.time < limit) {
                    break;
                }
                last_removed = Some(e);
                entries[index as usize] = None;
                count -= 1;
            }
        }
        index -= 1;
    }
    (count, last_removed)
}

/// 探索アイテム。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchItem {
    /// 種別（2はスキップ対象）。
    pub item_type: i32,
    /// キー。
    pub key: f64,
    /// フィールド列（floatとして読む）。
    pub fields: [f32; 8],
}

/// 二分探索＋線形走査（G351:340）。
/// hi-lo>2 の間 mid を調べ、種別2に当たれば抜ける。
/// その後 lo..hi を走査し、種別2を飛ばし、
/// (float)field + key >= 探索キー の最初のものについて
/// 探索キー >= そのキー ならそれを返し、そうでなければ打ち切る。
pub fn search_container(items: &[SearchItem], key: f64, field_index: usize) -> Option<usize> {
    let mut lo = 0i32;
    let mut hi = items.len() as i32;
    if hi > 2 {
        loop {
            let mid = (hi + lo) >> 1;
            let it = &items[mid as usize];
            if it.item_type == 2 {
                break;
            }
            if key < it.key {
                hi = mid;
            } else {
                lo = mid;
            }
            if hi - lo <= 2 {
                break;
            }
        }
    }
    let mut i = lo;
    if i >= hi {
        return None;
    }
    while i < hi {
        let it = &items[i as usize];
        if it.item_type != 2 {
            let f = it.fields[field_index];
            if f as f64 + it.key >= key {
                if key >= it.key {
                    return Some(i as usize);
                }
                break;
            }
        }
        i += 1;
    }
    None
}

/// 蓄積構造体（G351:1185）: 8つの float と、それに続く 8つの u16。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Accumulator {
    /// float欄（8個）。
    pub floats: [f32; 8],
    /// u16欄（8個、ラップ加算）。
    pub shorts: [u16; 8],
}

/// 蓄積加算（G351:1185）: float欄とう16欄をそれぞれ加算する
/// （u16は元の符号なし加算＝ラップ）。
pub fn accumulate(dst: &mut Accumulator, src: &Accumulator) {
    for i in 0..8 {
        dst.floats[i] += src.floats[i];
        dst.shorts[i] = dst.shorts[i].wrapping_add(src.shorts[i]);
    }
}

/// 方向との内積が最大のノードを探す（G351:1195）。
/// 先頭ノードを初期候補とし、全ノードを辿って内積が大きければ
/// 候補を差し替え、出力の第4成分へ添字 | 0x3f000000 のビット列を書く。
/// 戻り値: (出力ベクトル, 最大内積)
pub fn max_dot_node(nodes: &[[f32; 4]], direction: [f32; 4]) -> ([f32; 4], f32) {
    let mut out = nodes[0];
    let dot = |v: [f32; 4]| v[0] * direction[0] + v[1] * direction[1] + v[2] * direction[2];
    let mut best = dot(out);
    for (index, value) in nodes.iter().enumerate() {
        let d = dot(*value);
        if d > best {
            best = d;
            out = *value;
            out[3] = f32::from_bits((index as u32) | 0x3f00_0000);
        }
    }
    (out, best)
}

/// リスト内の最大値＋1（G351:1196）。空なら 0。
pub fn max_field_plus_one(nodes: &[ListNode], head: usize) -> i32 {
    let mut max_value = -1i32;
    let mut p = head;
    while p != usize::MAX {
        let v = nodes[p].field;
        if v > max_value {
            max_value = v;
        }
        p = nodes[p].next;
    }
    max_value + 1
}

/// 平面に対する頂点の符号分類（G351:1197）。
/// 距離の二乗が許容以下なら距離を0として記録し、
/// 負なら bit1、正なら bit0 相当の結果（正=1, 負=+2）を返す。
/// 戻り値: (結果コード, 記録した距離列)
pub fn classify_vertices_by_plane(
    distances: &[f32],
    squared_tolerance: f32,
) -> (i32, Vec<f32>) {
    let mut negative = false;
    let mut positive = false;
    let mut stored = Vec::with_capacity(distances.len());
    for &distance_in in distances {
        let mut distance = distance_in;
        if distance * distance <= squared_tolerance {
            distance = 0.0;
        }
        stored.push(distance);
        if distance < 0.0 {
            negative = true;
        }
        if distance > 0.0 {
            positive = true;
        }
    }
    let mut result = 0;
    if positive {
        result = 1;
    }
    if negative {
        result += 2;
    }
    (result, stored)
}

/// 全ノードへ同じ int 値を書く（G351:1198, 1200 の中核）。
/// 書き先フィールドは呼び出し側が抽出した列として渡す。
pub fn set_value_for_all_nodes(values: &mut [i32], value: i32) {
    for v in values.iter_mut() {
        *v = value;
    }
}

/// 全ノードへ同じ float 値を書く（G351:1199 の中核）。
pub fn set_float_for_all_nodes(values: &mut [f32], value: f32) {
    for v in values.iter_mut() {
        *v = value;
    }
}

/// 子ノード3つへ親の値 | 0x3f000000 を書く（G351:1201）。
/// parents: (親の値, [子0,子1,子2]の添字) の列。
pub fn propagate_flagged_value(nodes_field: &mut [i32], parents: &[(i32, [usize; 3])]) {
    for (value, children) in parents {
        let flagged = value | 0x3f00_0000u32 as i32;
        for c in children {
            nodes_field[*c] = flagged;
        }
    }
}

/// 閾値比較（G351:1202）: 距離関数（シーム）の結果が閾値未満なら 1。
pub fn below_threshold(distance_seam: &dyn Fn() -> f32, threshold: f32) -> i32 {
    if distance_seam() < threshold {
        1
    } else {
        0
    }
}

