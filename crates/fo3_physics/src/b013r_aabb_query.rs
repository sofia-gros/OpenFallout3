//! AABB 木の問い合わせ処理（B013 残り分、部分着地）。
//!
//! プロファイリング記録は名前つきシームとして分離し、中核の走査順序を実装する。

/// 木処理のシーム。
pub trait AabbTreeOps {
    /// プロファイル区間を開始する。
    fn profile_begin(&mut self, name: &str);
    /// プロファイル区間を終了する。
    fn profile_end(&mut self, name: &str);
    /// 第一の木を処理し、処理数を返す。
    fn process_first(&mut self, inner: usize, out: &mut Vec<i32>, count: i32) -> i32;
    /// 第二の木を処理し、処理数を返す。
    fn process_second(&mut self, inner: usize, out: &mut Vec<i32>, count: i32) -> i32;
    /// 第三の木を処理し、処理数を返す。
    fn process_third(&mut self, inner: usize, out: &mut Vec<i32>, count: i32) -> i32;
    /// 対象のコールバックを呼ぶ。
    fn process_callback(&mut self, frame: usize);
}

/// フレーム内の内部ブロック。
#[derive(Debug, Clone)]
pub struct AabbInner {
    /// 残り数カウンタ。
    pub count: i32,
    /// 初期値。
    pub initial: i32,
    /// 累積値。
    pub accumulated: i32,
}

/// フレーム。
pub struct AabbFrame {
    /// 第一の木があるか。
    pub has_first: bool,
    /// 第二の木があるか。
    pub has_second: bool,
    /// 第三の木があるか。
    pub has_third: bool,
    /// 内部ブロック列。
    pub inners: Vec<AabbInner>,
}

/// AABB 木のフレーム処理。
///
/// 順序: 開始プロファイル、各内部ブロックについて初期値を出力へ置き
/// 累積を 0 に戻し、第一・第二の木があれば処理数を累積へ加え残り数を
/// 減らし、第三の木があれば累積へ加える（残り数は減らさない）、
/// 終了プロファイル、コールバックの順。
pub fn process_aabb_tree(frame: &mut AabbFrame, frame_id: usize, ops: &mut dyn AabbTreeOps) {
    ops.profile_begin("TtCpuAabbTreeAabb");
    let n = frame.inners.len();
    for i in 0..n {
        let mut out: Vec<i32> = vec![0];
        let initial = frame.inners[i].initial;
        frame.inners[i].accumulated = 0;
        out[0] = initial;
        let mut count = frame.inners[i].count;
        if frame.has_first {
            let r = ops.process_first(i, &mut out, count);
            frame.inners[i].accumulated += r;
            count -= r;
        }
        if frame.has_second {
            let r = ops.process_second(i, &mut out, count);
            frame.inners[i].accumulated += r;
            count -= r;
        }
        if frame.has_third {
            let r = ops.process_third(i, &mut out, count);
            frame.inners[i].accumulated += r;
        }
        frame.inners[i].count = count;
    }
    ops.profile_end("Et");
    ops.process_callback(frame_id);
}

/// レイ振り分けのシーム。
pub trait FilterRaysOps {
    /// 葉かどうか。
    fn is_leaf(&self) -> bool;
    /// 子 0 の AABB がレイと重なるか。
    fn overlaps_child0(&mut self, ray_index: i32) -> bool;
    /// 子 1 の AABB がレイと重なるか。
    fn overlaps_child1(&mut self, ray_index: i32) -> bool;
    /// 葉でのヒット処理。
    fn leaf_hit(&mut self, ray_index: i32);
    /// バンドル処理（4 レイまで）。
    fn bundle(&mut self, ray_indices: &[i32]);
}

/// レイの子振り分け結果。
#[derive(Debug, Clone, PartialEq)]
pub struct FilterRaysOutput {
    /// 子 0 行きのレイ番号列。
    pub out0: Vec<i32>,
    /// 子 1 行きのレイ番号列。
    pub out1: Vec<i32>,
}

/// レイを子へ振り分ける（部分着地）。
///
/// 出力数は最初に両方 0 へ戻す。葉なら全レイをヒット処理へ回す。
/// 出力容量とタスク容量と本数（4 超）の条件を満たせば子ごとに振り分け、
/// そうでなければ 4 本単位のバンドル処理へ回す。
pub fn filter_rays(
    ops: &mut dyn FilterRaysOps,
    ray_indices: &[i32],
    out_cap0: i32,
    out_cap1: i32,
    task_cap: i32,
) -> FilterRaysOutput {
    let mut output = FilterRaysOutput { out0: vec![], out1: vec![] };
    let num_rays = ray_indices.len() as i32;
    if ops.is_leaf() {
        for &idx in ray_indices {
            ops.leaf_hit(idx);
        }
        return output;
    }
    if out_cap0 >= num_rays && out_cap1 >= num_rays && task_cap >= 2 && num_rays > 4 {
        for &idx in ray_indices {
            if ops.overlaps_child0(idx) {
                output.out0.push(idx);
            }
            if ops.overlaps_child1(idx) {
                output.out1.push(idx);
            }
        }
        return output;
    }
    let num_bundles = (num_rays + 3) >> 2;
    for b in 0..num_bundles {
        let n = (num_rays - b * 4).min(4);
        let start = (b * 4) as usize;
        ops.bundle(&ray_indices[start..start + n as usize]);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Ops {
        log: RefCell<Vec<String>>,
    }
    impl AabbTreeOps for Ops {
        fn profile_begin(&mut self, n: &str) {
            self.log.borrow_mut().push(n.into());
        }
        fn profile_end(&mut self, n: &str) {
            self.log.borrow_mut().push(n.into());
        }
        fn process_first(&mut self, _i: usize, _o: &mut Vec<i32>, _c: i32) -> i32 {
            2
        }
        fn process_second(&mut self, _i: usize, _o: &mut Vec<i32>, _c: i32) -> i32 {
            1
        }
        fn process_third(&mut self, _i: usize, _o: &mut Vec<i32>, _c: i32) -> i32 {
            3
        }
        fn process_callback(&mut self, _f: usize) {
            self.log.borrow_mut().push("cb".into());
        }
    }

    #[test]
    fn tree_accumulation() {
        let ops = Ops { log: RefCell::new(vec![]) };
        let mut ops = ops;
        let mut frame = AabbFrame {
            has_first: true,
            has_second: true,
            has_third: true,
            inners: vec![AabbInner { count: 10, initial: 5, accumulated: 99 }],
        };
        process_aabb_tree(&mut frame, 0, &mut ops);
        // 累積は 0 から 2+1+3=6、残り数は 10-2-1=7（第三では減らない）。
        assert_eq!(frame.inners[0].accumulated, 6);
        assert_eq!(frame.inners[0].count, 7);
        assert_eq!(*ops.log.borrow(), vec!["TtCpuAabbTreeAabb", "Et", "cb"]);
    }

    struct ROps;
    impl FilterRaysOps for ROps {
        fn is_leaf(&self) -> bool {
            false
        }
        fn overlaps_child0(&mut self, idx: i32) -> bool {
            idx % 2 == 0
        }
        fn overlaps_child1(&mut self, _idx: i32) -> bool {
            true
        }
        fn leaf_hit(&mut self, _idx: i32) {}
        fn bundle(&mut self, _r: &[i32]) {}
    }

    #[test]
    fn split_branch() {
        let out = filter_rays(&mut ROps, &[0, 1, 2, 3, 4], 5, 5, 2);
        assert_eq!(out.out0, vec![0, 2, 4]);
        assert_eq!(out.out1, vec![0, 1, 2, 3, 4]);
    }
}
