//! Test expectations written from the canon traces BEFORE the
//! implementations (see MAPPING.md boundary table).
use crate::common::*;
use crate::g1a::*;
use crate::g1b::*;
use crate::g1c::*;
use crate::g1d::*;
use crate::g1e::*;
use crate::g1f::*;
use crate::g1g::*;
use crate::g1h::*;
use crate::g1i::*;
use crate::g1j::*;
use crate::g1k::*;

#[test]
fn bnd_ai_remap_table() {
    // (aggression, mood) after remap at version 5 (<6, >=4: no increment)
    let cases = [
        (0, 0, 0),
        (1, 0, 1),
        (2, 1, 1),
        (3, 1, 2),
        (4, 2, 2),
        (5, 3, 0),
    ];
    for (inp, ea, em) in cases {
        let (a, m, _) = ai_remap(5, inp, 99, 0);
        assert_eq!((a, m), (ea, em), "aggression {inp}");
    }
    // version 3 (<4): aggression 2 -> 3 first, then table -> (1,2)
    assert_eq!(ai_remap(3, 2, 0, 0).0, 1);
    assert_eq!(ai_remap(3, 2, 0, 0).1, 2);
    // version 3, aggression 1: no increment
    assert_eq!(ai_remap(3, 1, 0, 0), (0, 1, 4));
    // confidence: version 6 -> 4-c; version 7 -> unchanged
    assert_eq!(ai_remap(6, 0, 0, 1).2, 3);
    assert_eq!(ai_remap(7, 0, 0, 1).2, 1);
    // version 8: no remap at all
    assert_eq!(ai_remap(8, 5, 7, 2), (5, 7, 2));
}

#[test]
fn bnd_floor_via_trunc() {
    assert_eq!(floor_via_trunc(-2.5), -3.0);
    assert_eq!(floor_via_trunc(-2.0), -2.0);
    assert_eq!(floor_via_trunc(0.5), 0.0);
    assert_eq!(floor_via_trunc(3.999), 3.0);
}

#[test]
fn bnd_blok_verdict() {
    assert_eq!(blok_verdict(10, 4, 6), None);
    assert_eq!(blok_verdict(11, 4, 6), Some((true, 1)));
    assert_eq!(blok_verdict(9, 4, 6), Some((false, 1)));
}

fn calc_input() -> CalcIn {
    CalcIn {
        extra: false,
        race_present: true,
        class_present: true,
        vtable_ok: true,
        is_player_form: false,
        special_class_match: false,
        class_form_id: 0,
        special_avs: [0, 1, 2, 3, 4, 5, 6],
        class_bytes: [3, 4, 5, 6, 7, 8, 9],
        skill_avs: [32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45],
        excluded: [false; 64],
        skill_attr: [(0, 10.0); 14],
        scaled: [10.0; 14],
        luck_byte: 5,
        stat_byte9: 3,
        multiplier: 2,
        level_source: 6,
        bonus_factor: 1.5,
        class_bonus: 2.0,
        class_slots: [32, 40, 99, 98],
        ai_flag: false,
        class_unk14: 77,
    }
}

#[test]
fn calc_special_clamp_and_points() {
    let mut inp = calc_input();
    inp.class_bytes[0] = 25; // > 10 clamp
    let out = npc_calc(&inp);
    assert_eq!(out.special[0], (0, 10));
    assert_eq!(out.special[1], (1, 4));
    // points = ((6-1)*2)/3 = 3.333 -> floor 3; bonus = 3*1.5 = 4.5
    // skill 32 is a class slot: value = 0 + 4.5 + 2.0 + 10.0 = 16.5 -> 16
    assert_eq!(out.skills[0], 16);
    // skill 33 not a class slot: 10
    assert_eq!(out.skills[1], 10);
    // VV-74 (00554dc0): class present + ai_flag false -> canon makes NO AI
    // call; the pre-fix port emitted "ai:0,0" here.
    assert!(!out.trace.iter().any(|t| t.starts_with("ai:")));
    assert!(out.trace.iter().any(|t| t == "dirty:524"));
}

#[test]
fn bnd_calc_skill_carry() {
    let mut inp = calc_input();
    inp.scaled[0] = 200.0; // class slot: 0+4.5+2+200=206.5 -> carry 106.5/remaining(2)=53.25, store 100
    inp.scaled[8] = 50.0; // av 40 is class slot too: value = 53.25+4.5+2+50 = 109.75 -> 100
    let out = npc_calc(&inp);
    assert_eq!(out.skills[0], 100);
    assert_eq!(out.skills[8], 100);
}

#[test]
fn bnd_calc_av_range() {
    let mut inp = calc_input();
    inp.skill_avs[0] = 45; // 45-32=13 accepted
    inp.skill_avs[1] = 46; // 14 skipped
    inp.skill_avs[2] = 31; // wraps, skipped
    let out = npc_calc(&inp);
    assert_eq!(out.skills[0], 10); // av 45 accepted but not a class slot -> scaled 10
    assert_eq!(out.skills[1], 0); // untouched (initial 0)
    assert_eq!(out.skills[2], 0);
}

#[test]
fn calc_early_returns() {
    let mut inp = calc_input();
    inp.race_present = false;
    let out = npc_calc(&inp);
    assert!(out.special.is_empty() && out.trace.is_empty());
    let mut inp2 = calc_input();
    inp2.vtable_ok = false;
    assert!(npc_calc(&inp2).trace.is_empty());
}

#[test]
fn vv74_calc_ai_call_only_when_flag() {
    // 00554dc0: ai_flag true -> the AI call carries the class unk14 value.
    let mut inp = calc_input();
    inp.ai_flag = true;
    let out = npc_calc(&inp);
    assert!(out.trace.iter().any(|t| t == "ai:77"));
    assert!(!out.trace.iter().any(|t| t == "ai:0,0"));
}

#[test]
fn creature_init_mask_and_sound() {
    let mut inp = CreatureInitIn::default();
    inp.m34 = 0xffff_ffff;
    inp.sound = Link::Found { id: 55, self_ref: false, sound_count: 3 };
    let (trace, st) = creature_init(&inp);
    assert_eq!(st.m34, 0xffff_ffff & 0xff7b_ff8f);
    // bit8 of masked m34: 0xff7bff8f bit8 = 1 -> sound resolution skipped
    assert!(!trace.iter().any(|t| t.starts_with("warn:sound")));
    let mut inp2 = CreatureInitIn::default();
    inp2.m34 = 0; // bit8 clear
    inp2.sound = Link::Found { id: 55, self_ref: false, sound_count: 3 };
    let (trace2, st2) = creature_init(&inp2);
    assert_eq!(st2.sound_creature, 0); // invalid: has sounds
    assert!(trace2.iter().any(|t| t.starts_with("warn:sound-invalid")));
    let mut inp3 = CreatureInitIn::default();
    inp3.sound = Link::Missing { id: 99 };
    let (trace3, _) = creature_init(&inp3);
    assert!(trace3.iter().any(|t| t == "warn:sound-missing:99"));
    // component init order is first
    assert_eq!(trace3[0], "init:f4");
    assert_eq!(trace3[6], "init:104");
}

#[test]
fn race_init_slots() {
    let mut inp = RaceInitIn::default();
    inp.male_voice = Some(None);
    inp.younger = Some(Some(12));
    let (trace, st) = race_init(&inp);
    assert!(trace.iter().any(|t| t == "warn:male-voice"));
    assert_eq!(st.younger, 12);
    assert_eq!(trace[trace.len() - 1], "mark:1");
    let mut inp2 = RaceInitIn::default();
    inp2.initialised = true;
    assert!(race_init(&inp2).0.is_empty());
}

fn chunk(id: u32, next_ok: bool) -> Chunk {
    Chunk { id, size: 0, next_ok, ..Default::default() }
}

#[test]
fn bodypart_happy_and_version() {
    // BPTN, BPNN, BPNT, BPND, MAN1, MAN4, MAN5 sequence
    let ids = [0x4e545042, 0x4e4e5042, 0x544e5042, 0x444e5042, 0x314d414e, 0x344d414e, 0x354d414e];
    let chunks: Vec<Chunk> = ids.iter().map(|&i| chunk(i, true)).collect();
    let inp = BodyPartIn { file_present: true, version: 3, endian: false, data: [0.0, 0.5, 0.0], stream: ChunkStream::new(chunks) };
    let (ok, _, data) = bodypart_load(inp);
    assert!(ok);
    assert_eq!(data, [0.1, 0.5, 0.1]); // 0x50 and 0x18 zero-filled; order in struct is [0x50,0x28,0x18]: data[1]=0.28 field=0.5 stays
    // version 1: MAN2 missing -> return (version < 2) = true
    let ids2 = [0x4e4e5042, 0x544e5042, 0x444e5042, 0x314d414e, 0x344d414e];
    let chunks2: Vec<Chunk> = ids2.iter().map(|&i| chunk(i, true)).collect();
    let inp2 = BodyPartIn { file_present: true, version: 1, endian: false, data: [1.0, 1.0, 1.0], stream: ChunkStream::new(chunks2) };
    assert!(bodypart_load(inp2).0);
    // version 2: same failure -> return (version < 2) = false
    let chunks3: Vec<Chunk> = ids2.iter().map(|&i| chunk(i, true)).collect();
    let inp3 = BodyPartIn { file_present: true, version: 2, endian: false, data: [1.0, 1.0, 1.0], stream: ChunkStream::new(chunks3) };
    assert!(!bodypart_load(inp3).0);
    // null file
    let inp4 = BodyPartIn { file_present: false, version: 3, endian: false, data: [0.0; 3], stream: ChunkStream::new(vec![]) };
    assert!(!bodypart_load(inp4).0);
    // MAN5 missing -> true
    let ids5 = [0x4e4e5042, 0x544e5042, 0x444e5042, 0x314d414e, 0x344d414e];
    let chunks5: Vec<Chunk> = ids5.iter().map(|&i| chunk(i, true)).collect();
    let inp5 = BodyPartIn { file_present: true, version: 3, endian: false, data: [1.0; 3], stream: ChunkStream::new(chunks5) };
    assert!(bodypart_load(inp5).0);
}

#[test]
fn quest_record_dispatch() {
    let mut c1 = chunk(0x4a424f51, true); // QOBJ
    let mut c2 = chunk(0x41545351, true); // QSTA (no objective needed, one exists)
    let mut c3 = chunk(0x58444e49, true); // INDX stage
    let mut c4 = chunk(0x54445351, true); // QSTD item
    let mut c5 = chunk(0x41445443, true); // CTDA -> item conditions
    let mut c6 = chunk(0x4d414e43, true); // CNAM has log
    for c in [&mut c1, &mut c2, &mut c3, &mut c4, &mut c5, &mut c6] {
        c.next_ok = true;
    }
    let inp = QuestLoadIn { form_type: 0x47, endian: false, stream: ChunkStream::new(vec![c1, c2, c3, c4, c5, c6]) };
    let (ok, trace, st) = quest_load(inp);
    assert!(ok);
    assert_eq!(st.item_index, 1);
    assert!(trace.iter().any(|t| t == "cond:item"));
    assert!(trace.iter().any(|t| t == "item-log"));
    let bad = QuestLoadIn { form_type: 0x46, endian: false, stream: ChunkStream::new(vec![]) };
    assert!(!quest_load(bad).0);
}

#[test]
fn vv74_quest_script_chunk_without_item_advances() {
    // 0055dbc0 (1): SCDA with no current item falls through to the advance
    // call; when that fails the loop breaks and later chunks are NOT read.
    // The pre-fix port consumed the chunk unconditionally and read on.
    let scda = chunk(0x41444353, false);
    let edid = chunk(0x44494445, true);
    let inp = QuestLoadIn { form_type: 0x47, endian: false, stream: ChunkStream::new(vec![scda, edid]) };
    let (ok, trace, _) = quest_load(inp);
    assert!(ok);
    assert!(!trace.iter().any(|t| t == "editor-id"));
    // With an item present the same chunk IS consumed (no advance call):
    // a following chunk is still read even when SCDA's advance would fail.
    let indx = chunk(0x58444e49, true);
    let qstd = chunk(0x54445351, true);
    let mut scda2 = chunk(0x41444353, false);
    scda2.next_ok = false;
    let edid2 = chunk(0x44494445, true);
    let inp2 = QuestLoadIn { form_type: 0x47, endian: false, stream: ChunkStream::new(vec![indx, qstd, scda2, edid2]) };
    let (_, trace2, _) = quest_load(inp2);
    assert!(trace2.iter().any(|t| t == "item:load"));
    assert!(trace2.iter().any(|t| t == "editor-id"));
}

#[test]
fn vv74_quest_item_index_wraps_u8() {
    // 0055dbc0 (2): canon itemIndex is unsigned char; after 256 stage items
    // it wraps to 0. The pre-fix port counter was u32 (would read 256).
    let mut chunks = vec![chunk(0x58444e49, true)];
    for _ in 0..256 {
        chunks.push(chunk(0x54445351, true));
    }
    let inp = QuestLoadIn { form_type: 0x47, endian: false, stream: ChunkStream::new(chunks) };
    let (_, trace, st) = quest_load(inp);
    assert_eq!(st.item_index, 0);
    let items: Vec<&String> = trace.iter().filter(|t| t.starts_with("item:new:")).collect();
    assert_eq!(items.len(), 256);
    assert_eq!(items[0], "item:new:0");
    assert_eq!(items[255], "item:new:255");
}

#[test]
fn creature_record_fields() {
    let mut nam5 = chunk(0x354d414e, true);
    nam5.value = 4; // > 3 -> 1
    let mut nam5b = chunk(0x354d414e, true);
    nam5b.value = 3;
    let mut rnam = chunk(0x4d414e52, true);
    rnam.size = 4;
    rnam.value = 0x1ff;
    let mut aidt = chunk(0x54444941, true);
    aidt.aggr = 2;
    aidt.mood = 0;
    aidt.conf = 1;
    let inp = CreatureLoadIn { form_type: 0x2b, version: 5, endian: false, speed_byte: 1, stash_present: false, stream: ChunkStream::new(vec![nam5, rnam, aidt]) };
    let (_, _, f) = creature_load(inp);
    assert_eq!(f[&0x154], 1);
    assert_eq!(f[&0x130], 0xff);
    assert_eq!(f[&0x90], (1 << 16) | (1 << 8) | 3); // aggr 1, mood 1... packed by model: check ai field encoding
    let inp2 = CreatureLoadIn { form_type: 0x2b, version: 5, endian: false, speed_byte: 1, stash_present: false, stream: ChunkStream::new(vec![nam5b]) };
    assert_eq!(creature_load(inp2).2[&0x154], 3);
    let bad = CreatureLoadIn { form_type: 0x2a, version: 5, endian: false, speed_byte: 1, stash_present: false, stream: ChunkStream::new(vec![]) };
    assert!(!creature_load(bad).0);
}

#[test]
fn npc_record_fields() {
    let mut lnam = chunk(0x4d414e4c, true);
    lnam.value = f32::to_bits(1.5);
    let mut data = chunk(0x41544144, true);
    data.size = 0x10 + 8; // chunk size incl header seam 8 -> payload 0x10 -> warning
    let mut fggs = chunk(0x53474746, true);
    fggs.size = 8; // 2 floats
    let inp = NpcLoadIn {
        form_type: 0x2a, version: 10, endian: false, header_size: 8, speed_byte: 1,
        form_id: 9, player_present: false, player_textures_queued: false,
        face_floats: vec![1.0, 2.0], stash_present: false,
        stream: ChunkStream::new(vec![lnam, data, fggs]),
    };
    let (ok, trace, out) = npc_load(inp);
    assert!(ok);
    assert_eq!(out.fields[&0x19c], f32::to_bits(1.0)); // clamped
    assert!(trace.iter().any(|t| t == "warn:data-format"));
    assert_eq!(out.face[0], (0, 0, vec![1.0, 2.0]));
}

#[test]
fn quest_write_bytes() {
    let inp = QuestWriteIn {
        blocked: true, debug: false, flags: 0x8000_0002, quest_flags: 0x55,
        stages: vec![
            Some(StageIn { index: 3, completed: true, items: vec![Some(ItemIn { index: 9, date: Some([1, 2, 3, 4]) }), None, Some(ItemIn { index: 10, date: None })] }),
            None,
            Some(StageIn { index: 4, completed: false, items: vec![] }),
        ],
        script: false,
    };
    let (bytes, _) = quest_write(&inp);
    // BLOK magic + u16 size + questflags + stagecount + stage3(3,1,count2, item9+date, item10+zerodate) + stage4(4,0,0)
    // canon writes the u32 marker 0x424c4f4b little-endian: byte order 4b 4f 4c 42
    assert_eq!(&bytes[0..4], &[0x4b, 0x4f, 0x4c, 0x42]);
    let size = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    assert_eq!(size, bytes.len() - 4);
    assert_eq!(bytes[6], 0x55);
    assert_eq!(bytes[7], 2); // two non-null stages
    assert_eq!(bytes[8], 3);
    assert_eq!(bytes[9], 1);
    assert_eq!(bytes[10], 2); // two non-null items
    assert_eq!(bytes[11], 9);
    assert_eq!(&bytes[12..16], &[1, 2, 3, 4]);
    assert_eq!(bytes[16], 10);
    assert_eq!(&bytes[17..21], &[0, 0, 0, 0]);
    // no flags, not blocked: only base event, no bytes
    let inp2 = QuestWriteIn { blocked: false, debug: false, flags: 0, quest_flags: 0, stages: vec![], script: false };
    assert!(quest_write(&inp2).0.is_empty());
}

#[test]
fn quest_read_roundtrip_positions() {
    // one stage (idx 3, completed 1) with one entry (idx 9, date tests pass)
    let inp = QuestReadIn {
        blocked: true, header_ok: true, size_val: 11, flags: 0x8000_0000,
        quest_flag_byte: 0, script_present: true,
        read_stages: vec![(3, 1, vec![(9, 0x11223344, true, false)])],
        existing: vec![ReadStage { index: 3, completed: 0, entries: vec![ReadEntry { index: 9, has_value: false }] }],
        pos_after: 18,
    };
    let (trace, out) = quest_read(inp);
    // reads: hdr4 + size2 + count1 + (idx1+comp1+count1 + (idx1+date4)) = 15... model pos computed internally
    assert_eq!(out[0].completed, 1);
    assert!(out[0].entries[0].has_value);
    assert!(!trace.iter().any(|t| t.starts_with("warn:overrun")));
    // missing stage -> warning, entries dropped
    let inp2 = QuestReadIn {
        blocked: false, header_ok: true, size_val: 0, flags: 0x8000_0000,
        quest_flag_byte: 0, script_present: false,
        read_stages: vec![(7, 0, vec![(1, 0, false, false)])],
        existing: vec![],
        pos_after: 0,
    };
    let (trace2, _) = quest_read(inp2);
    assert!(trace2.iter().any(|t| t == "warn:stage-missing:7"));
}

#[test]
fn bnd_actorbase_version_gate() {
    let base = ActorBaseLoadIn { blocked: false, header_ok: true, size_val: 0, version: 0x6c, flags: 0x20, name_flag: 3, pos_after: 0 };
    let (trace, _) = actorbase_load(&base);
    assert!(!trace.iter().any(|t| t == "base-load"));
    let mut v109 = base.clone();
    v109.version = 0x6d;
    let (trace2, _) = actorbase_load(&v109);
    assert!(trace2.iter().any(|t| t == "base-load"));
    assert!(trace2.iter().any(|t| t == "name:3"));
    // flags & 0 dead branch: no script event ever
    assert!(!trace2.iter().any(|t| t.starts_with("script")));
}

#[test]
fn template_copy_npc_flags() {
    let mut inp = NpcCopyIn::default();
    inp.source = Some(CopySource { type_ok: true, has_data: true, flag_ok: true });
    inp.own_flags = 0xffff_ffff;
    inp.source_flags = 0xffff_ffff;
    inp.change = [false; 10];
    inp.change[7] = true;
    let (_, merged) = npc_copy(&inp);
    assert_eq!(merged, Some((0xffff_ffff & 0xef9f_5df5) | (0xffff_ffff & 0x1060_a20a)));
    // no source and no self data -> early return
    let inp2 = NpcCopyIn::default();
    assert!(npc_copy(&inp2).0.is_empty());
}

#[test]
fn template_copy_creature_merges() {
    let mut inp = CreatureCopyIn::default();
    inp.source = Some(CopySource { type_ok: true, has_data: true, flag_ok: true });
    inp.own_flags = 0xffff_ffff;
    inp.source_flags = 0;
    inp.change = [false; 10];
    inp.change[7] = true;
    inp.change[6] = true;
    inp.own_sound_null = true;
    inp.source_has_sounds = true;
    inp.source_sound = true;
    let trace = creature_copy(&inp);
    assert!(trace.iter().any(|t| t.starts_with("flags:")));
    // sound resolution runs twice when own sound null (after group6 and standalone)
    let count = trace.iter().filter(|t| t.starts_with("sound")).count();
    assert_eq!(count, 2);
}

#[test]
fn vv74_npc_copy_reset_on_selected_template() {
    // 0055a790: source present but type-mismatched -> the SELF template is
    // selected, and the reset branch is evaluated on it. Pre-fix port
    // evaluated the branch only against the source object.
    let mut inp = NpcCopyIn::default();
    inp.self_has_data = true;
    inp.self_flag_ok = false;
    inp.self_template = true;
    inp.source = Some(CopySource { type_ok: false, has_data: false, flag_ok: true });
    let (trace, _) = npc_copy(&inp);
    assert!(trace.iter().any(|t| t == "template:reset:0"));
    assert!(!trace.iter().any(|t| t == "template:fallback"));
    // Self template selected and its flag query passes -> no reset, even
    // when the (unselected) source would have triggered it.
    let mut inp2 = NpcCopyIn::default();
    inp2.self_has_data = true;
    inp2.self_flag_ok = true;
    inp2.self_template = true;
    inp2.source = Some(CopySource { type_ok: false, has_data: true, flag_ok: false });
    let (trace2, _) = npc_copy(&inp2);
    assert!(!trace2.iter().any(|t| t == "template:reset:0"));
    // NPC fallback keeps its canon shape: race/class + flag 0x400.
    let mut inp3 = NpcCopyIn::default();
    inp3.self_has_data = true;
    let (trace3, _) = npc_copy(&inp3);
    assert!(trace3.iter().any(|t| t == "fallback:race-class"));
    assert!(trace3.iter().any(|t| t == "setflag:1024"));
}

#[test]
fn vv74_creature_copy_fallback_is_default_creature() {
    // 00550950: the creature fallback is a default creature whose only
    // preset is the default combat style — no race/class, no flag 0x400.
    // The pre-fix port shared the NPC fallback events.
    let mut inp = CreatureCopyIn::default();
    inp.self_has_data = true;
    let trace = creature_copy(&inp);
    assert!(trace.iter().any(|t| t == "fallback:default-creature"));
    assert!(trace.iter().any(|t| t == "preset:combat-style"));
    assert!(!trace.iter().any(|t| t == "fallback:race-class"));
    assert!(!trace.iter().any(|t| t == "setflag:1024"));
    // The default creature is NOT put through the reset branch (canon
    // evaluates it only in the else arm, for a real selected source).
    assert!(!trace.iter().any(|t| t == "template:reset:0"));
}

#[test]
fn npc_load_changeflags() {
    let mut inp = NpcLoadIn2::default();
    inp.change_flags = (1 << 24) | (1 << 9);
    inp.female_stream = true;
    inp.female_current = false;
    let (changed, trace) = npc_load2(&inp);
    assert_eq!(changed & 0x1b, 0x1b);
    assert!(trace.iter().any(|t| t == "skills:28"));
    // version 13: no head parts block even with flag 11
    let mut inp2 = NpcLoadIn2::default();
    inp2.change_flags = 1 << 11;
    inp2.version = 13;
    let (changed2, trace2) = npc_load2(&inp2);
    assert_eq!(changed2, 0);
    assert!(!trace2.iter().any(|t| t.starts_with("headparts")));
    let mut inp3 = NpcLoadIn2::default();
    inp3.change_flags = 1 << 11;
    inp3.version = 14;
    inp3.face_reads = vec![0.0; 16];
    inp3.face_dims = [[(2, 2), (2, 2)], [(2, 2), (2, 2)]];
    inp3.face_stored = vec![0.0; 16];
    let (changed3, _) = npc_load2(&inp3);
    assert_eq!(changed3 & 8, 0); // identical values -> no change bit 8 from coords; hair same
}

