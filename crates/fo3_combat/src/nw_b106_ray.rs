//! B106: レイ/反復系の行 (台帳 G018)。
//! テストの期待値は台帳トレースだけから先に決めた。


/// VA 0070c600: 全アクター走査の中核。
/// スキップでないアクターについて、プロセス結果の件数が正なら
/// 呼び出しを行い、常時カウンタ加算シームを呼ぶ。
pub fn iterate_actors(
    actors: &[ActorIterItem],
    invoke: &mut dyn FnMut(usize),
    bump: &mut dyn FnMut(usize),
) -> i32 {
    for (i, a) in actors.iter().enumerate() {
        if !a.skip && a.has_process {
            if a.result_count > 0 {
                invoke(i);
            }
        }
        bump(i);
    }
    -1
}

#[derive(Clone, Copy, Debug)]
pub struct ActorIterItem {
    pub skip: bool,
    pub has_process: bool,
    pub result_count: i32,
}

/// VA 007182b0 の中核: 射線ヒット列から最初の有効ヒットまでの
/// 距離を求める。ヒットが無ければ f32 最大値を返す。
pub fn ray_distance(
    hits: &[RayHit],
    self_id: usize,
    range_const: f32,
) -> f32 {
    let mut found = false;
    let mut distance = f32::MAX;
    for hit in hits {
        if found {
            break;
        }
        if hit.has_object && hit.has_owner && hit.actor_id != self_id {
            found = true;
            distance = hit.fraction * range_const;
        }
    }
    distance
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub has_object: bool,
    pub has_owner: bool,
    pub actor_id: usize,
    pub fraction: f32,
}

/// VA 00718620 の中核: 段階的に前進しながら遮蔽を調べ、
/// 遮られなかった最大の距離を返す。
/// 各段階の遮蔽判定はシーム (blocked)。
pub fn los_probe_distance(
    steps: i32,
    step_size: f32,
    blocked: &dyn Fn(i32) -> bool,
) -> f32 {
    let mut result = 0.0f32;
    let mut is_blocked = false;
    let mut i = 1;
    while !is_blocked && i - 1 < steps {
        is_blocked = blocked(i);
        if !is_blocked {
            result = i as f32 * step_size;
        }
        i += 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

#[test]
    fn iterate_actors_always_bumps() {
        let actors = [
            ActorIterItem { skip: true, has_process: true, result_count: 5 },
            ActorIterItem { skip: false, has_process: true, result_count: 0 },
            ActorIterItem { skip: false, has_process: true, result_count: 2 },
        ];
        let mut invoked = vec![];
        let mut bumped = vec![];
        let r = iterate_actors(&actors, &mut |i| invoked.push(i), &mut |i| bumped.push(i));
        assert_eq!(r, -1);
        assert_eq!(invoked, vec![2]);
        assert_eq!(bumped, vec![0, 1, 2]);
    }
#[test]
    fn ray_distance_first_valid() {
        let hits = [
            RayHit { has_object: true, has_owner: true, actor_id: 1, fraction: 0.5 },
            RayHit { has_object: true, has_owner: true, actor_id: 2, fraction: 0.25 },
        ];
        // 自分自身 (id=1) は飛ばし、次のヒットを使う。
        assert_eq!(ray_distance(&hits, 1, 100.0), 25.0);
        assert_eq!(ray_distance(&[], 1, 100.0), f32::MAX);
    }
#[test]
    fn los_probe_stops_at_block() {
        // i=1,2 は通過、i=3 で遮蔽 → result は 2*step。
        let d = los_probe_distance(10, 50.0, &|i| i >= 3);
        assert_eq!(d, 100.0);
        let d2 = los_probe_distance(3, 50.0, &|_| false);
        assert_eq!(d2, 150.0);
    }
}
