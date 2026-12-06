//! B025 ドラフト: 衝突エージェント群 (リストエージェント、1対N マシンの
//! 更新補助、GJK マニフォールドのエントリ集合) の関数群。
//!
//! 引数組み立てやペア更新、エントリ探索・昇格のような純粋計算は
//! トレース通りに写し、内部テーブル操作など外部依存は名前付きシーム
//! (クロージャ引数) として明示する。

// ------------------------------------------------------------ リストエージェント

/// 4 引数呼び出し用の引数レコード。原典トレース: 4 つの引数を順に格納し、
/// 第 5 スロットには自身の保持値、第 2 引数の仮想呼び出し結果を
/// 専用スロットへ格納する組み立て順序を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListAgentCallArgs {
    /// 第 1 引数。
    pub arg0: usize,
    /// 第 2 引数。
    pub arg1: usize,
    /// 第 2 引数への仮想呼び出し結果。
    pub virtual_result: usize,
    /// 第 3 引数。
    pub arg2: usize,
    /// 自身の保持値。
    pub own_value: usize,
    /// 第 4 引数。
    pub arg3: usize,
}

/// 引数レコードの組み立て。原典トレースの代入順そのまま: 引数 1・2 を
/// 格納し、引数 3、保持値、引数 4 の順に置き、最後に第 2 引数への
/// 仮想呼び出し (シーム) 結果を格納する。
pub fn assemble_list_agent_call_args(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    own_value: usize,
    virtual_call_on_a2: impl FnOnce(usize) -> usize,
) -> ListAgentCallArgs {
    let mut args = ListAgentCallArgs::default();
    args.arg0 = a1;
    args.arg1 = a2;
    args.arg2 = a3;
    args.own_value = own_value;
    args.arg3 = a4;
    args.virtual_result = virtual_call_on_a2(a2);
    args
}

/// 内部テーブルへの転送 (値 1 つ版)。原典トレース: 自身の内部テーブル
/// (オフセット +0x10 相当) へ引数をそのまま転送する。
pub fn list_agent_forward_value(table: &mut impl FnMut(usize), value: usize) {
    table(value);
}

/// 内部テーブルへの転送 (2 浮動小数 + 1 整数版)。原典トレースの転送形。
pub fn list_agent_forward_pair(table: &mut impl FnMut(f32, f32, i32), a: f32, b: f32, c: i32) {
    table(a, b, c);
}

// ------------------------------------------------------------ 1対N マシン補助

/// 更新結果の出力レコード。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MachineUpdateOut {
    /// 更新の戻り値。
    pub result: i32,
    /// 保存された値。
    pub value: i32,
}

/// 更新して結果を記録する。原典トレース: 更新 (シーム) を呼び、結果と
/// 保存値を出力レコードへ書き、結果を返す。
pub fn machine_update_and_store(
    saved_value: i32,
    value: i32,
    update: impl FnOnce(i32, i32) -> i32,
) -> (i32, MachineUpdateOut) {
    let result = update(saved_value, value);
    let out = MachineUpdateOut { result, value: saved_value };
    (result, out)
}

/// ペア (2 要素) の差分更新。原典トレース: 第 2 要素が変わった場合のみ
/// 先に更新して出力 1 へ記録し、次に第 1 要素が変わった場合のみ更新して
/// 出力 2 へ記録する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MachinePair {
    /// 第 1 要素。
    pub a: i32,
    /// 第 2 要素。
    pub b: i32,
}

/// ペア差分更新の本体。戻り値は (出力1, 出力2)。
pub fn machine_update_pair(
    dest: &mut MachinePair,
    src: &MachinePair,
    flag: i32,
    y: i32,
    update_self: impl Fn(i32, i32) -> i32,
    update_other: impl Fn(i32, i32) -> i32,
) -> (MachineUpdateOut, MachineUpdateOut) {
    let mut out1 = MachineUpdateOut::default();
    let mut out2 = MachineUpdateOut::default();
    let b = src.b;
    if dest.b != b {
        dest.b = b;
        out1.result = update_self(b, flag);
        out1.value = b;
    }
    let a = src.a;
    if dest.a != a {
        dest.a = a;
        out2.result = update_other(a, y);
        out2.value = a;
    }
    (out1, out2)
}

/// レイ区間のインプレース調整の中核。原典トレース: 先頭要素について
/// 差分が 0 以上かつ制限未満なら位置と終端をずらし、残りの要素は
/// 終端まで走査する (各要素への同処理は呼び出し側シーム)。
/// 戻り値は処理した先頭要素の新値ペア。制限は符号なし読み取り。
pub fn machine_adjust_first_ray_entry(
    entry_value: i32,
    entry_end: i32,
    a: i32,
    b: i32,
    limit: u32,
) -> Option<(i32, i32)> {
    let diff = entry_value - a;
    if diff >= 0 && (diff as u32) < limit {
        Some((diff + b, entry_end + b - a))
    } else {
        None
    }
}

// ------------------------------------------------------------ GJK マニフォールド

/// 探索キー。原典トレース: 2 群の個数と最大 4 個の ID を持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManifoldKey {
    /// 第 1 群の個数。
    pub num_a: usize,
    /// 第 2 群の個数。
    pub num_b: usize,
    /// ID 列 (最大 4)。
    pub ids: [u32; 4],
}

/// マニフォールドエントリ。原典トレース: 2 群の個数と最大 4 個の
/// オフセットを持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManifoldEntry {
    /// 第 1 群の個数。
    pub num_a: usize,
    /// 第 2 群の個数。
    pub num_b: usize,
    /// オフセット列 (最大 4)。
    pub offsets: [u32; 4],
}

/// エントリを探して先頭へ昇格させる。原典トレース: 個数が一致し、
/// ID 解決 (シーム) した値がキーの ID と一致するエントリがあれば、
/// 先頭でなければ先頭と交換して真を返す。無ければ、個数 1 のキーの
/// 場合は一致する単独エントリを無効化 (個数を 0 に) して偽を返す。
pub fn manifold_find_and_promote(
    entries: &mut [ManifoldEntry],
    key: &ManifoldKey,
    resolve_id: impl Fn(u32) -> u32,
) -> bool {
    for i in 0..entries.len() {
        let entry = entries[i];
        if key.num_a == entry.num_a && key.num_b == entry.num_b {
            let id_count = key.num_a + key.num_b;
            if key.ids[0] == resolve_id(entry.offsets[0])
                && key.ids[1] == resolve_id(entry.offsets[1])
                && (id_count <= 2 || key.ids[2] == resolve_id(entry.offsets[2]))
                && (id_count <= 3 || key.ids[3] == resolve_id(entry.offsets[3]))
            {
                if i > 0 {
                    entries.swap(i, 0);
                }
                return true;
            }
        }
    }
    if key.num_a == 1 || key.num_b == 1 {
        for entry in entries.iter_mut() {
            if key.num_a == 1 && entry.num_a == 1 && resolve_id(entry.offsets[0]) == key.ids[0] {
                entry.num_a = 0;
                entry.num_b = 0;
                return false;
            }
            if key.num_b == 1
                && entry.num_b == 1
                && resolve_id(entry.offsets[entry.num_a]) == key.ids[key.num_a]
            {
                entry.num_a = 0;
                entry.num_b = 0;
                return false;
            }
        }
    }
    false
}

/// 全エントリの解放。原典トレース: ID が 0xffff でないエントリについて
/// 解放 (シーム) を順に呼び、最後に個数と 2 つの補助値を 0 にする。
pub fn manifold_release_all(
    entries: &[ManifoldEntry],
    entry_ids: &[u16],
    release: &mut impl FnMut(u16),
    counters: &mut (usize, u8, u8),
) {
    for (i, _) in entries.iter().enumerate() {
        let id = entry_ids[i];
        if id != 0xffff {
            release(id);
        }
    }
    counters.0 = 0;
    counters.1 = 0;
    counters.2 = 0;
}

/// 接触形状の組み合わせによるディスパッチ。原典トレース:
/// 4 * 第1群個数 + 第2群個数 で分岐し、0 と既定は 1 を返し、それ以外は
/// 対応する形状ペア処理 (シーム) へ委譲する。
pub fn manifold_dispatch_contact(
    num_a: u32,
    num_b: u32,
    handlers: &[(u32, &dyn Fn() -> i32)],
) -> i32 {
    let code = 4 * num_a + num_b;
    match code {
        0 => 1,
        5 | 6 | 7 | 9 | 10 | 13 => {
            for (expected, handler) in handlers {
                if *expected == code {
                    return handler();
                }
            }
            1
        }
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_args_assembly_order_values() {
        let args = assemble_list_agent_call_args(10, 20, 30, 40, 99, |a2| a2 + 1);
        assert_eq!(args, ListAgentCallArgs { arg0: 10, arg1: 20, virtual_result: 21, arg2: 30, own_value: 99, arg3: 40 });
    }

    #[test]
    fn machine_update_stores_saved_value() {
        let (result, out) = machine_update_and_store(7, 3, |saved, value| saved + value);
        assert_eq!(result, 10);
        assert_eq!(out, MachineUpdateOut { result: 10, value: 7 });
    }

    #[test]
    fn machine_pair_updates_only_changed() {
        let mut dest = MachinePair { a: 1, b: 2 };
        let src = MachinePair { a: 1, b: 5 };
        let (out1, out2) = machine_update_pair(&mut dest, &src, 0, 0, |v, _| v * 10, |v, _| v * 100);
        assert_eq!(dest.b, 5);
        assert_eq!(out1, MachineUpdateOut { result: 50, value: 5 });
        assert_eq!(out2, MachineUpdateOut::default());
    }

    #[test]
    fn ray_entry_adjustment_window() {
        // 差分 3 が制限 10 未満なので調整される (トレースの条件式)
        assert_eq!(machine_adjust_first_ray_entry(8, 20, 5, 2, 10), Some((5, 17)));
        assert_eq!(machine_adjust_first_ray_entry(8, 20, 5, 2, 3), None);
        assert_eq!(machine_adjust_first_ray_entry(4, 20, 5, 2, 10), None);
    }

    #[test]
    fn manifold_promote_swaps_to_front() {
        let mut entries = vec![
            ManifoldEntry { num_a: 1, num_b: 1, offsets: [0, 1, 0, 0] },
            ManifoldEntry { num_a: 1, num_b: 1, offsets: [2, 3, 0, 0] },
        ];
        let key = ManifoldKey { num_a: 1, num_b: 1, ids: [12, 13, 0, 0] };
        assert!(manifold_find_and_promote(&mut entries, &key, |off| off + 10));
        assert_eq!(entries[0].offsets, [2, 3, 0, 0]);
    }

    #[test]
    fn manifold_single_key_invalidates_entry() {
        let mut entries = vec![ManifoldEntry { num_a: 1, num_b: 2, offsets: [4, 0, 0, 0] }];
        let key = ManifoldKey { num_a: 1, num_b: 1, ids: [4, 0, 0, 0] };
        assert!(!manifold_find_and_promote(&mut entries, &key, |off| off));
        assert_eq!(entries[0].num_a, 0);
        assert_eq!(entries[0].num_b, 0);
    }

    #[test]
    fn manifold_release_skips_sentinel() {
        let entries = vec![ManifoldEntry::default_for_test(), ManifoldEntry::default_for_test()];
        let mut released = Vec::new();
        let mut counters = (2usize, 1u8, 1u8);
        manifold_release_all(&entries, &[3, 0xffff], &mut |id| released.push(id), &mut counters);
        assert_eq!(released, vec![3]);
        assert_eq!(counters, (0, 0, 0));
    }

    #[test]
    fn manifold_dispatch_codes() {
        assert_eq!(manifold_dispatch_contact(0, 0, &[]), 1);
        assert_eq!(manifold_dispatch_contact(2, 2, &[]), 1);
        let handler = || 42;
        assert_eq!(manifold_dispatch_contact(1, 1, &[(5, &handler)]), 42);
    }
}

impl ManifoldEntry {
    /// テスト用の既定エントリ。
    pub fn default_for_test() -> Self {
        ManifoldEntry { num_a: 0, num_b: 0, offsets: [0; 4] }
    }
}
