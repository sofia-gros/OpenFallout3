//! S13-10 回帰テスト (実データ): CTDA の param1 / param2 が
//! ScriptFunction テーブルの宣言型に基づき全体空間へ変換され、
//! 整数スロットは原値のまま保持されること。
//!
//! 変換前は消費側 (fo3_script の条件評価) が FormID 関数の param1
//! を全体空間の ID と直接比較するため、DLC 側 CTDA では解決が
//! 大きく欠けていた (S13-9 実測: GetIsID の NPC/CREA 解決は
//! プラグイン別集計で 1,408 → 5,142 件、クエスト系関数は
//! 130 → 871/871 件、GetGlobalValue は 18 → 58/58 件)。
//!
//! 実 ESM が無い環境ではスキップする。
use std::collections::HashSet;
use std::path::Path;

use fo3_esm::records::TargetCondition;
use fo3_esm::{EsmMasterContext, FormId, LoadOrder};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";

/// 統合マスター内の全 CTDA (INFO / PACK / IDLE / 効果リスト) を
/// (所有プラグイン位置, 条件) で列挙する。
fn all_ctdas<'a>(
    ctx: &'a EsmMasterContext,
    order: &LoadOrder,
) -> Vec<(usize, &'a TargetCondition)> {
    let mut out = Vec::new();
    let mut push = |key: FormId, conds: &'a [TargetCondition]| {
        let owner = order.origin_of(key).unwrap_or(0);
        for c in conds {
            out.push((owner, c));
        }
    };
    for (k, info) in &ctx.info_map {
        push(*k, &info.conditions);
    }
    for (k, pack) in &ctx.pack_map {
        push(*k, &pack.conditions);
    }
    for (k, idle) in &ctx.idle_map {
        push(*k, &idle.conditions);
    }
    for (k, sp) in &ctx.spell_map {
        let owner = order.origin_of(*k).unwrap_or(0);
        for e in &sp.effects {
            for c in &e.conditions {
                out.push((owner, c));
            }
        }
    }
    for (k, en) in &ctx.enchantment_map {
        let owner = order.origin_of(*k).unwrap_or(0);
        for e in &en.effects {
            for c in &e.conditions {
                out.push((owner, c));
            }
        }
    }
    for (k, al) in &ctx.alch_map {
        let owner = order.origin_of(*k).unwrap_or(0);
        for e in &al.effects {
            for c in &e.conditions {
                out.push((owner, c));
            }
        }
    }
    for (k, ig) in &ctx.ingredient_map {
        let owner = order.origin_of(*k).unwrap_or(0);
        for e in &ig.effects {
            for c in &e.conditions {
                out.push((owner, c));
            }
        }
    }
    out
}

#[test]
fn merged_ctda_formid_params_are_global() {
    if !Path::new(ESM_DIR).exists() {
        eprintln!("実データなし: スキップ");
        return;
    }
    let order = LoadOrder::discover(Path::new(ESM_DIR)).unwrap();
    let ctx = EsmMasterContext::load_from_load_order(&order).unwrap();
    let npc_crea: HashSet<FormId> = ctx
        .npc_map
        .keys()
        .chain(ctx.creature_map.keys())
        .copied()
        .collect();
    let quests: HashSet<FormId> = ctx.quest_map.keys().copied().collect();
    let globs: HashSet<FormId> = ctx.glob_map.keys().copied().collect();
    let packs: HashSet<FormId> = ctx.pack_map.keys().copied().collect();

    // DLC 由来 INFO の GetIsID (72) / クエスト系 (56, 58) /
    // GetGlobalValue (74): param1 の解決数。
    let (mut t72, mut r72) = (0usize, 0usize);
    let (mut tq, mut rq) = (0usize, 0usize);
    let (mut tg, mut rg) = (0usize, 0usize);
    for (key, info) in &ctx.info_map {
        if order.origin_of(*key).unwrap_or(0) == 0 {
            continue;
        }
        for c in &info.conditions {
            match c.function_index {
                72 => {
                    t72 += 1;
                    r72 += npc_crea.contains(&FormId(c.param1)) as usize;
                }
                56 | 58 => {
                    tq += 1;
                    rq += quests.contains(&FormId(c.param1)) as usize;
                }
                74 => {
                    tg += 1;
                    rg += globs.contains(&FormId(c.param1)) as usize;
                }
                _ => {}
            }
        }
    }
    eprintln!("fn72: {r72}/{t72}, quest: {rq}/{tq}, glob: {rg}/{tg}");
    // 変換前の実測 (同一集計): fn72 = 1,345/5,298、クエスト系 =
    // 62/803、GetGlobalValue = 18/58。
    assert_eq!(t72, 5298, "DLC INFO の GetIsID 件数 (データ由来の定数)");
    // 変換後の解決数 (本パスの実測値)。プラグイン別集計の
    // 5,142/5,363 とは、上書きで潰れる INFO 分だけ異なる。
    assert_eq!(r72, 5077, "GetIsID param1 の NPC/CREA 解決数 (変換後)");
    assert_eq!(rq, tq, "クエスト系関数の param1 は全件 quest_map へ解決すること");
    assert_eq!(rg, tg, "GetGlobalValue の param1 は全件 glob_map へ解決すること");
    assert!(tq > 0 && tg > 0);

    let ctdas = all_ctdas(&ctx, &order);
    // GetIsCurrentPackage (161): param1 は全件 pack_map へ解決する
    // (変換前のプラグイン別実測 1,336/1,361 → 変換後 1,361/1,361)。
    let mut n161 = 0usize;
    for (_, c) in &ctdas {
        if c.function_index == 161 {
            n161 += 1;
            assert!(
                packs.contains(&FormId(c.param1)),
                "GetIsCurrentPackage param1 {:#010x} が pack_map へ解決すること",
                c.param1
            );
        }
    }
    assert!(n161 > 1000, "GetIsCurrentPackage の実データ件数: {n161}");

    // 整数スロットはバイト同一に保持されること。誤って全体化され
    // れば最上位バイトが立ち、値域を大きく外れる。
    let mut n14 = 0usize;
    for (_, c) in &ctdas {
        match c.function_index {
            // GetActorValue (14): param1 = AV インデックス (実測最大 72)。
            14 => {
                n14 += 1;
                assert!(c.param1 < 0x1_0000, "fn14 param1 {:#x} は AV インデックスのまま", c.param1);
            }
            // GetIsSex (70): param1 = Sex 列挙 {0, 1}。
            70 => assert!(c.param1 <= 1, "fn70 param1 {} は Sex 列挙のまま", c.param1),
            // GetStageDone (59): param2 = ステージ番号 (実測最大 255)。
            59 => assert!(c.param2 < 0x1_0000, "fn59 param2 {:#x} はステージ番号のまま", c.param2),
            // GetScriptVariable (53): param2 = 変数インデックス (実測最大 111)。
            53 => assert!(c.param2 < 0x1_0000, "fn53 param2 {:#x} は変数インデックスのまま", c.param2),
            _ => {}
        }
    }
    assert!(n14 > 1000, "GetActorValue の実データ件数: {n14}");
}
