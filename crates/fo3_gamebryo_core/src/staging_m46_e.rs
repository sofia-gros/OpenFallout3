//! 第 2 束: 委譲・生成・コピー系の下書き群。

/// レコードを 0,0,value で初期化して自分を返す。
pub fn init_record_zero_zero_value(record: &mut [i32; 3], value: i32) {
    record[0] = 0;
    record[1] = 0;
    record[2] = value;
}

/// 読み取り委譲: 読み取ったバイト数だけ改行バイトを数えて加算し、件数を返す。
pub fn read_and_count_newlines<F: FnMut(&mut [u8]) -> i32>(counter: &mut i32, buf: &mut [u8], mut read: F) -> i32 {
    let n = read(buf);
    for i in 0..n {
        *counter += (buf[i as usize] == 10) as i32;
    }
    n
}

/// 委譲結果が 0 なら退避フィールドへ現在値を移す（第 1 形）。
pub fn store_on_zero_result_a<F: FnMut(i32) -> i32>(saved: &mut i32, current: i32, value: i32, mut call: F) -> i32 {
    let r = call(value);
    if r == 0 {
        *saved = current;
    }
    r
}

/// 委譲結果が 0 なら別フィールドへ退避値を移す（第 2 形）。
pub fn store_on_zero_result_b<F: FnMut() -> i32>(target: &mut i32, saved: i32, mut call: F) -> i32 {
    let r = call();
    if r == 0 {
        *target = saved;
    }
    r
}

/// 種別定数 0xc と値をサブへ渡し、3 を返す。
pub fn forward_kind_c_and_return_three<F: FnMut(i32, i32)>(value: i32, mut call: F) -> i32 {
    call(0xc, value);
    3
}

/// 変換レコードのコピー（w 成分は写さない点が正典どおり）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct TransformRecord {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
    pub a: [f32; 4],
    pub index: i32,
    pub byte: u8,
}

pub fn copy_transform_record(dest: &mut TransformRecord, src: &TransformRecord) {
    dest.x = src.x;
    dest.y = src.y;
    dest.z = src.z;
    dest.a = src.a;
    dest.index = src.index;
    dest.byte = src.byte;
}

/// リストへの挿入委譲の後に要素の登録コールバックを呼ぶ。
pub fn insert_then_register<F1: FnMut(i32), F2: FnMut()>(mut insert: F1, mut register: F2) {
    insert(0);
    register();
}

/// 行列とベクトルの積（行優先の転置形の評価順序）。
pub fn matrix_vector_product(value: &mut [f32; 4], matrix: &[f32; 12], vector: &[f32; 3]) {
    let x = vector[0];
    let y = vector[1];
    let z = vector[2];
    value[0] = y * matrix[4] + x * matrix[0] + z * matrix[8];
    value[1] = y * matrix[5] + x * matrix[1] + z * matrix[9];
    value[2] = y * matrix[6] + x * matrix[2] + z * matrix[10];
    value[3] = y * matrix[7] + x * matrix[3] + z * matrix[11];
}

/// 参照先ベクトルを出力へコピーする。
pub fn copy_pointed_vector(out: &mut [f32; 4], pointed: &[f32; 4]) {
    *out = *pointed;
}

/// 6x6 行列の成分ごとの減算適用。
pub fn matrix6_subtract_assign(dest: &mut [[[[f32; 4]; 3]; 2]; 2], src: &[[[[f32; 4]; 3]; 2]; 2]) {
    for b in 0..2 {
        for c in 0..2 {
            for col in 0..3 {
                for i in 0..4 {
                    dest[b][c][col][i] -= src[b][c][col][i];
                }
            }
        }
    }
}

/// 値レコードの生成: 確保シームで 0x14 バイトを取り、サイズと参照数を入れ、値を構築する。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct HeapValueRecord {
    pub size: i16,
    pub refs: i16,
    pub value: i32,
    pub a: u16,
    pub b: u16,
    pub c: u16,
}

pub fn create_heap_value_record<F: FnMut(u32, u32)>(value: i32, mut allocate: F) -> HeapValueRecord {
    allocate(0x14, 0x1f);
    HeapValueRecord { size: 0x14, refs: 1, value, a: 0xffff, b: 0xffff, c: 0xffff }
}

/// 基底構築で番兵も入れる生成（第 1 形）。
pub fn new_agent_record_base_set(a: i32) -> (u16, i32, u16) {
    (1, a, 0xffff)
}

/// 基底では番兵を入れず派生構築で入れる生成（第 2 形）。
pub fn new_agent_record_derived_set(a: i32) -> (u16, i32, u16) {
    let mut rec = (1u16, a, 0u16);
    rec.2 = 0xffff;
    rec
}

/// スロット差し替え: 差し替えがある 2 件について旧側の参照解放シーム後に差し替える。
pub fn replace_two_slots<F: FnMut(usize)>(slots: &mut [Option<i32>; 2], replacements: &[Option<i32>; 2], mut release: F) {
    for i in 0..2 {
        if replacements[i].is_some() {
            release(i);
            slots[i] = replacements[i];
        }
    }
}

/// オブジェクト生成委譲: 確保シームで 0x38 バイトを取り、サイズを入れて構築シームへ渡す。
pub fn create_object_0x38<F1: FnMut(u32, u32), F2: FnMut(i32, i32, i32, i32)>(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    mut allocate: F1,
    mut construct: F2,
) -> u16 {
    allocate(0x38, 0x1f);
    let mem_size = 0x38u16;
    construct(a, b, c, d);
    mem_size
}

/// ノード生成委譲: 確保シームで 0x14 バイトを取り、サイズを入れて初期化シームへ渡す。
pub fn create_node_0x14<F1: FnMut(u32, u32), F2: FnMut(i32, i32, i32, i32)>(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    mut allocate: F1,
    mut init: F2,
) -> u16 {
    allocate(0x14, 0x1f);
    let size = 0x14u16;
    init(a1, a2, a3, a4);
    size
}

/// オブジェクト全体コピー（整数 9 件・浮動小数 4 件・バイト 2 件・整数 1 件）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct FullCopyObject {
    pub ints_a: [i32; 8],
    pub floats: [f32; 4],
    pub ints_b: [i32; 2],
    pub bytes: [u8; 2],
    pub last: i32,
}

pub fn copy_full_object(dest: &mut FullCopyObject, src: &FullCopyObject) {
    *dest = *src;
}

/// 混在オブジェクト全体コピー（符号なし 6 件・バイト 2 件・整数 1 件・浮動小数 8 件）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MixedCopyObject {
    pub uints: [u32; 6],
    pub bytes: [u8; 2],
    pub int1c: i32,
    pub floats: [f32; 8],
}

pub fn copy_mixed_object(dest: &mut MixedCopyObject, src: &MixedCopyObject) {
    *dest = *src;
}

/// オブジェクト初期化: フラグを 1 にし、末尾配列ヘッダを既定化する。
pub fn init_object_with_tail(flag_field: &mut u16, tail: &mut [i32; 3]) {
    *flag_field = 1;
    tail[0] = 0;
    tail[1] = 0;
    tail[2] = 0x8000_0000u32 as i32;
}

/// 共有テーブルを差し込んで委譲する（第 1 形）。
pub fn forward_with_shared_table<F: FnMut(i32, i32, i32) -> i32>(a: i32, b: i32, c: i32, mut call: F) -> i32 {
    call(a, b, c)
}

/// 共有テーブルを差し込んで委譲する（第 2 形、別テーブル）。
pub fn forward_with_shared_table_b<F: FnMut(i32, i32, i32) -> i32>(a: i32, b: i32, c: i32, mut call: F) -> i32 {
    call(a, b, c)
}

/// 取得シームの結果とグローバル値を差し込んで委譲する。
pub fn forward_with_factory_value<F1: FnOnce() -> i32, F2: FnMut(i32, i32, i32, i32)>(
    a: i32,
    b: i32,
    global_value: i32,
    get: F1,
    mut call: F2,
) {
    let v = get();
    call(a, b, v, global_value);
}

/// ベクトル配列の範囲コピー: 開始位置から件数分を順に写す。
pub fn copy_vector_range(values: &mut [[f32; 4]], start: i32, count: i32, source: &[[f32; 4]]) {
    let end = start + count;
    let mut src_index = 0usize;
    let mut i = start;
    while i < end {
        values[i as usize] = source[src_index];
        src_index += 1;
        i += 1;
    }
}

/// コマンド追加（線形版）: 成長シーム付き追加で 10 を入れ、線形フラグを立てる。
pub fn append_command_linear(commands: &mut Vec<i32>, capacity_flags: u32, linear: &mut bool, mut grow: impl FnMut()) {
    if commands.len() as i32 == (capacity_flags & 0x3fff_ffff) as i32 {
        grow();
    }
    commands.push(10);
    *linear = true;
}

/// コマンド追加（回転版）: 成長シーム付き追加で 11 を入れ、回転フラグを立てる。
pub fn append_command_angular(commands: &mut Vec<i32>, capacity_flags: u32, angular: &mut bool, mut grow: impl FnMut()) {
    if commands.len() as i32 == (capacity_flags & 0x3fff_ffff) as i32 {
        grow();
    }
    commands.push(11);
    *angular = true;
}

/// リスト項目の削除: 検索シームの添字が末尾添字以下なら削除シームを呼ぶ。
pub fn remove_list_item<F1: FnMut(i32) -> i32, F2: FnMut(i32)>(
    item: i32,
    last: i32,
    mut find: F1,
    mut remove: F2,
) {
    let index = find(item);
    if index <= last {
        remove(index);
    }
}

/// マップへの値設定: 添字が範囲内なら直接書き、そうでなければ挿入シームへ。
pub fn map_set_value<F1: FnMut(i32) -> i32, F2: FnMut(i32, i32)>(
    data: &mut [i32],
    hash_mod: i32,
    key: i32,
    value: i32,
    mut find: F1,
    mut insert: F2,
) {
    let i = find(key);
    if i <= hash_mod {
        data[(hash_mod + i + 1) as usize] = value;
    } else {
        insert(key, value);
    }
}

/// マップからの値取得: 添字が範囲内なら値を出力して真を返す。
pub fn map_get_value<F: FnMut(i32) -> i32>(data: &[i32], hash_mod: i32, key: i32, out: &mut i32, mut find: F) -> bool {
    let i = find(key);
    if i <= hash_mod {
        *out = data[(hash_mod + i + 1) as usize];
        return true;
    }
    false
}

/// キー連鎖をたどるマップ検索: 各キーで探し、無ければ次のキーへ、最後はフォールバック。
pub fn map_chain_lookup<F1: FnMut(usize) -> i32, F2: FnMut(usize) -> Option<usize>, F3: FnMut() -> i32>(
    data: &[i32],
    hash_mod: i32,
    start_key: usize,
    mut find: F1,
    mut next_key: F2,
    mut fallback: F3,
) -> i32 {
    let mut k = Some(start_key);
    while let Some(key) = k {
        let i = find(key);
        if i <= hash_mod {
            return data[(hash_mod + i + 1) as usize];
        }
        k = next_key(key);
    }
    fallback()
}

/// ノード連鎖の走査判定: 各ノードで判定シームが真を返せばその結果を返し、最後は末尾判定で 1/2。
pub fn chain_scan_value<F1: FnMut(usize, &mut u32) -> bool, F2: FnMut(usize) -> Option<usize>, F3: FnMut() -> bool>(
    initial: usize,
    mut probe: F1,
    mut next_node: F2,
    mut tail_check: F3,
) -> u32 {
    let mut result: u32 = 0;
    let mut node = Some(initial);
    while let Some(n) = node {
        if probe(initial, &mut result) {
            return result;
        }
        node = next_node(n);
    }
    if tail_check() {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundle2_checks() {
        let mut rec = [0; 3];
        init_record_zero_zero_value(&mut rec, 7);
        assert_eq!(rec, [0, 0, 7]);
        let mut counter = 0;
        let mut buf = [b'a', b'\n', b'b', b'\n'];
        let n = read_and_count_newlines(&mut counter, &mut buf, |b| {
            let _ = b;
            4
        });
        assert_eq!((n, counter), (4, 2));
        let mut v = [0.0; 4];
        matrix_vector_product(&mut v, &[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0], &[2.0, 3.0, 4.0]);
        assert_eq!(v, [2.0, 3.0, 4.0, 0.0]);
        let hv = create_heap_value_record(42, |_, _| {});
        assert_eq!(hv.value, 42);
        assert_eq!(hv.a, 0xffff);
        let mut cmds = Vec::new();
        let mut lin = false;
        append_command_linear(&mut cmds, 0x4000_0005, &mut lin, || {});
        assert_eq!(cmds, [10]);
        assert!(lin);
        let mut data = vec![0; 10];
        map_set_value(&mut data, 2, 5, 99, |_| 1, |_, _| panic!("insert"));
        assert_eq!(data[4], 99);
    }
}
