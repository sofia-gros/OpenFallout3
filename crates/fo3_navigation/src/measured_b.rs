//! 経路探索・デバッグ出力・ストリーム読み取り (原典アドレスは証拠コメントに記載)。
use std::fmt::Write as _;

/// 0x00607370: ロック下で field04 が 0 の項目だけを集計し、10 を超えたら打ち切る。
pub struct CountOwner { pub count: usize, pub item_field04: Vec<u32>, pub enter_log: Vec<i32>, pub leave_count: u32 }
pub fn total_00607370(owner: &mut CountOwner, compute: &mut dyn FnMut(usize) -> i32) -> i32 {
    let mut total: i32 = 0;
    owner.enter_log.push(0);
    for i in 0..owner.count {
        if owner.item_field04[i] != 0 { continue; }
        total += compute(i);
        if total > 10 { break; }
    }
    owner.leave_count += 1;
    total
}

/// 0x0060f290: ハッシュバケット (2039 本) の検索・挿入。
#[derive(Clone, Debug, PartialEq)]
pub struct BucketNode { pub time: f32, pub other: f32, pub a: u32, pub b: u32, pub c: u32, pub key: u32, pub next: Option<usize> }
pub struct BucketOwner { pub buckets: Vec<Option<usize>>, pub arena: Vec<BucketNode>, pub removed: Vec<usize> }
impl BucketOwner {
    pub fn new() -> Self { Self { buckets: vec![None; 2039], arena: Vec::new(), removed: Vec::new() } }
}
pub fn bucket_lookup_0060f290(owner: &mut BucketOwner, key: u32, time: f32) -> (i32, Option<usize>) {
    let bucket_index = (key % 2039) as usize;
    if let Some(head) = owner.buckets[bucket_index] {
        if owner.arena[head].key == key {
            if owner.arena[head].time > time {
                owner.removed.push(head);
                owner.arena[head].time = time;
                return (1, Some(head));
            }
            return (2, None);
        }
        let mut cursor = owner.arena[head].next;
        while let Some(idx) = cursor {
            if owner.arena[idx].key == key {
                if owner.arena[idx].time > time {
                    owner.removed.push(idx);
                    owner.arena[idx].time = time;
                    return (1, Some(idx));
                }
                return (2, None);
            }
            cursor = owner.arena[idx].next;
        }
    }
    // 割り当てシーム: 原典はゼロ初期化されたノードを得る。失敗時の参照は未定義動作のため対象外。
    let node = BucketNode { time: 0.0, other: 0.0, a: 0, b: 0, c: 0, key: 0, next: None };
    owner.arena.push(node);
    let idx = owner.arena.len() - 1;
    owner.arena[idx].key = key;
    owner.arena[idx].time = time;
    owner.arena[idx].next = owner.buckets[bucket_index];
    owner.buckets[bucket_index] = Some(idx);
    (0, Some(idx))
}

/// 0x00600b80: 経路要求のデバッグ出力を原典の順序で出す。
pub struct DebugRequest { pub actor_radius: f32, pub goal_z_delta: f32, pub target_radius: f32, pub allow_incomplete: bool, pub center: [f32; 3], pub center_radius: f32, pub face_target: bool, pub goal_angle: f32, pub has_heading: bool, pub initial_heading: f32, pub allow_direct: bool, pub curved: bool, pub ignore_locks: bool, pub retry_count: i32 }
pub fn debug_print_00600b80(req: &DebugRequest, origin_text: &str, dest_text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    let _ = write!(line, "Origin: {}", origin_text); out.push(line);
    out.push(format!("Destination: {}", dest_text));
    out.push(format!("Actor Radius: {:.6}", req.actor_radius));
    out.push(format!("Goal Z Delta: {:.6}", req.goal_z_delta));
    out.push(format!("Target Radius: {:.6}", req.target_radius));
    out.push(format!("Allow Incomplete Path: {}", if req.allow_incomplete { "true" } else { "false" }));
    if req.center_radius != 0.0 { out.push(format!("Center Radius: ({:.2},{:.2},{:.2}) {:.6}", req.center[0], req.center[1], req.center[2], req.center_radius)); }
    out.push(format!("Face Target at Goal: {}", if req.face_target { "true" } else { "false" }));
    if req.face_target { out.push(format!("Goal Angle: {:.6}", req.goal_angle)); }
    if req.has_heading { out.push(format!("Initial Path Heading: {:.6}", req.initial_heading)); }
    out.push(format!("Allow Direct Path If Pathing Fails: {}", if req.allow_direct { "true" } else { "false" }));
    out.push(format!("Using Curved path: {}", if req.curved { "true" } else { "false" }));
    out.push(format!("Ignoring Locks: {}", if req.ignore_locks { "true" } else { "false" }));
    out.push(format!("Pathsmoothing retry count: {}", req.retry_count));
    out
}

/// 0x006055d0: 経路の長さを区間ごとに積算する。
pub struct PathKeys { pub count: u32 }
pub fn path_length_006055d0(path: &PathKeys, parameter: f32, segment: &mut dyn FnMut(u32, f32, f32, u32) -> f32, total_length: &mut dyn FnMut() -> f32) -> f32 {
    if path.count == 0 { return 0.0; }
    if parameter >= (path.count - 1) as f32 { return total_length(); }
    let segment_index = parameter as i32;
    let mut length: f32 = 0.0;
    let mut index: i32 = 0;
    while index < segment_index { length += segment(index as u32, 0.0, 1.0, 2); index += 1; }
    let fraction = parameter - segment_index as f32;
    length += segment(segment_index as u32, 0.0, fraction, 2);
    length
}

/// 0x0060fc40: ノード位置から経路の総長を求める。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point3 { pub x: f32, pub y: f32, pub z: f32 }
impl Point3 {
    pub fn sub(self, other: Point3) -> Point3 { Point3 { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z } }
    pub fn length(self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
}
pub struct PathNode { pub position: Point3, pub stored_pos: Point3 }
pub struct TotalPath { pub unk08: i32, pub nodes: Vec<PathNode>, pub start: Point3, pub end: Point3 }
pub fn total_length_0060fc40(path: &TotalPath, global_value: f32, positions: &[Point3]) -> f32 {
    if path.unk08 == 0 { return global_value; }
    if path.nodes.is_empty() { return path.end.sub(path.start).length(); }
    let count = path.nodes.len();
    let mut total: f32 = 0.0;
    total += positions[0].sub(path.start).length();
    for i in 1..count {
        total += positions[i].sub(path.nodes[i - 1].stored_pos).length();
    }
    total + path.end.sub(path.nodes[count - 1].stored_pos).length()
}

/// 0x00603400 の配列リサイズ (原典の分岐をそのまま写す)。
#[derive(Default, Debug, PartialEq)]
pub struct PointArray { pub present: bool, pub size: usize, pub capacity: usize, pub log: Vec<String> }
pub fn array_resize_00603400(array: &mut PointArray, n: usize) {
    if n == 0 {
        if array.present { array.log.push("free".into()); array.present = false; array.capacity = 0; array.size = 0; }
    } else if n > array.capacity {
        if array.capacity == 0 { array.log.push(format!("allocate:{}", n)); array.present = true; } else { array.log.push(format!("grow:{}:{}", n, array.size)); }
        array.capacity = n; array.size = n;
    } else if n < array.size {
        array.size = n;
        if n <= (array.capacity >> 2) { array.log.push(format!("grow:{}:{}", n, n)); array.capacity = n; }
    } else { array.size = n; }
}

/// 0x00603400: ストリームから点列と付随フィールドを読む。
pub fn stream_read_00603400(count: u32, ops: &mut Vec<String>) {
    ops.push("base".into());
    ops.push("count".into());
    let mut array = PointArray::default();
    array_resize_00603400(&mut array, count as usize);
    ops.extend(array.log.iter().cloned());
    for _ in 0..count { ops.push("read12".into()); }
    ops.push("read4".into()); ops.push("read12".into()); ops.push("read4".into());
}

/// 0x00605ed0: 3 つの配列をそれぞれの要素ストライドでクリアする。
pub struct Storage { pub present: bool, pub size: u32, pub visited: Vec<usize>, pub released: bool }
pub fn clear_storage(storage: &mut Storage, stride: Option<usize>) {
    if storage.present {
        if let Some(step) = stride {
            // 要素サイズ = ストライド (バイト)。オフセットは要素番号 x ストライド。
            for i in 0..storage.size { storage.visited.push(i as usize * step); }
        }
        storage.released = true;
        storage.present = false;
        storage.size = 0;
    }
}
pub fn clear_all_00605ed0(arr08: &mut Storage, arr20: &mut Storage, arr30: &mut Storage) {
    clear_storage(arr08, Some(0x30));
    clear_storage(arr20, Some(0x3c));
    clear_storage(arr30, None);
}

/// 0x006022a0: 参照カウンタ付きオブジェクトのインデックス計算。
pub fn resource_index_006022a0(lookup: Option<(i32, u16)>, unk51: u8) -> i32 {
    match lookup {
        Some((field_0c, index)) => ((field_0c << 14) + index as i32) * 4 + unk51 as i32,
        None => 0,
    }
}

/// 0x0061c970: ターミナル表示のゲートと生成。
pub fn show_terminal_0061c970(enabled: Option<bool>, flag: bool, events: &mut Vec<&'static str>) -> bool {
    match enabled { Some(true) => {}, _ => return false }
    events.push("resolve");
    if flag {
        events.push("notify0"); events.push("create"); events.push("init"); events.push("show");
    }
    true
}
