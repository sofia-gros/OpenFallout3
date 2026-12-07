//! VV-80 discriminating tests for the six INV-13 completions.
//! Each test names the pre-fix shape it would fail against.
use crate::common::*;
use crate::g1c::*;
use crate::g1d::*;
use crate::g1h::*;
use crate::g1j::*;
use crate::g1k::*;

fn chunk(id: u32, next_ok: bool) -> Chunk {
    Chunk { id, size: 0, next_ok, ..Default::default() }
}

fn has(t: &Trace, s: &str) -> bool {
    t.iter().any(|x| x == s)
}

fn pos(t: &Trace, s: &str) -> usize {
    t.iter().position(|x| x == s).unwrap_or(usize::MAX)
}

// ---------- 0054ecd0 (g1c) ----------

#[test]
fn vv80_creature_cnto_coed_are_sequential_chunks() {
    // Pre-fix: the handler peeked at the NEXT chunk and consumed it, so
    // the chunk after a container chunk was skipped and the extra could
    // pair with the wrong chunk.
    let mut cnto = chunk(0x4f544e43, true);
    cnto.value = 0x1122_3344;
    cnto.value2 = 0x5566_7788;
    let edid = chunk(0x44494445, true);
    let mut coed = chunk(0x44454f43, true);
    coed.value = 7;
    coed.value2 = 8;
    coed.value3 = 1.5f32.to_bits();
    let inp = CreatureLoadIn {
        form_type: 0x2b, version: 10, endian: false, speed_byte: 1, stash_present: false,
        stream: ChunkStream::new(vec![cnto, edid, coed]),
    };
    let (ok, trace, _) = creature_load(inp);
    assert!(ok);
    // Entry node: node+0 = second word, node+4 = first word, node+8 = 0.
    assert!(has(&trace, "container:entry:node0=1432778632:node4=287454020:node8=0"));
    // The chunk between them is processed normally (not consumed).
    assert!(has(&trace, "editor-id"));
    assert!(has(&trace, "container:extra:init=0,0,1:store=7:8:1.5"));
    assert!(has(&trace, "stash:out:0"));
}

#[test]
fn vv80_creature_coed_without_stash_reads_nothing() {
    let mut coed = chunk(0x44454f43, true);
    coed.value = 1;
    coed.value2 = 2;
    coed.value3 = 3;
    let inp = CreatureLoadIn {
        form_type: 0x2b, version: 10, endian: false, speed_byte: 1, stash_present: false,
        stream: ChunkStream::new(vec![coed]),
    };
    let (_, trace, _) = creature_load(inp);
    assert!(!trace.iter().any(|x| x.starts_with("container:extra")));
    // A stash carried in from a previous record DOES pair with it.
    let mut coed2 = chunk(0x44454f43, true);
    coed2.value = 1;
    coed2.value2 = 2;
    coed2.value3 = 0x0000_c03f; // swaps to the bits of 1.5f
    let inp2 = CreatureLoadIn {
        form_type: 0x2b, version: 10, endian: true, speed_byte: 1, stash_present: true,
        stream: ChunkStream::new(vec![coed2]),
    };
    let (_, trace2, _) = creature_load(inp2);
    // Endian: all three words swapped (1 -> 0x01000000 etc.).
    assert!(has(&trace2, "container:extra:init=0,0,1:store=16777216:33554432:1.5"));
    assert!(has(&trace2, "stash:out:0"));
}

#[test]
fn vv80_creature_snam_swaps_first_word_only() {
    // Pre-fix g1c swapped both words; the swap helper touches only +0.
    let mut snam = chunk(0x4d414e53, true);
    snam.value = 0x1122_3344;
    snam.value2 = 0x5566_7788;
    let inp = CreatureLoadIn {
        form_type: 0x2b, version: 10, endian: true, speed_byte: 1, stash_present: false,
        stream: ChunkStream::new(vec![snam]),
    };
    let (_, trace, _) = creature_load(inp);
    assert!(has(&trace, &format!("bounds:{}:{}", 0x4433_2211u32, 0x5566_7788u32)));
}

// ---------- 0055bc40 (g1d) ----------

fn npc_in(stream: ChunkStream, endian: bool, stash: bool) -> NpcLoadIn {
    NpcLoadIn {
        form_type: 0x2a, version: 10, endian, header_size: 8, speed_byte: 1,
        form_id: 9, player_present: false, player_textures_queued: false,
        face_floats: vec![], stash_present: stash, stream,
    }
}

#[test]
fn vv80_npc_snam_swaps_first_word_only() {
    // Pre-fix g1d emitted the pair with no swap at all.
    let mut snam = chunk(0x4d414e53, true);
    snam.value = 0x1122_3344;
    snam.value2 = 0x5566_7788;
    let (_, trace, _) = npc_load(npc_in(ChunkStream::new(vec![snam]), true, false));
    assert!(has(&trace, &format!("bounds:{}:{}", 0x4433_2211u32, 0x5566_7788u32)));
}

#[test]
fn vv80_npc_cnto_coed_sequential_and_own_stash() {
    let mut cnto = chunk(0x4f544e43, true);
    cnto.value = 10;
    cnto.value2 = 20;
    let edid = chunk(0x44494445, true);
    let mut coed = chunk(0x44454f43, true);
    coed.value = 1;
    coed.value2 = 2;
    coed.value3 = 0;
    let (_, trace, _) = npc_load(npc_in(ChunkStream::new(vec![cnto, edid, coed]), false, false));
    assert!(has(&trace, "container:entry:node0=20:node4=10:node8=0"));
    assert!(has(&trace, "editor-id"));
    assert!(has(&trace, "container:extra:init=0,0,1:store=1:2:0"));
    assert!(has(&trace, "stash:out:0"));
}

// ---------- 00558640 (g1h) ----------

fn head_base() -> HeadAttachIn {
    let mut inp = HeadAttachIn::default();
    inp.gate = true;
    inp.input_present = true;
    inp.global_present = true;
    inp.source_root = true;
    inp.skeleton = true;
    inp
}

fn geo_child() -> ChildIn {
    ChildIn { present: true, is_geometry: true, skin_clone_ok: true, ..Default::default() }
}

#[test]
fn vv80_head_first_model_decision_uses_second_refcount() {
    // Pre-fix: model A's own refcount decided. A=5 (would clone), B=1
    // -> canon uses A as-is, with no skin rebind.
    let mut inp = head_base();
    inp.model_a = Some(ModelIn { refcount: 5, children: vec![geo_child()] });
    inp.model_b = Some(ModelIn { refcount: 1, children: vec![] });
    let (trace, _) = head_attach(&inp);
    assert!(has(&trace, "use:first"));
    assert!(!trace.iter().any(|x| x.starts_with("skin:rebind:first")));
    // A=1 (would use), B=2 -> canon clones A and rebinds.
    let mut inp2 = head_base();
    inp2.model_a = Some(ModelIn { refcount: 1, children: vec![geo_child()] });
    inp2.model_b = Some(ModelIn { refcount: 2, children: vec![] });
    let (trace2, _) = head_attach(&inp2);
    assert!(has(&trace2, "clone:first"));
    assert!(has(&trace2, "skin:rebind:first:0"));
}

#[test]
fn vv80_head_second_loop_skin_rebind_and_bone_block() {
    // Pre-fix: the second loop had no skin rebind at all, its bone gate
    // was a single flag, and partition was tied to bone success with no
    // error output.
    let mut child = geo_child();
    child.has_bone_data = true;
    child.bone_gate_word = true;
    child.bone_target_ok = true;
    child.target_geometry_ok = true;
    child.target_skin_data_ok = true;
    child.bone_count = 3;
    child.bone_values = vec![100, 200, 300];
    child.partition_clone_ok = true;
    let mut inp = head_base();
    inp.model_b = Some(ModelIn { refcount: 2, children: vec![child] });
    let (trace, _) = head_attach(&inp);
    assert!(has(&trace, "skin:clone:second:0:first-holder"));
    assert!(has(&trace, "skin:rebind:second:0"));
    // Bones come from the target, set in ascending order.
    assert!(has(&trace, "bones:set:0:100"));
    assert!(has(&trace, "bones:set:1:200"));
    assert!(has(&trace, "bones:set:2:300"));
    assert!(has(&trace, "skin:partition:0"));
    // Second gate word clear: no bone block, no partition.
    let mut child2 = geo_child();
    child2.has_bone_data = true;
    child2.bone_gate_word = false;
    let mut inp2 = head_base();
    inp2.model_b = Some(ModelIn { refcount: 2, children: vec![child2] });
    let (trace2, _) = head_attach(&inp2);
    assert!(!trace2.iter().any(|x| x.starts_with("bones:")));
    assert!(!trace2.iter().any(|x| x.starts_with("skin:partition")));
    // Target failure: error first, partition still runs.
    let mut child3 = geo_child();
    child3.has_bone_data = true;
    child3.bone_gate_word = true;
    child3.bone_target_ok = false;
    child3.partition_clone_ok = true;
    let mut inp3 = head_base();
    inp3.model_b = Some(ModelIn { refcount: 2, children: vec![child3] });
    let (trace3, _) = head_attach(&inp3);
    assert!(has(&trace3, "warn:bone-skinning"));
    assert!(pos(&trace3, "warn:bone-skinning") < pos(&trace3, "skin:partition:0"));
}

#[test]
fn vv80_head_generate_stores_race_and_caches_roots() {
    let mut inp = head_base();
    inp.race_present = true;
    inp.gen_first = true;
    inp.gen_second = true;
    let (trace, _) = head_attach(&inp);
    assert!(has(&trace, "generate:models"));
    assert!(has(&trace, "generate:race-partition"));
    assert!(has(&trace, "generate:cache"));
    assert!(has(&trace, "attach:first"));
    assert!(has(&trace, "attach:second"));
}

#[test]
fn vv85_head_generate_requires_race_present() {
    // Pre-fix: with both models absent, generation ran unconditionally.
    // Canon: no race pointer -> no generation, no roots, warn only,
    // skeleton update still runs.
    let inp = head_base();
    let (trace, attached) = head_attach(&inp);
    assert!(!trace.iter().any(|x| x.starts_with("generate:")));
    assert!(has(&trace, "warn:no-roots"));
    assert!(!trace.iter().any(|x| x.starts_with("attach:")));
    assert!(!has(&trace, "controller:play"));
    assert!(has(&trace, "update:skeleton"));
    assert!(!attached);
}

#[test]
fn vv85_head_generated_roots_are_independent() {
    // Pre-fix: generation fixed both roots present. Canon: each
    // generated root may independently be null.
    let mut inp = head_base();
    inp.race_present = true;
    inp.gen_first = true;
    inp.gen_second = false;
    let (trace, attached) = head_attach(&inp);
    assert!(has(&trace, "generate:models"));
    assert!(has(&trace, "attach:first"));
    assert!(!trace.iter().any(|x| x.starts_with("attach:second")));
    assert!(!has(&trace, "warn:no-roots"));
    assert!(attached);
    // Both generated roots null: generation events fire, then the
    // no-roots warning, and nothing attaches.
    let mut inp2 = head_base();
    inp2.race_present = true;
    inp2.gen_first = false;
    inp2.gen_second = false;
    let (trace2, attached2) = head_attach(&inp2);
    assert!(has(&trace2, "generate:models"));
    assert!(has(&trace2, "warn:no-roots"));
    assert!(!trace2.iter().any(|x| x.starts_with("attach:")));
    assert!(!attached2);
}

#[test]
fn vv85_creature_essential_second_disjunct_needs_player_gate() {
    // Pre-fix: the second disjunct was !teammate alone. Canon: it also
    // needs the player's flag gate (0x400 set, 0x800 clear).
    // Discriminating domain: essential, not in combat, activator is the
    // player, not knocked, not teammate, fun3 clear, gate flag clear ->
    // the essential branch must NOT fire and no essential event appears.
    let mut inp = ActIn::default();
    inp.target_cast = true;
    inp.activator_cast = true;
    inp.process = true;
    inp.essential = true;
    inp.activator_is_player = true;
    inp.teammate = false;
    inp.knocked_flag = false;
    inp.player_c200 = false;
    inp.fun3 = false;
    let (_, trace) = activate_creature(&inp);
    assert!(!has(&trace, "menu:1:target:2"));
    assert!(!has(&trace, "msg:pickpocket"));
    assert!(trace.is_empty());
    // Same domain with the gate flag set: the essential branch fires.
    let mut inp2 = inp.clone();
    inp2.player_c200 = true;
    let (ok2, trace2) = activate_creature(&inp2);
    assert!(ok2);
    assert!(has(&trace2, "menu:1:target:2"));
}

// ---------- 0054c5c0 (g1j) ----------

fn anim_in(keys: Vec<KeyIn>) -> AnimGroupIn {
    let mut inp = AnimGroupIn::default();
    inp.root_name = "Root".into();
    inp.sequence_name = "Idle".into();
    inp.cycle_type = 0;
    inp.keys = keys;
    inp
}

fn key(text: &str, time: f32) -> KeyIn {
    KeyIn { text: Some(text.into()), time }
}

#[test]
fn vv80_animgroup_morph_prefix_is_m_colon() {
    // Pre-fix: the morph prefix was an unidentified seam and morph lines
    // fell into the generic line record.
    let inp = anim_in(vec![key("Start", 0.0), key("m:x", 0.5)]);
    let (trace, _) = animgroup(&inp);
    assert!(has(&trace, "group:create:0:maketype:0:0:0"));
    assert!(has(&trace, "morph:x"));
    // Morph before any group: no morph event (null-group UB not reproduced).
    let inp2 = anim_in(vec![key("m:y", 0.0)]);
    let (trace2, _) = animgroup(&inp2);
    assert!(!has(&trace2, "morph:y"));
    assert!(has(&trace2, "note:morph-before-group"));
}

#[test]
fn vv80_animgroup_enum_and_sound_entries() {
    // Pre-fix: Sound:/Enum: lines were recorded as generic lines.
    let mut inp = anim_in(vec![
        key("Start", 0.0),
        key("Enum: Attack", 1.0),
        key("Sound: Boom,0.5,2", 2.0),
        key("Enum: Nope", 3.0),
    ]);
    inp.sound_ids = vec![("Boom".into(), 0x1234)];
    let (trace, warned) = animgroup(&inp);
    assert!(warned);
    // Enum Attack = kind 6; data = (line offset 0 << 8) | key index 1.
    assert!(has(&trace, "entry:enum:0:6:1"));
    // Sound: preload precedes the entry; byte = 0.5 * 250 = 125;
    // third parameter 2.0 as f32 bits = 0x40000000.
    assert!(pos(&trace, "sound:preload:4660") < pos(&trace, "entry:sound:1:4660"));
    assert!(has(&trace, "entry:byte:1:125"));
    assert!(has(&trace, "entry:word8:1:1073741824"));
    // Unknown enum name -> bad note with frame = 3.0 * 30 = 90.
    assert!(has(&trace, "warn:bad-note:Enum: Nope:90"));
}

#[test]
fn vv80_animgroup_sound_without_group_is_silent() {
    let mut inp = anim_in(vec![key("Sound: Boom", 0.0)]);
    inp.sound_ids = vec![("Boom".into(), 7)];
    let (trace, warned) = animgroup(&inp);
    assert!(!warned);
    assert!(!trace.iter().any(|x| x.starts_with("sound:preload")));
    assert!(!trace.iter().any(|x| x.starts_with("entry:")));
}

#[test]
fn vv80_animgroup_group_scan_state_and_abort() {
    // Action persists across lines: Start (action 0) then End (action 1).
    let inp = anim_in(vec![key("Start", 0.0), key("End", 1.0)]);
    let (trace, _) = animgroup(&inp);
    assert!(has(&trace, "group:slot-time:0:0"));
    assert!(has(&trace, "group:slot-time:1:1"));
    // A non-matching first line creates nothing and warns nothing:
    // pre-fix, any generic line set group_created = true.
    let inp2 = anim_in(vec![key("End", 0.0)]);
    let (trace2, _) = animgroup(&inp2);
    assert!(!trace2.iter().any(|x| x.starts_with("group:create")));
    assert!(!has(&trace2, "finalise:sequence"));
    // Unknown sequence: unable-to-find warning and all remaining keys cut.
    let mut inp3 = anim_in(vec![key("Start", 0.0), key("BlendIn: 5", 0.0)]);
    inp3.sequence_name = "NoSuchSequence".into();
    let (trace3, warned3) = animgroup(&inp3);
    assert!(warned3);
    assert!(has(&trace3, "warn:unable-to-find:NoSuchSequence"));
    assert!(!has(&trace3, "blendin:5"));
}

#[test]
fn vv80_animgroup_looping_warning() {
    // Group 0 (Idle): kind 1, looping 0. Cycle type non-zero -> warning.
    let mut inp = anim_in(vec![key("Start", 0.0)]);
    inp.cycle_type = 1;
    let (trace, warned) = animgroup(&inp);
    assert!(warned);
    assert!(has(&trace, "warn:should-loop"));
}

#[test]
fn vv80_anim_entry_guards_and_defaults() {
    let mut e = AnimEntries::default();
    e.grow(1);
    // Fresh element defaults: flag 0xFA, word8 = 1.0f, word12 = 0.
    assert_eq!(e.entries[0].flag, 0xFA);
    assert_eq!(e.entries[0].word8, 1.0f32.to_bits());
    assert_eq!(e.entries[0].word12, 0);
    // Asymmetric guards: enum writer allows index == count, others do not.
    assert!(e.set_enum(1, 3, 42));
    assert!(!e.set_time(1, 1.0));
    assert!(!e.set_sound_ptr(1, 5));
    assert!(!e.set_word8_f32(1, 1.0));
    assert!(!e.set_byte_from_f64(1, 1.0));
    assert!(!e.set_enum(2, 3, 42));
}

// ---------- 0054f830 / 00556810 (g1k) ----------

fn creature_dialogue_in() -> ActIn {
    let mut inp = ActIn::default();
    inp.target_cast = true;
    inp.activator_cast = true;
    inp.process = true;
    inp.has_health = false;
    inp.fun3 = true;
    inp.dialogue_item = true;
    inp
}

#[test]
fn vv80_creature_branch_p_sequence() {
    // Pre-fix: the gate interior was a single menu-chain event.
    let mut inp = creature_dialogue_in();
    inp.activator_is_player = true;
    inp.idle_state = 0;
    let (ok, trace) = activate_creature(&inp);
    assert!(ok);
    assert!(has(&trace, "move:stop-target"));
    assert!(has(&trace, "menu:4:target:0:1"));
    assert!(has(&trace, "item:delete"));
    assert!(!has(&trace, "dialogue:menu-chain"));
    // Idle state 9: the v-call replaces the menu.
    let mut inp2 = creature_dialogue_in();
    inp2.activator_is_player = true;
    inp2.idle_state = 9;
    let (_, trace2) = activate_creature(&inp2);
    assert!(has(&trace2, "vcall:target:player"));
    assert!(!has(&trace2, "menu:4:target:0:1"));
}

#[test]
fn vv80_creature_branch_q_aim_failure_keeps_item() {
    // Pre-fix: every gate path deleted the item.
    let mut inp = creature_dialogue_in();
    inp.activator_is_player = false;
    inp.target_is_player = true;
    inp.magic_number_ok = true;
    inp.activator_aiming = false;
    let (ok, trace) = activate_creature(&inp);
    assert!(!ok);
    assert!(!has(&trace, "item:delete"));
    let mut inp2 = creature_dialogue_in();
    inp2.activator_is_player = false;
    inp2.target_is_player = true;
    inp2.magic_number_ok = true;
    inp2.activator_aiming = true;
    let (ok2, trace2) = activate_creature(&inp2);
    assert!(ok2);
    assert!(has(&trace2, "menu:4:activator:topic:1"));
    assert!(has(&trace2, "item:delete"));
}

#[test]
fn vv80_creature_say_once_needs_extra_conditions() {
    // Pre-fix: say-once alone removed the topic.
    let mut inp = creature_dialogue_in();
    inp.activator_is_player = true;
    inp.say_once = true;
    inp.say_once_extra_ok = false;
    let (_, trace) = activate_creature(&inp);
    assert!(!has(&trace, "topic:remove"));
    let mut inp2 = creature_dialogue_in();
    inp2.activator_is_player = true;
    inp2.say_once = true;
    inp2.say_once_extra_ok = true;
    let (_, trace2) = activate_creature(&inp2);
    assert!(has(&trace2, "topic:remove"));
}

fn npc_base() -> ActIn {
    let mut inp = ActIn::default();
    inp.target_cast = true;
    inp.activator_cast = true;
    inp.process = true;
    inp
}

#[test]
fn vv80_npc_healthy_has_no_dialogue_construction() {
    // Pre-fix: a healthy NPC still ran the dialogue construction.
    let mut inp = npc_base();
    inp.has_health = true;
    inp.activator_is_player = true;
    inp.dialogue_item = true;
    inp.detected = true;
    let (ok, trace) = activate_npc(&inp);
    assert!(ok);
    assert!(has(&trace, "menu:1:target:1"));
    assert!(!has(&trace, "topic:get"));
    assert!(!trace.iter().any(|x| x.starts_with("menu:4")));
    // Healthy, non-player activator, object does not cast -> removal
    // with the false flag; cast success -> no removal.
    let mut inp2 = npc_base();
    inp2.has_health = true;
    inp2.object_to_get = true;
    inp2.object_cast_ok = false;
    let (_, trace2) = activate_npc(&inp2);
    assert!(has(&trace2, "remove-item:0"));
    let mut inp3 = npc_base();
    inp3.has_health = true;
    inp3.object_to_get = true;
    inp3.object_cast_ok = true;
    let (_, trace3) = activate_npc(&inp3);
    assert!(!trace3.iter().any(|x| x.starts_with("remove-item")));
}

#[test]
fn vv80_npc_dead_branch_p_uses_activator_package_topic() {
    let mut inp = npc_base();
    inp.has_health = false;
    inp.activator_is_player = true;
    inp.dialogue_item = true;
    inp.activator_dialogue_topic = true;
    let (ok, trace) = activate_npc(&inp);
    assert!(ok);
    assert!(has(&trace, "topic:get"));
    assert!(has(&trace, "item:fetch:target"));
    assert!(has(&trace, "menu-topic:activator-package"));
    assert!(has(&trace, "menu:4:target:topic:1"));
    assert!(has(&trace, "item:delete"));
    // NPC branch P calls neither actor's anim function.
    assert!(!has(&trace, "anim:target"));
    assert!(!has(&trace, "anim:activator"));
}

#[test]
fn vv80_npc_dead_branch_q_aim_failure_and_r_object_path() {
    // Q: aim check fails -> false, item kept.
    let mut inp = npc_base();
    inp.has_health = false;
    inp.target_is_player = true;
    inp.magic_number_ok = true;
    inp.activator_aiming = false;
    let (ok, trace) = activate_npc(&inp);
    assert!(!ok);
    assert!(!has(&trace, "item:delete"));
    // R: branch R is the else side of the dialogue-entry condition,
    // so it runs only when the entry condition is FALSE (here:
    // non-player activator and target is not the player). Object-to-get
    // cast fails -> removal (true flag), take, return true.
    let mut inp2 = npc_base();
    inp2.has_health = false;
    inp2.target_is_player = false;
    inp2.object_to_get = true;
    inp2.object_cast_ok = false;
    let (ok2, trace2) = activate_npc(&inp2);
    assert!(ok2);
    assert!(has(&trace2, "remove-item:1"));
    assert!(has(&trace2, "take:activator"));
    assert!(!has(&trace2, "item:delete"));
}

#[test]
fn vv83_npc_branch_r_runs_only_when_dialogue_entry_false() {
    // Entry false, no object: the R tail (process-target, target
    // block, face, v-call) runs and there is no item deletion.
    let mut inp = npc_base();
    inp.has_health = false;
    inp.target_is_player = false;
    inp.activator_package_present = true;
    inp.activator_package_type = 3;
    inp.target_package_present = true;
    inp.target_package_type = 0;
    inp.activator_is_character = true;
    inp.target_is_character = true;
    inp.activator_vcall_ok = true;
    let (ok, trace) = activate_npc(&inp);
    assert!(ok);
    assert!(has(&trace, "proc-target:activator:1"));
    assert!(has(&trace, "proc-target:target:1"));
    assert!(has(&trace, "face:activator"));
    assert!(has(&trace, "vcall:activator:target"));
    assert!(has(&trace, "proc-target:target:2"));
    assert!(!has(&trace, "item:delete"));
    assert!(!trace.iter().any(|x| x.starts_with("menu:4")));
}

#[test]
fn vv83_npc_entry_true_magic_failure_deletes_only() {
    // Entry true (target is the player, activator package type 0) and
    // the magic check fails: neither branch P/Q nor branch R runs,
    // even with a failing object cast; only the item deletion remains.
    let mut inp = npc_base();
    inp.has_health = false;
    inp.target_is_player = true;
    inp.activator_package_present = true;
    inp.activator_package_type = 0;
    inp.magic_number_ok = false;
    inp.object_to_get = true;
    inp.object_cast_ok = false;
    inp.dialogue_item = true;
    let (ok, trace) = activate_npc(&inp);
    assert!(ok);
    assert!(has(&trace, "item:delete"));
    assert!(!has(&trace, "remove-item:1"));
    assert!(!has(&trace, "take:activator"));
    assert!(!trace.iter().any(|x| x.starts_with("menu:4")));
    assert!(!trace.iter().any(|x| x.starts_with("proc-target")));
}

#[test]
fn vv83_npc_branch_r_package_type2_short_circuits() {
    // Entry false, activator package type 2: only the single
    // process-target call runs; the target block, face call and
    // v-call (all armed below) must not run.
    let mut inp = npc_base();
    inp.has_health = false;
    inp.target_is_player = false;
    inp.activator_package_present = true;
    inp.activator_package_type = 2;
    inp.target_package_present = true;
    inp.target_package_type = 0;
    inp.activator_is_character = true;
    inp.target_is_character = true;
    inp.activator_vcall_ok = true;
    let (ok, trace) = activate_npc(&inp);
    assert!(ok);
    assert!(has(&trace, "proc-target:activator:2"));
    assert!(!has(&trace, "proc-target:target:1"));
    assert!(!has(&trace, "face:activator"));
    assert!(!has(&trace, "vcall:activator:target"));
    assert!(!has(&trace, "item:delete"));
}

#[test]
fn vv80_npc_dead_reverse_attack_check() {
    // Pre-fix: only the activator direction existed, and its verdict
    // was not consulted.
    let mut inp = npc_base();
    inp.has_health = false;
    inp.should_attack = false;
    inp.target_should_attack = true;
    inp.activator_not_blocked = true;
    inp.attack_verdict2 = true;
    let (ok, trace) = activate_npc(&inp);
    assert!(ok);
    assert!(has(&trace, "attack:should:target"));
    // Verdict false -> no early return; the call continues to its end.
    let mut inp2 = npc_base();
    inp2.has_health = false;
    inp2.activator_is_player = true;
    inp2.should_attack = true;
    inp2.attack_verdict = false;
    let (ok2, trace2) = activate_npc(&inp2);
    assert!(ok2);
    assert!(!has(&trace2, "attack:should:activator"));
}
