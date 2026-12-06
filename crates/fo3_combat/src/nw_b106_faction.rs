//! B106: 派閥リスト収集と反応・関係判定群 (台帳 G018, 正典 f3blk_00700000_o2.cpp)。
//!
//! 中核は 2 本のリンクリストから ID を集める収集関数で、多くの行が
//! 容量 128 でこれを呼ぶ。リストは sentinel 方式 (先頭ノード自体が
//! 最初の要素を持ち、next==None かつ item==None のノードで終わる)
//! のため、本モデルではノード列をスライスで表し、各要素は
//! `Option<Entry>` とする。収集先は固定容量バッファとして
//! スライスで表す。
//!
//! テストの期待値は台帳トレースだけから先に決めたものである。

/// 収集対象エントリ。`id` は原典のポインタ同値性で比べられる識別子、
/// `rank` は原典の count フィールド (-1 は無効印)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionEntry {
    pub id: usize,
    pub rank: i32,
    /// +0x34 のフラグバイト (0070b120 が読む)。
    pub flag34: bool,
    /// 有効フラグ (0070b1a0 が読む)。
    pub enabled: bool,
    /// 値 (0070b220 が合計する)。
    pub value: u32,
    /// +0x40 の値 (0070b280 が合計する)。
    pub value40: i32,
    /// flags フィールド (>>8 のビット 0 を複数行が読む)。
    pub flags: u32,
}

/// VA 007032b0: 2 本のリストから ID を収集する。
///
/// 第 1 リスト: item があり rank > -1 の要素の id を順に詰める。
/// 詰めた直後に count >= limit なら警告シームを呼んで limit を返す。
/// 第 2 リスト: item がある要素について、既収集分の中の同一 id の
/// **最後** の位置を探す (探索は途中で止まらない)。無ければ
/// rank > -1 のときだけ同じ規則で詰める。あれば rank == -1 のとき
/// その位置を 0 で潰す。limit は原典では volatile 読みされる。
pub fn collect_faction_ids(
    out: &mut [usize],
    limit: usize,
    first: &[Option<FactionEntry>],
    second: &[Option<FactionEntry>],
    warn: &mut dyn FnMut(usize),
) -> usize {
    let mut count: usize = 0;
    for node in first {
        if let Some(item) = node {
            if item.rank > -1 {
                out[count] = item.id;
                count += 1;
                if count >= limit {
                    warn(limit);
                    return limit;
                }
            }
        }
    }
    for node in second {
        if let Some(item) = node {
            let mut index: i64 = -1;
            for i in 0..count {
                if out[i] == item.id {
                    index = i as i64;
                }
            }
            if index == -1 {
                if item.rank > -1 {
                    out[count] = item.id;
                    count += 1;
                    if count >= limit {
                        warn(limit);
                        return limit;
                    }
                }
            } else if item.rank == -1 {
                out[index as usize] = 0;
            }
        }
    }
    count
}

/// VA 0070b220: 収集した要素の value 合計 (u32 の回り込み加算)。
pub fn faction_value_sum(entries: &[Option<FactionEntry>]) -> u32 {
    let mut sum: u32 = 0;
    for e in entries {
        if let Some(item) = e {
            sum = sum.wrapping_add(item.value);
        }
    }
    sum
}

/// VA 0070b280: 収集した要素の value40 合計 (i32 の回り込み加算)。
pub fn faction_value40_sum(entries: &[Option<FactionEntry>]) -> i32 {
    let mut total: i32 = 0;
    for e in entries {
        if let Some(item) = e {
            total = total.wrapping_add(item.value40);
        }
    }
    total
}

/// VA 0070b480: 収集分に value と同一の要素があれば 1、無ければ -1。
/// 原典はループを止めず、一致のたびに 1 を代入し直す。
pub fn faction_presence(entries: &[Option<FactionEntry>], value: usize) -> i32 {
    let mut result: i32 = -1;
    for e in entries {
        if let Some(item) = e {
            if item.id == value {
                result = 1;
            }
        }
    }
    result
}

/// VA 0070b5d0: 収集分に flags のビット 8 が立つ要素があれば true。
/// 最初の一致で走査を打ち切る。
pub fn faction_any_flag8(entries: &[Option<FactionEntry>]) -> bool {
    for e in entries {
        if let Some(item) = e {
            let bit = ((item.flags >> 8) & 0xff) as u8;
            if bit & 1 != 0 {
                return true;
            }
        }
    }
    false
}

/// VA 0070b2e0: 2 者の派閥反応の最良/最悪を返す。
///
/// 同一派閥同士は自己反応 rel(f,f) で最良 (best) を更新し、
/// best がまだ初期値 -100000 の間に限って異なる派閥同士の反応で
/// 最悪 (worst) を更新する。flag/out は更新が起きた時だけ書かれる。
pub fn faction_reaction(
    a: &[Option<FactionEntry>],
    b: &[Option<FactionEntry>],
    rel: &dyn Fn(usize, usize) -> i32,
    flag: &mut i32,
    out_a: &mut Option<usize>,
    out_b: &mut Option<usize>,
) -> i32 {
    let mut best: i32 = -100000;
    let mut worst: i32 = 100000;
    let mut result: i32 = 0;
    for fa in a {
        let Some(f) = fa else { continue };
        for gb in b {
            let Some(g) = gb else { continue };
            if f.id == g.id {
                let r = rel(f.id, f.id);
                if r > best {
                    *flag = 1;
                    *out_a = Some(f.id);
                    best = r;
                    *out_b = Some(f.id);
                    result = r;
                }
            } else if best == -100000 {
                let r = rel(f.id, g.id);
                if r < worst {
                    *flag = 1;
                    *out_a = Some(f.id);
                    worst = r;
                    *out_b = Some(g.id);
                    result = r;
                }
            }
        }
    }
    result
}

/// VA 0070b780 の内部合成 (正典 in-file の inline 定義から回収):
/// state 0 なら value を採用、1 なら value が 0 でない時だけ採用、
/// 3 なら value が 2 の時だけ採用、それ以外は不変。
pub fn merge_reaction(state: &mut i32, value: i32) {
    match *state {
        0 => *state = value,
        1 => {
            if value != 0 {
                *state = value;
            }
        }
        3 => {
            if value == 2 {
                *state = value;
            }
        }
        _ => {}
    }
}

/// 0070b780 の 1 要素分の比較対象。shifted は原典 getItem()->shifted()
/// のビット 0、compare は原典 FUN_00459b70 の戻り値。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReactionItem {
    pub id: usize,
    pub shifted_bit0: bool,
}

/// VA 0070b780: 派閥反応の合成。4 分岐 (両側の拡張データ有無) は
/// 収集済みかどうかだけが違い、走査本体は共通なので、呼び出し側で
/// 収集した列同士の走査としてモデル化する。原典の差分として、
/// 両側とも拡張データがある分岐では special を立てない。
/// other_is_player が真で要素の shifted ビット 0 が立つ場合は
/// 内側走査をせず result=1 にする。result が 2 になったら即座に返す。
pub fn faction_reaction_merge(
    mine: &[ReactionItem],
    theirs: &[ReactionItem],
    other_is_player: bool,
    both_collected: bool,
    special: &mut bool,
    compare: &dyn Fn(usize, usize) -> i32,
) -> i32 {
    let mut result: i32 = 0;
    for item in mine {
        if other_is_player && item.shifted_bit0 {
            result = 1;
            if !both_collected {
                *special = true;
            }
        } else {
            for other in theirs {
                let value = compare(item.id, other.id);
                merge_reaction(&mut result, value);
                if result == 2 {
                    return 2;
                }
            }
        }
    }
    result
}

/// VA 0070b4f0 の入力。allowed 判定の材料はシームで受ける。
pub struct TransferSeams<'a> {
    /// other 側に item が含まれているか (原典 FUN_0044fc00)。
    pub contained: &'a dyn Fn(usize) -> bool,
    /// other 側の除外リストに載っているか (原典 FUN_0041f9e0)。
    pub excluded: &'a dyn Fn(usize) -> bool,
    /// other 側の包含リストに載っているか (原典 FUN_0041f9a0)。
    pub included: &'a dyn Fn(usize) -> bool,
    /// other 側に修飾リストがあるか。
    pub has_modifiers: bool,
}

/// VA 0070b4f0: flags ビット 8 が立つ要素のうち許可されたものを
/// 通知 (シーム) して出力へ移す (シーム)。1 件でも移せば true。
pub fn faction_transfer_allowed(
    entries: &[Option<FactionEntry>],
    seams: &TransferSeams,
    notify: &mut dyn FnMut(usize),
    out_add: &mut dyn FnMut(usize),
) -> bool {
    let mut result = false;
    for e in entries {
        let Some(item) = e else { continue };
        if ((item.flags >> 8) as u8) & 1 != 0 {
            let mut allowed = (seams.contained)(item.id);
            if seams.has_modifiers {
                allowed = (allowed && !(seams.excluded)(item.id)) || (seams.included)(item.id);
            }
            if allowed {
                notify(item.id);
                out_add(item.id);
                result = true;
            }
        }
    }
    result
}

/// VA 0070b120: 収集した要素のうち +0x34 フラグが立つものへ通知する。
pub fn faction_notify_flagged(entries: &[Option<FactionEntry>], arg: i32, notify: &mut dyn FnMut(usize, i32)) {
    for e in entries {
        let Some(item) = e else { continue };
        if item.flag34 {
            notify(item.id, arg);
        }
    }
}

/// VA 0070b1a0: 収集した要素のうち enabled なものへ通知する。
pub fn faction_notify_enabled(entries: &[Option<FactionEntry>], arg: i32, notify: &mut dyn FnMut(usize, i32)) {
    for e in entries {
        let Some(item) = e else { continue };
        if item.enabled {
            notify(item.id, arg);
        }
    }
}

/// VA 0070b650 のキャッシュシーム。
pub trait IdCache {
    fn remove(&mut self, id: usize);
    fn set(&mut self, id: usize, value: i8);
    fn insert_new(&mut self, id: usize, value: i8);
}

/// VA 0070b650: ID キャッシュへの値設定。id が 0 なら何もしない。
/// 収集分に id があれば、value==-1 なら削除、それ以外は設定して
/// 戻る。無ければ新規挿入する。キャッシュが無い場合は生成シームを
/// 呼んでから再取得する (生成後の再取得結果は呼び出し側の cache
/// 引数に反映済みとして扱うため、ここでは生成通知だけを行う)。
pub fn faction_cache_set(
    id: usize,
    value: i8,
    collected: &[usize],
    cache: &mut dyn IdCache,
    lock: &mut dyn FnMut(),
) {
    if id == 0 {
        return;
    }
    lock();
    for &cid in collected {
        if cid == id {
            if value == -1 {
                cache.remove(id);
            } else {
                cache.set(id, value);
            }
            return;
        }
    }
    cache.insert_new(id, value);
}

/// VA 0070b740: 存在確認 (0070b480) の結果が -1 より大きければ
/// delta を加えて 0 未満を 0 に丸め、キャッシュ設定 (0070b650) する。
pub fn faction_adjust(
    item: Option<usize>,
    delta: i8,
    context: i32,
    presence: &dyn Fn(usize, i32) -> i32,
    cache_set: &mut dyn FnMut(usize, i8),
) {
    if let Some(item) = item {
        let mut value = presence(item, context);
        if value > -1 {
            value += delta as i32;
            if value < 0 {
                value = 0;
            }
            cache_set(item, value as i8);
        }
    }
}

#[cfg(test)]
#[path = "nw_b106_faction_tests.rs"]
mod tests;
