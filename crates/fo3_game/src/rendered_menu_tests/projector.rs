//! 装置提示 (Gene Projector) の実データ検証。
//! `rendered_menu_tests` のサブモジュール (400 行制限による分割)。

use super::*;

/// 領域平均色 (x0..x1, y0..y1 は 0..1 の割合、w/h は画素寸法)。
fn region_mean(px: &[u8], w: usize, h: usize, x0: f32, x1: f32, y0: f32, y1: f32) -> [f32; 3] {
    let (mut acc, mut n) = ([0f32; 3], 0usize);
    let (xa, xb) = ((x0 * w as f32) as usize, (x1 * w as f32) as usize);
    let (ya, yb) = ((y0 * h as f32) as usize, (y1 * h as f32) as usize);
    for y in ya..yb.min(h) {
        for x in xa..xb.min(w) {
            let i = (y * w + x) * 4;
            for c in 0..3 {
                acc[c] += px[i + c] as f32;
            }
            n += 1;
        }
    }
    if n == 0 {
        return [0.0; 3];
    }
    [acc[0] / n as f32, acc[1] / n as f32, acc[2] / n as f32]
}

/// 装置提示: 装置シーンが描かれ、画面ジオメトリに実際の
/// メニューテクスチャ (タイル + 顔) が載り、状態変更が
/// 装置ビューへ反映される。
#[test]
fn racesex_projector_presenter_renders_device() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {ESM_PATH}");
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");

    use crate::face_presenter::ProjectorPresenter;
    use crate::racesex_presenter::RaceSexPresenter;
    let mut tiles = RaceSexPresenter::new();
    let mut projector = ProjectorPresenter::new();
    let begin = |is_female: bool| {
        let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
        st.begin_session(&ctx, is_female, fo3_esm::FormId(0x00000019));
        st
    };
    let frame = |tiles: &mut RaceSexPresenter,
                 projector: &mut ProjectorPresenter,
                 rig: &mut Rig,
                 state: &fo3_engine::chargen_menu::race_sex_state::RaceSexState|
     -> (Vec<u8>, Vec<u8>) {
        let mut menu_batch = TextBatch::default();
        assert!(
            tiles.render(state, &mut menu_batch, &mut rig.vfs, 1280.0, 720.0),
            "タイル提示が成功する"
        );
        let mut screen_batch = TextBatch::default();
        let ok = projector.render(
            state,
            &ctx,
            &rig.device,
            &rig.queue,
            &rig.context,
            &mut rig.vfs,
            FORMAT,
            &mut rig.ui,
            &mut menu_batch,
            &mut screen_batch,
            1280.0,
            720.0,
        );
        assert!(ok, "装置提示が成功する");
        let dev = projector.present_texture().expect("device texture");
        let dev_px = readback(&rig.device, &rig.queue, dev, 1280, 720);
        let menu = projector.menu_texture().expect("menu texture");
        let menu_px = readback(
            &rig.device,
            &rig.queue,
            menu,
            crate::face_presenter::MENU_CANVAS_W as u32,
            crate::face_presenter::MENU_CANVAS_H as u32,
        );
        (dev_px, menu_px)
    };

    let st = begin(false);
    let (dev, menu) = frame(&mut tiles, &mut projector, &mut rig, &st);
    let fb = bright_fraction(&dev);
    println!("projector device bright={fb:.3}\n{}", ascii_map(&dev, 1280, 720));
    assert!(fb > 0.05, "装置が描かれる (明部率 {fb:.3})");

    // メニューテクスチャ: Face_Grab 領域 (原典キャンバス
    // 1280x1050 の著述座標) に顔の肌色がある。
    let (cw, ch) = (
        crate::face_presenter::MENU_CANVAS_W as usize,
        crate::face_presenter::MENU_CANVAS_H as usize,
    );
    let face_zone = region_mean(&menu, cw, ch, 0.25, 0.45, 0.35, 0.60);
    println!("menu face zone mean={face_zone:?}");
    assert!(
        face_zone[0] > 60.0 && face_zone[0] > face_zone[2],
        "メニューテクスチャの顔領域に肌色がある {face_zone:?}"
    );
    // 座標写像の是正確認 (殻 E2E レーン申し送り 2026-12-18):
    // パネル全体が原典キャンバス内に描かれ、Back/Next ボタン
    // 矩形 (著述 y=890) がキャンバス内に収まる。窓高 720 への
    // 1:1 写像では y=890 が窓外へ落ちていた。
    let panel_tex = region_mean(&menu, cw, ch, 0.727, 0.992, 0.524, 1.0);
    println!("menu panel mean={panel_tex:?}");
    assert!(
        panel_tex[0] + panel_tex[1] + panel_tex[2] > 30.0,
        "メニューテクスチャのパネル領域に内容がある {panel_tex:?}"
    );
    {
        use crate::tile_assets::{eval_env, load_tile_assets};
        let mut assets = load_tile_assets(
            &mut rig.vfs,
            "menus/chargen/race_sex_menu.xml",
            HashMap::new(),
        )
        .expect("tile assets");
        let env = eval_env(
            &assets.fonts,
            &assets.strings,
            &assets.palette,
            &assets.io,
            crate::face_presenter::MENU_CANVAS_W,
            crate::face_presenter::MENU_CANVAS_H,
        );
        for name in ["RSM_back_button", "RSM_next_button"] {
            let b = assets
                .menu
                .tile_box(&env, name)
                .unwrap_or_else(|| panic!("{name} の矩形が評価できる"));
            println!("{name} box={:?}", b.rect);
            assert!(
                b.rect[1] >= 800.0 && b.rect[1] + b.rect[3] <= crate::face_presenter::MENU_CANVAS_H,
                "{name} がキャンバス内のボタン帯 (y≈890) にある: {:?}",
                b.rect
            );
            assert!(
                b.rect[0] >= 930.0
                    && b.rect[0] + b.rect[2] <= crate::face_presenter::MENU_CANVAS_W,
                "{name} がキャンバス内のパネル列にある: {:?}",
                b.rect
            );
        }
    }

    // 装置ビュー: 画面パネル領域 (中央) が背景 (黒) と異なる。
    let panel = region_mean(&dev, 1280, 720, 0.38, 0.62, 0.35, 0.60);
    println!("device panel mean={panel:?}");
    assert!(
        panel[0] + panel[1] + panel[2] > 30.0,
        "装置画面に内容がある {panel:?}"
    );

    // 状態変更 (性別切替) で装置ビューの画面が変わる。
    let st2 = begin(true);
    let (dev2, _) = frame(&mut tiles, &mut projector, &mut rig, &st2);
    let d = diff_fraction(&dev, &dev2);
    println!("projector sex-change diff={d:.4}");
    assert!(d > 0.002, "状態変更が装置ビューへ反映される (差分率 {d:.4})");

    // アクティブリスト変更でグローが切り替わり装置ビューが変わる。
    let mut st3 = begin(false);
    st3.active_list = fo3_engine::chargen_menu::race_sex::list::FACE;
    let (dev3, _) = frame(&mut tiles, &mut projector, &mut rig, &st3);
    let d3 = diff_fraction(&dev, &dev3);
    println!("projector list-change diff={d3:.4}");
    assert!(d3 > 0.0005, "リスト変更が装置ビューへ反映される (差分率 {d3:.4})");
}

