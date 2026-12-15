use glam::Vec3;
use std::collections::{HashMap, HashSet};

/// 原典の屋外セルグリッド幅 `uGridsToLoad` の exe 内蔵 INI 既定値。
///
/// 根拠: Fallout3.exe の設定コレクション実測に基づくプロジェクト内
/// INI 台帳 (`crates/fo3_ui/src/ini_registry.rs` の
/// `("General", "uGridsToLoad", "5")`)。原典はプレイヤーを中心に
/// 5×5 セルを常駐させる。実 INI による上書きの接続は Step 19
/// (INI 完全読込) の担当であり、現時点では既定値を用いる。
pub const U_GRIDS_TO_LOAD_DEFAULT: i32 = 5;

/// 屋外ストリーミングのロード半径 (中心セルから各方向へのセル数)。
/// `uGridsToLoad` は中心を含む全体幅のため半径は (幅 - 1) / 2。
pub const EXTERIOR_LOAD_RADIUS: i32 = (U_GRIDS_TO_LOAD_DEFAULT - 1) / 2;

/// ワールド空間のセルストリーミング所有権レジストリ。
///
/// グリッド ↔ セルの対応とセルごとの参照数を一元管理する。グリッド座標を
/// 持たないセル (ワールドのパーシステントセル等) は範囲内の全グリッドから
/// 参照されるため、参照数が 0 になるまでアンロードしてはならない。
/// ロード/アンロードの実作業は呼び出し側が行い、本構造は「どのセルが
/// 新規に必要か / どのセルが不要になったか」の判定だけを担う。
pub struct WorldStreamer {
    pub current_grid: Option<(i32, i32)>,
    pub loaded_grids: HashSet<(i32, i32)>,
    pub loaded_cells_by_grid: HashMap<(i32, i32), Vec<u32>>,
    /// セル FormID → そのセルを参照しているグリッド数。
    pub cell_refcounts: HashMap<u32, u32>,
    pub world_edid: String,
    pub radius: i32,
}

impl WorldStreamer {
    pub fn new(world_edid: String, radius: i32) -> Self {
        Self {
            current_grid: None,
            loaded_grids: HashSet::new(),
            loaded_cells_by_grid: HashMap::new(),
            cell_refcounts: HashMap::new(),
            world_edid,
            radius,
        }
    }

    /// プレイヤー座標から現在のグリッドを計算
    pub fn calculate_grid(pos: Vec3) -> (i32, i32) {
        let x = (pos.x / fo3_esm::LAND_REAL_SIZE).floor() as i32;
        let y = (pos.y / fo3_esm::LAND_REAL_SIZE).floor() as i32;
        (x, y)
    }

    /// グリッドが変化したかどうかを確認し、更新が必要なら (to_load, to_unload) のリストを返す。
    ///
    /// 本メソッドはロード済み集合を変更しない。呼び出し側が実際のロード完了後に
    /// `register_grid_cells`、アンロード時に `unregister_grid` を呼ぶこと。
    /// (ロード前に集合へ入れてしまうと、ロード失敗時に「ロード済みだが実体が無い」
    /// 状態になり、対象グリッドが二度と再試行されなくなる。)
    pub fn check_update(&mut self, pos: Vec3) -> Option<(Vec<(i32, i32)>, Vec<(i32, i32)>)> {
        let grid = Self::calculate_grid(pos);
        if Some(grid) == self.current_grid {
            return None;
        }

        self.current_grid = Some(grid);
        let mut target_grids = HashSet::new();
        for x in (grid.0 - self.radius)..=(grid.0 + self.radius) {
            for y in (grid.1 - self.radius)..=(grid.1 + self.radius) {
                target_grids.insert((x, y));
            }
        }

        let to_load: Vec<(i32, i32)> = target_grids
            .difference(&self.loaded_grids)
            .copied()
            .collect();
        let to_unload: Vec<(i32, i32)> = self
            .loaded_grids
            .difference(&target_grids)
            .copied()
            .collect();

        if to_load.is_empty() && to_unload.is_empty() {
            return None;
        }

        Some((to_load, to_unload))
    }

    /// グリッドが現在の対象範囲 (current_grid ± radius) 内にあるか。
    /// バックグラウンドロードの結果取り込み時に、到着が遅れた結果を
    /// 現在の対象範囲と照合するために使う (Phase 12-H)。
    pub fn wants_grid(&self, grid: (i32, i32)) -> bool {
        match self.current_grid {
            Some(cur) => {
                (grid.0 - cur.0).abs() <= self.radius && (grid.1 - cur.1).abs() <= self.radius
            }
            None => false,
        }
    }

    /// セルの現在の参照数を返す (未登録は 0)。
    pub fn cell_refcount(&self, cell_id: u32) -> u32 {
        self.cell_refcounts.get(&cell_id).copied().unwrap_or(0)
    }

    /// グリッド分のセルを登録し、今回初めて必要になった (参照数 0→1) セルを返す。
    /// 呼び出し側は戻り値のセルだけを実ロードすればよい (既登録セルは共有)。
    pub fn register_grid_cells(&mut self, grid: (i32, i32), cells: &[u32]) -> Vec<u32> {
        let mut newly = Vec::new();
        let entry = self.loaded_cells_by_grid.entry(grid).or_default();
        for &cell in cells {
            if entry.contains(&cell) {
                continue;
            }
            entry.push(cell);
            let count = self.cell_refcounts.entry(cell).or_insert(0);
            if *count == 0 {
                newly.push(cell);
            }
            *count += 1;
        }
        self.loaded_grids.insert(grid);
        newly
    }

    /// グリッドの登録を解除し、参照数が 0 になって不要になったセルを返す。
    /// 呼び出し側は戻り値のセルだけを実アンロードすればよい。
    pub fn unregister_grid(&mut self, grid: &(i32, i32)) -> Vec<u32> {
        let mut unloaded = Vec::new();
        if let Some(cells) = self.loaded_cells_by_grid.remove(grid) {
            for cell in cells {
                if let Some(count) = self.cell_refcounts.get_mut(&cell) {
                    *count = count.saturating_sub(1);
                    if *count == 0 {
                        unloaded.push(cell);
                    }
                }
            }
            self.cell_refcounts.retain(|_, c| *c > 0);
        }
        self.loaded_grids.remove(grid);
        unloaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_cell_survives_until_last_grid_unregisters() {
        let mut s = WorldStreamer::new("Wasteland".to_string(), 1);
        // グリッド A: セル 10, 11 と共有セル 99 / グリッド B: セル 12 と共有セル 99
        assert_eq!(s.register_grid_cells((0, 0), &[10, 11, 99]), vec![10, 11, 99]);
        assert_eq!(s.register_grid_cells((1, 0), &[12, 99]), vec![12]);
        assert_eq!(s.cell_refcount(99), 2);

        // A を解除しても共有セル 99 は残る
        assert_eq!(s.unregister_grid(&(0, 0)), vec![10, 11]);
        assert_eq!(s.cell_refcount(99), 1);
        // B を解除して初めて 99 が不要になる
        assert_eq!(s.unregister_grid(&(1, 0)), vec![12, 99]);
        assert!(s.cell_refcounts.is_empty());
        assert!(s.loaded_grids.is_empty());
    }

    #[test]
    fn reregister_same_grid_does_not_double_count() {
        let mut s = WorldStreamer::new("Wasteland".to_string(), 1);
        assert_eq!(s.register_grid_cells((0, 0), &[10]), vec![10]);
        assert_eq!(s.register_grid_cells((0, 0), &[10]), Vec::<u32>::new());
        assert_eq!(s.cell_refcount(10), 1);
        assert_eq!(s.unregister_grid(&(0, 0)), vec![10]);
    }

    #[test]
    fn check_update_does_not_mutate_loaded_set() {
        let mut s = WorldStreamer::new("Wasteland".to_string(), 0);
        s.register_grid_cells((0, 0), &[10]);
        // プレイヤーが隣グリッドへ移動: ロード/アンロード候補が返るが、
        // 実際の登録は呼び出し側が行うまで集合は変わらない。
        let (to_load, to_unload) = s
            .check_update(Vec3::new(fo3_esm::LAND_REAL_SIZE * 1.5, 0.0, 0.0))
            .expect("grid change must produce work");
        assert_eq!(to_load, vec![(1, 0)]);
        assert_eq!(to_unload, vec![(0, 0)]);
        assert!(s.loaded_grids.contains(&(0, 0)));
        assert!(!s.loaded_grids.contains(&(1, 0)));
        // 同じ位置では再報告しない
        assert!(s
            .check_update(Vec3::new(fo3_esm::LAND_REAL_SIZE * 1.5, 0.0, 0.0))
            .is_none());
    }

    #[test]
    fn repeated_register_unregister_cycles_return_to_baseline() {
        let mut s = WorldStreamer::new("Wasteland".to_string(), 1);
        for _ in 0..5 {
            s.register_grid_cells((0, 0), &[10, 99]);
            s.register_grid_cells((1, 0), &[11, 99]);
            s.unregister_grid(&(0, 0));
            s.unregister_grid(&(1, 0));
        }
        assert!(s.cell_refcounts.is_empty());
        assert!(s.loaded_cells_by_grid.is_empty());
        assert!(s.loaded_grids.is_empty());
    }
}
