//! B110 雑多な状態初期化・コレクション操作の下書き。
//! 未モデル化の呼び出し先は名前つきシームとして分離する。検証は後段フェーズ。

use crate::b110_geom::Pt3;

/// 台帳 G013:31 — 境界のリセット（最大/最小を逆向き無限大にして2リストを消去）。
pub struct BoundsReset {
    pub maximum: Pt3,
    pub minimum: Pt3,
    pub first: Vec<u32>,
    pub second: Vec<u32>,
}

/// 台帳 G013:31 本体。
pub fn reset_bounds(b: &mut BoundsReset) {
    b.maximum = Pt3::new(-f32::MAX, -f32::MAX, -f32::MAX);
    b.minimum = Pt3::new(f32::MAX, f32::MAX, f32::MAX);
    b.second.clear();
    b.first.clear();
}

/// 台帳 G013:38 — 6フィールド複写＋2つの部分複写（シーム）。
pub fn copy_record_6<T: Copy>(
    src: &[T; 6],
    dest: &mut [T; 6],
    copy_part_b: &mut dyn FnMut(),
    copy_part_c: &mut dyn FnMut(),
) {
    dest[0] = src[0];
    dest[1] = src[1];
    dest[2] = src[2];
    dest[3] = src[3];
    dest[4] = src[4];
    dest[5] = src[5];
    copy_part_b();
    copy_part_c();
}

/// 台帳 G013:43 — スケール・オフセットによるグリッド座標変換。
pub fn grid_to_world(scale_x: f32, scale_y: f32, offset_x: f32, offset_y: f32, z: f32, x: u32, y: u32) -> Pt3 {
    Pt3::new(
        scale_x * x as f32 + offset_x,
        scale_y * y as f32 + offset_y,
        z,
    )
}

/// 台帳 G013:60 — アイテム列の全要素へ Reset(0) を呼ぶ（シーム）。
pub fn reset_all_items(count: usize, reset: &mut dyn FnMut(usize)) {
    for i in 0..count {
        reset(i);
    }
}

/// 台帳 G013:127 — 20スロットの先頭要素を取り出す循環処理。
/// スロットはノードへのインデックス、次の要素へのリンクでつながるモデル。
pub struct SlotNode {
    pub next: Option<usize>,
    pub link_slot: Option<usize>,
}

/// 台帳 G013:127 本体。取り出したノードのリンクを外し、スロットを次へ進める。
pub fn slot_pop_first(slots: &mut [Option<usize>; 20], nodes: &mut [SlotNode]) -> Option<usize> {
    let mut p: Option<usize> = None;
    let mut i = 0usize;
    while i < 20 {
        if slots[i] != p {
            p = slots[i];
            let node = p.unwrap();
            if let Some(next) = nodes[node].next {
                nodes[next].link_slot = Some(i);
                slots[i] = Some(next);
            } else {
                slots[i] = None;
            }
            nodes[node].link_slot = None;
            nodes[node].next = None;
            break;
        }
        i += 1;
    }
    p
}

/// 台帳 G013:131 — 探索基底の初期化。scale=-1、表はゼロ埋め、カウンタ0。
pub struct SearchBase {
    pub scale: f32,
    pub table: Vec<u8>,
    pub field2048: u32,
    pub field204c: u32,
    pub field2050: u32,
    pub field2054: bool,
}

/// 台帳 G013:131 本体。table_len は元の固定長表サイズ。
pub fn init_search_base(table_len: usize) -> SearchBase {
    SearchBase {
        scale: -1.0,
        table: vec![0; table_len],
        field2048: 0,
        field204c: 0,
        field2050: 0,
        field2054: false,
    }
}

/// 台帳 G013:132 — 管理体の消去。バッファ消去＋スロットゼロ埋め＋カウンタ0。
pub fn clear_manager(buffer: &mut Vec<u8>, slots: &mut [u8], counters: &mut [u32; 3]) {
    buffer.clear();
    for s in slots.iter_mut() {
        *s = 0;
    }
    counters[0] = 0;
    counters[1] = 0;
    counters[2] = 0;
}

/// 台帳 G013:171 — 視線探索体の初期化。
pub struct LosSearch {
    pub field2058: u32,
    pub field2074: bool,
    pub field2090: u32,
    pub field2094: u32,
    pub field2098: u32,
    pub field208c: i32,
}

/// 台帳 G013:171 本体。
pub fn init_los_search() -> LosSearch {
    LosSearch {
        field2058: 0,
        field2074: false,
        field2090: 0,
        field2094: 0,
        field2098: 0,
        field208c: -3,
    }
}

/// 台帳 G013:236 — POV探索体の初期化。
pub struct PovSearch {
    pub current: u32,
    pub field207c: u32,
    pub field2080: u32,
    pub goal: u32,
    pub field20c4: u32,
    pub field20c8: u32,
    pub searching: bool,
    pub field210c: u32,
}

/// 台帳 G013:236 本体。
pub fn init_pov_search() -> PovSearch {
    PovSearch {
        current: 0,
        field207c: 0,
        field2080: 0,
        goal: 0,
        field20c4: 0,
        field20c8: 0,
        searching: false,
        field210c: 0,
    }
}

/// 台帳 G013:297 — 情報探索体の初期化（3フィールドとも0）。
pub fn init_info_search() -> [u32; 3] {
    [0, 0, 0]
}

/// 台帳 G013:265 — 問い合わせ所有者の初期化。point は全域既定点のシーム。
pub struct QueryOwnerInit {
    pub field08: u32,
    pub field00: u32,
    pub field04: u32,
    pub field1c: u32,
    pub field0c: u32,
    pub point: Pt3,
    pub field20: f32,
    pub field58: u32,
    pub field54: u32,
}

/// 台帳 G013:265 本体。field0c の初期値は 0xdeaddead。
pub fn init_query_owner(default_point: Pt3) -> QueryOwnerInit {
    QueryOwnerInit {
        field08: 0,
        field00: 0,
        field04: 0,
        field1c: 0,
        field0c: 0xdead_dead,
        point: default_point,
        field20: 0.0,
        field58: 0,
        field54: 0,
    }
}

/// 台帳 G013:282 — 小さな初期化体（フィールドは 0x38）。
pub fn init_small_record() -> u32 {
    0x38
}

/// 台帳 G013:335 — 探索ノードの初期化。複数フィールドが 0xffff で埋まる。
#[derive(Clone, Debug, PartialEq)]
pub struct SearchNodeInit {
    pub field00: i32,
    pub field04: i32,
    pub field08: u16,
    pub field10: i32,
    pub field0a: u16,
    pub field0c: u16,
    pub field0e: u16,
    pub field16: u16,
    pub field18: bool,
    pub field19: bool,
    pub field14: u16,
    pub field20: u32,
    pub field24: u16,
    pub field28: i32,
    pub field2c: u16,
    pub field2e: bool,
}

/// 台帳 G013:335 本体。
pub fn init_search_node(a: i32, b: i32, c: i32) -> SearchNodeInit {
    SearchNodeInit {
        field00: a,
        field04: b,
        field08: 0xffff,
        field10: c,
        field0a: 0xffff,
        field0c: 0xffff,
        field0e: 0xffff,
        field16: 0,
        field18: false,
        field19: false,
        field14: 0xffff,
        field20: 0,
        field24: 0xffff,
        field28: -1,
        field2c: 0xffff,
        field2e: false,
    }
}

/// 台帳 G013:287 — イベント写し出し。out を消去し 0x800 を予約して全件追加。
pub fn collect_events<T: Copy>(events: &[T], out: &mut Vec<T>, reserve_log: &mut Vec<usize>) {
    out.clear();
    reserve_log.push(0x800);
    out.reserve(0x800);
    for e in events {
        out.push(*e);
    }
}

/// 台帳 G013:347 — 元リストの全要素について先リストから同値を1つ除去。
pub fn remove_each_from(source: &[u32], dest: &mut Vec<u32>) {
    for i in 0..source.len() {
        let value = source[i];
        if let Some(index) = dest.iter().position(|&v| v == value) {
            dest.remove(index);
        }
    }
}

/// 台帳 G013:348 — 三角形中心を計算して点テストシームへ渡す。
pub fn triangle_center_test(verts: &[Pt3], i0: u16, i1: u16, i2: u16, test: &mut dyn FnMut(Pt3)) {
    let a = verts[i0 as usize];
    let b = verts[i1 as usize];
    let c = verts[i2 as usize];
    let center = Pt3::new(
        (a.x + b.x + c.x) * (1.0f32 / 3.0),
        (a.y + b.y + c.y) * (1.0f32 / 3.0),
        (a.z + b.z + c.z) * (1.0f32 / 3.0),
    );
    test(center);
}

/// 台帳 G013:340 — リストの全三角形へ点テストを行い、最初に通れば true。
pub fn any_triangle_contains(
    indices: &[u16],
    point: Pt3,
    test_triangle: &dyn Fn(u16, &Pt3) -> bool,
) -> bool {
    let mut i = 0usize;
    if i < indices.len() {
        loop {
            let pi = indices[i];
            if test_triangle(pi, &point) {
                return true;
            }
            i += 1;
            if i >= indices.len() {
                break;
            }
        }
    }
    false
}

/// 台帳 G013:341 — 回数分だけ重なりテストシームを繰り返し、通れば true。
/// テスト対象の要素はトレース上ループ変数に依存しない（毎回同じ呼び出し）。
pub fn any_overlap_repeated(count: usize, overlap: &dyn Fn() -> bool) -> bool {
    for _ in 0..count {
        if overlap() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_values() {
        let b = init_search_base(4);
        assert_eq!(b.scale, -1.0);
        assert_eq!(b.table, vec![0, 0, 0, 0]);
        let los = init_los_search();
        assert_eq!(los.field208c, -3);
        let q = init_query_owner(Pt3::new(1.0, 2.0, 3.0));
        assert_eq!(q.field0c, 0xdead_dead);
        assert_eq!(init_small_record(), 0x38);
        let n = init_search_node(1, 2, 3);
        assert_eq!(n.field08, 0xffff);
        assert_eq!(n.field28, -1);
        assert_eq!(n.field00, 1);
    }

    #[test]
    fn bounds_reset_and_grid() {
        let mut b = BoundsReset {
            maximum: Pt3::new(1.0, 1.0, 1.0),
            minimum: Pt3::default(),
            first: vec![1],
            second: vec![2],
        };
        reset_bounds(&mut b);
        assert_eq!(b.maximum.x, -f32::MAX);
        assert_eq!(b.minimum.x, f32::MAX);
        assert!(b.first.is_empty() && b.second.is_empty());
        let w = grid_to_world(2.0, 3.0, 10.0, 20.0, 5.0, 4, 5);
        assert_eq!(w, Pt3::new(18.0, 35.0, 5.0));
    }

    #[test]
    fn remove_each_and_events() {
        let mut dest = vec![1, 2, 2, 3];
        remove_each_from(&[2, 9], &mut dest);
        assert_eq!(dest, vec![1, 2, 3]);
        let mut out = vec![99];
        let mut log = Vec::new();
        collect_events(&[7, 8], &mut out, &mut log);
        assert_eq!(out, vec![7, 8]);
        assert_eq!(log, vec![0x800]);
    }

    #[test]
    fn slot_pop() {
        let mut slots: [Option<usize>; 20] = [None; 20];
        slots[0] = Some(0);
        let mut nodes = vec![SlotNode { next: Some(1), link_slot: None }, SlotNode { next: None, link_slot: None }];
        let popped = slot_pop_first(&mut slots, &mut nodes);
        assert_eq!(popped, Some(0));
        assert_eq!(slots[0], Some(1));
        assert_eq!(nodes[1].link_slot, Some(0));
        assert_eq!(nodes[0].next, None);
    }

    #[test]
    fn triangle_any() {
        let verts = vec![Pt3::new(0.0, 0.0, 0.0), Pt3::new(3.0, 0.0, 0.0), Pt3::new(0.0, 3.0, 0.0)];
        let mut seen = Pt3::default();
        triangle_center_test(&verts, 0, 1, 2, &mut |c| seen = c);
        assert_eq!(seen, Pt3::new(1.0, 1.0, 0.0));
        assert!(any_triangle_contains(&[5, 6], Pt3::default(), &|idx, _| idx == 6));
        assert!(!any_triangle_contains(&[5], Pt3::default(), &|_, _| false));
        assert!(any_overlap_repeated(3, &|| true));
        assert!(!any_overlap_repeated(0, &|| true));
    }
}
