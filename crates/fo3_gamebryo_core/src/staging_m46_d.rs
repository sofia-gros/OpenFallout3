//! 第 1 束: レコード書き出し・初期化・幾何補助の下書き群。

/// 書き出し対象コレクション: 先頭要素の状態で早期 return し、配列と要素を順に書き出す。
pub fn write_collection<W>(
    first_field: Option<i32>,
    array_count: i32,
    element_count: i32,
    flag: bool,
    add_array: &mut W,
    mut add_obj: impl FnMut(i32),
    mut set_thing: impl FnMut(i32),
) -> i32
where
    W: FnMut(i32, i32),
{
    if let Some(v) = first_field {
        if v != 0 {
            return 1;
        }
    }
    add_array(array_count, 1);
    for i in 0..element_count {
        add_obj(i);
    }
    if flag {
        let n = array_count;
        for j in 0..n {
            set_thing(j);
        }
    }
    0
}

/// 骨格レコードのコピー（識別 2 件と浮動小数 14 件、間の整数 2 件は写さない）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct BoneRecord {
    pub id_a: u16,
    pub id_b: u16,
    pub skip_a: i32,
    pub skip_b: i32,
    pub values: [f32; 14],
}

pub fn copy_bone_record(dest: &mut BoneRecord, src: &BoneRecord) {
    dest.id_a = src.id_a;
    dest.id_b = src.id_b;
    for i in 0..14 {
        dest.values[i] = src.values[i];
    }
}

/// 種別 1 の要素が種別 1 でない要素へ向かう内積が正かどうか。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct DirectedItem {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub dx: f32,
    pub dy: f32,
    pub dz: f32,
    pub kind: i32,
}

pub fn directed_item_faces(a: &DirectedItem, b: &DirectedItem) -> bool {
    if a.kind == 1 && b.kind != 1 {
        let delta = [a.x - b.x, a.y - b.y, a.z - b.z];
        let dot = a.dy * delta[1] + a.dx * delta[0] + a.dz * delta[2];
        if dot > 0.0 {
            return true;
        }
    }
    false
}

/// 木ノードの根をたどる。
pub fn node_root(parents: &[Option<usize>], mut node: usize) -> usize {
    while let Some(p) = parents[node] {
        node = p;
    }
    node
}

/// 衝突候補の保持: より近い入力が来たときだけ差し替える。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct HitCandidate {
    pub distance: f32,
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub left: Option<usize>,
    pub left_value: i32,
    pub right: Option<usize>,
    pub right_value: i32,
}

pub fn update_hit_candidate(
    cand: &mut HitCandidate,
    parents: &[Option<usize>],
    values: &[i32],
    in_a: &[f32; 4],
    in_b: &[f32; 4],
    in_left: usize,
    in_right: usize,
) {
    if cand.left.is_none() || in_b[3] < cand.b[3] {
        cand.a = *in_a;
        cand.b = *in_b;
        cand.left = Some(node_root(parents, in_left));
        cand.left_value = values[in_left];
        cand.right = Some(node_root(parents, in_right));
        cand.right_value = values[in_right];
        cand.distance = in_b[3];
    }
}

/// 点と線分の最近点の区分コード（8=始点側、4=終点側、0=内部）。
pub fn closest_point_on_segment_coded(p: &[f32; 4], a: &[f32; 4], b: &[f32; 4], out: &mut [f32; 4]) -> i32 {
    let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2], p[3] - a[3]];
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2], b[3] - a[3]];
    let dot3 = |u: &[f32; 4], v: &[f32; 4]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    let t = dot3(&ab, &ap);
    let l = dot3(&ab, &ab);
    if t <= 0.0 {
        *out = *a;
        return 8;
    }
    if l <= t {
        for i in 0..4 {
            out[i] = a[i] + ab[i];
        }
        return 4;
    }
    *out = *a;
    let s = t / l;
    for i in 0..4 {
        out[i] += s * ab[i];
    }
    0
}

/// 球の中心と半径＋許容差から軸平行ボックスを作る。
pub fn sphere_aabb(position: &[f32; 4], radius: f32, tolerance: f32, minimum: &mut [f32; 4], maximum: &mut [f32; 4]) {
    let r = radius + tolerance;
    for i in 0..4 {
        minimum[i] = position[i] - r;
        maximum[i] = position[i] + r;
    }
}

/// 計測フィールド 20 件のうち 18 件を 0 にする（m08/m0c は対象外）。
pub fn reset_metrics(m: &mut [f32; 20]) {
    m[0] = 0.0;
    m[1] = 0.0;
    m[7] = 0.0;
    m[6] = 0.0;
    m[5] = 0.0;
    m[4] = 0.0;
    m[8] = 0.0;
    m[9] = 0.0;
    m[10] = 0.0;
    m[11] = 0.0;
    m[12] = 0.0;
    m[13] = 0.0;
    m[14] = 0.0;
    m[15] = 0.0;
    m[16] = 0.0;
    m[17] = 0.0;
    m[18] = 0.0;
    m[19] = 0.0;
}

/// 変換パラメータ一式をサブオブジェクトへコピーし、時間刻みをスケールで割って委譲する。
pub fn copy_transform_params(
    src_t: &[f32; 4],
    src_m: &[f32; 12],
    scale: f32,
    dt: f32,
    dst_t: &mut [f32; 4],
    dst_m: &mut [f32; 12],
    dst_dt: &mut f32,
    mut apply: impl FnMut(f32),
) {
    let q = dt / scale;
    let s_dt = dst_dt;
    *s_dt = dt;
    for i in 0..4 {
        dst_t[i] = src_t[i];
    }
    for i in 0..12 {
        dst_m[i] = src_m[i];
    }
    apply(q);
}

/// 浮動小数フィールドへスケールを掛け、サブオブジェクトへも同じスケールを委譲する。
pub fn scale_value_and_sub(value: &mut f32, scale: f32, mut apply_sub: impl FnMut(f32)) {
    *value *= scale;
    apply_sub(scale);
}

/// 浮動小数 2 件と値 16 件のコピーを作る（間の整数 2 件は写さない）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Profile16 {
    pub first: f32,
    pub second: f32,
    pub values: [f32; 16],
}

pub fn copy_profile16(src: &Profile16) -> Profile16 {
    let mut out = Profile16 { first: src.first, second: src.second, ..Default::default() };
    for i in 0..16 {
        out.values[i] = src.values[i];
    }
    out
}

/// スイープ変換の初期化: 開始/終了の位置と回転を同値にし、重心を 0 にする。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SweptTransform {
    pub from_position: [f32; 4],
    pub to_position: [f32; 4],
    pub from_rotation: [f32; 4],
    pub to_rotation: [f32; 4],
    pub center_of_mass: [f32; 4],
}

pub fn init_swept_transform(t: &mut SweptTransform, position: &[f32; 3], rotation: &[f32; 4]) {
    t.from_position = [position[0], position[1], position[2], 0.0];
    t.to_position = [position[0], position[1], position[2], 0.0];
    t.from_rotation = *rotation;
    t.to_rotation = *rotation;
    t.center_of_mass = [0.0, 0.0, 0.0, 0.0];
}

/// 本体への位置適用: メンバー初期化→本体更新→位置コピー→速度 0→スケール 1 の順。
pub fn apply_body_position(
    position: &mut [f32; 4],
    velocity: &mut [f32; 4],
    scale: &mut f32,
    new_position: &[f32; 4],
    arg: i32,
    mut init_member: impl FnMut(&[f32; 4], i32),
    mut update_self: impl FnMut(i32),
) {
    init_member(new_position, arg);
    update_self(arg);
    *position = *new_position;
    *velocity = [0.0, 0.0, 0.0, 0.0];
    *scale = 1.0;
}

/// アクションの対象差し替え: 旧対象の切り離し処理後に新対象を登録する。
pub fn swap_action_entity(
    world_present: bool,
    entity: &mut Option<i32>,
    next: i32,
    mut detach_world: impl FnMut(i32),
    mut release: impl FnMut(i32),
    mut acquire: impl FnMut(i32),
    mut attach_world: impl FnMut(i32),
) {
    if let Some(old) = *entity {
        if world_present {
            detach_world(old);
        }
        release(old);
        *entity = None;
    }
    *entity = Some(next);
    acquire(next);
    if world_present {
        attach_world(next);
    }
}

/// マップが空なら初期化してから検索する委譲。
pub fn lookup_or_init_map(
    count: u32,
    key: u16,
    mut init: impl FnMut(),
    mut lookup: impl FnMut(u16) -> bool,
) -> bool {
    if count == 0 {
        init();
    }
    lookup(key)
}

/// 境界ボックスのリセット: 最大を最小値、最小を最大値へし、2 つの配列をクリアする。
pub fn reset_bounds(maximum: &mut [f32; 3], minimum: &mut [f32; 3], mut clear_second: impl FnMut(), mut clear_first: impl FnMut()) {
    *maximum = [-f32::MAX; 3];
    *minimum = [f32::MAX; 3];
    clear_second();
    clear_first();
}

/// レコードコピー: 先に 6 フィールドを写し、パート B・パート C の順に委譲コピーする。
pub fn copy_record_with_parts(
    dest_fields: &mut [i32; 6],
    src_fields: &[i32; 6],
    mut copy_part_b: impl FnMut(),
    mut copy_part_c: impl FnMut(),
) {
    *dest_fields = *src_fields;
    copy_part_b();
    copy_part_c();
}

/// 範囲表の検索: 開始以上・終了未満の区間の番号を返す（無ければ -1）。
pub fn range_table_lookup(starts: &[u32; 4], ends: &[u32; 4], index: u32) -> i32 {
    for i in 0..4 {
        if index >= starts[i] && index < ends[i] {
            return i as i32;
        }
    }
    -1
}

/// 状態マップへの登録列（第 1 の型）: 3 つのマップへ順に登録する。
pub fn register_state_entries_type1(mut record: impl FnMut(u8, i32, i32)) {
    record(0, 3, 0);
    record(0, 8, 0);
    record(1, 5, 1);
    record(1, 6, 0);
    record(1, 11, 0);
    record(1, 10, 0);
    record(2, 0, 1);
}

/// 状態マップへの登録列（第 2 の型）: 前提・効果・値の順に登録する。
pub fn register_state_entries_type2(mut record: impl FnMut(u8, i32, i32)) {
    record(0, 3, 0);
    record(0, 8, 0);
    record(1, 5, 1);
    record(1, 11, 3);
    record(1, 10, 3);
    record(2, 0, 1);
}

/// バッファ比較: まず他方比較シーム、次に件数、次にデータ内容の順で判定する。
pub fn compared_buffer_equals(
    precheck: bool,
    count: u32,
    other_count: u32,
    data: &[u16],
    other_data: &[u16],
) -> bool {
    if !precheck {
        return false;
    }
    if count != other_count {
        return false;
    }
    if data[..count as usize] != other_data[..count as usize] {
        return false;
    }
    true
}

/// 形式コードから成分數・バイト数・分類を決める。
pub fn format_info(format: u32, components: &mut u32, bytes: &mut u32) -> u32 {
    *components = 1;
    *bytes = 4;
    match format {
        1 | 22 => {
            *bytes = 1;
            4
        }
        2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 14 | 15 | 18 | 19 | 20 | 21 => 7,
        12 | 13 | 23 | 24 => {
            *components = 4;
            *bytes = 16;
            9
        }
        16 | 17 => {
            *components = 3;
            *bytes = 12;
            8
        }
        _ => 0,
    }
}

/// フラグ値が番兵でない方を優先して選ぶ。
pub fn pick_flagged<'a, T>(a: &'a T, b: &'a T, flag_a: u16, flag_b: u16) -> &'a T {
    if flag_a != 0xffff {
        return a;
    }
    if flag_b != 0xffff {
        return b;
    }
    a
}

/// 関数テーブル登録（汎用版）: フラグを 0 にして初期化シームを呼び、(5,5) で登録する。
pub fn register_funcs_5_5<F: Copy, I: FnMut(&mut Option<F>), R: FnMut(Option<F>, i32, i32)>(mut init: I, mut reg: R) {
    let mut f: Option<F> = None;
    init(&mut f);
    reg(f, 5, 5);
}

/// プールからの取り出し: 空でない最初のスロットの先頭ノードを取り出す。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct PoolNode {
    pub slot_ref: Option<usize>,
    pub next: Option<usize>,
}

pub fn pool_pop(nodes: &mut [PoolNode], slots: &mut [Option<usize>; 20]) -> Option<usize> {
    let mut p: Option<usize> = None;
    for i in 0..20 {
        if slots[i] != p {
            p = slots[i];
            let pi = p.unwrap();
            if let Some(nx) = nodes[pi].next {
                nodes[nx].slot_ref = Some(i);
                slots[i] = nodes[pi].next;
            } else {
                slots[i] = None;
            }
            nodes[pi].slot_ref = None;
            nodes[pi].next = None;
            break;
        }
    }
    p
}

/// 大容量バッファ保持レコードの構築: プール規模・バッファ零・スケール -1・表零・各値 0。
pub struct BigBufferRecord {
    pub pool_size: u32,
    pub buffer: Vec<u8>,
    pub count: i32,
    pub scale: f32,
    pub table: [u8; 0x50],
    pub f2048: i32,
    pub f204c: i32,
    pub f2050: i32,
    pub flag: bool,
}

pub fn new_big_buffer_record() -> BigBufferRecord {
    BigBufferRecord {
        pool_size: 0x7800,
        buffer: vec![0; 0x1fdc],
        count: 0,
        scale: -1.0,
        table: [0; 0x50],
        f2048: 0,
        f204c: 0,
        f2050: 0,
        flag: false,
    }
}

/// マネージャのクリア: 件数があればバッファを零にし、スロット表と 3 値を 0 にする。
pub fn clear_manager_buffer(buffer: &mut [u8], count: &mut i32, slots: &mut [u8; 0x50], fields: &mut [i32; 3]) {
    if *count != 0 {
        for b in buffer.iter_mut() {
            *b = 0;
        }
        *count = 0;
    }
    *slots = [0; 0x50];
    *fields = [0; 3];
}

/// 探索レコードの構築: 基底構築の後、数値 0 群と符号付きバイト -3 を入れる。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SearchRecord {
    pub zero_int: i32,
    pub max_float: f32,
    pub f2058: i32,
    pub flag2074: bool,
    pub byte208c: i8,
    pub f2090: i32,
    pub f2094: i32,
    pub f2098: i32,
}

pub fn new_search_record() -> SearchRecord {
    SearchRecord {
        zero_int: 0,
        max_float: f32::MAX,
        f2058: 0,
        flag2074: false,
        byte208c: -3,
        f2090: 0,
        f2094: 0,
        f2098: 0,
    }
}

/// スケールから段階値を決める（0.0625 倍し、丸め規則を選び、15 でクランプ）。
pub fn scaled_step_value(scale: f32, a: bool, b: bool) -> u32 {
    let result: u32;
    let p = 0.0625 * scale;
    if b {
        let f = p.floor();
        let d = p - f;
        if d < 0.25 {
            result = f as u32;
        } else {
            result = p.ceil() as u32;
        }
    } else if a {
        result = p.floor() as u32;
    } else {
        result = p.ceil() as u32;
    }
    if result > 15 {
        return 15;
    }
    result
}

/// サイズ計算: 基本 0x1c に子ブロックのサイズ（あれば）を加え、最後に 4 を加える。
pub fn owner_size_with_block(block_size: Option<i32>) -> i32 {
    let mut size = 0x1c;
    if let Some(s) = block_size {
        size += s;
    }
    size + 4
}

/// サイズ計算: 3 フィールドの和の 4 倍 + 0xc。
pub fn triple_field_size(a: u32, b: u32, c: u32) -> u32 {
    (a + b + c) * 4 + 0xc
}

/// バイト種別が 0x43 なら真、そうでなければ判定シームへ委ねる。
pub fn kind_byte_is_43_or<F: FnOnce() -> bool>(byte_at_4: u8, fallback: F) -> bool {
    if byte_at_4 == 0x43 {
        return true;
    }
    fallback()
}

/// 値レコードの番兵判定。
pub fn value_record_is_terminal(first: u16, second: u16, kind: u32) -> bool {
    if first == 0xffff {
        return true;
    }
    if second == 0xffff && kind != 1 && kind != 3 && kind != 4 {
        return true;
    }
    false
}

/// レコード等価判定（3 フィールド一致で 1）。
pub fn record_fields_equal(a: &(i32, i16, i32), b: &(i32, i16, i32)) -> i32 {
    if a.0 == b.0 && a.1 == b.1 && a.2 == b.2 {
        return 1;
    }
    0
}

/// 記録レコードの構築: 3 引数を入れ、番兵・0・-1 を正典の順序で入れる。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct EntryRecord {
    pub f00: i32,
    pub f04: i32,
    pub w08: u16,
    pub w0a: u16,
    pub w0c: u16,
    pub w0e: u16,
    pub f10: i32,
    pub w14: u16,
    pub w16: u16,
    pub b18: bool,
    pub b19: bool,
    pub ptr_present: bool,
    pub f20: i32,
    pub w24: u16,
    pub f28: i32,
    pub w2c: u16,
    pub b2e: bool,
}

pub fn new_entry_record(a: i32, b: i32, c: i32) -> EntryRecord {
    EntryRecord {
        f00: a,
        f04: b,
        w08: 0xffff,
        f10: c,
        w0a: 0xffff,
        w0c: 0xffff,
        w0e: 0xffff,
        w16: 0,
        b18: false,
        b19: false,
        w14: 0xffff,
        f20: 0,
        w24: 0xffff,
        f28: -1,
        w2c: 0xffff,
        b2e: false,
        ptr_present: false,
    }
}

/// 参照保持レコードの構築: 基底は種別 10、値は引数、参照は引数、末尾は 0。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct RefHoldingRecord {
    pub kind: u8,
    pub value: i32,
    pub target: Option<i32>,
    pub f14: i32,
    pub f18: i32,
}

pub fn new_ref_holding_record(value: i32, target: Option<i32>) -> RefHoldingRecord {
    RefHoldingRecord { kind: 10, value, target, f14: 0, f18: 0 }
}

/// 文字列フィールド群への選択代入: セレクタで対象フィールド番号が決まる。
pub fn assign_selected_string(selector: u32, text: &str, mut set_field: impl FnMut(usize, &str)) {
    match selector {
        0 => set_field(0, text),
        1 => set_field(1, text),
        2 => set_field(3, text),
        3 => set_field(4, text),
        4 => set_field(5, text),
        5 => set_field(2, text),
        _ => {}
    }
}

/// 値配列タスクの構築: 基底へ種別を入れ、配列を空にし、初期化シームを呼ぶ。
pub fn new_value_task<F: FnMut(u32, bool)>(kind: i32, count: u32, mut init: F) -> (i32, f32, bool, u32) {
    let task = (kind, 0.0f32, false, 0u32);
    init(count, true);
    task
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundle1_checks() {
        assert_eq!(range_table_lookup(&[0, 10, 20, 30], &[10, 20, 30, 40], 25), 2);
        assert_eq!(range_table_lookup(&[0, 10, 20, 30], &[10, 20, 30, 40], 99), -1);
        let (mut comp, mut bytes) = (0u32, 0u32);
        assert_eq!(format_info(12, &mut comp, &mut bytes), 9);
        assert_eq!((comp, bytes), (4, 16));
        assert_eq!(scaled_step_value(16.0, false, false), 1);
        assert_eq!(scaled_step_value(1000.0, true, false), 15);
        assert_eq!(owner_size_with_block(None), 0x20);
        assert_eq!(triple_field_size(1, 2, 3), 36);
        assert!(value_record_is_terminal(0xffff, 0, 0));
        assert!(!value_record_is_terminal(1, 0xffff, 1));
        let r = new_entry_record(1, 2, 3);
        assert_eq!(r.f28, -1);
        assert_eq!(r.w08, 0xffff);
        let mut nodes = [PoolNode { slot_ref: None, next: Some(1) }, PoolNode::default()];
        let mut slots: [Option<usize>; 20] = [None; 20];
        slots[0] = Some(0);
        assert_eq!(pool_pop(&mut nodes, &mut slots), Some(0));
        assert_eq!(slots[0], Some(1));
        assert_eq!(nodes[1].slot_ref, Some(0));
        let mut calls = Vec::new();
        register_state_entries_type2(|m, k, v| calls.push((m, k, v)));
        assert_eq!(calls.len(), 6);
        assert_eq!(calls[3], (1, 11, 3));
    }
}

/// 関数テーブル登録（2,2 版）: フラグを 0 にして初期化シームを呼び、(2,2) で登録する。
pub fn register_funcs_2_2<F: Copy, I: FnMut(&mut Option<F>), R: FnMut(Option<F>, i32, i32)>(mut init: I, mut reg: R) {
    let mut f: Option<F> = None;
    init(&mut f);
    reg(f, 2, 2);
}
