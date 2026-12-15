//! Step 17 の実 ESM 証拠テスト: 出生シーン (CG00) の視点はカメラ専用の
//! スクリプト命令ではなく、一般機構 (マーカー配置 + プレイヤーへの
//! パッケージ Idle 姿勢 + カメラノード追従) で決まることを
//! Fallout3.esm の実レコードで固定する。
//!
//! 正典 (すべて実測):
//! - QUST 0x0001F388 (CG00) の全ステージ Result Script にカメラ/角度
//!   操作命令は存在しない。ステージ 0 は `player.moveto
//!   CG00PlayerStartMarker`、ステージ 5 は `disableplayercontrols
//!   1 1 1 1 1` と `player.addscriptpackage CG00PlayerSection0`、
//!   ステージ 10 は `player.addScriptPackage CG00PlayerSection1`。
//! - CG00PlayerStartMarker (0x00039562): pos (-5275.8867, -7148.175,
//!   7542.536)、rot (0, 0, π)。Mom 開始マーカーは約 55 単位先、
//!   Dad 開始マーカーは約 202 単位先 (遺伝子プロジェクター側)。
//! - PACK 0x00038EA3 (CG00PlayerSection1): 移動先 = プレイヤー開始
//!   マーカー、Idle = 0x00069EF9 (cg00playersection01.kf は Step 12 で
//!   解決済み)。
//!
//! 実 ESM が無い環境ではスキップする (step14_real_data_test と同じ方式)。

use fo3_esm::reader::EsmEntry;
use fo3_esm::{EsmReader, FormId};
use std::path::Path;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn cg00_view_is_driven_by_general_mechanism_not_camera_scripting() {
    let path = Path::new(ESM_PATH);
    if !path.exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {:?}", path);
        return;
    }
    let mut reader = EsmReader::open(path).expect("open esm");
    let mut stages: Vec<(u16, String)> = Vec::new();
    let mut markers: Vec<(u32, [f32; 3], [f32; 3])> = Vec::new();
    while let Some(entry) = reader.read_next_entry().expect("read entry") {
        if let EsmEntry::Record(record, subs) = entry {
            if record.type_id == fo3_esm::types::REC_QUST && record.form_id == FormId(0x0001F388) {
                let q = fo3_esm::QuestRecord::parse(record.form_id, &subs).expect("parse qust");
                assert_eq!(q.script_form_id, Some(FormId(0x0003A17C)));
                for st in &q.stages {
                    stages.push((st.index, st.script_source.clone().unwrap_or_default()));
                }
            }
            if record.type_id == fo3_esm::types::REC_REFR {
                if matches!(
                    record.form_id,
                    FormId(0x00039562) | FormId(0x0006A810) | FormId(0x0003A17B)
                ) {
                    let r = fo3_esm::records::refr::RefrRecord::from_record(&record, &subs)
                        .expect("parse refr");
                    markers.push((record.form_id.0, r.position, r.rotation));
                }
            }
        }
    }

    // --- ステージスクリプト: 配置と制御無効化とパッケージ付与のみ ---
    let stage = |idx: u16| -> String {
        stages
            .iter()
            .find(|(i, _)| *i == idx)
            .map(|(_, s)| s.clone())
            .unwrap_or_else(|| panic!("ステージ {} が無い", idx))
    };
    let s0 = stage(0).to_lowercase();
    assert!(s0.contains("setinchargen 1"), "ステージ 0: {}", s0);
    assert!(
        s0.contains("player.moveto cg00playerstartmarker"),
        "ステージ 0: {}",
        s0
    );
    let s5 = stage(5).to_lowercase();
    assert!(s5.contains("disableplayercontrols"), "ステージ 5: {}", s5);
    assert!(
        s5.contains("player.addscriptpackage cg00playersection0"),
        "ステージ 5: {}",
        s5
    );
    let s10 = stage(10).to_lowercase();
    assert!(
        s10.contains("player.addscriptpackage cg00playersection1"),
        "ステージ 10: {}",
        s10
    );
    // 全ステージを通してカメラ/角度操作命令は存在しない
    for (idx, script) in &stages {
        let low = script.to_lowercase();
        assert!(
            !low.contains("camera") && !low.contains("angle"),
            "ステージ {} にカメラ操作が含まれてはならない: {}",
            idx,
            script
        );
    }

    // --- マーカー配置 (実測値) ---
    let find = |id: u32| markers.iter().find(|(f, _, _)| *f == id).expect("marker");
    let (_, p_pos, p_rot) = find(0x00039562);
    assert!(close(p_pos[0], -5275.8867) && close(p_pos[1], -7148.175));
    assert!(close(p_pos[2], 7542.536) && close(p_rot[2], std::f32::consts::PI));
    let (_, m_pos, _) = find(0x0006A810);
    assert!(close(m_pos[0], -5220.8076) && close(m_pos[1], -7153.035));
    let (_, d_pos, _) = find(0x0003A17B);
    assert!(close(d_pos[0], -5360.3623) && close(d_pos[1], -7332.082));
    let dist = |a: [f32; 3], b: [f32; 3]| -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
    };
    let d_mom = dist(*p_pos, *m_pos);
    let d_dad = dist(*p_pos, *d_pos);
    assert!((54.0..56.0).contains(&d_mom), "Mom までの距離: {}", d_mom);
    assert!((200.0..205.0).contains(&d_dad), "Dad までの距離: {}", d_dad);

    // --- プレイヤーパッケージ: 移動先は開始マーカー、Idle が姿勢を作る ---
    let mut reader2 = EsmReader::open(path).expect("reopen esm");
    let packs = reader2.read_all_packages_map().expect("packs");
    let section1 = packs.get(&FormId(0x00038EA3)).expect("CG00PlayerSection1");
    assert_eq!(section1.editor_id.as_deref(), Some("CG00PlayerSection1"));
    let loc = section1.location.as_ref().expect("location");
    assert_eq!(loc.form_id, Some(FormId(0x00039562)));
    let idles = &section1
        .idle_collection
        .as_ref()
        .expect("idle collection")
        .animation_form_ids;
    assert_eq!(idles, &vec![FormId(0x00069EF9)]);
    let section0 = packs
        .values()
        .find(|p| p.editor_id.as_deref() == Some("CG00PlayerSection0"))
        .expect("CG00PlayerSection0");
    let idles0 = &section0
        .idle_collection
        .as_ref()
        .expect("section0 idle collection")
        .animation_form_ids;
    assert!(!idles0.is_empty(), "Section0 にも Idle があること");
    println!(
        "CG00PlayerSection0 idles: {:?}",
        idles0.iter().map(|f| format!("0x{:08X}", f.0)).collect::<Vec<_>>()
    );
}
