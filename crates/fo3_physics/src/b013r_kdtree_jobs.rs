//! KD 木構築ジョブとヤコビアン構築（B013 残り分、部分着地）。

/// ヤコビアン構築のシーム。
pub trait JacobianBuildOps {
    /// 接触型アトムのヤコビアンを作る。
    fn build_contact(&mut self, atom_index: usize);
    /// 非接触型アトムのヤコビアンを作る。
    fn build_non_contact(&mut self, atom_index: usize, size: i32);
    /// 終端スキーマへ 0 を書く。
    fn write_terminal_zero(&mut self);
    /// 次タスクへの分岐スキーマを書く（オフセットが正の場合のみ呼ばれる）。
    fn write_goto(&mut self, offset: i32);
}

/// アトム情報。
#[derive(Debug, Clone)]
pub struct AtomInfo {
    /// 変換 A の識別値。
    pub transform_a: i32,
    /// 変換 B の識別値。
    pub transform_b: i32,
    /// 蓄積器インデックス A。
    pub accumulator_a: i32,
    /// 蓄積器インデックス B。
    pub accumulator_b: i32,
    /// 全アトムサイズ。
    pub atoms_size: i32,
    /// 接触型かどうか。
    pub is_contact: bool,
}

/// 問い合わせ入力（アトムごとに書き換わる）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct QueryInState {
    /// 変換 A。
    pub transform_a: i32,
    /// 変換 B。
    pub transform_b: i32,
    /// 蓄積器インデックス A。
    pub accumulator_a: i32,
    /// 蓄積器インデックス B。
    pub accumulator_b: i32,
}

/// タスク入力からヤコビアンを構築する。
///
/// 各アトムについて問い合わせ入力へ複写してから、接触型なら接触用、
/// そうでなければ非接触用の構築を呼ぶ。最後に、次タスクへ進める
/// 指定がなければ終端 0 を書き、指定があれば正の分岐オフセットの
/// ときだけ分岐スキーマを書く。
pub fn build_jacobians_from_task(
    atom_infos: &[AtomInfo],
    finish_with_goto: bool,
    branch_offset: i32,
    query_in: &mut QueryInState,
    ops: &mut dyn JacobianBuildOps,
) {
    for (i, info) in atom_infos.iter().enumerate() {
        query_in.transform_a = info.transform_a;
        query_in.transform_b = info.transform_b;
        query_in.accumulator_a = info.accumulator_a;
        query_in.accumulator_b = info.accumulator_b;
        if info.is_contact {
            ops.build_contact(i);
        } else {
            ops.build_non_contact(i, info.atoms_size);
        }
    }
    if !finish_with_goto {
        ops.write_terminal_zero();
    } else if branch_offset > 0 {
        ops.write_goto(branch_offset);
    }
}

/// 積分ジョブのシーム。
pub trait IntegrateJobOps {
    /// 一時領域を 16 単位で消去する。
    fn clear_temp(&mut self, count: i32);
    /// スキーマ構築を呼ぶ。
    fn build_schemas(&mut self);
    /// ジョブを投入する。
    fn enqueue_job(&mut self);
    /// 後片付けを呼ぶ。
    fn cleanup(&mut self);
    /// 次ジョブ取得を呼ぶ。
    fn finish_and_next(&mut self);
}

/// 積分ジョブの実行（部分着地）。
///
/// 一時領域サイズは「要素数×4＋15 を 16 境界へ切り上げ」で、
/// 消去個数はその 16 分の 1。その後の構築・投入・後片付け・次取得は
/// シームで順序だけを固定する。
pub fn run_integrate_job(num_solver_elem_temps: u32, ops: &mut dyn IntegrateJobOps) {
    let size = (num_solver_elem_temps * 4 + 15) & 0xffff_fff0;
    ops.clear_temp((size >> 4) as i32);
    ops.build_schemas();
    ops.enqueue_job();
    ops.cleanup();
    ops.finish_and_next();
}

/// 分散構築のシーム。
pub trait DistributedBuildOps {
    /// 小規模経路: チャネル混合を行い作業値を返す。
    fn mix_channels(&mut self) -> i32;
    /// 子の充填を行い、加算される作業値を返す。
    fn fill_child(&mut self, child: usize) -> i32;
    /// 項目を登録する。
    fn insert_child(&mut self, child: usize);
}

/// 分散 KD 木構築の分岐（部分着地）。
///
/// 要素数が 8 未満なら混合経路で結果 0 を返し、出力先があれば作業値を
/// 4 要素へ複写する。そうでなければ四分し、各子の充填と件数加算
/// （第 1・第 2 子は四分の奇偶剰余、第 3・第 4 子は作業値加算）を
/// 行った後に 4 子を登録する。戻り値は処理コールバックの結果（シーム
/// ではなく引数で受ける固定値ではなく、登録後の戻り値として
/// 小規模経路では混合結果以外は 0 を使う）。
pub fn build_kdtree_distributed(
    element_count: i32,
    total: i32,
    counts: &mut [i32; 4],
    output: Option<&mut [i32; 4]>,
    ops: &mut dyn DistributedBuildOps,
) -> i32 {
    if 8 > element_count {
        let scratch = ops.mix_channels();
        if let Some(out) = output {
            *out = [scratch; 4];
        }
        return 0;
    }
    let quarter = total / 4;
    let mut cumulative = 8;
    let rem = quarter & 1;
    let s0 = ops.fill_child(0);
    let _ = s0;
    counts[0] += rem + quarter;
    cumulative += counts[0];
    let _ = ops.fill_child(1);
    counts[1] += rem + quarter;
    cumulative += counts[1];
    let s2 = ops.fill_child(2);
    counts[2] += s2 + quarter;
    cumulative += counts[2];
    let s3 = ops.fill_child(3);
    counts[3] += s3 + quarter;
    let _ = cumulative;
    for child in 0..4 {
        ops.insert_child(child);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct JOps {
        log: RefCell<Vec<String>>,
    }
    impl JacobianBuildOps for JOps {
        fn build_contact(&mut self, i: usize) {
            self.log.borrow_mut().push(format!("c{i}"));
        }
        fn build_non_contact(&mut self, i: usize, s: i32) {
            self.log.borrow_mut().push(format!("n{i}:{s}"));
        }
        fn write_terminal_zero(&mut self) {
            self.log.borrow_mut().push("zero".into());
        }
        fn write_goto(&mut self, o: i32) {
            self.log.borrow_mut().push(format!("goto{o}"));
        }
    }

    #[test]
    fn jacobian_order_and_terminal() {
        let ops = JOps { log: RefCell::new(vec![]) };
        let mut ops = ops;
        let infos = vec![
            AtomInfo { transform_a: 1, transform_b: 2, accumulator_a: 3, accumulator_b: 4, atoms_size: 16, is_contact: true },
            AtomInfo { transform_a: 5, transform_b: 6, accumulator_a: 7, accumulator_b: 8, atoms_size: 32, is_contact: false },
        ];
        let mut q = QueryInState::default();
        build_jacobians_from_task(&infos, false, 0, &mut q, &mut ops);
        assert_eq!(*ops.log.borrow(), vec!["c0", "n1:32", "zero"]);
        assert_eq!(q.accumulator_b, 8);
    }

    struct IOps {
        cleared: RefCell<i32>,
    }
    impl IntegrateJobOps for IOps {
        fn clear_temp(&mut self, c: i32) {
            *self.cleared.borrow_mut() = c;
        }
        fn build_schemas(&mut self) {}
        fn enqueue_job(&mut self) {}
        fn cleanup(&mut self) {}
        fn finish_and_next(&mut self) {}
    }

    #[test]
    fn integrate_clear_size() {
        let ops = IOps { cleared: RefCell::new(0) };
        let mut ops = ops;
        // (5*4+15)&~15 = 32、32>>4 = 2。
        run_integrate_job(5, &mut ops);
        assert_eq!(*ops.cleared.borrow(), 2);
    }

    struct DOps;
    impl DistributedBuildOps for DOps {
        fn mix_channels(&mut self) -> i32 {
            77
        }
        fn fill_child(&mut self, _c: usize) -> i32 {
            0
        }
        fn insert_child(&mut self, _c: usize) {}
    }

    #[test]
    fn distributed_small_path() {
        let mut counts = [0; 4];
        let mut out = [0; 4];
        let r = build_kdtree_distributed(4, 100, &mut counts, Some(&mut out), &mut DOps);
        assert_eq!(r, 0);
        assert_eq!(out, [77; 4]);
    }

    #[test]
    fn distributed_large_accounting() {
        let mut counts = [0; 4];
        // quarter=25、rem=1 → 子0/1は +26、子2/3は作業値0で +25。
        build_kdtree_distributed(8, 100, &mut counts, None, &mut DOps);
        assert_eq!(counts, [26, 26, 25, 25]);
    }
}
