//! B026 ドラフト: 衝突エージェント群 (カプセル×三角形・球×三角形・
//! 球×カプセル等) と平面構築の関数群。
//!
//! モニターストリームへの計測開始/終了マーカー書き込みは、ストリームに
//! 空きがある場合のみ行う副作用としてモデル化する。最接近点の計算本体は
//! 名前つきシーム (クロージャ) とし、エージェント側の制御フロー
//! (コレクタ追加・接点 ID 管理・予約/確定/中止) をトレース通り写す。

/// 無効な接点 ID。
pub const INVALID_CONTACT_POINT: i32 = -1;

/// 計測マーカーの記録先。空きが無い場合は何も記録しない。
#[derive(Debug, Default)]
pub struct MonitorLog {
    /// 書き込まれたマーカー列。
    pub entries: Vec<&'static str>,
    /// ストリームに空きがあるか。
    pub available: bool,
}

impl MonitorLog {
    /// 空きがあれば開始マーカーを記録する。
    pub fn begin(&mut self, marker: &'static str) {
        if self.available {
            self.entries.push(marker);
        }
    }
    /// 空きがあれば終了マーカー "Et" を記録する。
    pub fn end(&mut self) {
        if self.available {
            self.entries.push("Et");
        }
    }
}

/// CD ポイントコレクタ (追加されたイベントのボディ対)。
#[derive(Debug, Default)]
pub struct CdPointCollector {
    /// 追加された (bodyA, bodyB) 対。
    pub points: Vec<(u32, u32)>,
}

impl CdPointCollector {
    /// ポイントを追加する。
    pub fn add(&mut self, body_a: u32, body_b: u32) {
        self.points.push((body_a, body_b));
    }
}

/// 最接近問い合わせの結果種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosestStatus {
    /// ヒットしなかった。
    Miss,
    /// ヒットした。
    Hit,
}

/// カプセル×三角形 (インスタンス経路): 計測開始→キャッシュ済み最接近点が
/// 得られればコレクタへ追加→計測終了。
pub fn capsule_triangle_get_closest_point(
    monitor: &mut MonitorLog,
    collector: &mut CdPointCollector,
    body_a: u32,
    body_b: u32,
    mut get_closest_point: impl FnMut() -> bool,
) {
    monitor.begin("TtCapsTriangle");
    if get_closest_point() {
        collector.add(body_a, body_b);
    }
    monitor.end();
}

/// カプセル×三角形 (静的経路): 三角形キャッシュ構築シームを先に呼び、
/// 以後はインスタンス経路と同じ。
pub fn capsule_triangle_get_closest_point_static(
    monitor: &mut MonitorLog,
    collector: &mut CdPointCollector,
    body_a: u32,
    body_b: u32,
    mut build_triangle_cache: impl FnMut(),
    mut get_closest_point: impl FnMut() -> bool,
) {
    monitor.begin("TtCapsTriangle");
    build_triangle_cache();
    if get_closest_point() {
        collector.add(body_a, body_b);
    }
    monitor.end();
}

/// カプセル×カプセル: 計測開始→最接近点が得られれば追加→計測終了。
pub fn capsule_capsule_get_closest_point(
    monitor: &mut MonitorLog,
    collector: &mut CdPointCollector,
    body_a: u32,
    body_b: u32,
    mut get_closest_point: impl FnMut() -> bool,
) {
    monitor.begin("TtCapsCaps");
    if get_closest_point() {
        collector.add(body_a, body_b);
    }
    monitor.end();
}

/// 球×カプセル: 最接近問い合わせが Miss でなければコレクタへ追加する。
pub fn sphere_capsule_get_closest_point(
    monitor: &mut MonitorLog,
    collector: &mut CdPointCollector,
    body_a: u32,
    body_b: u32,
    mut get_closest_point: impl FnMut() -> ClosestStatus,
) {
    monitor.begin("TtSphereCapsule");
    if get_closest_point() != ClosestStatus::Miss {
        collector.add(body_a, body_b);
    }
    monitor.end();
}

/// プロセス衝突出力 (予約済み接点の置き場)。
#[derive(Debug, Default)]
pub struct ProcessOutput {
    /// 確定した接点 (位置・分離法線・接点 ID)。
    pub committed: Vec<([f32; 4], [f32; 4], i32)>,
    /// 中止された予約数。
    pub aborted: usize,
}

/// 最接近点 (距離・位置・分離法線)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosestPoint {
    /// 分離距離。
    pub distance: f32,
    /// 接点位置。
    pub position: [f32; 4],
    /// 分離法線。
    pub separating_normal: [f32; 4],
}

/// カプセル×三角形のプロセス経路: 3 点それぞれについて、距離が許容値
/// 未満なら接点 ID を (無ければ追加シームで) 確保して出力へ書き込み、
/// そうでなければ既存接点を削除して ID を無効化する。
#[allow(clippy::too_many_arguments)]
pub fn capsule_triangle_process(
    monitor: &mut MonitorLog,
    contact_point_ids: &mut [i32; 3],
    points: &[ClosestPoint; 3],
    tolerance: f32,
    output: &mut ProcessOutput,
    mut add_contact_point: impl FnMut(usize) -> i32,
    mut remove_contact_point: impl FnMut(i32),
) {
    monitor.begin("TtCapsuleTri");
    for p in 0..3 {
        if points[p].distance < tolerance {
            if contact_point_ids[p] == INVALID_CONTACT_POINT {
                contact_point_ids[p] = add_contact_point(p);
            }
            if contact_point_ids[p] != INVALID_CONTACT_POINT {
                output.committed.push((
                    points[p].position,
                    points[p].separating_normal,
                    contact_point_ids[p],
                ));
            }
        } else if contact_point_ids[p] != INVALID_CONTACT_POINT {
            remove_contact_point(contact_point_ids[p]);
            contact_point_ids[p] = INVALID_CONTACT_POINT;
        }
    }
    monitor.end();
}

/// 球×三角形のプロセス経路: 接点を 1 件予約し、最接近点が得られれば
/// ID を確保して確定、確保できなければ予約を中止する。得られなければ
/// 既存接点を削除して ID を無効化する (予約はそのまま残る)。
#[allow(clippy::too_many_arguments)]
pub fn sphere_triangle_process(
    monitor: &mut MonitorLog,
    contact_point_id: &mut i32,
    output: &mut ProcessOutput,
    mut get_closest_point: impl FnMut(&mut ([f32; 4], [f32; 4])) -> bool,
    mut add_contact_point: impl FnMut() -> i32,
    mut remove_contact_point: impl FnMut(i32),
) {
    monitor.begin("TtSphereTri");
    let mut contact = ([0.0f32; 4], [0.0f32; 4]);
    if get_closest_point(&mut contact) {
        if *contact_point_id == INVALID_CONTACT_POINT {
            *contact_point_id = add_contact_point();
        }
        if *contact_point_id != INVALID_CONTACT_POINT {
            output.committed.push((contact.0, contact.1, *contact_point_id));
        } else {
            output.aborted += 1;
        }
    } else if *contact_point_id != INVALID_CONTACT_POINT {
        remove_contact_point(*contact_point_id);
        *contact_point_id = INVALID_CONTACT_POINT;
    }
    monitor.end();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capsule_triangle_adds_only_on_hit() {
        let mut monitor = MonitorLog { available: true, ..Default::default() };
        let mut collector = CdPointCollector::default();
        capsule_triangle_get_closest_point(&mut monitor, &mut collector, 1, 2, || true);
        assert_eq!(collector.points, vec![(1, 2)]);
        assert_eq!(monitor.entries, vec!["TtCapsTriangle", "Et"]);
        let mut collector2 = CdPointCollector::default();
        capsule_triangle_get_closest_point(&mut monitor, &mut collector2, 1, 2, || false);
        assert!(collector2.points.is_empty());
    }

    #[test]
    fn capsule_triangle_process_manages_ids() {
        let mut monitor = MonitorLog::default();
        let mut ids = [INVALID_CONTACT_POINT; 3];
        let mut output = ProcessOutput::default();
        let points = [
            ClosestPoint { distance: 0.5, position: [1.0, 0.0, 0.0, 0.0], separating_normal: [0.0, 1.0, 0.0, 0.0] },
            ClosestPoint { distance: 9.0, position: [0.0; 4], separating_normal: [0.0; 4] },
            ClosestPoint { distance: 0.25, position: [2.0, 0.0, 0.0, 0.0], separating_normal: [0.0, 0.0, 1.0, 0.0] },
        ];
        let mut next_id = 100;
        capsule_triangle_process(
            &mut monitor,
            &mut ids,
            &points,
            1.0,
            &mut output,
            |_| {
                next_id += 1;
                next_id
            },
            |_| {},
        );
        assert_eq!(ids, [101, INVALID_CONTACT_POINT, 102]);
        assert_eq!(output.committed.len(), 2);
        // 2 回目: 全点が遠いので既存 ID は削除され無効化される。
        let far = [ClosestPoint { distance: 5.0, position: [0.0; 4], separating_normal: [0.0; 4] }; 3];
        let mut removed = Vec::new();
        capsule_triangle_process(
            &mut monitor,
            &mut ids,
            &far,
            1.0,
            &mut output,
            |_| 999,
            |id| removed.push(id),
        );
        assert_eq!(removed, vec![101, 102]);
        assert_eq!(ids, [INVALID_CONTACT_POINT; 3]);
    }

    #[test]
    fn sphere_triangle_process_aborts_when_no_id() {
        let mut monitor = MonitorLog::default();
        let mut id = INVALID_CONTACT_POINT;
        let mut output = ProcessOutput::default();
        sphere_triangle_process(
            &mut monitor,
            &mut id,
            &mut output,
            |c| {
                *c = ([1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]);
                true
            },
            || INVALID_CONTACT_POINT,
            |_| {},
        );
        assert_eq!(output.aborted, 1);
        assert!(output.committed.is_empty());
    }

}
