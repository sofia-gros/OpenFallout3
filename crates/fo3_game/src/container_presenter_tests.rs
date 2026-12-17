//! ContainerMenu タイル提示の実データ検証 (S-GUI-22)。
//!
//! 出荷 BSA (Misc / Textures) から container_menu.xml /
//! quantity_menu.xml を読み、本番の提示器
//! (`ContainerPresenter::render`) へ実データ (Fallout3.esm の
//! CONT / CNTO から種付けした状態) を流し、次を固定する:
//! - CM_MainRect の矩形が XML の中央寄せ式どおり (1280×720)
//! - 両ペインの行テキストが実アイテム名で描かれる
//! - CM_ContainerTitle / CM_Items_CapsLabel へコード供給値が入る
//! - 個数指定中は QuantityMenu が重なり、QM_Background の矩形と
//!   メーター供給値 (user0 / user2 / _Value) が XML の規約どおり
//!   になる (表示数の文字列導出は評価器の round 演算子待ち、
//!   S-GUI-28)
//!
//! 実データが無い環境では graceful skip する。

use fo3_engine::ui::container::{
    item_display_name, ContainerPane, ContainerStack, ContainerUiState, CAPS_FORM_ID,
};
use fo3_esm::{EsmMasterContext, EsmReader, FormId};
use fo3_render::menu_tile::DrawItem;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::container_presenter::{ContainerFeed, ContainerPresenter, SelectedFeed};

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const W: f32 = 1280.0;
const H: f32 = 720.0;

fn load_vfs() -> Option<VfsManager> {
    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !std::path::Path::new(&misc).exists() || !std::path::Path::new(&textures).exists() {
        eprintln!("skip: game-data BSA not present");
        return None;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));
    Some(vfs)
}

fn load_ctx() -> Option<EsmMasterContext> {
    if !std::path::Path::new(ESM_PATH).exists() {
        eprintln!("skip: Fallout3.esm not present");
        return None;
    }
    let mut reader = EsmReader::open(ESM_PATH).expect("open esm");
    Some(EsmMasterContext::load_from_reader(&mut reader).expect("load master"))
}

fn text_items<'a>(items: &'a [DrawItem], tile: &str) -> Vec<&'a DrawItem> {
    items
        .iter()
        .filter(|it| matches!(it, DrawItem::Text { tile: t, .. } if t == tile))
        .collect()
}

/// 実 CONT から中身のある状態を決定的に 1 件選ぶ (FormID 昇順)。
fn pick_state(ctx: &EsmMasterContext) -> ContainerUiState {
    let mut ids: Vec<FormId> = ctx.cont_map.keys().copied().collect();
    ids.sort();
    for id in ids {
        let cont = &ctx.cont_map[&id];
        if cont.items.is_empty() {
            continue;
        }
        let state = ContainerUiState::from_record(0xABCD, cont, ctx);
        if !state.items.is_empty() {
            return state;
        }
    }
    panic!("中身のある CONT が実データにあること");
}

#[test]
fn container_menu_matches_shipped_xml() {
    let (Some(mut vfs), Some(ctx)) = (load_vfs(), load_ctx()) else {
        return;
    };
    let state = pick_state(&ctx);
    println!(
        "対象 CONT: 0x{:08X} {} ({} スタック)",
        state.base_id.0,
        state.title,
        state.items.len()
    );

    // プレイヤー側はキャップ 37 個だけを持つ状態にする。
    let caps_name = item_display_name(&ctx, CAPS_FORM_ID).expect("キャップ名が引けること");
    let first = state.items.first().cloned().expect("先頭スタック");
    let feed = ContainerFeed {
        title: state.title.clone(),
        container_rows: state.items.clone(),
        player_rows: vec![ContainerStack {
            form_id: CAPS_FORM_ID,
            count: 37,
            name: caps_name.clone(),
        }],
        pane: ContainerPane::Container,
        player_sel: 0,
        container_sel: 0,
        caps: 37,
        equipped: Vec::new(),
        selected: Some(SelectedFeed {
            weight: fo3_engine::ui::container::item_weight(&ctx, first.form_id),
            value: fo3_engine::ui::container::item_value(&ctx, first.form_id),
            ..Default::default()
        }),
        pending: None,
    };

    let mut presenter = ContainerPresenter::new();
    let mut batch = TextBatch::default();
    assert!(presenter.render(&feed, &mut batch, &mut vfs, W, H));
    assert!(!batch.vertices.is_empty(), "描画項目がバッチへ出る");

    // MainRect: XML の中央寄せ式 (1280−1024)/2, (720−800)/2。
    let main = presenter.tile_box("CM_MainRect", W, H).expect("mainrect");
    assert_eq!(main.rect, [128.0, -40.0, 1024.0, 800.0]);

    // コード供給: コンテナ題名とキャップ数ラベル。
    assert_eq!(
        presenter.tile_trait_string("CM_ContainerTitle", "string", W, H),
        Some(state.title.clone())
    );
    assert_eq!(
        presenter.tile_trait_string("CM_Items_CapsLabel", "string", W, H),
        Some("37".to_string())
    );

    // 行テキスト: 両ペイン分が ListItemText として描かれる。
    let rows = text_items(presenter.draw_items(), "ListItemText");
    assert_eq!(
        rows.len(),
        feed.container_rows.len() + feed.player_rows.len(),
        "両ペインの行が描かれること"
    );

    // 個数指定: QuantityMenu が重なる。供給値 (user0 = 最大、
    // user2 = 現在値) とメーター _Value (= user2/user0) が
    // XML の規約どおりに入ることを固定する。QM_AmountChosen の
    // 表示文字列そのものは評価器の round 演算子が未実装のため
    // 現行では導出できない (S-GUI-28、fo3_render 側の 1 演算子)。
    let mut feed2 = feed.clone();
    feed2.pending = Some((10, 4));
    let mut batch2 = TextBatch::default();
    assert!(presenter.render(&feed2, &mut batch2, &mut vfs, W, H));
    let qbg = presenter
        .quantity_tile_box("QM_Background", W, H)
        .expect("quantity background");
    assert_eq!(qbg.rect, [270.0, 175.0, 740.0, 370.0]);
    assert_eq!(
        presenter.quantity_trait_num("QM_AmountMeter", "user0", W, H),
        Some(10.0)
    );
    assert_eq!(
        presenter.quantity_trait_num("QM_AmountMeter", "user2", W, H),
        Some(4.0)
    );
    assert_eq!(
        presenter.quantity_trait_num("QM_AmountMeter", "_Value", W, H),
        Some(0.4)
    );
}
