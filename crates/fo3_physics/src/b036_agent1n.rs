//! 1対n エージェント機械の下書き: ストリーム走査（無効化/値伝播/破棄）、
//! TOI 述語、ストリーム詰め替え、エントリ対処理、ブロックプール初期化。

/// ストリームエントリの最小表現。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamEntry {
    /// エージェント種別（0=空き, 1=終端, 2..6=処理対象）
    pub agent_type: u8,
    /// トラック種別（ディスパッチャ表の添字）
    pub nn_track_type: u8,
    /// エントリ全体のバイト長
    pub element_count: i32,
    /// +0x0C の float 値（種別4/5で使う）
    pub float_value: f32,
    /// 分離法線（種別4/5で使う4成分）
    pub normal: [f32; 4],
}

/// 無効化走査の中核: セクタを順に辿り、種別ごとに処理する。
/// 2/3/6 はデータ位置（エントリ+16）で無効化関数（シーム）を呼び、
/// 4/5 は float 値を既定値（シーム）へ戻し法線を 0 にしてから
/// データ位置（エントリ+32）で呼ぶ。0 は読み飛ばし、1 で即座に終了。
/// 戻り値は (呼び出し回数, 終端で終わったか)。
pub fn invalidate_stream(
    sectors: &mut [Vec<StreamEntry>],
    default_value: f32,
    mut call: impl FnMut(u8, usize),
) -> (usize, bool) {
    let mut calls = 0;
    for sector in sectors.iter_mut() {
        for (idx, e) in sector.iter_mut().enumerate() {
            match e.agent_type {
                2 | 3 | 6 => {
                    call(e.nn_track_type, 16);
                    calls += 1;
                    let _ = idx;
                }
                4 | 5 => {
                    e.float_value = default_value;
                    e.normal = [0.0; 4];
                    call(e.nn_track_type, 32);
                    calls += 1;
                }
                0 => {}
                1 => return (calls, true),
                _ => {}
            }
        }
    }
    (calls, false)
}

/// 値伝播走査の中核: 種別 2/3/6 はデータ位置 +16、4/5 は +32 で
/// 関数（シーム、トラック種別で引く）を呼ぶ。4/5 では先に
/// float 値が fa と一致すれば fb へ、一致しなければ -1.0 へ書き換える。
/// 種別 1 で即座に終了。戻り値は (呼び出し回数, 終端で終わったか)。
pub fn propagate_stream(
    sectors: &mut [Vec<StreamEntry>],
    fa: f32,
    fb: f32,
    mut call: impl FnMut(u8, usize),
) -> (usize, bool) {
    let mut calls = 0;
    for sector in sectors.iter_mut() {
        for e in sector.iter_mut() {
            match e.agent_type {
                2 | 3 | 6 => {
                    call(e.nn_track_type, 16);
                    calls += 1;
                }
                4 | 5 => {
                    if e.float_value == fa {
                        e.float_value = fb;
                    } else {
                        e.float_value = -1.0;
                    }
                    call(e.nn_track_type, 32);
                    calls += 1;
                }
                0 => {}
                1 => return (calls, true),
                _ => {}
            }
        }
    }
    (calls, false)
}

/// TOI 述語で使う原典定数群（値が未解決のため名前つきシームとして渡す）。
#[derive(Clone, Copy, Debug)]
pub struct ToiConstants {
    /// dot の上限その1
    pub dot_limit_a: f32,
    /// dot の下限
    pub dot_limit_b: f32,
    /// x+y の下限
    pub sum_limit: f32,
    /// 変位の倍率
    pub displacement_scale: f64,
}

/// TOI 述語の中核: 位置差 d と方向から w（d・方向A, d・方向B）、
/// dot（方向B・方向A）を計算し、x = -w.y + (dot-1)*許容誤差、
/// y = (dot-1)*許容誤差 + w.x、g = 許容誤差 + バイアス とする。
/// x > g なら 0。dot が上限超えで識別子が 0xffff なら 0。
/// 識別子が 0xffff の場合は追加条件で 2 を返すことがある。
/// それ以外は変位（識別子が 0xffff でない場合のみ speed * 倍率）を用いた
/// 最終比較の否定を 0/1 で返す。
#[allow(clippy::too_many_arguments)]
pub fn toi_predicate(
    pos_b: [f32; 4],
    pos_a: [f32; 4],
    dir_b: [f32; 4],
    dir_a: [f32; 4],
    tolerance: f32,
    speed: f32,
    bias: f32,
    id_b: u16,
    consts: &ToiConstants,
) -> i32 {
    let d = [pos_b[0] - pos_a[0], pos_b[1] - pos_a[1], pos_b[2] - pos_a[2]];
    let wx = d[0] * dir_a[0] + d[1] * dir_a[1] + d[2] * dir_a[2];
    let wy = d[0] * dir_b[0] + d[1] * dir_b[1] + d[2] * dir_b[2];
    let dot = dir_b[0] * dir_a[0] + dir_b[1] * dir_a[1] + dir_b[2] * dir_a[2];
    let nv = -wy;
    let x = nv + (dot - 1.0) * tolerance;
    let y = (dot - 1.0) * tolerance + wx;
    let g = tolerance + bias;
    if x > g {
        return 0;
    }
    if dot > consts.dot_limit_a && id_b == 0xffff {
        return 0;
    }
    if id_b == 0xffff {
        if dot < consts.dot_limit_b {
            if x + y < consts.sum_limit {
                if dir_b[3] + dir_a[3] < 2.0 * (-g) {
                    return 2;
                }
            }
        }
    }
    let mut displacement = 0.0f32;
    if id_b != 0xffff {
        displacement = (speed as f64 * consts.displacement_scale) as f32;
    }
    if dir_a[3] <= dir_b[3] - displacement {
        0
    } else {
        1
    }
}

/// エントリ対処理の分岐結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryPairOutcome {
    /// 更新関数を通常順序（A, B）で呼んだ
    UpdatedNormal,
    /// 更新関数を逆順序（B, A）で呼んだ（種別 3/5）
    UpdatedSwapped,
    /// 更新関数が無く、次エントリへ進む
    AdvanceWithoutUpdate,
    /// フィルタ無効のため破棄関数を呼び、同じエントリに留まる
    DestroyedStay,
}

/// エントリ対処理の中核: フィルタ（シーム）が有効なら更新関数（シーム）の
/// 有無を確認し、有れば種別 3/5 で引数順序を入れ替えて呼ぶ扱いにし、
/// いずれも次エントリへ進む。無効なら破棄関数（シーム）を呼び留まる。
pub fn process_entry_pair(
    agent_type: u8,
    filter_enabled: bool,
    has_update_func: bool,
) -> EntryPairOutcome {
    if filter_enabled {
        if has_update_func {
            if agent_type == 3 || agent_type == 5 {
                EntryPairOutcome::UpdatedSwapped
            } else {
                EntryPairOutcome::UpdatedNormal
            }
        } else {
            EntryPairOutcome::AdvanceWithoutUpdate
        }
    } else {
        EntryPairOutcome::DestroyedStay
    }
}

/// 詰め替えの容量上限（1ブロックに収める使用量の目安）。
pub const REPACK_BLOCK_CAPACITY: i32 = 416;

/// ストリーム詰め替えの中核（エントリ単位）: エントリを順にコピーし、
/// 種別 4/5 はオフセット 32、それ以外（2/3/6）は 16 で変換（シーム相当の
/// 記録）対象とし、種別 1 はオフセット分だけ進める。
/// 次エントリの長さ + 現在の使用量が容量を超える場合はブロックを確定する。
/// 戻り値は確定したブロックごとのエントリ件数。
pub fn repack_entries(entries: &[StreamEntry]) -> Vec<usize> {
    let mut blocks = Vec::new();
    let mut used: i32 = 0;
    let mut count = 0usize;
    for (i, e) in entries.iter().enumerate() {
        used += e.element_count;
        count += 1;
        if let Some(next) = entries.get(i + 1) {
            if next.element_count + used > REPACK_BLOCK_CAPACITY {
                blocks.push(count);
                count = 0;
                used = 0;
            }
        }
    }
    if count > 0 {
        blocks.push(count);
    }
    blocks
}

/// 変換対象エントリのオフセット: 種別 4/5 は 32、2/3/6 は 16、その他は None。
pub fn transform_offset(agent_type: u8) -> Option<i32> {
    match agent_type {
        4 | 5 => Some(32),
        2 | 3 | 6 => Some(16),
        _ => None,
    }
}

/// 破棄走査後の配列状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolArrayState {
    /// データポインタ（常に 0 = ヌル）
    pub data: u64,
    /// 要素数（常に 0）
    pub element_count: i32,
    /// 容量状態（上位2ビット保持 + 最上位ビット）
    pub capacity_state: u32,
    /// 配列メモリを解放したか
    pub freed_array: bool,
    /// 解放サイズ（要素数×4、解放しない場合は 0）
    pub freed_size: i32,
}

/// 破棄走査の終端処理の中核: 現在セクタを解放し、容量状態の最上位ビットが
/// 立っていなければ配列メモリを解放（サイズ = 下位30ビット × 4）し、
/// データをヌル・要素数 0・容量状態 = (旧 & 0xc0000000) | 0x80000000 にする。
pub fn finalize_pool_destroy(capacity_state: u32) -> PoolArrayState {
    let freed = (capacity_state & 0x80000000) == 0;
    let n = (capacity_state & 0x3fffffff) as i32;
    PoolArrayState {
        data: 0,
        element_count: 0,
        capacity_state: (capacity_state & 0xc0000000) | 0x80000000,
        freed_array: freed,
        freed_size: if freed { n * 4 } else { 0 },
    }
}

/// ブロックプール初期化時のブロックフィールド。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoolBlockInit {
    /// 使用量フィールド（0x10）
    pub used: i32,
    /// フィールド +0x10（1）
    pub field10: i32,
    /// フィールド +0x13（0x10）
    pub field13: i32,
    /// フィールド +0x14（-1）
    pub field14: i32,
    /// フィールド +0x18（-1）
    pub field18: i32,
}

/// ブロックプール初期化の中核: 要素数 0、容量を 4 へ拡張（シーム）、
/// 1件分広げ（シーム）、0x200 バイトのブロックを確保して先頭へ置き、
/// ブロックの各フィールドへ初期値を入れる。
pub fn init_block_pool() -> (i32, i32, usize, PoolBlockInit) {
    (
        0,
        4,
        0x200,
        PoolBlockInit { used: 0x10, field10: 1, field13: 0x10, field14: -1, field18: -1 },
    )
}

/// ストリーム変換へ渡す変換関数の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamTransformKind {
    /// エントリ対処理を使う変換
    EntryPair,
}

/// 変換ラッパ: ブロックとヘッダを受け取り、エントリ対処理の変換で
/// ストリーム変換本体（シーム）へ委譲する。
pub fn stream_transform_kind_for_entry_pair() -> StreamTransformKind {
    StreamTransformKind::EntryPair
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(t: u8) -> StreamEntry {
        StreamEntry { agent_type: t, nn_track_type: 2, element_count: 16, float_value: 3.0, normal: [1.0, 2.0, 3.0, 4.0] }
    }

    #[test]
    fn invalidate_walk() {
        let mut sectors = vec![vec![entry(2), entry(4), entry(0), entry(1), entry(2)]];
        let mut calls = Vec::new();
        let (n, term) = invalidate_stream(&mut sectors, -1.0, |tt, off| calls.push((tt, off)));
        assert_eq!(n, 2);
        assert!(term);
        assert_eq!(calls, [(2, 16), (2, 32)]);
        assert_eq!(sectors[0][1].float_value, -1.0);
        assert_eq!(sectors[0][1].normal, [0.0; 4]);
    }

    #[test]
    fn propagate_walk() {
        let mut sectors = vec![vec![entry(5), entry(5), entry(1)]];
        sectors[0][1].float_value = 9.0;
        let (n, term) = propagate_stream(&mut sectors, 3.0, 7.0, |_, _| {});
        assert_eq!((n, term), (2, true));
        assert_eq!(sectors[0][0].float_value, 7.0);
        assert_eq!(sectors[0][1].float_value, -1.0);
    }

    #[test]
    fn toi_rules() {
        let consts = ToiConstants { dot_limit_a: 0.999, dot_limit_b: 0.5, sum_limit: -0.1, displacement_scale: 0.0 };
        // 同一位置・同一方向: d=0 → x=0,y=0、g=0.1。最終比較: dir_a[3]=0 <= dir_b[3]-0=0 → 0
        let r = toi_predicate([0.0; 4], [0.0; 4], [1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], 0.1, 0.0, 0.0, 7, &consts);
        assert_eq!(r, 0);
        // x > g で早期 0: b が a の後方にあり逆向き成分が大きいケース
        let r2 = toi_predicate(
            [10.0, 0.0, 0.0, 0.0],
            [0.0; 4],
            [1.0, 0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
            0.0,
            0.0,
            0.0,
            7,
            &consts,
        );
        // d=(10,0,0), wy=10, x=-10 <= g=0 → 早期0にはならない。最終: 0<=0 → 0
        assert_eq!(r2, 0);
    }

    #[test]
    fn entry_pair_branches() {
        assert_eq!(process_entry_pair(3, true, true), EntryPairOutcome::UpdatedSwapped);
        assert_eq!(process_entry_pair(5, true, true), EntryPairOutcome::UpdatedSwapped);
        assert_eq!(process_entry_pair(2, true, true), EntryPairOutcome::UpdatedNormal);
        assert_eq!(process_entry_pair(2, true, false), EntryPairOutcome::AdvanceWithoutUpdate);
        assert_eq!(process_entry_pair(2, false, true), EntryPairOutcome::DestroyedStay);
    }

    #[test]
    fn repack_and_offsets() {
        let mut es = Vec::new();
        for _ in 0..3 {
            es.push(StreamEntry { element_count: 200, ..entry(2) });
        }
        // 200+200=400 <= 416 で同居、次の 200 で 600 > 416 となるため [2,1]
        assert_eq!(repack_entries(&es), [2, 1]);
        assert_eq!(transform_offset(4), Some(32));
        assert_eq!(transform_offset(6), Some(16));
        assert_eq!(transform_offset(1), None);
    }

    #[test]
    fn pool_finalize_and_init() {
        let s = finalize_pool_destroy(0x40000005);
        assert_eq!(s.capacity_state, 0xc0000000);
        assert!(s.freed_array);
        assert_eq!(s.freed_size, 20);
        let s2 = finalize_pool_destroy(0x80000003);
        assert!(!s2.freed_array);
        assert_eq!(s2.freed_size, 0);
        let (count, cap, alloc, block) = init_block_pool();
        assert_eq!((count, cap, alloc), (0, 4, 0x200));
        assert_eq!((block.used, block.field10, block.field14, block.field18), (0x10, 1, -1, -1));
    }
}
