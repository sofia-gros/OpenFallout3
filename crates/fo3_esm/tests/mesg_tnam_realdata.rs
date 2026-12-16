//! MESG の TNAM (表示秒数) 抽出の実データ回帰テスト。
//!
//! 意味論は 2026-12-16 GUI レーンが実 ESM の生バイトで確定した:
//! TNAM は u32 の秒数で、ボタン無しメッセージの自動消去時間。
//! 本テストはマージ済みマスター (GOTY 全 6 本) で次を固定する:
//!
//! - CGTutorialHeal (0x000ABC59): TNAM = 10 秒、ボタン無し
//!   (生バイト 0a000000 の実測と一致)。
//! - CG00ChooseSexMessage (0x0005AD5C): TNAM は存在せず、
//!   ボタン付き (Boy / Girl)。
//! - センサス不変条件: TNAM を持つ MESG は 157 件で、その全てが
//!   ボタン無し (TNAM ⇒ ボタン無しがデータ全体で成立する)。
//!
//! 実 ESM が無い環境ではスキップする。
use std::path::Path;

use fo3_esm::{EsmMasterContext, FormId, LoadOrder};

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";

fn load() -> Option<EsmMasterContext> {
    let dir = Path::new(ESM_DIR);
    if !dir.exists() {
        return None;
    }
    let order = LoadOrder::discover(dir).unwrap();
    Some(EsmMasterContext::load_from_load_order(&order).unwrap())
}

#[test]
fn tnam_display_time_is_extracted_from_real_data() {
    let Some(ctx) = load() else {
        return;
    };

    let heal = &ctx.mesg_map[&FormId(0x000ABC59)];
    assert_eq!(heal.editor_id, "CGTutorialHeal");
    assert_eq!(
        heal.display_time_secs,
        Some(10),
        "CGTutorialHeal の TNAM は 10 秒 (実バイト 0a000000)"
    );
    assert!(heal.buttons.is_empty(), "CGTutorialHeal はボタン無し");

    let choose_sex = &ctx.mesg_map[&FormId(0x0005AD5C)];
    assert_eq!(choose_sex.editor_id, "CG00ChooseSexMessage");
    assert_eq!(
        choose_sex.display_time_secs, None,
        "ボタン付きメッセージには TNAM が存在しない"
    );
    assert_eq!(choose_sex.buttons.len(), 2, "Boy / Girl の 2 ボタン");

    let with_tnam: Vec<_> = ctx
        .mesg_map
        .values()
        .filter(|m| m.display_time_secs.is_some())
        .collect();
    assert_eq!(with_tnam.len(), 157, "TNAM を持つ MESG の件数 (実測)");
    assert!(
        with_tnam.iter().all(|m| m.buttons.is_empty()),
        "TNAM を持つ MESG は全てボタン無しであること"
    );
}
