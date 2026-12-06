//! 連続シミュレーション（TOI イベント処理）の基礎ユーティリティの下書き。
//!
//! 中核の走査・比較・振り分け順序は台帳トレース通りに実装し、
//! ワールド本体への作用は名前つきシームとして分離する。

/// トラックエントリの集合へ一括でオフセットを加える。
/// 先頭から末尾まで順に、各エントリの時刻へ offset を加算する。
pub fn offset_entries(entries: &mut [f32], offset: f32) {
    for e in entries.iter_mut() {
        *e = *e + offset;
    }
}

/// ワード列のインデックス 0x30 同士を比較し、第一が小さいかを返す。
pub fn is_less_by_word_30<'a>(first: &[u32], second: &[u32], out: &'a mut bool) -> &'a mut bool {
    *out = first[0x30] < second[0x30];
    out
}

/// 優先度比較に使う要素。
#[derive(Debug, Clone, Copy)]
pub struct PriorityElement {
    /// 要素の優先度。
    pub priority: i32,
}

/// サブアイテム：要素列への参照と現在インデックスを持つ。
#[derive(Debug, Clone, Copy)]
pub struct SubItem<'a> {
    /// 要素列。
    pub array: &'a [PriorityElement],
    /// 現在インデックス。
    pub index: usize,
    /// サブアイテム自体の識別順序（同値時の比較用）。
    pub order: usize,
}

/// アイテム優先度の比較。
/// まず現在要素の優先度が第一＜第二なら真。優先度が等しければ
/// サブアイテムの順序比較を返し、それ以外は偽を返す。
pub fn compare_item_priority(a: &SubItem, b: &SubItem) -> bool {
    let sub_a = a.array[a.index];
    let sub_b = b.array[b.index];
    if sub_a.priority < sub_b.priority {
        return true;
    }
    let elem_a = a.array[a.index];
    let elem_b = b.array[b.index];
    if elem_a.priority == elem_b.priority {
        return a.order < b.order;
    }
    false
}

/// TOI イベント。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToiEvent {
    /// イベント時刻。
    pub time: f32,
    /// 第一アクタの固有 ID。
    pub actor_a_id: u32,
    /// 第二アクタの固有 ID。
    pub actor_b_id: u32,
}

/// TOI イベントキューと処理文脈の下書き表現。
#[derive(Debug, Default)]
pub struct ToiProcessor {
    /// イベントキュー。
    pub queue: Vec<ToiEvent>,
    /// 現在区間の開始時刻。
    pub ray_start: f32,
    /// 現在区間の終了時刻。
    pub ray_end: f32,
    /// 文脈の深さ。
    pub depth: i32,
    /// 文脈がロックされているか。
    pub locked: bool,
    /// 未処理の後片付けがあるか。
    pub pending: bool,
    /// 処理済みカウンタ。
    pub processed: u32,
}

impl ToiProcessor {
    /// 最も早いイベントを繰り返し取り出して処理する中核ループ。
    ///
    /// 同時刻の場合は (第一 ID, 第二 ID) の組が小さい方を優先する。
    /// dispatch シームが処理を行い、全体停止フラグが立っていれば 3 を返す。
    /// キューが尽きれば 0 を返す。
    pub fn process_toi_events(
        &mut self,
        min_time: f32,
        dispatch: &mut dyn FnMut(&mut ToiProcessor, &ToiEvent),
        flush_pending: &mut dyn FnMut(),
        stop_flag: &dyn Fn() -> bool,
    ) -> i32 {
        loop {
            let mut earliest = min_time;
            let mut best: i32 = -1;
            for i in 0..self.queue.len() {
                let cand = self.queue[i];
                if cand.time < earliest {
                    best = i as i32;
                    earliest = cand.time;
                } else if cand.time == earliest && best != -1 {
                    let best_ev = self.queue[best as usize];
                    if (cand.actor_a_id, cand.actor_b_id) < (best_ev.actor_a_id, best_ev.actor_b_id) {
                        best = i as i32;
                        earliest = cand.time;
                    }
                }
            }
            if best < 0 {
                return 0;
            }
            let event = self.queue.remove(best as usize);
            self.ray_start = event.time;
            self.depth += 1;
            dispatch(self, &event);
            self.depth -= 1;
            if self.depth == 0 && !self.locked && self.pending {
                flush_pending();
            }
            self.processed += 1;
            if stop_flag() {
                return 3;
            }
        }
    }
}

/// 前進シミュレーションの状態。
#[derive(Debug, Default)]
pub struct AdvanceState<R> {
    /// 保持中の結果（失敗後の再試行用）。
    pub held: Option<R>,
    /// 最終デルタ時刻。
    pub last_delta: f32,
    /// TOI 処理が有効か。
    pub toi_enabled: bool,
}

/// 前進処理の振り分け順序。
/// 保持結果があれば先に再試行シームを呼び、結果が得られればそれを返す。
/// 次にクランプ済みデルタを得て、TOI が有効なら TOI シームを呼び、
/// 結果があれば保持して返す。どちらも無ければ保持を消し、
/// デルタを記録して 0 相当（None）を返す。
pub fn advance_simulation<R>(
    state: &mut AdvanceState<R>,
    retry: &mut dyn FnMut() -> Option<R>,
    clamped_delta: &mut dyn FnMut() -> f32,
    toi: &mut dyn FnMut(f32) -> Option<R>,
) -> Option<R> {
    if state.held.is_some() {
        if let Some(q) = retry() {
            return Some(q);
        }
    }
    let delta = clamped_delta();
    if state.toi_enabled {
        if let Some(p) = toi(delta) {
            state.held = p.into();
            return state.held.take();
        }
    }
    state.held = None;
    state.last_delta = delta;
    None
}

/// 後方走査で一致エントリを取り除く対象。
#[derive(Debug)]
pub struct ScopedEntries<T: Clone> {
    /// エントリ列（要素サイズは概念上のもの）。
    pub entries: Vec<T>,
    /// 各エントリの照合キー。
    pub keys: Vec<u32>,
}

impl<T: Clone> ScopedEntries<T> {
    /// 末尾から先頭へ走査し、キーが query_key と一致する位置へ
    /// 末尾要素を代入して要素数を減らす（走査は継続する）。
    pub fn remove_matching(&mut self, query_key: u32) {
        let mut count: i32 = self.entries.len() as i32 - 1;
        if count < 0 {
            return;
        }
        loop {
            let idx = count as usize;
            if self.keys[idx] == query_key {
                let last = self.entries[self.entries.len() - 1].clone();
                let lk = self.keys[self.keys.len() - 1];
                let new_len = self.entries.len() - 1;
                self.entries.truncate(new_len);
                self.keys.truncate(new_len);
                if idx < new_len {
                    self.entries[idx] = last;
                    self.keys[idx] = lk;
                }
            }
            count -= 1;
            if count < 0 {
                break;
            }
        }
    }
}

/// TOI イベントキューの容量制限つき追加。
/// 容量（下位 30 ビット）に達していればエラーシームを呼んで追加しない。
pub fn queue_toi_event(
    queue: &mut Vec<ToiEvent>,
    capacity_state: u32,
    event: ToiEvent,
    on_full: &mut dyn FnMut(),
) -> bool {
    if queue.len() as u32 == (capacity_state & 0x3fff_ffff) {
        on_full();
        return false;
    }
    queue.push(event);
    true
}

/// 衝突イベント処理パラメータ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionParams {
    /// 分離速度。
    pub separating_velocity: f32,
    /// 追加速度（定数 0.1）。
    pub extra_velocity: f32,
    /// デルタ時刻。
    pub delta_time: f32,
    /// 摩擦係数（テーブル引き）。
    pub friction: f32,
    /// 反発係数（1/128 倍済み）。
    pub restitution: f32,
    /// 最大インパルス。
    pub maximum_impulse: f32,
    /// 制限超過フラグ（ソルバシームが立てる）。
    pub limit_breached: bool,
}

/// 生イベントから処理パラメータを組み立てる。
/// 反発は生値 × (1.0/128.0)、最大インパルスは生値 0 のとき定数、
/// そうでなければテーブル引きの値を使う。
pub fn build_collision_params(
    separating_velocity: f32,
    delta_time: f32,
    friction_index: usize,
    restitution_raw: f32,
    maximum_impulse_index: usize,
    table: &[f32],
    default_impulse: f32,
) -> CollisionParams {
    CollisionParams {
        separating_velocity,
        extra_velocity: 0.1,
        delta_time,
        friction: table[friction_index],
        restitution: restitution_raw * (1.0 / 128.0),
        maximum_impulse: if maximum_impulse_index == 0 { default_impulse } else { table[maximum_impulse_index] },
        limit_breached: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_and_less() {
        let mut e = [1.0f32, 2.0, -0.5];
        offset_entries(&mut e, 0.25);
        assert_eq!(e, [1.25, 2.25, -0.25]);
        let a = vec![0u32; 0x31];
        let mut b = vec![0u32; 0x31];
        b[0x30] = 1;
        let mut out = true;
        is_less_by_word_30(&a, &b, &mut out);
        assert!(out);
    }

    #[test]
    fn priority_compare() {
        let arr_a = [PriorityElement { priority: 1 }, PriorityElement { priority: 5 }];
        let arr_b = [PriorityElement { priority: 3 }, PriorityElement { priority: 5 }];
        let sa = SubItem { array: &arr_a, index: 0, order: 0 };
        let sb = SubItem { array: &arr_b, index: 0, order: 1 };
        assert!(compare_item_priority(&sa, &sb));
        let sa2 = SubItem { array: &arr_a, index: 1, order: 0 };
        let sb2 = SubItem { array: &arr_b, index: 1, order: 1 };
        assert!(compare_item_priority(&sa2, &sb2));
        assert!(!compare_item_priority(&sb2, &sa2));
    }

    #[test]
    fn toi_earliest_and_tiebreak() {
        let mut p = ToiProcessor::default();
        p.queue = vec![
            ToiEvent { time: 2.0, actor_a_id: 1, actor_b_id: 1 },
            ToiEvent { time: 1.0, actor_a_id: 9, actor_b_id: 9 },
            ToiEvent { time: 1.0, actor_a_id: 3, actor_b_id: 4 },
        ];
        let mut order = Vec::new();
        let r = p.process_toi_events(10.0, &mut |_s, e| order.push((e.actor_a_id, e.actor_b_id)), &mut || {}, &|| false);
        assert_eq!(r, 0);
        assert_eq!(order, vec![(3, 4), (9, 9), (1, 1)]);
    }

    #[test]
    fn collision_params_build() {
        let table = [0.0f32, 0.5, 2.0];
        let p = build_collision_params(1.0, 0.016, 1, 64.0, 0, &table, 99.0);
        assert_eq!(p.extra_velocity, 0.1);
        assert_eq!(p.friction, 0.5);
        assert_eq!(p.restitution, 0.5);
        assert_eq!(p.maximum_impulse, 99.0);
        let p2 = build_collision_params(1.0, 0.016, 1, 64.0, 2, &table, 99.0);
        assert_eq!(p2.maximum_impulse, 2.0);
    }


    #[test]
    fn remove_matching_entries() {
        let mut s = ScopedEntries { entries: vec![10, 11, 12], keys: vec![1, 2, 1] };
        s.remove_matching(1);
        assert_eq!(s.entries.len(), 1);
        assert_eq!(s.entries[0], 11);
    }
}
