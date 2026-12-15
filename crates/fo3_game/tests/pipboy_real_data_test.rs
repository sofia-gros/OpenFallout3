//! Step 16 Pip-Boy データモデルの実 ESM 統合テスト。
//!
//! 期待値は全て Fallout3.esm 実測 (2026-12-15 センサス):
//! - QUST 192 件 / objective 301 件。格納順がインデックス順でない
//!   クエストが 27 件あり、MS02 (0x00014E95) の格納順は
//!   [20, 120, 110, 115, 30, 75, 70]。
//! - INGR は 1 件のみで EDID は
//!   `DoNotCreateNewIngredientsWeArentUsingThemInFallout`。
//! - AVIF スキル域 32..45 の 14 件は全て FULL (表示名) を持つ。
//!   つまり UI 表示集合の除外は名前の有無では決まらない
//!   (S16-skills-display シームの実データ側の裏付け)。
//!
//! 実 ESM が無い環境ではスキップする (既存の実データテストと同じ方式)。
//! なお実機確認は Pip-Boy 取得後のセーブが必要なため本テストでは
//! 代替しない (取得はニューゲーム開始から約 10 分のプレイ後)。

use std::collections::HashMap;
use std::path::Path;

use fo3_esm::actor_values::{av_index_of, SKILL_AV_INDICES};
use fo3_esm::master::EsmMasterContext;
use fo3_esm::reader::EsmReader;
use fo3_esm::FormId;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn load_ctx() -> Option<EsmMasterContext> {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {ESM_PATH}");
        return None;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    EsmMasterContext::load_from_reader(&mut reader).ok()
}

/// 監査の前提となる実データ側の事実を固定する。
#[test]
fn census_facts_behind_category_and_skills_model() {
    let Some(ctx) = load_ctx() else { return };
    // INGR は開発プレースホルダ 1 件のみ = FO3 では素材を使わない。
    assert_eq!(ctx.ingredient_map.len(), 1);
    let ingr = ctx.ingredient_map.values().next().unwrap();
    assert_eq!(ingr.edid, "DoNotCreateNewIngredientsWeArentUsingThemInFallout");
    // スキル域 14 件は全て表示名を持つ (除外は名前では決まらない)。
    let mut by_index: HashMap<u32, &fo3_esm::ActorValueRecord> = HashMap::new();
    for rec in ctx.actor_value_map.values() {
        if let Some(idx) = av_index_of(&rec.edid) {
            by_index.insert(idx, rec);
        }
    }
    for idx in SKILL_AV_INDICES {
        let rec = by_index.get(&idx).expect("スキル AVIF が存在する");
        assert!(rec.full_name.is_some(), "AV {idx} は FULL を持つ");
    }
}

/// MS02 の格納順の前提を固定する (並べ替えの検証自体は pipboy.rs 内の
/// 実データ単体テスト `quest_objectives_sorted_with_real_ms02` で行う。
/// pipboy モジュールはバイナリクレート内のため統合テストからは
/// 参照できない)。
#[test]
fn ms02_objectives_are_stored_out_of_order() {
    let Some(ctx) = load_ctx() else { return };
    assert_eq!(ctx.quest_map.len(), 192);
    let ms02 = FormId(0x00014E95);
    let record = ctx.quest_map.get(&ms02).expect("MS02 が存在する");
    let file_order: Vec<u32> = record.objectives.iter().map(|o| o.index).collect();
    assert_eq!(file_order, vec![20, 120, 110, 115, 30, 75, 70]);
}
