//! ピック結果の並び替え、消去、実行判定とコールバック表の初期化記録。
//!
//! 結果レコードは当たり距離と優先度を持つ。並び替えは選択ソート相当の
//! 入れ替え順序をそのまま再現する。

/// ピック結果レコード。
#[derive(Clone, Debug, PartialEq)]
pub struct PickRecord {
    /// 当たり距離。
    pub hit_distance: f32,
    /// 優先度（小さいほど優先）。
    pub priority: f32,
    /// 親参照があるか。
    pub has_parent_ref: bool,
    /// 参照先があるか。
    pub has_referenced_ref: bool,
}

/// ピック結果集合。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PickResults {
    /// 有効件数。
    pub valid_count: usize,
    /// レコード列（確保済み全体）。
    pub records: Vec<Option<PickRecord>>,
    /// 解放済みかどうか。
    pub freed: bool,
}

impl PickResults {
    /// 有効範囲を取得する。
    pub fn get_at(&self, index: usize) -> Option<&PickRecord> {
        self.records.get(index).and_then(|r| r.as_ref())
    }

    /// 有効範囲へ設定する。
    pub fn set_at(&mut self, index: usize, record: PickRecord) {
        if index < self.records.len() {
            self.records[index] = Some(record);
        }
    }

    /// 結果を当たり距離の昇順に入れ替える（コールバック呼出し相当の並び替え）。
    /// 外側 i、内側 j=i+1.. の順に、より近いものを i へ持ってくる。
    pub fn sort_by_hit_distance(&mut self) {
        for i in 0..self.valid_count {
            let mut record = match self.get_at(i).cloned() {
                Some(r) => r,
                None => continue,
            };
            for j in (i + 1)..self.valid_count {
                let other = match self.get_at(j).cloned() {
                    Some(r) => r,
                    None => continue,
                };
                if other.hit_distance < record.hit_distance {
                    self.set_at(j, record.clone());
                    self.set_at(i, other.clone());
                    record = other;
                }
            }
        }
    }

    /// 最も優先度の低い（優先度値が最小の）レコードを先頭へ移し、有効件数を 1 にする。
    /// 件数が 0 なら何もしない。先頭と最小のものを入れ替える。
    pub fn move_lowest_priority_to_front(&mut self) {
        if self.valid_count == 0 {
            return;
        }
        // 有効件数を records 長として扱うキュー形状では valid_count が件数。
        let count = self.valid_count;
        let first = match self.get_at(0).cloned() {
            Some(r) => r,
            None => return,
        };
        let mut lowest = first.clone();
        let mut lowest_index = 0usize;
        for i in (lowest_index + 1)..count {
            if let Some(item) = self.get_at(i).cloned() {
                if item.priority < lowest.priority {
                    lowest = item;
                    lowest_index = i;
                }
            }
        }
        self.set_at(lowest_index, first);
        self.set_at(0, lowest);
        self.valid_count = 1;
    }

    /// 全レコードを解放する。各レコードについて親参照・参照先の順に
    /// 参照を外し、レコードを解放し、最後に配列自体を解放する流れを記録する。
    pub fn clear_record(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        for i in 0..self.records.len() {
            if let Some(record) = self.records[i].take() {
                if record.has_parent_ref {
                    out.push(format!("dec_parent_{i}"));
                }
                if record.has_referenced_ref {
                    out.push(format!("dec_referenced_{i}"));
                }
                out.push(format!("deallocate_{i}"));
            }
        }
        out.push("free_array".to_string());
        self.freed = true;
        self.valid_count = 0;
        out
    }
}

/// ピックの並び替え方法。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickSortMode {
    /// 並び替えない。
    NoSort,
    /// その他（並び替える）。
    Sort,
}

/// ピックの交差方法。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickIntersectionMode {
    /// 境界のみ。
    BoundIntersect,
    /// その他。
    Other,
}

/// ピックの探索方法。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickMode {
    /// 全て探す。
    FindAll,
    /// その他。
    Other,
}

/// ピック実行の判定。
/// 追加でなければ有効件数を 0 にする。交差が見つからないか有効件数が
/// 0 なら偽。並び替え条件を満たし有効件数が 2 以上なら、全探索では
/// 距離順並び替え、それ以外では最高優先コールバックのシームを呼ぶ。
pub fn perform_pick(
    results: &mut PickResults,
    append: bool,
    intersections_found: bool,
    sort_mode: PickSortMode,
    intersection_mode: PickIntersectionMode,
    pick_mode: PickMode,
    log: &mut Vec<String>,
) -> bool {
    if !append {
        results.valid_count = 0;
    }
    if !intersections_found || results.valid_count == 0 {
        return false;
    }
    if sort_mode != PickSortMode::NoSort
        && intersection_mode != PickIntersectionMode::BoundIntersect
        && results.valid_count > 1
    {
        if pick_mode == PickMode::FindAll {
            results.sort_by_hit_distance();
        } else {
            log.push("find_highest_priority_callback".to_string());
        }
    }
    true
}

/// ストリームコールバック初期化済みかどうかと登録カウンタ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StreamCallbackRegistry {
    /// 初期化済みかどうか。
    pub initialized: bool,
    /// 登録カウンタ。
    pub register_count: i32,
    /// 交差関数の表（名前の列、36 要素）。
    pub intersection_table: Vec<Option<String>>,
}

impl StreamCallbackRegistry {
    /// 初期化。既に初期化済みなら何もしない。
    /// 交差関数の表は決められた位置だけ名前が入り、それ以外は空になる。
    pub fn init(&mut self) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        let mut table: Vec<Option<String>> = vec![None; 36];
        table[0] = Some("check_swept_sphere_overlap".to_string());
        table[6] = Some("intersects_sphere_and_box".to_string());
        table[12] = Some("sweep_sphere_against_capsule".to_string());
        table[14] = Some("is_capsule_swept_hit".to_string());
        table[28] = Some("find_matching_item_pair".to_string());
        self.intersection_table = table;
    }

    /// 終了処理。初期化済みの場合だけ登録を外し、表を解放して状態を戻す。
    pub fn shutdown(&mut self) {
        if self.initialized {
            self.initialized = false;
            self.intersection_table.clear();
        }
    }

    /// 登録カウンタを増やし、増やす前が 0 の場合だけ初期化登録を行う。
    pub fn register_once(&mut self) -> bool {
        let previous = self.register_count;
        self.register_count += 1;
        if previous == 0 {
            self.init();
            return true;
        }
        false
    }
}

/// テクスチャプール。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TexturePool {
    /// 確保済みテクスチャの識別値列。
    pub textures: Vec<i32>,
    /// 次に使う位置。
    pub next: usize,
}

impl TexturePool {
    /// 次のテクスチャを得る。残りがあれば既存へ値を設定して位置を進め、
    /// なければ新規作成して追加し、位置を進める。
    pub fn get_texture(&mut self, value: i32) -> i32 {
        if self.next < self.textures.len() {
            let texture = self.textures[self.next];
            // 既存テクスチャへ値を設定するシーム（識別値は保持）。
            let _ = texture;
            self.textures[self.next] = value;
            self.next += 1;
            return self.textures[self.next - 1];
        }
        self.textures.push(value);
        self.next += 1;
        value
    }
}

/// ピック本体の破棄。結果集合を消去することだけを行う。
pub fn destroy_pick(results: &mut PickResults) -> Vec<String> {
    results.clear_record()
}

/// 結果集合の破棄。消去し、解放フラグの第 1 ビットが立っていれば自身も解放済みにする。
pub fn destroy_results(results: &mut PickResults, free_flag: u8) -> bool {
    results.clear_record();
    free_flag & 1 != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(dist: f32, prio: f32) -> PickRecord {
        PickRecord { hit_distance: dist, priority: prio, has_parent_ref: false, has_referenced_ref: false }
    }

    #[test]
    fn sort_literals() {
        let mut r = PickResults {
            valid_count: 3,
            records: vec![Some(rec(30.0, 0.0)), Some(rec(10.0, 0.0)), Some(rec(20.0, 0.0))],
            freed: false,
        };
        r.sort_by_hit_distance();
        let dists: Vec<f32> = r.records.iter().map(|x| x.as_ref().unwrap().hit_distance).collect();
        assert_eq!(dists, vec![10.0, 20.0, 30.0]);
    }

    #[test]
    fn lowest_priority_front() {
        let mut r = PickResults {
            valid_count: 3,
            records: vec![Some(rec(0.0, 5.0)), Some(rec(0.0, 1.0)), Some(rec(0.0, 3.0))],
            freed: false,
        };
        r.move_lowest_priority_to_front();
        assert_eq!(r.valid_count, 1);
        assert_eq!(r.records[0].as_ref().unwrap().priority, 1.0);
        assert_eq!(r.records[1].as_ref().unwrap().priority, 5.0);
    }

    #[test]
    fn registry_and_pool() {
        let mut reg = StreamCallbackRegistry::default();
        assert!(reg.register_once());
        assert!(!reg.register_once());
        assert_eq!(reg.intersection_table.len(), 36);
        assert_eq!(reg.intersection_table[0].as_deref(), Some("check_swept_sphere_overlap"));
        assert_eq!(reg.intersection_table[1], None);
        reg.shutdown();
        assert!(!reg.initialized);
        let mut pool = TexturePool::default();
        assert_eq!(pool.get_texture(7), 7);
        assert_eq!(pool.next, 1);
        assert_eq!(pool.get_texture(8), 8);
    }

    #[test]
    fn perform_pick_flow() {
        let mut r = PickResults {
            valid_count: 2,
            records: vec![Some(rec(2.0, 0.0)), Some(rec(1.0, 0.0))],
            freed: false,
        };
        let mut log = Vec::new();
        assert!(perform_pick(&mut r, true, true, PickSortMode::Sort, PickIntersectionMode::Other, PickMode::FindAll, &mut log));
        assert_eq!(r.records[0].as_ref().unwrap().hit_distance, 1.0);
        assert!(!perform_pick(&mut r, false, true, PickSortMode::Sort, PickIntersectionMode::Other, PickMode::FindAll, &mut log));
    }
}
