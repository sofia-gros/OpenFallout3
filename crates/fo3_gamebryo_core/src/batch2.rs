//! バッチ2: バイトバッファ初期化、照会シーム、行列、種別フラグ、キー消去、
//! ファイル書き出し、リスト操作、親チェーン合算などの下書き。

// ---- 大きなバイト領域の初期化 ----

/// ワッチャ領域 (0x1427c バイト) の初期化。代入と消去の順序は原典どおり。
pub fn watcher_initialize(raw: &mut [u8]) {
    fn set_i32(raw: &mut [u8], offset: usize, value: i32) {
        raw[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    // 先頭の小構造 (2 ワード) を 0 にする。
    set_i32(raw, 0x3ac, 0);
    set_i32(raw, 0x3b0, 0);
    set_i32(raw, 0x00, 0);
    set_i32(raw, 0x68, 0);
    raw[0x04] = 0;
    for byte in &mut raw[8..8 + 28] {
        *byte = 0;
    }
    raw[0x24] = 0;
    set_i32(raw, 0x50, 0);
    set_i32(raw, 0x6c, 0);
    set_i32(raw, 0x70, 0);
    set_i32(raw, 0x64, 0);
    set_i32(raw, 0x74, 1);
    set_i32(raw, 0x78, 1);
    set_i32(raw, 0x80, -1);
    set_i32(raw, 0x7c, -1);
    raw[0x84] = 1;
    raw[0x85] = 1;
    raw[0x86] = 0;
    raw[0x87] = 1;
    raw[0x88] = 0;
    for byte in &mut raw[0x3b8..0x3b8 + 0x13ec0] {
        *byte = 0;
    }
    for byte in &mut raw[0x8c..0x8c + 0x320] {
        *byte = 0;
    }
    set_i32(raw, 0x14278, 0);
    set_i32(raw, 0x3b4, 0);
}

// ---- 照会シーム経由の値取得 ----

/// 照会結果: 値とフラグ。
#[derive(Clone, Copy, Debug, Default)]
pub struct QueryResult {
    /// 値。
    pub value: i32,
    /// フラグ。
    pub flags: u32,
}

/// 照会先があれば 20 バイトの照会を行い、成功かつ present が立っていれば
/// フラグのビット 7 で決まる状態 ((bit ? -1 : 0) + 2) と値を返す。そうでなければ 0。
pub fn query_value(
    has_callee: bool,
    mut query: impl FnMut(u32, &mut QueryResult, &mut i32) -> i32,
    output: &mut i32,
) -> i32 {
    if has_callee {
        let mut present: i32 = 1;
        let mut result = QueryResult::default();
        if query(20, &mut result, &mut present) == 0 && present != 0 {
            let status = if (result.flags & 0x80) != 0 { -1 } else { 0 } + 2;
            *output = result.value;
            return status;
        }
    }
    0
}

// ---- 行列による局所変換 ----

/// 3 次元点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    /// x。
    pub x: f32,
    /// y。
    pub y: f32,
    /// z。
    pub z: f32,
}

impl Point3 {
    /// 成分ごとの加算。
    pub fn add(self, other: Point3) -> Point3 {
        Point3 { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }
    /// 成分ごとの減算。
    pub fn sub(self, other: Point3) -> Point3 {
        Point3 { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
}

/// 3x3 行列 (行優先)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Matrix3 {
    /// 成分 [行][列]。
    pub m: [[f32; 3]; 3],
}

impl Matrix3 {
    /// 行列と点の積: 各行について m[row][0]*x + m[row][1]*y + m[row][2]*z の順に加える。
    pub fn mul_point(&self, pt: Point3) -> Point3 {
        Point3 {
            x: self.m[0][0] * pt.x + self.m[0][1] * pt.y + self.m[0][2] * pt.z,
            y: self.m[1][0] * pt.x + self.m[1][1] * pt.y + self.m[1][2] * pt.z,
            z: self.m[2][0] * pt.x + self.m[2][1] * pt.y + self.m[2][2] * pt.z,
        }
    }
}

/// 局所回転と局所移動の設定: 回転をそのまま格納し、
/// 移動は (trans + center) - (rot * center) で計算して格納する。
pub fn set_local_transform(
    local_rotate: &mut Matrix3,
    local_translate: &mut Point3,
    rot: &Matrix3,
    center: Point3,
    trans: Point3,
) {
    *local_rotate = *rot;
    *local_translate = trans.add(center).sub(rot.mul_point(center));
}

// ---- 種別からフラグへの変換 ----

/// 種別番号をフラグ値へ変換する。対応表にない種別は 0。
pub fn type_flag(type_id: i32) -> u32 {
    let mut flag: u32 = 0;
    match type_id {
        1 => flag = 0x1,
        2 => flag = 0x2,
        5 => flag = 0x4,
        4 => flag = 0x8,
        6 => flag = 0x10,
        7 => flag = 0x20,
        8 => flag = 0x40,
        9 => flag = 0x80,
        15 => flag = 0x100,
        14 => flag = 0x200,
        10 => flag = 0x1000,
        11 => flag = 0x2000,
        12 => flag = 0x4000,
        13 => flag = 0x8000,
        _ => {}
    }
    flag
}

// ---- 入力状態の消去 ----

/// 入力大域 (バイト 2 + ワード 5)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputGlobals {
    /// バイト a。
    pub byte_a: u8,
    /// バイト b。
    pub byte_b: u8,
    /// ワード群。
    pub words: [u16; 5],
}

/// 指定オフセットのキー枠を走査 (i = 0..4) し、0xff でない枠について
/// デバイス別の消去先を 0 にする。最後に大域 7 件を全て 0 にする。
pub fn clear_key_slots(raw: &mut [u8], offset: i32, globals: &mut InputGlobals) {
    for i in 0..4usize {
        let key = raw[i * 28 + offset as usize + 0x1b94];
        if key == 0xff {
            continue;
        }
        match i {
            0 => raw[0x18f8 + key as usize] = 0,
            1 => raw[0x1b30 + key as usize] = 0,
            2 => {
                if key < 32 {
                    raw[0x64 + key as usize] = 0;
                } else {
                    raw[0x54..0x58].copy_from_slice(&0u32.to_le_bytes());
                }
            }
            _ => {}
        }
    }
    globals.byte_a = 0;
    globals.byte_b = 0;
    for word in &mut globals.words {
        *word = 0;
    }
}

// ---- 方向キー状態の設定 ----

/// 方向入力の大域群。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirectionGlobals {
    /// 有効フラグ。
    pub enabled: bool,
    /// ワード a4。
    pub word_a4: u16,
    /// バイト a6。
    pub byte_a6: u8,
    /// バイト a7。
    pub byte_a7: u8,
    /// ワード a8。
    pub word_a8: u16,
    /// ワード aa。
    pub word_aa: u16,
}

/// 有効フラグが立っている場合だけ、方向パラメータに応じて大域を設定する。
/// 既定分岐ではパラメータが 0x1d 未満のときだけ種別フラグを a4 へ OR する。
pub fn set_direction_state(param: i32, globals: &mut DirectionGlobals) {
    if globals.enabled {
        match param {
            0x13 => globals.word_aa = 0x7fff,
            0x14 => globals.word_aa = 0x8001,
            0x16 => globals.word_a8 = 0x7fff,
            0x17 => globals.word_a8 = 0x8001,
            0x10 => globals.byte_a6 = 0xff,
            0x11 => globals.byte_a7 = 0xff,
            _ => {
                if param < 0x1d {
                    globals.word_a4 |= type_flag(param) as u16;
                }
            }
        }
    }
}

// ---- 文字メトリクス ----

/// 文字の出力メトリクス。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlyphMetrics {
    /// x。
    pub x: f32,
    /// y。
    pub y: f32,
    /// z。
    pub z: f32,
    /// w。
    pub w: f32,
}

/// 名前先頭文字と種別からメトリクスを決める。x は常に 60、z は保持値から始める。
pub fn glyph_metrics(value_2c: f32, name: &[u8], type_id: i32) -> GlyphMetrics {
    let mut out = GlyphMetrics::default();
    out.x = 60.0;
    out.z = value_2c;
    let first = name.first().copied().unwrap_or(0);
    if first == b'a' || first == b'b' || first == b'x' || first == b'y' {
        out.y = -15.0;
        out.w = -30.0;
    } else if (first == b'l' || first == b'r')
        && (name.get(1).copied().unwrap_or(0) == b's' || name.get(1).copied().unwrap_or(0) == b't')
    {
        out.y = -12.5;
        out.w = -25.0;
    } else {
        out.y = -10.0;
        out.w = -20.0;
    }
    match type_id {
        1 => {
            out.y -= 2.5;
            out.z -= 3.0;
            out.w -= 5.0;
        }
        7 => {
            out.y += 2.5;
            out.z -= 10.0;
            out.w -= 5.0;
        }
        _ => {}
    }
    out
}

// ---- 値によるキー探索 (連想表) ----

/// バケット列で表した連想表。反復順序はバケット順、バケット内は格納順。
pub struct BucketMap {
    /// バケット列: (キー, 値) の列。
    pub buckets: Vec<Vec<(i32, i32)>>,
}

impl BucketMap {
    /// 全エントリを反復順序に走査し、値が target と一致する最初のキーを返す。なければ 0。
    pub fn key_for_value(&self, target: i32) -> i32 {
        for bucket in &self.buckets {
            for &(key, value) in bucket {
                if value == target {
                    return key;
                }
            }
        }
        0
    }
}

// ---- 名前付きオブジェクトの派生初期化 ----

/// 基底の名前初期化 (シーム) の後に、派生フィールド 2 件を 0 にする。
pub fn derived_named_init(field_40: &mut i32, field_44: &mut i32) {
    *field_40 = 0;
    *field_44 = 0;
}

// ---- 初回だけ記録するメッセージ ----

/// メッセージ記録の大域。
#[derive(Clone, Debug, Default)]
pub struct MessageLatch {
    /// 記録済みヘッダ (0 は未記録)。
    pub recorded_header: i32,
    /// 記録バッファ (256 バイト + 終端)。
    pub buffer: Vec<u8>,
}

impl MessageLatch {
    /// 未記録の場合だけ記録する。長さが 0x100 以上なら警告シームを呼んで 0xff に切り詰める。
    /// バッファへ長さ分を写し、末尾に 0 を書く。
    pub fn record_once(
        &mut self,
        header: i32,
        text: &[u8],
        on_heap: bool,
        heap_text: &[u8],
        mut warn: impl FnMut(),
    ) {
        if self.recorded_header == 0 {
            let mut len = text.len();
            self.recorded_header = header;
            if len >= 0x100 {
                warn();
                len = 0xff;
            }
            let src = if on_heap { heap_text } else { text };
            if self.buffer.len() < len + 1 {
                self.buffer.resize(len + 1, 0);
            }
            self.buffer[..len].copy_from_slice(&src[..len]);
            self.buffer[len] = 0;
        }
    }
}

// ---- 親チェーンでの値探索 ----

/// 値ノードのペイロード。
#[derive(Clone, Copy, Debug)]
pub struct ValueNode {
    /// ノード種別。
    pub kind: i32,
    /// ペイロード (first, second)。なしの場合あり。
    pub payload: Option<(u32, u32)>,
}

/// タイル値: ノード列。
#[derive(Clone, Copy, Debug)]
pub struct TileValue<'a> {
    /// ノード列。
    pub nodes: &'a [ValueNode],
}

/// 自分から親へ辿り、最初に値が見つかったタイルで種別 2023 のノードを探す。
/// 見つかれば (second を戻り値, first を out) を返し、辿り切れば 0 を返す (out は不変)。
/// 値が見つからない各反復では result を 0 に戻す (原典の代入順序どおり)。
pub fn find_value_up_chain<'a>(
    mut tile: Option<&'a ChainTile<'a>>,
    id: i32,
    lookup: impl Fn(&'a ChainTile<'a>, i32) -> Option<TileValue<'a>>,
    out: &mut u32,
) -> u32 {
    let mut result: u32 = 0;
    let mut value = tile.and_then(|t| lookup(t, id));
    while value.is_none() {
        match tile.and_then(|t| t.parent) {
            None => return result,
            Some(parent) => {
                tile = Some(parent);
                value = lookup(parent, id);
                result = 0;
            }
        }
    }
    let value = value.unwrap();
    let mut found = false;
    for node in value.nodes {
        if found {
            break;
        }
        if node.kind == 2023 {
            if let Some((first, second)) = node.payload {
                result = second;
                *out = first;
                found = true;
            }
        }
    }
    result
}

/// 親チェーンのタイル。
pub struct ChainTile<'a> {
    /// 親タイル。
    pub parent: Option<&'a ChainTile<'a>>,
}

// ---- スマートポインタ代入とオブジェクト初期化 ----

/// 参照カウント付きポインタの代入。現在の値と新しい値が異なる場合だけ、
/// 旧値の参照を減らし (0 になれば破棄シーム)、値を差し替え、新値の参照を増やす。
pub fn assign_counted_pointer<T: Copy + PartialEq>(
    current: &mut Option<T>,
    new_value: Option<T>,
    mut release: impl FnMut(T),
    mut add_ref: impl FnMut(T),
) {
    let old = *current;
    if old != new_value {
        if let Some(old_value) = old {
            release(old_value);
        }
        *current = new_value;
        if let Some(value) = new_value {
            add_ref(value);
        }
    }
}

/// オブジェクトの初期状態: 参照なし、末尾ワード 2 件は 0。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefObjectInit {
    /// 参照があるかどうか。
    pub has_ref: bool,
    /// ワード 0x38。
    pub word38: u32,
    /// ワード 0x3c。
    pub word3c: u32,
}

// ---- リストの全消去 ----

/// 先頭から順にノードを取り除く。1 件ごとにノード解放シーム、件数減算、
/// 要素解放シームの順序を保つ。
pub fn clear_pooled_list<E>(
    list: &mut std::collections::VecDeque<E>,
    mut delete_node: impl FnMut(),
    mut delete_element: impl FnMut(E),
) {
    while !list.is_empty() {
        let element = list.pop_front().unwrap();
        delete_node();
        delete_element(element);
    }
}

// ---- 書式化して転送 ----

/// 2 つの整数を書式化シームでバッファへ書き (バッファ長 200)、
/// そのバッファと各引数を転送シームへ渡す。浮動小数へ変換する順序は原典どおり。
pub fn format_and_forward(
    first: i32,
    field_row: &[i32],
    index: i32,
    third: i32,
    fourth: i32,
    fifth: i32,
    sixth: i32,
    global_value: f32,
    mut format: impl FnMut(&mut [u8; 200], i32, i32),
    mut forward: impl FnMut(&[u8; 200], f32, f32, i32, i32, f32, i32, i32),
) {
    let mut buffer = [0u8; 200];
    // 原典は第 4・第 5 引数を揮発読みして書式化へ渡す (ここでは引数の値そのもの)。
    format(&mut buffer, fourth, fifth);
    forward(
        &buffer,
        first as f32,
        field_row[index as usize] as f32,
        third,
        -1,
        global_value,
        0,
        sixth,
    );
}

// ---- 配列への挿入 ----

/// 容量管理付きの整数配列。
#[derive(Clone, Debug, Default)]
pub struct GrowArray {
    /// データ (長さは容量に一致させる)。
    pub data: Vec<i32>,
    /// 要素数。
    pub size: i32,
    /// 容量。
    pub capacity: u32,
}

impl GrowArray {
    /// 挿入。index == size の場合は成長シームが返すスロットへ直接書いて戻る (size は増えない)。
    /// 容量不足なら新しい容量 (capacity > 8 なら +8、そうでなければ 2 倍) で再確保し、
    /// 前半と後半を写してから挿入する。容量が足りればその場で後ろへずらす。
    /// 最後に size を増やし、index へ値を書く。
    pub fn insert(&mut self, index: i32, value: i32, mut grow_slot: impl FnMut() -> i32) {
        let index = index as usize;
        if index as i32 == self.size {
            let slot = grow_slot();
            self.data[slot as usize] = value;
            return;
        }
        if self.size as u32 == self.capacity {
            let new_capacity = if self.capacity > 8 { self.capacity + 8 } else { self.capacity * 2 };
            let mut new_data = vec![0i32; new_capacity as usize];
            new_data[..index].copy_from_slice(&self.data[..index]);
            let tail = (self.size as usize) - index;
            new_data[index + 1..index + 1 + tail].copy_from_slice(&self.data[index..index + tail]);
            self.data = new_data;
            self.capacity = new_capacity;
        } else {
            let tail = (self.size as usize) - index;
            self.data.copy_within(index..index + tail, index + 1);
        }
        self.size += 1;
        self.data[index] = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_flag_table() {
        assert_eq!(type_flag(1), 0x1);
        assert_eq!(type_flag(5), 0x4);
        assert_eq!(type_flag(4), 0x8);
        assert_eq!(type_flag(15), 0x100);
        assert_eq!(type_flag(14), 0x200);
        assert_eq!(type_flag(10), 0x1000);
        assert_eq!(type_flag(13), 0x8000);
        assert_eq!(type_flag(3), 0);
        assert_eq!(type_flag(0), 0);
    }

    #[test]
    fn glyph_metric_rules() {
        let m = glyph_metrics(7.0, b"a", 0);
        assert_eq!((m.x, m.y, m.z, m.w), (60.0, -15.0, 7.0, -30.0));
        let m2 = glyph_metrics(7.0, b"ls", 1);
        assert_eq!((m2.y, m2.z, m2.w), (-15.0, 4.0, -30.0));
        let m3 = glyph_metrics(7.0, b"q", 7);
        assert_eq!((m3.y, m3.z, m3.w), (-7.5, -3.0, -25.0));
    }

    #[test]
    fn direction_state_rules() {
        let mut g = DirectionGlobals { enabled: true, ..Default::default() };
        set_direction_state(0x13, &mut g);
        assert_eq!(g.word_aa, 0x7fff);
        set_direction_state(5, &mut g);
        assert_eq!(g.word_a4, 0x4);
        set_direction_state(0x1d, &mut g);
        assert_eq!(g.word_a4, 0x4);
        let mut off = DirectionGlobals::default();
        set_direction_state(0x13, &mut off);
        assert_eq!(off.word_aa, 0);
    }

    #[test]
    fn grow_array_insert_paths() {
        let mut array = GrowArray { data: vec![1, 2, 3, 0], size: 3, capacity: 4 };
        array.insert(1, 99, || panic!("grow not expected"));
        assert_eq!(array.data[..4], [1, 99, 2, 3]);
        assert_eq!(array.size, 4);
        // 容量不足: 4 -> 8 へ成長。
        array.insert(0, 7, || panic!("grow not expected"));
        assert_eq!(array.capacity, 8);
        assert_eq!(array.data[..5], [7, 1, 99, 2, 3]);
        // 末尾: 成長シームのスロットへ直接書く。
        let mut tail = GrowArray { data: vec![0, 0, 0, 0], size: 3, capacity: 4 };
        tail.insert(3, 42, || 3);
        assert_eq!(tail.data[3], 42);
        assert_eq!(tail.size, 3);
    }

    #[test]
    fn bucket_map_search() {
        let map = BucketMap { buckets: vec![vec![(10, 1)], vec![], vec![(20, 2), (30, 2)]] };
        assert_eq!(map.key_for_value(2), 20);
        assert_eq!(map.key_for_value(9), 0);
    }

    #[test]
    fn local_transform_math() {
        let rot = Matrix3 { m: [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]] };
        let center = Point3 { x: 1.0, y: 2.0, z: 3.0 };
        let trans = Point3 { x: 10.0, y: 0.0, z: 0.0 };
        let mut out_rot = Matrix3::default();
        let mut out_trans = Point3::default();
        set_local_transform(&mut out_rot, &mut out_trans, &rot, center, trans);
        assert_eq!(out_rot, rot);
        // (trans+center) = (11,2,3); rot*center = (1,-3,2); 差 = (10,5,1)。
        assert_eq!(out_trans, Point3 { x: 10.0, y: 5.0, z: 1.0 });
    }
}

/// 参照オブジェクトの構築: 参照ポインタへなしを代入 (初期値はなしのため
/// 参照数の増減は発生しない) し、末尾ワード 2 件を 0 にする。
pub fn construct_ref_object() -> RefObjectInit {
    let mut current: Option<usize> = None;
    assign_counted_pointer(&mut current, None, |_| {}, |_| {});
    RefObjectInit { has_ref: current.is_some(), word38: 0, word3c: 0 }
}
