//! Havok メッシュのグループ別再構築（バンドル B082）。
//!
//! 境界辺の収集（第 1 走査）は b082_mesh_ops の collect_group_boundaries と
//! 同じ手順で、ここでは格子三角形分割を使う第 2 段階を着地させる。
//! 格子オブジェクトの内部は GridOps トレイトのシームで表す。

use crate::b082_mesh_geom::Vec4;

/// 格子三角形分割オブジェクトのシーム。
pub trait GridOps {
    /// 位置列とグループ平面で射影する。
    fn project(&mut self, positions: &[Vec4], group: usize);
    /// 位置を格子空間へ変換する。
    fn transform(&mut self, p: Vec4) -> Vec4;
    /// 格子の境界幅。
    fn border(&self) -> i32;
    /// 点の検索（結果は不透明なハンドル）。
    fn find(&mut self, x: i32, y: i32) -> u64;
    /// 点の挿入。成功時は対象頂点スロットを返す。
    fn insert(&mut self, x: i32, y: i32, found: u64) -> Option<usize>;
    /// 頂点スロットの符号化値を読む。
    fn vertex_encoded(&self, slot: usize) -> u32;
    /// 頂点スロットの符号化値を書く。
    fn set_vertex_encoded(&mut self, slot: usize, value: u32);
    /// 境界辺 1 本分の制約を加える（引数は始点・終点の格子座標と辺）。
    fn constrain(&mut self, first: (i32, i32), last: (i32, i32), edge: (usize, usize));
    /// 連結成分数。
    fn component_count(&self) -> usize;
    /// 三角形分割を実行する。
    fn triangulate(&mut self);
    /// 分割後の面列（フラグ、頂点スロット 3 つ）。
    fn faces(&self) -> Vec<(u32, [usize; 3])>;
}

/// 再構築の入力面。
pub struct RebuildFaceInput {
    /// グループ番号。
    pub group: i32,
    /// タグ。
    pub tag: i32,
    /// 辺リンク（符号化値）。
    pub links: [u32; 3],
    /// 頂点添字 3 つ。
    pub vertices: [usize; 3],
}

/// 再構築で生成される面。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RebuiltFace {
    /// マテリアル（-1）。
    pub material: i32,
    /// リンク（全て 0）。
    pub links: [u32; 3],
    /// グループ番号。
    pub group: i32,
    /// 平面。
    pub plane: Vec4,
    /// タグ。
    pub tag: i32,
    /// 頂点添字 3 つ（境界辺の開始頂点）。
    pub vertices: [usize; 3],
}

/// グループ別再構築の全体手順。
///
/// 平面数が 0 なら何もせず戻る。第 1 走査でグループごとのタグと境界辺を
/// 集める。グループごとに: 境界辺の開始位置列を作り、格子を作って射影し、
/// 各位置を変換・丸め・検索・挿入して（成功時は頂点の符号化値へ
/// 添字を書き込む）、各境界辺へ制約を加える。連結成分数が 1 より
/// 大きければ三角形分割し、グループ除去シームを呼び、フラグ 0x10 を
/// 持つ格子面ごとに新しい面（マテリアル -1、リンク 0、グループ・平面・
/// タグ・開始頂点）を面追加シームへ渡す。最後に除去シーム
/// （引数は旧平面数）、後始末シーム、更新シームを順に呼び、
/// ダーティフラグを下ろす。
#[allow(clippy::too_many_arguments)]
pub fn rebuild_mesh(
    faces: &[RebuildFaceInput],
    vertex_positions: &[Vec4],
    planes: &[Vec4],
    make_grid: &mut dyn FnMut() -> Box<dyn GridOps>,
    round: &dyn Fn(f32, i32, i32) -> i32,
    remove_group: &mut dyn FnMut(i32, i32),
    add_face: &mut dyn FnMut(RebuiltFace),
    remove_by_count: &mut dyn FnMut(i32),
    cleanup: &mut dyn FnMut(),
    refresh: &mut dyn FnMut(),
    dirty: &mut bool,
) {
    let old_count = planes.len() as i32;
    if old_count == 0 {
        return;
    }
    let group_count = planes.len();
    let mut tags = vec![-1i32; group_count];
    let mut edges: Vec<Vec<(usize, usize)>> = vec![Vec::new(); group_count];
    for (fi, face) in faces.iter().enumerate() {
        if face.group >= 0 {
            let g = face.group as usize;
            tags[g] = face.tag;
            for side in 0..3 {
                let v = face.links[side];
                let is_boundary = v & !3u32 == 0 || {
                    let other = ((v >> 2) - 1) as usize;
                    other >= faces.len() || faces[other].group != face.group
                };
                if is_boundary {
                    edges[g].push((fi, side));
                }
            }
        }
    }
    for (group, boundary) in edges.iter().enumerate() {
        let positions: Vec<Vec4> = boundary
            .iter()
            .map(|&(fi, side)| vertex_positions[faces[fi].vertices[side]])
            .collect();
        let mut grid = make_grid();
        grid.project(&positions, group);
        for (n, &pos) in positions.iter().enumerate() {
            let t = grid.transform(pos);
            let low = grid.border();
            let high = 0x7fff - low;
            let px = round(t[0], low, high);
            let py = round(t[1], low, high);
            let found = grid.find(px, py);
            if let Some(slot) = grid.insert(px, py, found) {
                let enc = grid.vertex_encoded(slot);
                grid.set_vertex_encoded(slot, (enc & 1) | ((n as u32) << 1));
            }
        }
        for &(fi, side) in boundary.iter() {
            let face = &faces[fi];
            let start = vertex_positions[face.vertices[side]];
            let end = vertex_positions[face.vertices[(9 >> (side << 1)) & 3]];
            let low = grid.border();
            let a = grid.transform(start);
            let first = (round(a[0], low, 0x7fff - low), round(a[1], low, 0x7fff - low));
            let b = grid.transform(end);
            let last = (round(b[0], low, 0x7fff - low), round(b[1], low, 0x7fff - low));
            grid.constrain(first, last, (fi, side));
        }
        if grid.component_count() > 1 {
            grid.triangulate();
            remove_group(group as i32, old_count);
            for (flags, slots) in grid.faces() {
                if flags & 0x10 != 0 {
                    let mut vertices = [0usize; 3];
                    for (k, slot) in slots.iter().enumerate() {
                        let (fi, side) = boundary[(grid.vertex_encoded(*slot) >> 1) as usize];
                        vertices[k] = faces[fi].vertices[side];
                    }
                    add_face(RebuiltFace {
                        material: -1,
                        links: [0; 3],
                        group: group as i32,
                        plane: planes[group],
                        tag: tags[group],
                        vertices,
                    });
                }
            }
        }
    }
    remove_by_count(old_count);
    cleanup();
    refresh();
    *dirty = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct FakeGrid {
        encodings: Vec<u32>,
        components: usize,
        faces: Vec<(u32, [usize; 3])>,
        constrained: Rc<RefCell<Vec<(usize, usize)>>>,
    }
    impl GridOps for FakeGrid {
        fn project(&mut self, _: &[Vec4], _: usize) {}
        fn transform(&mut self, p: Vec4) -> Vec4 { p }
        fn border(&self) -> i32 { 0 }
        fn find(&mut self, _: i32, _: i32) -> u64 { 0 }
        fn insert(&mut self, _: i32, _: i32, _: u64) -> Option<usize> {
            self.encodings.push(0);
            Some(self.encodings.len() - 1)
        }
        fn vertex_encoded(&self, slot: usize) -> u32 { self.encodings[slot] }
        fn set_vertex_encoded(&mut self, slot: usize, v: u32) { self.encodings[slot] = v; }
        fn constrain(&mut self, _: (i32, i32), _: (i32, i32), edge: (usize, usize)) {
            self.constrained.borrow_mut().push(edge);
        }
        fn component_count(&self) -> usize { self.components }
        fn triangulate(&mut self) {}
        fn faces(&self) -> Vec<(u32, [usize; 3])> { self.faces.clone() }
    }

    #[test]
    fn rebuild_one_group() {
        let faces = vec![RebuildFaceInput { group: 0, tag: 7, links: [0; 3], vertices: [0, 1, 2] }];
        let positions = vec![[0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]];
        let planes = vec![[0.0, 0.0, 1.0, 0.0]];
        let constrained = Rc::new(RefCell::new(Vec::new()));
        let c2 = constrained.clone();
        let mut make = move || -> Box<dyn GridOps> {
            Box::new(FakeGrid {
                encodings: Vec::new(),
                components: 2,
                faces: vec![(0x10, [0, 1, 2]), (0x00, [0, 1, 2])],
                constrained: c2.clone(),
            })
        };
        let mut added = Vec::new();
        let mut removed = Vec::new();
        let mut dirty = true;
        rebuild_mesh(
            &faces, &positions, &planes, &mut make,
            &|v, _, _| v as i32,
            &mut |g, old| removed.push((g, old)),
            &mut |f| added.push(f),
            &mut |_| {}, &mut || {}, &mut || {},
            &mut dirty,
        );
        assert_eq!(constrained.borrow().len(), 3);
        assert_eq!(removed, vec![(0, 1)]);
        // フラグ 0x10 の面だけが生成され、頂点は境界辺の開始頂点
        assert_eq!(added.len(), 1);
        assert_eq!(added[0].vertices, [0, 1, 2]);
        assert_eq!(added[0].tag, 7);
        assert_eq!(added[0].material, -1);
        assert!(!dirty);
    }

    #[test]
    fn rebuild_no_planes_returns() {
        let mut dirty = true;
        rebuild_mesh(
            &[], &[], &[],
            &mut || -> Box<dyn GridOps> { panic!("格子は作られないはず") },
            &|v, _, _| v as i32,
            &mut |_, _| {}, &mut |_| {}, &mut |_| {}, &mut || {}, &mut || {},
            &mut dirty,
        );
        assert!(dirty);
    }
}
