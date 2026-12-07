//! 範囲表・シェルソート・参照差替え・戦闘行動・タスク前提条件等の下書き。

/// 範囲表検索: 4区間の [開始, 終了) に入る区間番号を返し、無ければ -1。
pub fn range_table_lookup(starts: &[u32; 4], ends: &[u32; 4], index: u32) -> i32 {
    for i in 0..4 {
        if index >= starts[i] && index < ends[i] {
            return i as i32;
        }
    }
    -1
}

/// 間隔列 (1,4,13,...) を使うシェルソート。キー比較は「小さい方を前へ」。
/// ソート後に上限を超える末尾を null 化しながら切り詰める。
/// 入口でロック取得 (引数 0) を、出口で解放を呼ぶ。
pub fn shell_sort_and_trim<T: Clone, K: PartialOrd>(
    items: &mut Vec<Option<T>>,
    key: impl Fn(&T) -> K,
    limit: usize,
    mut acquire: impl FnMut(i32),
    mut unlock: impl FnMut(),
) {
    acquire(0);
    let last = items.len() as i32 - 1;
    if last < 1 {
        // 要素が1以下でも切詰めは行われる
    } else {
        let mut h = 1i32;
        while h <= last / 9 {
            h = 3 * h + 1;
        }
        while h > 0 {
            let mut i = h;
            while i <= last {
                let value = items[i as usize].clone();
                let mut j = i;
                while j >= h {
                    let prev = items[(j - h) as usize].clone();
                    let kv = value.as_ref().map(&key);
                    let kp = prev.as_ref().map(&key);
                    if !(kv < kp) {
                        break;
                    }
                    items[j as usize] = items[(j - h) as usize].clone();
                    j -= h;
                }
                items[j as usize] = value;
                i += 1;
            }
            h /= 3;
        }
    }
    while items.len() > limit {
        let n = items.len();
        items[n - 1] = None;
        items.truncate(n - 1);
    }
    unlock();
}

/// 参照差替えの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RefSwap {
    /// 旧参照を解放したか
    pub released_old: bool,
    /// 新参照を加算したか
    pub increfed_new: bool,
    /// 実際に差替えたか
    pub changed: bool,
}

/// 参照差替え: 旧値と異なるときだけ、旧を解放し、フィールドへ代入し、
/// 新値が非0なら参照カウントを加算する（この順序で実行する）。
pub fn ref_swap(
    old: usize,
    new: usize,
    mut release: impl FnMut(usize),
    mut assign: impl FnMut(usize),
    mut incref: impl FnMut(usize),
) -> RefSwap {
    if old == new {
        return RefSwap { released_old: false, increfed_new: false, changed: false };
    }
    if old != 0 {
        release(old);
    }
    assign(new);
    if new != 0 {
        incref(new);
    }
    RefSwap { released_old: old != 0, increfed_new: new != 0, changed: true }
}

/// 最良候補探索の条件: リストが空でない前提で、種別6・副要素あり・
/// 現在の最良より小さい・所有者が対象と一致・値述語が真、を全て満たすもの。
pub fn candidate_better(kind: i32, has_sub: bool, score: f32, best: f32, owner_matches: bool, value_ok: bool) -> bool {
    kind == 6 && has_sub && score < best && owner_matches && value_ok
}

/// 最良候補探索の1要素。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BestCandidate {
    /// 種別（6 のものだけが対象）
    pub kind: i32,
    /// 副要素があるか
    pub has_sub: bool,
    /// スコア（小さいほど良い）
    pub score: f32,
    /// 副要素の所有者 ID（所有者が無い場合は None）
    pub owner_id: Option<usize>,
}

/// 最良候補の探索と発動: リストが空でなければ先頭から辿り、各要素について
/// 種別6・副要素あり・現在の最良より小さい・所有者 ID が対象と一致・値述語が真、
/// の順に短絡評価し（値述語は前段が全て真のときだけ呼ぶ）、全て満たす最小スコアの
/// 候補を記録する。見つかれば2つの発動処理を順に行い真を、無ければ偽を返す。
pub fn search_and_activate_best(
    list_empty: bool,
    entries: &[BestCandidate],
    target: usize,
    mut value_ok: impl FnMut() -> bool,
    mut activate_first: impl FnMut(usize),
    mut activate_second: impl FnMut(usize),
) -> bool {
    if list_empty {
        return false;
    }
    let mut best = f32::MAX;
    let mut found: Option<usize> = None;
    for (index, entry) in entries.iter().enumerate() {
        if entry.kind == 6 && entry.has_sub && entry.score < best {
            if let Some(owner) = entry.owner_id {
                if owner == target && value_ok() {
                    best = entry.score;
                    found = Some(index);
                }
            }
        }
    }
    if let Some(index) = found {
        activate_first(index);
        activate_second(index);
        return true;
    }
    false
}

/// 戦闘行動の生成: 種別を保持し、記述子表から種別位置の値を引く。
pub fn combat_action_descriptor<T: Clone>(table: &[T], action_type: usize) -> (usize, T) {
    (action_type, table[action_type].clone())
}

/// タスク生成時のフラグ設定呼出し列（第1タスク型）。
pub fn task_flag_calls_first() -> Vec<(u8, u32, u32)> {
    vec![
        (0, 3, 0),
        (0, 8, 0),
        (1, 5, 1),
        (1, 6, 0),
        (1, 11, 0),
        (1, 10, 0),
        (2, 0, 1),
    ]
}

/// タスク生成時のフラグ設定呼出し列（第2タスク型）。
pub fn task_flag_calls_second() -> Vec<(u8, u32, u32)> {
    vec![(0, 3, 0), (0, 8, 0), (1, 5, 1), (1, 11, 3), (1, 10, 3), (2, 0, 1)]
}

/// 配置試行の回転角前進: 前進時のみ、角度へ asin(min(1, 半幅/配置距離)) を
/// 二度加え（途中で回転行列を作る）、一回転分を超えたら引く。
pub fn advance_spin_angle(angle: f32, span: f32, place_dist: f32, full_turn: f32) -> (f32, f32) {
    let mut a = angle;
    if a != 0.0 {
        a += (span * 0.5 / place_dist).min(1.0).asin();
    }
    let used = a;
    a += (span * 0.5 / place_dist).min(1.0).asin();
    if a > full_turn {
        a -= full_turn;
    }
    (used, a)
}

/// 配置試行回数: 周囲試行ありなら10、無しなら0（ループは i<=tries で回る）。
pub fn placement_tries(try_around: bool) -> i32 {
    if try_around {
        10
    } else {
        0
    }
}

/// 試行 i>=1 の方向回転角: (i-1) * (2π / 試行回数)。
pub fn placement_step_angle(i: i32, tries: i32) -> f32 {
    (i - 1) as f32 * (6.283_185_5 / tries as f32)
}

/// 命中時の引き戻し: 命中長 - 半幅。配置点は眼位置 + 方向×引き戻し。
pub fn placement_pullback(hit_len: f32, span: f32) -> f32 {
    hit_len - span / 2.0
}

/// 配置失敗時の持ち上げ量: min(64, 半幅)。
pub fn placement_lift(span: f32) -> f32 {
    64.0f32.min(span / 2.0)
}

/// 隙間判定: 平面方向の長さ - 半幅 と最小隙間の差が正なら空き。
pub fn placement_clear(gap_len: f32, span: f32, min_gap: f32) -> bool {
    gap_len - span / 2.0 - min_gap > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_table() {
        let s = [0, 10, 20, 30];
        let e = [10, 20, 30, 40];
        assert_eq!(range_table_lookup(&s, &e, 0), 0);
        assert_eq!(range_table_lookup(&s, &e, 25), 2);
        assert_eq!(range_table_lookup(&s, &e, 40), -1);
    }
    #[test]
    fn shell_sort_trims() {
        let mut v: Vec<Option<i32>> = vec![Some(5), Some(1), Some(4), Some(2), Some(3), Some(9), Some(0)];
        let order = std::cell::RefCell::new(Vec::new());
        shell_sort_and_trim(
            &mut v,
            |x| *x,
            5,
            |flags| {
                assert_eq!(flags, 0);
                order.borrow_mut().push("acquire");
            },
            || order.borrow_mut().push("unlock"),
        );
        assert_eq!(v, vec![Some(0), Some(1), Some(2), Some(3), Some(4)]);
        assert_eq!(*order.borrow(), vec!["acquire", "unlock"]);
    }
    #[test]
    fn swap_and_candidate() {
        let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let record = |name: &'static str| {
            let shared = calls.clone();
            move |value: usize| shared.borrow_mut().push((name, value))
        };
        assert_eq!(
            ref_swap(1, 1, record("release"), record("assign"), record("incref")),
            RefSwap { released_old: false, increfed_new: false, changed: false }
        );
        assert!(calls.borrow().is_empty());
        assert_eq!(
            ref_swap(1, 2, record("release"), record("assign"), record("incref")),
            RefSwap { released_old: true, increfed_new: true, changed: true }
        );
        assert_eq!(*calls.borrow(), vec![("release", 1), ("assign", 2), ("incref", 2)]);
        calls.borrow_mut().clear();
        assert_eq!(ref_swap(0, 0, record("release"), record("assign"), record("incref")).changed, false);
        assert!(candidate_better(6, true, 1.0, 2.0, true, true));
        assert!(!candidate_better(6, true, 3.0, 2.0, true, true));
    }
    #[test]
    fn search_best_activates_smallest() {
        let entries = [
            BestCandidate { kind: 5, has_sub: true, score: 0.5, owner_id: Some(7) },
            BestCandidate { kind: 6, has_sub: true, score: 3.0, owner_id: Some(7) },
            BestCandidate { kind: 6, has_sub: true, score: 1.0, owner_id: Some(9) },
            BestCandidate { kind: 6, has_sub: true, score: 2.0, owner_id: Some(7) },
            BestCandidate { kind: 6, has_sub: false, score: 0.25, owner_id: Some(7) },
        ];
        let mut predicate_calls = 0;
        let activated = std::cell::RefCell::new(Vec::new());
        let found = search_and_activate_best(
            false,
            &entries,
            7,
            || {
                predicate_calls += 1;
                true
            },
            |index| activated.borrow_mut().push(("first", index)),
            |index| activated.borrow_mut().push(("second", index)),
        );
        assert!(found);
        // 述語は種別・副要素・スコア・所有者が全て通った要素でのみ呼ばれる (要素1と要素3)
        assert_eq!(predicate_calls, 2);
        assert_eq!(*activated.borrow(), vec![("first", 3), ("second", 3)]);
        assert!(!search_and_activate_best(true, &entries, 7, || true, |_| {}, |_| {}));
        assert!(!search_and_activate_best(false, &entries, 42, || true, |_| {}, |_| {}));
    }
    #[test]
    fn placement_math() {
        assert_eq!(placement_tries(true), 10);
        assert_eq!(placement_tries(false), 0);
        assert_eq!(placement_pullback(10.0, 4.0), 8.0);
        assert_eq!(placement_lift(200.0), 64.0);
        assert_eq!(placement_lift(20.0), 10.0);
        assert!(placement_clear(10.0, 4.0, 3.0));
        assert_eq!(task_flag_calls_first().len(), 7);
        assert_eq!(task_flag_calls_second()[3], (1, 11, 3));
        let (used, next) = advance_spin_angle(0.0, 2.0, 2.0, 6.283_185_5);
        assert!((used - 0.0).abs() < 1e-6);
        // asin(min(1, 2*0.5/2)) = asin(0.5)
        assert!((next - 0.5f32.asin()).abs() < 1e-6);
    }
}
