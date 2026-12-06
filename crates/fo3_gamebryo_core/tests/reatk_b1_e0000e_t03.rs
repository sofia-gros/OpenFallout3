// Tests derived from canon traces BEFORE implementation.
// m03: generate_grass (0x004fcbb0), refresh_actor (0x004ed800)
use fo3_gamebryo_core::reatk_b1_e0000e::m03::*;

fn grass_base() -> GrassCtx {
    let table = vec![1.0f32; 512];
    GrassCtx {
        heap_type: 7,
        can_place: true,
        land_ready: true,
        raw_shift: 1,
        divisor_g: 1,
        unk08: 256.0,
        flag_1c: false,
        flag_1e: false,
        grid: [[0.0; 3]; 3],
        origin: (256.0, 256.0, 0.0),
        mode: 0,
        height0: 0.0,
        range: 0,
        max_angle: 90,
        min_angle: 0,
        sin_table: table,
        pi_const: std::f32::consts::PI,
        rand_const: 1.0,
        rand_queue: vec![],
        rand_idx: 0,
        dice_queue: vec![],
        dice_idx: 0,
        land_hits: vec![],
        land_idx: 0,
        heights: vec![],
        height_idx: 0,
        dir_land: (0.0, 0.0, 1.0),
        nrm_land: (0.0, 0.0, 1.0),
        dir_world: (0.0, 0.0, 1.0),
        nrm_world: (0.0, 0.0, 1.0),
        col_land: (1.0, 0.0, 0.0, 0.0),
        col_world: (0.0, 1.0, 0.0, 0.0),
        stored: vec![],
        log: Vec::new(),
    }
}

#[test]
fn grass_single_candidate_stored() {
    let mut c = grass_base();
    c.grid[0][0] = 1.0; // density 1 -> threshold 32768
    c.dice_queue = vec![0];
    c.rand_queue = vec![0, 0]; // Rand() = -1.0 each
    c.land_hits = vec![true];
    c.heights = vec![10.0];
    generate_grass(&mut c);
    // pos: (256,256,0)+jitter(-256,-256) -> (0,0); z=floor(10)=10; dir (0,0,1) packed (0.5,0.5,1->0.97? z: 1*0.5+0.5=1.0 >=0.97 -> 0.97)
    // pos += dir -> (0.5, 0.5, 10.97); shade = 0.31
    assert_eq!(c.stored.len(), 1);
    let (p, shade) = c.stored[0];
    assert!((p.0 - 0.5).abs() < 1e-6);
    assert!((p.1 - 0.5).abs() < 1e-6);
    assert!((p.2 - 10.97).abs() < 1e-4);
    assert!((shade - 0.31).abs() < 1e-6);
    assert_eq!(c.log, vec![Ev3::Populate(1)]);
    assert_eq!(c.heap_type, 7); // scope restored
}

#[test]
fn grass_zero_density_no_store() {
    let mut c = grass_base();
    generate_grass(&mut c);
    assert!(c.stored.is_empty());
    assert!(c.log.is_empty());
}

#[test]
fn grass_dice_rejects() {
    let mut c = grass_base();
    c.grid[0][0] = 0.5; // threshold 16384
    c.dice_queue = vec![20000];
    generate_grass(&mut c);
    assert!(c.stored.is_empty());
}

#[test]
fn grass_mode2_height_above_skips() {
    let mut c = grass_base();
    c.grid[0][0] = 1.0;
    c.dice_queue = vec![0];
    c.rand_queue = vec![0, 0];
    c.land_hits = vec![true];
    c.heights = vec![10.0];
    c.mode = 2; // skip if height > height0 - range = 0
    generate_grass(&mut c);
    assert!(c.stored.is_empty());
}

#[test]
fn grass_cannot_place_returns() {
    let mut c = grass_base();
    c.can_place = false;
    c.grid[0][0] = 1.0;
    generate_grass(&mut c);
    assert!(c.stored.is_empty());
    assert_eq!(c.heap_type, 7);
}

#[test]
fn grass_dir_from_normal_when_flag1e_1c() {
    let mut c = grass_base();
    c.grid[0][0] = 1.0;
    c.dice_queue = vec![0];
    c.rand_queue = vec![0, 0];
    c.land_hits = vec![true];
    c.heights = vec![10.0];
    c.flag_1e = true;
    c.flag_1c = true;
    c.nrm_land = (1.0, 0.0, 0.0);
    // dir = nrm = (1,0,0): z=0; minZ = sin_table[0]=1.0 -> dir.z < minZ -> skip
    generate_grass(&mut c);
    assert!(c.stored.is_empty());
}

// ---------- refresh_actor ----------
fn ref_base() -> RefCtx {
    RefCtx {
        has_node: true,
        list_present: true,
        extra_found: false,
        extra_obj: false,
        is_player_ref: false,
        player_check: false,
        byte_5ad: false,
        byte_5ab: false,
        script_first: false,
        script_second: false,
        script_normal: false,
        is_actor: true,
        process_present: true,
        found_present: false,
        seq_a_present: true,
        seq_a_active: false,
        seq_b_present: true,
        seq_b_active: false,
        items: vec![],
        obj_id: 77,
        data_present: false,
        data_unk04: 0,
        game_flag: false,
        g_flag: false,
        log: Vec::new(),
    }
}

#[test]
fn refr_no_node_returns() {
    let mut c = ref_base();
    c.has_node = false;
    refresh_actor(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn refr_extra_consumed() {
    let mut c = ref_base();
    c.extra_found = true;
    c.extra_obj = true;
    c.seq_a_present = false;
    c.seq_b_present = false;
    refresh_actor(&mut c);
    assert!(c.log.contains(&Ev3::ExtraConsume));
    assert!(c.log.contains(&Ev3::FreeExtra));
}

#[test]
fn refr_script_path_sets_global_flag() {
    let mut c = ref_base();
    c.script_normal = true;
    refresh_actor(&mut c);
    // script branch: FlagSet(true), ScriptRun, FlagSet(false); then seq queueing still runs;
    // no ActorEvent0 (script present); NodeEvent; process data absent -> end
    assert_eq!(
        c.log,
        vec![
            Ev3::FlagSet(true),
            Ev3::ScriptRun,
            Ev3::FlagSet(false),
            Ev3::QueueSeqA,
            Ev3::SeqRefreshA,
            Ev3::NodeEvent,
        ]
    );
    assert!(!c.g_flag);
}

#[test]
fn refr_no_script_bow_item_queues_b() {
    let mut c = ref_base();
    c.items = vec![Item { name_present: true, match_a: false, match_b: true }];
    c.seq_b_active = true;
    refresh_actor(&mut c);
    // no script: Backpack search (not found); seq_a inactive; seq_b scan: match_a false -> active stays false;
    // process pass: seq_a queue; seq_b scan match_b true -> QueueSeqB + SeqRefreshB, break.
    // !script && process && !game_flag -> ActorEvent0; NodeEvent.
    assert_eq!(
        c.log,
        vec![
            Ev3::QueueSeqA,
            Ev3::SeqRefreshA,
            Ev3::QueueSeqB,
            Ev3::SeqRefreshB,
            Ev3::ActorEvent0,
            Ev3::NodeEvent,
        ]
    );
}

#[test]
fn refr_active_seq_plays_sound_with_obj() {
    let mut c = ref_base();
    c.extra_found = true;
    c.extra_obj = true;
    c.seq_a_active = true;
    refresh_actor(&mut c);
    assert!(c.log.contains(&Ev3::SoundPlay(77)));
}

#[test]
fn refr_player_path() {
    let mut c = ref_base();
    c.is_player_ref = true;
    c.player_check = true;
    c.byte_5ab = true;
    c.script_first = true;
    c.script_second = false;
    refresh_actor(&mut c);
    // player pre: PlayerReset (check && byte), script=first;
    // player block: MenuEvent, ScriptRun (first), script=second(false);
    // player_check -> SoundA; SoundB always.
    // then script absent -> else branch...
    let head = &c.log[..6];
    assert_eq!(
        head,
        &[
            Ev3::PlayerReset,
            Ev3::MenuEvent,
            Ev3::ScriptRun,
            Ev3::SoundA,
            Ev3::SoundB,
            Ev3::QueueSeqA,
        ][..]
    );
}

#[test]
fn refr_data_sets_process_flag() {
    let mut c = ref_base();
    c.data_present = true;
    c.data_unk04 = 3;
    refresh_actor(&mut c);
    assert!(c.log.contains(&Ev3::ProcFlag));
}
