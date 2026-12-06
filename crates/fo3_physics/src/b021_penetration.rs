//! B021 ドラフト: 凸浸透ユーティリティ。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// シンプレックスエントリ（台帳 G307:7）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SimplexEntry {
    /// 点 A
    pub point_a: Vec4,
    /// 点 B
    pub point_b: Vec4,
    /// 第3値
    pub third: Vec4,
    /// フラグ
    pub flag: i32,
}

/// シンプレックス（台帳 G307:7）。
#[derive(Debug, Clone, PartialEq)]
pub struct Simplex {
    /// エントリ列
    pub entries: Vec<SimplexEntry>,
    /// エントリ数
    pub num: i32,
    /// 第3値
    pub third_value: i32,
}

impl Simplex {
    /// エントリの設定（台帳 G307:7）。
    /// 件数を 4 にし、4 件分の 3 ベクトルとフラグ 0 を写してから
    /// 後段シームを呼び、第3値を 0 にする。
    pub fn set_entries(&mut self, a: &[Vec4], b: &[Vec4], c: &[Vec4], post: fn()) {
        self.num = 4;
        for i in 0..4 {
            self.entries[i].point_a = a[i];
            self.entries[i].point_b = b[i];
            self.entries[i].third = c[i];
            self.entries[i].flag = 0;
        }
        post();
        self.third_value = 0;
    }
}

/// ベクトル三つ組の蓄積（台帳 G307:5）。
#[derive(Debug, Clone, PartialEq)]
pub struct VectorTripleStore {
    /// 第1スロット列（オフセット 0x68）
    pub slots_first: Vec<Vec4>,
    /// 第2スロット列（オフセット 0x60）
    pub slots_second: Vec<Vec4>,
    /// 第3スロット列（オフセット 0x64）
    pub slots_third: Vec<Vec4>,
    /// 件数（オフセット 0x6c）
    pub count: i32,
}

impl VectorTripleStore {
    /// 三つ組の追加（台帳 G307:5）。
    /// 現在件数の位置へ 3 ベクトルを写し、件数を 1 増やす。
    pub fn push_triple(&mut self, src: &[Vec4; 3]) {
        let idx = self.count as usize;
        self.slots_first[idx] = src[0];
        self.slots_second[idx] = src[1];
        self.slots_third[idx] = src[2];
        self.count = idx as i32 + 1;
    }
}

/// 浸透ソルバのシーム（台帳 G307:2）。
pub struct PenetrationSeams {
    /// 前進ステップ（成功で 1）
    pub step: fn(&mut i32) -> i32,
    /// 最近エントリの取得
    pub nearest_entry: fn(&Simplex) -> usize,
    /// エントリの充填
    pub fill_entry: fn(usize, &mut SimplexEntry),
    /// 展開（成功で 1）
    pub expand: fn(&mut Simplex, usize, usize, &mut i32) -> i32,
    /// 終了処理
    pub finish: fn(&Simplex, usize, i32),
    /// 時刻取得
    pub time_now: fn() -> f64,
    /// 時刻原点
    pub time_origin: f64,
    /// 時刻スケール
    pub time_scale: f64,
}

/// 浸透ソルバ（台帳 G307:2）— 部分着地。
/// ステップ成功→結果 3 ならシンプレックスを組み直して展開し、
/// 失敗が続く間は上限 0x37 と反復 0x14 回で打ち切る状態機械。
/// 中核の分岐順序は着地し、各下位処理はシームに残す。
pub fn solve_penetration(
    seams: &PenetrationSeams,
    simplex: &mut Simplex,
    store: &VectorTripleStore,
    arg: i32,
    counter: &mut i32,
    flag: &mut i32,
    center: &mut Vec4,
) -> i32 {
    loop {
        let mut res = 0i32;
        if (seams.step)(&mut res) == 1 {
            let mut ret = res;
            if ret != 3 {
                return ret;
            }
            simplex.set_entries(
                &store.slots_second,
                &store.slots_third,
                &store.slots_first,
                || {},
            );
            let mut vi = (seams.nearest_entry)(simplex);
            let e_index = simplex.num as usize;
            simplex.num += 1;
            simplex.entries[e_index].flag = 0;
            let mut entry = simplex.entries[e_index];
            (seams.fill_entry)(vi, &mut entry);
            simplex.entries[e_index] = entry;
            if (seams.expand)(simplex, vi, e_index, &mut res) != 1 {
                loop {
                    let n = simplex.num;
                    if n >= 0x37 {
                        ret = 2;
                        (seams.finish)(simplex, vi, arg);
                        return ret;
                    }
                    vi = (seams.nearest_entry)(simplex);
                    simplex.num += 1;
                    let idx = n as usize;
                    simplex.entries[idx].flag = 0;
                    let mut e = simplex.entries[idx];
                    (seams.fill_entry)(vi, &mut e);
                    simplex.entries[idx] = e;
                    if (seams.expand)(simplex, vi, idx, &mut res) == 1 {
                        break;
                    }
                    ret = res;
                    if ret != 3 {
                        (seams.finish)(simplex, vi, arg);
                        return ret;
                    }
                    *counter += 1;
                    if *counter == 1 {
                        *flag = 1;
                        continue;
                    }
                    if *counter >= 0x14 {
                        *flag = 0;
                        let f = (((seams.time_now)() - seams.time_origin) * seams.time_scale)
                            as f32;
                        *center = [center[0] + f, center[1] + f, center[2] + f, center[3] + f];
                    }
                    (seams.finish)(simplex, vi, arg);
                    return ret;
                }
            }
            (seams.finish)(simplex, vi, arg);
            return ret;
        }
    }
}

/// 計時名（台帳 G307:3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenetrationTimer {
    /// 浸透テスト開始
    PenetrationBegin,
    /// 終了
    End,
}

/// 浸透テスト（台帳 G307:3）。
/// ソルバを構築して解き、結果が 3 なら後段シームで解き直して
/// 結果を 1 にする。計時で全体を挟む。
pub fn test_penetration(
    timer: &mut dyn FnMut(PenetrationTimer),
    solve: fn(i32) -> i32,
    fallback: fn(),
    arg: i32,
) -> i32 {
    timer(PenetrationTimer::PenetrationBegin);
    let mut res = solve(arg);
    if res == 3 {
        fallback();
        res = 1;
    }
    timer(PenetrationTimer::End);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_triple_stores() {
        let mut store = VectorTripleStore {
            slots_first: vec![[0.0; 4]; 55],
            slots_second: vec![[0.0; 4]; 55],
            slots_third: vec![[0.0; 4]; 55],
            count: 0,
        };
        store.push_triple(&[[1.0; 4], [2.0; 4], [3.0; 4]]);
        assert_eq!(store.count, 1);
        assert_eq!(store.slots_first[0], [1.0; 4]);
        assert_eq!(store.slots_second[0], [2.0; 4]);
        assert_eq!(store.slots_third[0], [3.0; 4]);
    }

    #[test]
    fn set_entries_writes_four() {
        let mut simplex = Simplex {
            entries: vec![SimplexEntry::default(); 55],
            num: 0,
            third_value: 9,
        };
        let a = [[1.0; 4]; 4];
        simplex.set_entries(&a, &a, &a, || {});
        assert_eq!(simplex.num, 4);
        assert_eq!(simplex.third_value, 0);
        assert_eq!(simplex.entries[3].point_a, [1.0; 4]);
    }
}
