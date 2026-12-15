//! S13-9 回帰テスト (実データ): 統合マスターで SCPT の ref_objects が
//! 全体空間へ変換されていること。
//!
//! ThePitt の DLC01Quest01SCRIPT はファイル空間では自ファイルを
//! 最上位バイト 1 で指すが、統合空間では ThePitt は位置 2 のため、
//! ShowMessage 先の DLC01DownloadMessage は 0x020009A8 でなければ
//! 引けない (変換漏れが実機フリーズの原因だった:
//! STEP13-CONV-HANDOFF-REPORT 参照)。
//!
//! 実 ESM が無い環境ではスキップする。
use std::path::Path;

use fo3_esm::{EsmMasterContext, FormId, LoadOrder};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
/// DLC01Quest01SCRIPT (ThePitt、統合空間キー)。
const DLC01_SCRIPT: FormId = FormId(0x0200_0875);
/// DLC01DownloadMessage (MESG、統合空間)。
const DLC01_MESSAGE: FormId = FormId(0x0200_09A8);
/// DLC01Quest01SCRIPT の参照先クエスト (統合空間)。
const DLC01_QUEST: FormId = FormId(0x0200_108C);

#[test]
fn merged_script_ref_objects_are_global() {
    if !Path::new(ESM_DIR).exists() {
        eprintln!("実データなし: スキップ");
        return;
    }
    let order = LoadOrder::discover(Path::new(ESM_DIR)).unwrap();
    let ctx = EsmMasterContext::load_from_load_order(&order).unwrap();

    let script = ctx
        .script_map
        .get(&DLC01_SCRIPT)
        .expect("DLC01Quest01SCRIPT が統合マスターにあること");
    assert!(
        script.ref_objects.contains(&DLC01_MESSAGE),
        "ref_objects に全体空間の DLC01DownloadMessage (0x020009A8) を含むこと: {:?}",
        script.ref_objects
    );
    assert!(
        !script.ref_objects.contains(&FormId(0x0100_09A8)),
        "ファイル空間の 0x010009A8 が残っていないこと"
    );
    assert!(
        script.ref_objects.contains(&DLC01_QUEST),
        "参照先クエストも全体空間 (0x0200108C) であること: {:?}",
        script.ref_objects
    );

    // クエスト側の script_form_id も全体空間で script_map を引けること。
    let quest = ctx
        .quest_map
        .get(&DLC01_QUEST)
        .expect("DLC01 クエストが統合マスターにあること");
    let script_id = quest
        .script_form_id
        .expect("DLC01 クエストにスクリプトが付属すること");
    assert!(
        ctx.script_map.contains_key(&script_id),
        "quest.script_form_id {script_id:?} が script_map で引けること"
    );
}
