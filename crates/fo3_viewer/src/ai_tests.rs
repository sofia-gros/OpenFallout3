//! パッケージ Idle 収集の回帰テスト。
//!
//! AiManager 本体の意味論テスト (スケジュールゲート、Begin/End セクション
//! 発火、Must Complete、スクリプト変数条件の解決) は、AiManager の
//! fo3_engine 移送 (Step 8 S8-2) に伴い fo3_engine 側の `ai_tests` へ
//! 移った。本ファイルには、ビューアー側に残る描画層の収集関数
//! (`action::collect_package_idle_work`) を対象とするテストだけを残す。

use fo3_engine::ai::AiManager;
use fo3_esm::types::FormId;
use fo3_esm::{EsmMasterContext, FourCC, PackRecord, RecordHeader, Subrecord};
use fo3_script::ScriptVm;
use std::collections::HashMap;

fn sub(sig: &[u8; 4], data: Vec<u8>) -> Subrecord {
    Subrecord { type_id: FourCC(*sig), data }
}
fn pkdt(pack_type: u8, flags: u32) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&flags.to_le_bytes());
    v.push(pack_type);
    v.push(0);
    v.extend_from_slice(&0u16.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v
}
fn psdt(time: u8, duration: u32) -> Vec<u8> {
    let mut v = vec![255u8, 255, 0, time];
    v.extend_from_slice(&duration.to_le_bytes());
    v
}
fn pack(id: u32, edid: &str, subs: Vec<Subrecord>) -> PackRecord {
    let mut all = vec![sub(b"EDID", format!("{edid}\0").into_bytes())];
    all.extend(subs);
    PackRecord::parse(FormId(id), 0, &all).unwrap()
}
fn world(packs: Vec<PackRecord>, npc_id: u32, pack_ids: &[u32]) -> EsmMasterContext {
    let mut ctx = EsmMasterContext::new();
    for p in packs {
        ctx.pack_map.insert(p.form_id, p);
    }
    let header = RecordHeader {
        type_id: FourCC(*b"NPC_"),
        data_size: 0,
        flags: 0,
        form_id: FormId(npc_id),
        vc_info: 0,
        form_version: 0,
        vc_info2: 0,
    };
    let mut subs = vec![sub(b"EDID", b"TestNpc\0".to_vec())];
    for pid in pack_ids {
        subs.push(sub(b"PKID", pid.to_le_bytes().to_vec()));
    }
    let npc = fo3_esm::NpcRecord::from_record(&header, &subs).unwrap();
    ctx.npc_map.insert(FormId(npc_id), npc);
    ctx
}
fn run(
    ai: &mut AiManager,
    vm: &mut ScriptVm,
    ctx: &EsmMasterContext,
    hour: f32,
) -> Option<FormId> {
    vm.globals.insert("GameHour".to_string(), hour);
    let nav = fo3_navigation::NavGraph::default();
    ai.update(vm, ctx, &nav, &HashMap::new());
    ai.actors[&FormId(0x9000)].current_package
}

#[test]
fn package_idle_work_resolves_kf_and_tracks_applied() {
    // パッケージ Idle 適用の回帰テスト (NPC が T ポーズのままになる不具合)。
    // AiManager が選択したパッケージの IDLA→IDLE→MODL が KF パスへ解決され、
    // 適用済み記録の後は再収集されないことを検証する。
    let idle = fo3_esm::IdleRecord::parse(
        FormId(0x2001),
        0,
        &[
            sub(b"EDID", b"TestIdle\0".to_vec()),
            sub(b"MODL", b"Characters\\_Male\\IdleAnims\\TestIdle.kf\0".to_vec()),
        ],
    )
    .unwrap();
    let pack_with_idle = pack(0x1001, "IdleP", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"IDLF", vec![0]),
        sub(b"IDLC", vec![1]),
        sub(b"IDLT", 5.0f32.to_le_bytes().to_vec()),
        sub(b"IDLA", 0x2001u32.to_le_bytes().to_vec()),
    ]);
    let mut ctx = world(vec![pack_with_idle], 0x8000, &[0x1001]);
    ctx.idle_map.insert(FormId(0x2001), idle);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1001)));

    let work = crate::action::collect_package_idle_work(&ai, &ctx);
    assert_eq!(work.len(), 1);
    assert_eq!(work[0].0, FormId(0x9000));
    assert_eq!(work[0].1, Some(FormId(0x1001)));
    assert_eq!(
        work[0].2,
        vec!["meshes\\characters\\_male\\idleanims\\testidle.kf".to_string()]
    );

    ai.actors.get_mut(&FormId(0x9000)).unwrap().applied_idle_pack = Some(FormId(0x1001));
    assert!(crate::action::collect_package_idle_work(&ai, &ctx).is_empty());
}
