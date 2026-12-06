//! 複合系の下書き。未モデル化 callee は名前つきシーム (クロージャ) として分離する。

/// 要素配列 (data/count/capacityAndFlags) の共通モデル。
pub struct ElemArray<T> { pub data: Vec<Option<T>>, pub count: usize, pub cap_flags: u32 }

// 行108 / 行410 共通: 先頭要素を仮想破棄 (シーム) しながら末尾要素で詰める後始末ループ。
pub fn drain_array<T>(arr: &mut ElemArray<T>, delete: &mut dyn FnMut(&T)) {
    while arr.count != 0 {
        if let Some(e) = &arr.data[0] { delete(e); }
        arr.count -= 1;
        if arr.count == 0 { break; }
        arr.data[0] = arr.data[arr.count].take();
    }
}
// 行108: コレクタで集め、ワールドへ渡し (シーム)、配列を drain し、必要なら解放する (シーム)。
pub fn va_00a66dc0<T>(
    a1: i32, a2: i32, a3: i32,
    collect: &mut dyn FnMut(i32, &mut ElemArray<T>),
    world_call: &mut dyn FnMut(&ElemArray<T>, i32, i32, i32, i32),
    delete: &mut dyn FnMut(&T),
    free: &mut dyn FnMut(usize),
) {
    let mut arr: ElemArray<T> = ElemArray { data: Vec::new(), count: 0, cap_flags: 0 };
    // arr / collector のコンストラクタはシーム側 (collect 呼び出し前段) で表現する。
    collect(a1, &mut arr);
    arr.cap_flags = 0x8000_0000;
    world_call(&arr, a2, a3, 0, a1);
    drain_array(&mut arr, delete);
    if arr.cap_flags & 0x8000_0000 == 0 {
        let allocated = (arr.cap_flags & 0x3fff_ffff) as usize;
        free(allocated * 4);
    }
}
// 行410: 同型の列挙→drain→解放。列挙と解放はシーム。
pub fn va_00de0fe0<T>(
    arg1: i32, arg2: i32, arg3: i32,
    fill: &mut dyn FnMut(i32, &mut ElemArray<T>),
    for_each: &mut dyn FnMut(&ElemArray<T>, i32, i32, i32, i32),
    delete: &mut dyn FnMut(&T),
    free: &mut dyn FnMut(usize),
) {
    let mut arr: ElemArray<T> = ElemArray { data: Vec::new(), count: 0, cap_flags: 0x8000_0000 };
    fill(arg1, &mut arr);
    for_each(&arr, arg2, arg3, 0, arg1);
    drain_array(&mut arr, delete);
    arr.count = 0;
    if arr.cap_flags & 0x8000_0000 == 0 {
        let allocated = (arr.cap_flags & 0x3fff_ffff) as usize;
        free(allocated * 4);
    }
}
// 行107: 恒等変換を作り、準備シームを呼び、出力サイズを 0 にしてから収集シームを呼ぶ。
pub struct Points { pub size: usize }
pub fn va_00a66d50(shape: i32, output: &mut Points, prepare: &mut dyn FnMut(), collect: &mut dyn FnMut(i32, [f32; 16], &mut Points)) {
    let identity: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    prepare();
    output.size = 0;
    collect(shape, identity, output);
}

// 行415: 同じキーを持つペアが既にあれば何もせず、なければ末尾へ追加する。
pub struct Registry { pub pairs: Vec<(i32, i32)> } // (key, value の順はトレースの Pair(value, key) を保持側で吸収)
pub fn va_00de30a0(reg: &mut Registry, value: i32, key: i32) {
    for i in 0..reg.pairs.len() {
        if reg.pairs[i].0 == key { return; }
    }
    reg.pairs.push((key, value));
}
// 行416: 形状オブジェクト生成 (ファクトリシーム)。
pub fn create_shape(factory: &mut dyn FnMut() -> i32) -> i32 { factory() }

// 行131: 登録シームを呼び、所有者の状態フラグへ entry_type を OR する。
pub struct OwnerState { pub flags: u8 }
pub fn set_owner_state_flags(item: i32, owner_state: &mut OwnerState, entry_type: u8, register: &mut dyn FnMut(i32)) {
    register(item);
    owner_state.flags |= entry_type;
}

// 行134: 初期値をシーム定数から置き、ctx 呼び出し結果が 1 なら走査シームへ、そうでなければ 2 を返す。
pub struct FloatPair { pub first: f32, pub second: f32 }
pub fn va_00a7fed0(
    pair: &mut FloatPair, input: i32, out_a: &mut i32, out_b: &mut i32,
    initial_seam: f64, second_seam: f32,
    ctx_call: &mut dyn FnMut(i32, f32) -> i32,
    traverse: &mut dyn FnMut(i32, &mut i32, &mut i32) -> i32,
    result44: &mut i32,
) -> i32 {
    let initial = initial_seam;
    *out_b = 0;
    *out_a = 0;
    pair.first = initial as f32;
    pair.second = second_seam;
    *result44 = ctx_call(input, pair.second);
    if *result44 == 1 {
        return traverse(input, out_a, out_b);
    }
    2
}

// 行518: 16 バイト単位コピー (シーム) の後、サブタイプ 0..=4 で分割シームへ振り分ける。
pub fn split_job(sub_type: u8, copy16: &mut dyn FnMut(), splits: &mut [&mut dyn FnMut() -> i32; 5]) -> i32 {
    copy16();
    match sub_type {
        3 => splits[3](),
        4 => splits[4](),
        0 => splits[0](),
        1 => splits[1](),
        2 => splits[2](),
        _ => 0,
    }
}

// 行527: 32 ワードをコピーし、種別ごとに残量・ポインタを進める。
pub struct AdvanceSrc { pub words: [i32; 32], pub kind: i32, pub unk20: i32, pub unk24: i32, pub unk28: i32, pub unk30: i32 }
pub fn copy_and_advance(src: &mut AdvanceSrc, dst: &mut [i32]) -> i32 {
    let mut s = 0usize;
    let mut d = 0usize;
    let mut i = 8;
    loop {
        dst[d] = src.words[s];
        dst[d + 1] = src.words[s + 1];
        dst[d + 2] = src.words[s + 2];
        dst[d + 3] = src.words[s + 3];
        s += 4; d += 4;
        i -= 1;
        if i <= 0 { break; }
    }
    match src.kind {
        0 => {
            if src.unk28 > src.unk20 {
                dst[0x28 / 4] = src.unk20;
                src.unk28 -= src.unk20;
                src.unk24 += src.unk20 * 80;
                return 1;
            }
            0
        }
        1 => {
            if src.unk28 > src.unk20 {
                dst[0x28 / 4] = src.unk20;
                src.unk28 -= src.unk20;
                src.unk24 += src.unk20 * 64;
                src.unk30 = 0;
                return 1;
            }
            0
        }
        _ => 0,
    }
}

// 行560: バッファ後始末。フラグを読み、長さを 0 にし、必要なら解放 (シーム) し、状態を初期値へ戻す。
pub struct BufferBac0 { pub word04: i32, pub data: i32, pub flags: u32 }
pub fn va_00dfbac0(buf: &mut BufferBac0, free: &mut dyn FnMut(i32, usize)) {
    let flags = buf.flags;
    buf.word04 = 0;
    if flags & 0x8000_0000 == 0 {
        free(buf.data, ((flags & 0x3fff_ffff) as usize) * 2);
    }
    buf.data = 0;
    buf.flags = 0x8000_0000;
}
// 行548: 要素破棄 (シーム) →長さ 0→必要なら解放 (要素 8 バイト) →基底後始末 (シーム)。
pub struct BufferB5a0 { pub data: i32, pub length: i32, pub cap: u32 }
pub fn va_00dfb5a0(buf: &mut BufferB5a0, destruct: &mut dyn FnMut(i32, i32), free: &mut dyn FnMut(i32, usize), base: &mut dyn FnMut()) {
    destruct(buf.data, buf.length);
    buf.length = 0;
    if buf.cap & 0x8000_0000 == 0 {
        free(buf.data, ((buf.cap & 0x3fff_ffff) as usize) * 8);
    }
    buf.data = 0;
    buf.cap = 0x8000_0000;
    base();
}
// 行584: 2 本のバッファを順に解放 (倍率 1 と 40) し、基底後始末 (シーム) を呼ぶ。
pub struct BufferC150 { pub data1: i32, pub count1: i32, pub cap1: u32, pub data2: i32, pub count2: i32, pub cap2: u32 }
pub fn va_00dfc150(buf: &mut BufferC150, free: &mut dyn FnMut(i32, usize), base_dtor: &mut dyn FnMut()) {
    let cap = buf.cap1;
    buf.count1 = 0;
    if cap & 0x8000_0000 == 0 { free(buf.data1, (cap & 0x3fff_ffff) as usize); }
    buf.data1 = 0;
    buf.cap1 = 0x8000_0000;
    let cap = buf.cap2;
    buf.count2 = 0;
    if cap & 0x8000_0000 == 0 { free(buf.data2, ((cap & 0x3fff_ffff) as usize) * 40); }
    buf.data2 = 0;
    buf.cap2 = 0x8000_0000;
    base_dtor();
}

// 行514: 計測マーク→ジョブ実行シーム→計測マーク→コールバックシームの順序。
pub fn va_00df6f80(job: (i32, i32, i32), mark: &mut dyn FnMut(&str), run: &mut dyn FnMut(i32, i32, i32), callback: &mut dyn FnMut(i32, i32)) {
    mark("TtCollQueryPairGetClosestPoints");
    run(job.0, job.1, job.2);
    mark("Et");
    callback(job.0, 0);
}

// 行505 の境界エントリ。
#[derive(Clone, Copy, Default)]
pub struct BndEntry { pub minimum: [i32; 3], pub maximum: [i32; 3] }
/// 行505 の分割結果。
#[derive(Clone, Copy, Default)]
pub struct BndSplit { pub right_minimum: i32, pub left_maximum: i32, pub axis: i32, pub middle: i32 }
// 行505: 最大広がり軸を選び、平均で左右へ振り分ける。トレースの分岐順をそのまま再現する。
pub fn va_00df33b0(source: &[BndEntry], dest: &mut [BndEntry], begin: i32, end: i32, split: &mut BndSplit, bounds_min: [i32; 3], bounds_max: [i32; 3]) -> i32 {
    let input = begin as usize;
    let count = end - begin;
    let extent_x = bounds_max[0] - bounds_min[0];
    let extent_y = bounds_max[1] - bounds_min[1];
    let extent_z = bounds_max[2] - bounds_min[2];
    let axis: i32 = if extent_x > extent_y {
        if extent_z < extent_x { 0 } else { 2 }
    } else if extent_z < extent_y { 1 } else { 2 };
    let ax = axis as usize;
    let mut left_count = 0i32;
    let mut right_count = 0i32;
    let mut sum = 0i32;
    for i in 0..count as usize {
        let e = &source[input + i];
        sum += (e.minimum[ax] + e.maximum[ax]) >> 1;
    }
    let mean = sum / count;
    for i in 0..count as usize {
        let e = &source[input + i];
        if e.minimum[ax] <= mean { left_count += 1; }
        if e.maximum[ax] >= mean { right_count += 1; }
    }
    let degenerate = left_count == 0 || right_count == 0;
    if left_count == right_count && left_count == count { return 1; }
    let mut right_minimum = bounds_max[ax];
    let mut left_maximum = bounds_min[ax];
    let middle: i32;
    let mut left = begin as usize;
    if degenerate {
        middle = begin + (count >> 1);
        let mut i = 0i32;
        while i < (count >> 1) {
            let e = source[input + i as usize];
            dest[left] = e;
            if e.maximum[ax] > left_maximum { left_maximum = e.maximum[ax]; }
            i += 1; left += 1;
        }
        while i < count {
            let e = source[input + i as usize];
            dest[left] = e;
            if e.minimum[ax] < right_minimum { right_minimum = e.minimum[ax]; }
            i += 1; left += 1;
        }
    } else if left_count < right_count {
        middle = begin + left_count;
        let mut right = middle as usize;
        for i in 0..count as usize {
            let e = source[input + i];
            let minimum = e.minimum[ax];
            let maximum = e.maximum[ax];
            if minimum > mean {
                dest[right] = e; right += 1;
                if right_minimum >= minimum { right_minimum = minimum; }
            } else {
                dest[left] = e; left += 1;
                if left_maximum <= maximum { left_maximum = maximum; }
            }
        }
    } else {
        middle = begin + (count - right_count);
        let mut right = middle as usize;
        for i in 0..count as usize {
            let e = source[input + i];
            let minimum = e.minimum[ax];
            let maximum = e.maximum[ax];
            if maximum >= mean {
                dest[right] = e; right += 1;
                if right_minimum >= minimum { right_minimum = minimum; }
            } else {
                dest[left] = e; left += 1;
                if left_maximum <= maximum { left_maximum = maximum; }
            }
        }
    }
    split.right_minimum = right_minimum;
    split.left_maximum = left_maximum;
    split.axis = axis;
    split.middle = middle;
    // swapped は呼び出し側で source/destination を入れ替える (トレースの最終格納)。
    0
}

