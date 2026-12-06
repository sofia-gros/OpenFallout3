//! マルチレイ形状の統計と境界計算（B013 残り分）。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 統計収集のシーム。
pub trait RayStatisticsCollector {
    /// 名前つき配列を追加する。
    fn add_array(&mut self, name: &str, count: usize);
    /// 基底統計を追加する。
    fn add_base_statistics(&mut self);
}

/// レイ群を統計へ追加する（配列追加の後に基底統計）。
pub fn add_rays_to_statistics(collector: &mut dyn RayStatisticsCollector, ray_count: usize) {
    collector.add_array("Rays", ray_count);
    collector.add_base_statistics();
}

/// 変換済みレイ端点群から境界を求める（部分着地）。
///
/// 点列変換はシーム。最小・最大の初期値は呼び出し側が渡す
/// （元は固定テーブル値で、本下書きでは値を特定できないため）。
/// 各レイについて終点、始点の順に最小・最大を更新する。
pub fn multiray_aabb(
    rays: &[(Vec4, Vec4)],
    transform_points: &mut dyn FnMut(&[(Vec4, Vec4)]) -> Vec<(Vec4, Vec4)>,
    initial_min: Vec4,
    initial_max: Vec4,
) -> (Vec4, Vec4) {
    let world = transform_points(rays);
    let mut mn = initial_min;
    let mut mx = initial_max;
    for (start, end) in &world {
        for i in 0..4 {
            mn[i] = mn[i].min(end[i]);
            mx[i] = mx[i].max(end[i]);
            mn[i] = mn[i].min(start[i]);
            mx[i] = mx[i].max(start[i]);
        }
    }
    (mn, mx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Col {
        log: RefCell<Vec<String>>,
    }
    impl RayStatisticsCollector for Col {
        fn add_array(&mut self, name: &str, count: usize) {
            self.log.borrow_mut().push(format!("{name}:{count}"));
        }
        fn add_base_statistics(&mut self) {
            self.log.borrow_mut().push("base".into());
        }
    }

    #[test]
    fn statistics_order() {
        let col = Col { log: RefCell::new(vec![]) };
        let mut col = col;
        add_rays_to_statistics(&mut col, 3);
        assert_eq!(*col.log.borrow(), vec!["Rays:3", "base"]);
    }

    #[test]
    fn aabb_min_max() {
        let rays = [([0.0, 0.0, 0.0, 0.0], [2.0, -1.0, 5.0, 0.0])];
        let (mn, mx) = multiray_aabb(&rays, &mut |r| r.to_vec(), [10.0; 4], [-10.0; 4]);
        assert_eq!(mn, [0.0, -1.0, 0.0, 0.0]);
        assert_eq!(mx, [2.0, 0.0, 5.0, 0.0]);
    }
}
