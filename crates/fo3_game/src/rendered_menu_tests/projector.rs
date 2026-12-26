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

/// 装置提示: 装置シーンが描かれ、その上へメニュータイル
/// (パネル + 顔) がタイル空間の写像で重なり、状態変更が
/// 装置ビューへ反映される (D5 の原典フロー)。
#[test]
fn racesex_projector_presenter_renders_device() {
    let Some(mut rig) = build_rig() else { return };
    let esm_path = crate::test_data_paths::esm_path();
    if !Path::new(&esm_path).exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {esm_path}");
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path)).expect("open esm");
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
     -> Vec<u8> {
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
        // ビュー寸法は原典 RT 0x2F の式 (1280 × trunc(1280*720/1280)
        // = 1280x720、D4)。
        assert_eq!((dev.size().width, dev.size().height), (1280, 720));
        readback(&rig.device, &rig.queue, dev, 1280, 720)
    };

    let st = begin(false);
    let dev = frame(&mut tiles, &mut projector, &mut rig, &st);
    let fb = bright_fraction(&dev);
    println!("projector device bright={fb:.3}\n{}", ascii_map(&dev, 1280, 720));
    assert!(fb > 0.05, "装置が描かれる (明部率 {fb:.3})");

    // タイルの重ね描き: Face_Grab 領域 (タイル空間
    // [150..830]x[50..670] = フレーム比 x 0.117..0.648 /
    // y 0.052..0.698) の中央に顔の肌色がある。
    let face_zone = region_mean(&dev, 1280, 720, 0.30, 0.45, 0.30, 0.55);
    println!("device face zone mean={face_zone:?}");
    assert!(
        face_zone[0] > 60.0 && face_zone[0] > face_zone[2],
        "装置ビューの顔領域に肌色がある {face_zone:?}"
    );
    // パネル領域 (タイル空間 [930..1270]x[550..960] = フレーム比
    // x 0.727..0.992 / y 0.573..1.0) にタイルの内容がある。
    // あわせて Back/Next ボタン矩形 (著述 y=890) がタイル空間
    // 1280x960 内に収まることを評価器でも確認する (原典では
    // 空間外はフラスタムで切り取られる)。
    let panel_tex = region_mean(&dev, 1280, 720, 0.727, 0.992, 0.573, 1.0);
    println!("device panel mean={panel_tex:?}");
    assert!(
        panel_tex[0] + panel_tex[1] + panel_tex[2] > 30.0,
        "装置ビューのパネル領域に内容がある {panel_tex:?}"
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

    // 装置ビュー: 丸窓領域 (中央) に内容がある。
    let panel = region_mean(&dev, 1280, 720, 0.38, 0.62, 0.35, 0.60);
    println!("device center mean={panel:?}");
    assert!(
        panel[0] + panel[1] + panel[2] > 30.0,
        "装置画面に内容がある {panel:?}"
    );

    // 状態変更 (性別切替) で装置ビューの画面が変わる。
    let st2 = begin(true);
    let dev2 = frame(&mut tiles, &mut projector, &mut rig, &st2);
    let d = diff_fraction(&dev, &dev2);
    println!("projector sex-change diff={d:.4}");
    assert!(d > 0.002, "状態変更が装置ビューへ反映される (差分率 {d:.4})");

    // アクティブリスト変更でグローが切り替わり装置ビューが変わる。
    let mut st3 = begin(false);
    st3.active_list = fo3_engine::chargen_menu::race_sex::list::FACE;
    let dev3 = frame(&mut tiles, &mut projector, &mut rig, &st3);
    let d3 = diff_fraction(&dev, &dev3);
    println!("projector list-change diff={d3:.4}");
    assert!(d3 > 0.0005, "リスト変更が装置ビューへ反映される (差分率 {d3:.4})");
}

