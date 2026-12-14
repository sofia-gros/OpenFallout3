
//! AiManager のパッケージ意味論テスト (Phase 8): スケジュールゲート、
//! Begin/End セクション発火、Must Complete の粘着性を合成データで検証する。
//! 実データ側の検証は diff-harness の pack-eval モードが担う。

use crate::ai::AiManager;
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
fn schr() -> Vec<u8> {
    let mut v = vec![0u8; 20];
    v[19] = 1;
    v
}
fn getstage_ge(quest: u32, stage: f32) -> Vec<u8> {
    // CTDA: operator 3 = >=, function 58 = GetStage, param1 = quest
    let mut v = vec![0u8; 28];
    v[0] = 3;
    v[4..8].copy_from_slice(&stage.to_le_bytes());
    v[8..10].copy_from_slice(&58u16.to_le_bytes());
    v[12..16].copy_from_slice(&quest.to_le_bytes());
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
fn schedule_gates_package_selection() {
    let sleep = pack(0x1001, "SleepP", vec![
        sub(b"PKDT", pkdt(6, 0)),
        sub(b"PSDT", psdt(22, 8)),
    ]);
    let day = pack(0x1002, "DayP", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
    ]);
    let ctx = world(vec![sleep, day], 0x8000, &[0x1001, 0x1002]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1002)));
    assert_eq!(run(&mut ai, &mut vm, &ctx, 23.0), Some(FormId(0x1001)));
    assert_eq!(run(&mut ai, &mut vm, &ctx, 5.0), Some(FormId(0x1001)));
    assert_eq!(run(&mut ai, &mut vm, &ctx, 12.0), Some(FormId(0x1002)));
}

#[test]
fn begin_and_end_sections_fire_on_switch() {
    let mut sleep_subs = vec![
        sub(b"PKDT", pkdt(6, 0)),
        sub(b"PSDT", psdt(22, 8)),
        sub(b"POBA", vec![]),
        sub(b"INAM", 0xAAAAu32.to_le_bytes().to_vec()),
        sub(b"SCHR", schr()),
        sub(b"POEA", vec![]),
        sub(b"INAM", 0xBBBBu32.to_le_bytes().to_vec()),
        sub(b"SCHR", schr()),
        sub(b"POCA", vec![]),
    ];
    let sleep = pack(0x1001, "SleepS", std::mem::take(&mut sleep_subs));
    let day = pack(0x1002, "DayS", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
    ]);
    let ctx = world(vec![sleep, day], 0x8000, &[0x1001, 0x1002]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    run(&mut ai, &mut vm, &ctx, 23.0);
    // Begin section fired: its idle marker is recorded
    assert_eq!(
        ai.actors[&FormId(0x9000)].current_idle_marker,
        Some(FormId(0xAAAA))
    );
    run(&mut ai, &mut vm, &ctx, 12.0);
    // End section of the old package fired on switch-away
    assert_eq!(
        ai.actors[&FormId(0x9000)].current_idle_marker,
        Some(FormId(0xBBBB))
    );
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

#[test]
fn must_complete_holds_until_own_window_closes() {
    let gated = pack(0x2001, "GatedB", vec![
        sub(b"PKDT", pkdt(5, 0)),
        sub(b"PSDT", psdt(255, 0)),
        sub(b"CTDA", getstage_ge(0x3000, 10.0)),
    ]);
    let sticky = pack(0x2002, "StickyA", vec![
        sub(b"PKDT", pkdt(5, fo3_esm::FLAG_MUST_COMPLETE)),
        sub(b"PSDT", psdt(8, 2)),
    ]);
    let ctx = world(vec![gated, sticky], 0x8000, &[0x2001, 0x2002]);
    let mut vm = ScriptVm::default();
    let mut ai = AiManager::new();
    ai.register_actor(FormId(0x9000), FormId(0x8000), &ctx);
    // 08:30, quest stage 0: B gated off -> A runs
    assert_eq!(run(&mut ai, &mut vm, &ctx, 8.5), Some(FormId(0x2002)));
    // Stage 10 at 09:00: B now qualifies and is first in list, but A is
    // Must Complete and its window is still open -> A stays
    vm.quest_stages.insert(FormId(0x3000), 10);
    assert_eq!(run(&mut ai, &mut vm, &ctx, 9.0), Some(FormId(0x2002)));
    // 11:00: A's window closed -> selection falls through to B
    assert_eq!(run(&mut ai, &mut vm, &ctx, 11.0), Some(FormId(0x2001)));
}

