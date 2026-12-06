//! 経路前進・頂点分割・経路管理キャンセル・ツリー型ロード (原典アドレスは証拠コメント)。

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point { pub x: f32, pub y: f32, pub z: f32 }
impl std::ops::Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point { Point { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
}

// 0x00604f70: スプライン区間をまたいで距離ぶん前進/後退する。
pub struct AdvanceSeams {
    pub advance: Box<dyn FnMut(f32, f32, bool, &mut Option<f32>, &mut Option<Point>, f32) -> bool>,
    pub segment_length: Box<dyn FnMut(f32, f32, u32) -> f32>,
    pub end_point: Box<dyn FnMut() -> Point>,
}
pub fn advance_along_path_00604f70(
    key_points: &[Point], current: f32, distance: f32, forward: bool,
    new_param: &mut Option<f32>, new_point: &mut Option<Point>, seams: &mut AdvanceSeams,
) -> bool {
    let count = key_points.len();
    if count == 0 { return false; }
    if forward {
        let size = (count - 1) as i32;
        if current >= size as f32 {
            if new_param.is_some() { *new_param = Some(size as f32); }
            if new_point.is_some() { *new_point = Some((seams.end_point)()); }
            return false;
        }
        let mut idx = current as i32;
        let mut param = current;
        let mut dist = distance;
        let mut found = (seams.advance)(param - idx as f32, dist, forward, new_param, new_point, 1.0);
        while !found {
            dist -= (seams.segment_length)(param - idx as f32, 1.0, 2);
            idx += 1;
            param = idx as f32;
            if idx >= size - 1 {
                if new_param.is_some() { *new_param = Some(size as f32); }
                if new_point.is_some() { *new_point = Some((seams.end_point)()); }
                return false;
            }
            found = (seams.advance)(0.0, dist, forward, new_param, new_point, 1.0);
        }
        if let Some(p) = new_param { *p += idx as f32; }
        true
    } else {
        let size = (count - 1) as i32;
        if current <= 0.0 {
            if new_param.is_some() { *new_param = Some(0.0); }
            if new_point.is_some() { *new_point = Some(key_points[0]); }
            return false;
        }
        let mut idx = current as i32;
        if idx < 0 { idx = 0; }
        if idx >= size { idx -= 1; }
        let mut param = current;
        let mut dist = distance;
        let mut found = (seams.advance)(param - idx as f32, dist, forward, new_param, new_point, 1.0);
        while !found {
            dist -= (seams.segment_length)(0.0, param - idx as f32, 2);
            idx -= 1;
            param = (idx + 1) as f32;
            if idx < 0 {
                if new_param.is_some() { *new_param = Some(0.0); }
                if new_point.is_some() { *new_point = Some(key_points[0]); }
                return false;
            }
            found = (seams.advance)(1.0, dist, forward, new_param, new_point, 1.0);
        }
        if let Some(p) = new_param { *p += idx as f32; }
        true
    }
}

// 0x0060c3d0: 頂点を分割し、接続の後半を新しい頂点へ移し、リンクと接続を挿入する。
#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    pub first: usize, pub second: usize, pub first_link: usize, pub second_link: usize,
    pub index: usize, pub metadata: i32, pub dot: f32,
}
#[derive(Clone, Debug)]
pub struct Vertex {
    pub position: Point, pub mesh: i32, pub triangle: i32,
    pub end: Point, pub direction: Point, pub connections: Vec<usize>,
}
#[derive(Clone, Debug)]
pub struct Link { pub previous: usize, pub next: usize, pub metadata: i32, pub active: bool }
pub struct SplitWorld {
    pub vertices: Vec<Vertex>,
    pub connections: Vec<Connection>,
    pub first_vertices: Vec<usize>, pub second_vertices: Vec<usize>,
    pub first_links: Vec<Link>, pub second_links: Vec<Link>,
    pub events: Vec<String>,
}
pub fn split_vertex_0060c3d0(
    w: &mut SplitWorld, index: usize, first: bool, p1: Point, p2: Point,
    side_test: &mut dyn FnMut(Point, Point, usize, Point) -> bool,
) -> usize {
    let old_id = if first { w.first_vertices[index] } else { w.second_vertices[index] };
    let added_id = w.vertices.len();
    let proto = w.vertices[old_id].clone();
    w.vertices.push(Vertex { position: proto.position, mesh: proto.mesh, triangle: proto.triangle, end: proto.end, direction: proto.direction, connections: Vec::new() });
    let count = w.vertices[old_id].connections.len();
    w.vertices[old_id].end = p1;
    let od = p1 - w.vertices[old_id].position;
    w.vertices[old_id].direction = od;
    w.vertices[added_id].end = p2;
    let ad = p2 - w.vertices[added_id].position;
    w.vertices[added_id].direction = ad;
    if count == 1 {
        let c = w.vertices[old_id].connections[0];
        w.vertices[added_id].connections.push(c);
    } else {
        let half = count >> 1;
        for i in half..count {
            let c = w.vertices[old_id].connections[i];
            if first { w.connections[c].first = added_id; } else { w.connections[c].second = added_id; }
            w.vertices[added_id].connections.push(c);
        }
        w.vertices[old_id].connections.truncate(half);
    }
    if first { w.first_vertices.insert(index + 1, added_id); } else { w.second_vertices.insert(index + 1, added_id); }
    w.events.push("alloc_link".into());
    let mut link = Link { previous: old_id, next: added_id, metadata: 0, active: false };
    if first {
        link.metadata = w.first_links[index].metadata;
        link.active = w.first_links[index].active;
        w.events.push("insert_link_first".into());
        w.first_links.insert(index + 1, link);
        w.first_links[index + 1].previous = added_id;
    } else {
        link.metadata = w.second_links[index].metadata;
        link.active = w.second_links[index].active;
        w.events.push("insert_link_second".into());
        w.second_links.insert(index + 1, link);
        w.second_links[index + 1].previous = added_id;
    }
    let link_id = index + 1;
    w.events.push("alloc_connection".into());
    let mut conn = Connection { first: 0, second: 0, first_link: 0, second_link: 0, index: 0, metadata: 0, dot: 0.0 };
    if first {
        let other_end = { let c0 = w.vertices[added_id].connections[0]; w.vertices[w.connections[c0].second].end };
        let last_c = *w.vertices[old_id].connections.last().unwrap();
        if side_test(w.vertices[old_id].end, other_end, added_id, w.vertices[added_id].end) {
            conn.first = added_id;
            conn.second = w.connections[last_c].second;
            conn.first_link = link_id;
            conn.second_link = w.connections[last_c].second_link;
        } else {
            conn.first = old_id;
            let c0 = w.vertices[added_id].connections[0];
            conn.second = w.connections[c0].second;
            conn.first_link = w.connections[last_c].first_link;
            conn.second_link = w.connections[c0].second_link;
        }
    } else {
        let other_end = { let c0 = w.vertices[added_id].connections[0]; w.vertices[w.connections[c0].first].end };
        let last_c = *w.vertices[old_id].connections.last().unwrap();
        if side_test(w.vertices[old_id].end, other_end, added_id, w.vertices[added_id].end) {
            conn.first = w.connections[last_c].first;
            conn.second = added_id;
            conn.first_link = w.connections[last_c].first_link;
            conn.second_link = link_id;
        } else {
            let c0 = w.vertices[added_id].connections[0];
            conn.first = w.connections[c0].first;
            conn.second = old_id;
            conn.first_link = w.connections[c0].first_link;
            conn.second_link = w.connections[last_c].second_link;
        }
    }
    let conn_index = { let c0 = w.vertices[added_id].connections[0]; w.connections[c0].index };
    conn.metadata = w.connections[conn_index].metadata;
    conn.dot = 1.0;
    w.connections.insert(conn_index, conn);
    for i in conn_index..w.connections.len() { w.connections[i].index = i; }
    added_id
}

// 0x00608e00: 現在の経路をキャンセルして一時停止する。
#[derive(Clone, Debug, PartialEq)]
pub struct PathMessage { pub kind: i32, pub request: u32, pub task: usize } // kind: 0=Ok,1=Error,2=Other
#[derive(Clone, Debug)]
pub struct PathTask { pub solution: i32, pub deleted: bool, pub pushed: Vec<(i32, i32)> }
pub struct PathManager {
    pub active: bool, pub state: i32,
    pub incoming: Vec<PathMessage>,
    pub tasks: Vec<(u32, PathTask)>,
    pub events: Vec<String>,
}
pub fn cancel_and_pause_00608e00(m: &mut PathManager) {
    m.events.push("enter_critical".into());
    m.events.push("close_group".into());
    m.active = true;
    m.events.push("wait_false".into());
    let incoming = std::mem::take(&mut m.incoming);
    for msg in &incoming {
        if msg.kind == 0 || msg.kind == 1 {
            if let Some(pos) = m.tasks.iter().position(|(r, _)| *r == msg.request) {
                m.tasks.remove(pos);
            }
            m.events.push(format!("remove_delete:{}", msg.task));
        }
    }
    let remaining: Vec<usize> = m.tasks.iter().enumerate().map(|(i, _)| i).collect();
    for i in remaining {
        let sol = m.tasks[i].1.solution;
        m.tasks[i].1.pushed.push((1, sol));
        m.tasks[i].1.deleted = true;
        m.events.push(format!("push_error_delete:{}", i));
    }
    m.tasks.clear();
    m.events.push("clear_tasks_false".into());
    m.events.push("release_lock".into());
    m.state = 2;
    m.active = false;
    m.events.push("reopen_group".into());
    m.events.push("leave_critical".into());
}

// 0x00612c00: ツリー型ファイル全体をグローバル配列へ読み直す。
pub struct ValueArray {
    pub data: Vec<i32>, pub capacity: usize, pub events: Vec<String>,
}
impl ValueArray {
    pub fn clear(&mut self) {
        if !self.data.is_empty() || self.capacity != 0 {
            self.events.push("destroy_all".into());
            self.events.push("release".into());
        }
        self.data.clear(); self.capacity = 0;
    }
    pub fn add(&mut self) -> usize {
        if self.data.len() == self.capacity {
            if self.capacity == 0 { self.capacity = 4; self.events.push("alloc4".into()); }
            else {
                let grown = if self.capacity > 0x400 { self.capacity + 0x400 } else { self.capacity * 2 };
                self.events.push(format!("grow:{}", grown));
                self.capacity = grown;
            }
        }
        self.data.push(0);
        self.data.len() - 1
    }
}
pub fn load_tree_types_00612c00(
    array: &mut ValueArray, reads: &mut Vec<u32>,
    read_count: &mut dyn FnMut() -> u32,
    read_value: &mut dyn FnMut() -> i32,
    post: &mut dyn FnMut(i32),
    events: &mut Vec<String>,
) {
    events.push("ctx37".into());
    array.clear();
    reads.push(4);
    let count = read_count();
    for _ in 0..count {
        reads.push(0x20);
        let v = read_value();
        events.push("value_ref_clear".into());
        let idx = array.add();
        array.data[idx] = v;
        events.push("assign".into());
        let last = *array.data.last().unwrap();
        post(last);
    }
    events.push("ctx_restore".into());
}
