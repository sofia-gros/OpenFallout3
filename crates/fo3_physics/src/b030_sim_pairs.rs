//! マルチスレッドシミュレーションのペア通知・キー比較・クイックソートと、
//! ワールドエージェント支援（島選択、イベント配送、ブロック処理）の下書き。
//!
//! ハンドル種別コード: 2 = ファントム系（重なり通知対象）、3 = ファントム
//! （別系統の通知対象）、モーション種別 7 は遅延ペアリングから除外され、
//! 島 ID は対象レコードの比較に使う。

/// ファントム系ハンドルの種別コード。
pub const HANDLE_TYPE_PHANTOM: u8 = 2;
/// 別系統ファントムの種別コード。
pub const HANDLE_TYPE_PHANTOM_ALT: u8 = 3;
/// 遅延ペアリングから除外されるモーション種別。
pub const MOTION_TYPE_EXCLUDED: i8 = 7;
/// 島選択の値ウィンドウ幅。
pub const ISLAND_VALUE_WINDOW: u32 = 0x200;

/// 重なり通知のシーム。
pub trait OverlapTarget {
    /// 相手ハンドル識別値を受けて通知する。
    fn notify_overlap(&mut self, other: u64);
}

/// 種別付きハンドル。
pub struct PairHandle<'a> {
    /// ハンドル種別。
    pub kind: u8,
    /// 通知先。種別が対象外なら使わない。
    pub target: Option<&'a mut dyn OverlapTarget>,
    /// 自身の識別値。
    pub id: u64,
}

/// ハンドルペアの両方向通知。種別 2 の側から相手へ通知する処理を
/// 第 1、第 2 の順に行う。
pub fn dispatch_handle_pair(first: &mut PairHandle, second: &mut PairHandle) {
    if first.kind == HANDLE_TYPE_PHANTOM {
        let other = second.id;
        if let Some(t) = first.target.as_deref_mut() {
            t.notify_overlap(other);
        }
    }
    if second.kind == HANDLE_TYPE_PHANTOM {
        let other = first.id;
        if let Some(t) = second.target.as_deref_mut() {
            t.notify_overlap(other);
        }
    }
}

/// 所有者経由の通知シーム。
pub trait OwnerChain {
    /// 所有者の所有者へ通知する。
    fn notify_via_owner(&mut self, other: u64);
}

/// 型付きコライダブルのペア。
pub struct TypedPair<'a> {
    /// 第 1 要素の種別。
    pub a_kind: u8,
    /// 第 2 要素の種別。
    pub b_kind: u8,
    /// 第 1 要素側の所有者連鎖シーム。
    pub a_chain: &'a mut dyn OwnerChain,
    /// 第 2 要素側の所有者連鎖シーム。
    pub b_chain: &'a mut dyn OwnerChain,
    /// 第 1 要素の所有者識別値。
    pub a_owner: u64,
    /// 第 2 要素の所有者識別値。
    pub b_owner: u64,
}

/// 種別 2 の要素がある側から、相手の所有者へ通知する。
pub fn dispatch_typed_pair(pair: &mut TypedPair) {
    if pair.a_kind == HANDLE_TYPE_PHANTOM {
        let other = pair.b_owner;
        pair.a_chain.notify_via_owner(other);
    }
    if pair.b_kind == HANDLE_TYPE_PHANTOM {
        let other = pair.a_owner;
        pair.b_chain.notify_via_owner(other);
    }
}

/// ファントム衝突通知。両方とも種別 3 なら何もしない。種別 3 の側の
/// ファントムが相手の所有者へ通知する。
pub fn dispatch_phantom_pair(pair: &mut TypedPair) {
    if pair.a_kind == HANDLE_TYPE_PHANTOM_ALT && pair.b_kind == HANDLE_TYPE_PHANTOM_ALT {
        return;
    }
    if pair.a_kind == HANDLE_TYPE_PHANTOM_ALT {
        let other = pair.b_owner;
        pair.a_chain.notify_via_owner(other);
    }
    if pair.b_kind == HANDLE_TYPE_PHANTOM_ALT {
        let other = pair.a_owner;
        pair.b_chain.notify_via_owner(other);
    }
}

/// 種別 3 版の所有者連鎖通知。両方種別 3 なら何もせず、種別 3 の側の
/// 所有者の所有者が相手の所有者へ通知する。
pub fn dispatch_phantom_pair_owner(pair: &mut TypedPair) {
    dispatch_phantom_pair(pair);
}

/// キー比較用オブジェクト。参照先の値レコードの比較キーを保持する。
pub struct CompareObject {
    /// 比較キー値。
    pub key_c0: u64,
}

/// オブジェクトキーの比較。左のキーが右より小さいかを結果へ書き込む。
pub fn compare_object_keys(result: &mut bool, left: &CompareObject, right: &CompareObject) {
    *result = left.key_c0 < right.key_c0;
}

/// ソート対象ペア（8 バイト相当の写しとして 2 単語で表す）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SortPair {
    /// 第 1 単語。
    pub first: u32,
    /// 第 2 単語。
    pub second: u32,
}

/// ペア列のクイックソート。中点ピボット、再帰は左部分のみで右部分は
/// ループ継続とする原典の走査順序を再現する。
pub fn quick_sort_pairs(pairs: &mut [SortPair], mut lo: i32, hi: i32, less: &dyn Fn(&SortPair, &SortPair) -> bool) {
    loop {
        let mut j = hi;
        let mut i = lo;
        let pivot = pairs[((lo + hi) >> 1) as usize];
        loop {
            while less(&pairs[i as usize], &pivot) {
                i += 1;
            }
            while less(&pivot, &pairs[j as usize]) {
                j -= 1;
            }
            if j < i {
                break;
            }
            if j != i {
                pairs.swap(j as usize, i as usize);
            }
            j -= 1;
            i += 1;
            if i > j {
                break;
            }
        }
        if lo < j {
            quick_sort_pairs(pairs, lo, j, less);
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

/// 遅延ペア追加の判定材料。
pub struct PairGate {
    /// ワールドの有効フラグ（対象バイトが 0 でないこと）。
    pub world_enabled: bool,
    /// 第 1 要素のモーション種別。
    pub a_motion: i8,
    /// 第 2 要素のモーション種別。
    pub b_motion: i8,
    /// 第 1 要素の島 ID。
    pub a_island: i32,
    /// 第 2 要素の島 ID。
    pub b_island: i32,
}

/// 遅延ペアとして追加すべきか。有効で、両方とも種別 7 でなく、島 ID が
/// 異なるとき真。
pub fn pair_should_defer(g: &PairGate) -> bool {
    g.world_enabled
        && g.a_motion != MOTION_TYPE_EXCLUDED
        && g.b_motion != MOTION_TYPE_EXCLUDED
        && g.a_island != g.b_island
}

/// アイテム列挙の文脈。
pub struct ItemEnumContext<'a> {
    /// アイテム識別値列。
    pub items: &'a [u64],
}

/// アイテム所有者への列挙コールバックシーム。
pub trait ItemEnumTarget {
    /// アイテムと固定の引数 4 を受けて処理する。
    fn on_item(&mut self, item: u64, arg: i32);
}

/// 文脈中の全アイテムを順にコールバックする。引数は常に 4。
pub fn enumerate_items(target: &mut dyn ItemEnumTarget, ctx: &ItemEnumContext) {
    for i in 0..ctx.items.len() {
        target.on_item(ctx.items[i], 4);
    }
}

/// 島のモデル。要素数と値配列を持つ。
pub struct Island {
    /// 値配列。
    pub values: Vec<u32>,
}

impl Island {
    /// 要素数。
    pub fn count(&self) -> usize {
        self.values.len()
    }
}

/// 値による島選択。要素数が少ない側（同数なら第 1）を候補とし、その値配列に
/// [v, v+0x200) の範囲で val を含む要素があれば発見とする。
/// 戻り値は (発見 XOR 少ない側が第 1 か) で反転し、真なら第 2、偽なら第 1。
pub fn pick_island_by_value<'a>(val: u32, a: &'a Island, b: &'a Island) -> &'a Island {
    let less = a.count() <= b.count();
    let p = if less { a } else { b };
    let n = p.count();
    let mut found = false;
    for i in 0..n {
        let v = p.values[i];
        if v <= val && val < v + ISLAND_VALUE_WINDOW {
            found = true;
            break;
        }
    }
    if found ^ less {
        b
    } else {
        a
    }
}

/// セレクタ対象の種別値。
pub struct SelectorTarget {
    /// 先頭フィールド値。
    pub kind: u32,
}

/// セレクタのオフセット選択。種別が 4 なら 0x30、そうでなければ 0x20。
pub fn selector_offset(t: &SelectorTarget) -> usize {
    if t.kind == 4 {
        0x30
    } else {
        0x20
    }
}

