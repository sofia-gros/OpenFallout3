//! B079 ワールド系: ブロードフェーズのペア探索と、拘束のワールド追加。
//!
//! ポインタで結ばれた原典の構造は、インデクスとオフセットで置き換えたシーム構造で再現する。
//! 計算順序 (走査順・挿入位置決定・ランタイム領域の詰め替え) は台帳トレースに一致させる。

use crate::b079_core::{Aabb, Vec4};

/// ペア記録。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairRecord {
    /// 補間パラメータ0。
    pub p0: Vec4,
    /// 点Aのキー。
    pub key_point_a: i16,
    /// 点Bのキー。
    pub key_point_b: i16,
    /// 補間パラメータ1。
    pub p1: Vec4,
}

/// ペア探索器 (ledger-G029:5)。
pub struct PairFinder {
    /// 初回走査済みフラグ。
    pub flag: bool,
    /// アイテム数。
    pub item_count: i16,
    /// 順序インデクス列。
    pub idx: Vec<i16>,
    /// インデクス付き値 (0/1/2 のマークに使う)。
    pub indexed_values: Vec<i32>,
}

impl PairFinder {
    /// ペア探索を実行する。ペアが1件以上あれば真。
    ///
    /// `get_box` はボックスベクトル取得、`sink` は AABB 受け口、`tester` はペア検査
    /// (p0/p1 を書き込む)、`collect_reachable` は到達可能ノード収集の各シーム。
    /// `aabb_init_min`/`aabb_init_max` は原典の定数スカラ (実値未同定のためシーム引数)。
    #[allow(clippy::too_many_arguments)]
    pub fn find_pairs(
        &mut self,
        aabb_init_min: f32,
        aabb_init_max: f32,
        get_box: &dyn Fn(i16) -> Vec4,
        sink: &mut dyn FnMut(&Aabb),
        tester: &mut dyn FnMut(&Vec4, &Vec4, &mut Vec4, &mut Vec4) -> bool,
        collect_reachable: &dyn Fn(i32) -> Vec<i32>,
        out: &mut Vec<PairRecord>,
    ) -> bool {
        out.clear();
        if !self.flag {
            let mut aabb = Aabb { min: Vec4::all(aabb_init_min), max: Vec4::all(aabb_init_max) };
            let mut i: i16 = 1;
            while i < self.item_count {
                let idx = self.idx[i as usize];
                if self.indexed_values[idx as usize] != 0 {
                    let a = get_box(idx);
                    let b = get_box(i);
                    aabb.include_point(&a);
                    aabb.include_point(&b);
                }
                i += 1;
            }
            if aabb.is_valid() {
                sink(&aabb);
            }
            let mut p0 = Vec4::zero();
            let mut p1 = Vec4::zero();
            let mut i: i16 = 1;
            while i < self.item_count {
                let idx = self.idx[i as usize];
                if self.indexed_values[idx as usize] != 0 {
                    let a = get_box(idx);
                    let b = get_box(i);
                    if tester(&a, &b, &mut p0, &mut p1) {
                        out.push(PairRecord { p0, key_point_a: idx, key_point_b: i, p1 });
                    }
                }
                i += 1;
            }
        }
        for k in 0..self.indexed_values.len() {
            self.indexed_values[k] = 0;
        }
        if out.is_empty() {
            self.flag = true;
            return false;
        }
        for j in 0..out.len() {
            let c = out[j].key_point_a as usize;
            if self.indexed_values[c] != 2 {
                self.indexed_values[c] = 1;
            }
            let list = collect_reachable(out[j].key_point_a as i32);
            for p in list {
                if self.indexed_values[p as usize] != 2 {
                    self.indexed_values[p as usize] = 2;
                }
            }
        }
        true
    }
}
