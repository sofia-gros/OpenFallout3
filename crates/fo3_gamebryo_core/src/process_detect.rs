// Group J2: 0x0073cf20 detection scan. Derivation: MAPPING.md 2.3.
// Tags: 12=SourceDisabled 13=PlayerState 14=GetProcess 15=Controlled
// 16=Clear 17=GetCrime 18=RoundedValue 19=CreateRecord 20=RecordStamp
// 21=CandidateState 22=FindRecord.

use crate::process_gate_use::trunc_i64;
use crate::process_model::{seam_call, Obj, Seam};
use crate::process_named_seams::tagged;

pub struct Candidate {
    pub token: i64,
    pub null: bool,
    pub flag1: bool,
    pub is_actor: bool,
    pub dist_to_source: f32,
    pub dist_to_player: f32,
    pub has_crime: bool,
    pub crime_key: i64,
    pub crime_cell_flags: Option<u32>, // None: no subject cell
    pub detected: bool,                // combined detection predicate result
    pub score_call: i64,               // result of the score seam for this one
    pub alarm: i64,
    pub has_record: bool,
}

pub struct DetectInputs {
    pub source_token: i64,
    pub player_token: i64,
    pub gate_value: i64,     // global check seam result, compared >
    pub gate_threshold: i64,
    pub source_kind: i64,
    pub source_mode: i64,    // source mode byte
    pub player_mode: i64,
    pub player_dist: f32,    // source-to-player distance seam result
    pub dist_threshold: f32, // compared with >=
    pub global_flag: bool,
    pub player_state_ok: bool,
    pub player_process_controlled: bool,
    pub self_controlled: bool,
    pub vis_pred: bool,      // visibility predicate between source and other
    pub crime_gate: bool,    // second visibility predicate result
    pub base_range: f32,
    pub source_cell_flags: Option<u32>,
    pub close_threshold: f32,
    pub score_threshold: f32, // float threshold for score <=
    pub calc_threshold: f32,  // float threshold for calculated >
    pub near_threshold: f32,
    pub default_severity: i64,
    pub now: f32,
    pub delta: f32,
    // player-directed pass values
    pub player_score: i64,
    pub player_alarm: i64,
    pub player_has_crime: bool,
    pub player_crime_key: i64,
    pub player_crime_cell_flags: Option<u32>,
    pub player_detected: bool,
    pub rounded: f32, // process rounded value, cast to int in canon
}

pub struct DetectState {
    pub cycle: i64,
    pub next_time: f32,
    pub updated: i64,
    pub player_detect_flag: i64,
    /// (target token, severity, alarm, calculated) per created record.
    pub records: Vec<(i64, i64, i64, i64)>,
}

fn cell_flag(flags: &Option<u32>) -> bool {
    match flags {
        Some(f) => f & 1 == 0,
        None => true,
    }
}

/// The calculated-score block shared by the player pass and the candidate
/// pass (MAPPING 2.3 steps 9 and 10 use identical order and arguments).
fn calc_score(seam: Seam, source: &mut Obj, other: &mut Obj, inp: &DetectInputs, score: i64, relation: bool, close: bool, cellflag: bool, key: i64, mode_of_source: i64, special: bool) -> i64 {
    let value = seam_call(seam, 0x005a29a0, source, &[0x2a]);
    let pos_rel = seam_call(seam, 0x004e7e00, source, &[]);
    let misc = seam_call(seam, 0x006f6fb0, source, &[]);
    let _ = other;
    seam_call(seam, 0x00580d50, source, &[value, relation as i64, pos_rel, 0, trunc_i64(inp.rounded), special as i64, misc, mode_of_source, key, close as i64, cellflag as i64])
}

/// 0x0073cf20: detection scan (MAPPING 2.3).
pub fn detection_scan(seam: Seam, obj: &mut Obj, source: &mut Obj, player: &mut Obj, inp: &DetectInputs, candidates: &[Candidate], st: &mut DetectState) {
    seam_call(seam, 0x006c8220, obj, &[]);
    seam_call(seam, 0x006c8220, obj, &[]);
    if inp.gate_value > inp.gate_threshold {
        return;
    }
    if tagged(seam, source, 12, &[]) != 0 {
        return;
    }
    if inp.source_kind == 4 && seam_call(seam, 0x006f7ba0, source, &[]) != 0 {
        return;
    }
    if inp.player_dist >= inp.dist_threshold {
        return;
    }
    if !inp.global_flag {
        return;
    }
    // reset flag write is a plain field store in canon (no seam)
    seam_call(seam, 0x006c8220, obj, &[]);
    if !inp.player_state_ok {
        if inp.player_process_controlled {
            tagged(seam, player, 15, &[]);
        }
        if inp.self_controlled {
            tagged(seam, obj, 15, &[]);
        }
    }
    let source_mode = inp.source_mode;
    if inp.player_token != inp.source_token {
        let mut mode: i64 = if source_mode != 0 { 1 } else { 0 };
        let detected = inp.player_detected;
        if source_mode != 0 && !inp.vis_pred {
            tagged(seam, player, 16, &[inp.player_token, 0]);
            tagged(seam, player, 16, &[inp.source_token, 1]);
        } else {
            let mut score = inp.player_score;
            let alarm = inp.player_alarm;
            let mut calculated: i64 = -100;
            if (score as f32) <= inp.score_threshold && inp.player_has_crime && detected && (source_mode == 0 || inp.crime_gate) {
                let relation = seam_call(seam, 0x007060d0, source, &[1, 1]) != 0;
                let close = relation && seam_call(seam, 0x006f6220, source, &[inp.close_threshold.to_bits() as i64]) != 0;
                calculated = calc_score(seam, source, player, inp, score, relation, close, cell_flag(&inp.player_crime_cell_flags), inp.player_crime_key, source_mode, false);
                if calculated > score && (calculated as f32) > inp.calc_threshold {
                    score = trunc_i64(inp.calc_threshold) + 1;
                }
            }
            let _ = &mut mode;
            tagged(seam, source, 19, &[inp.player_token, 0, alarm, score, 0, mode, source_mode]);
            if score > 0 {
                tagged(seam, player, 19, &[inp.source_token, 0, alarm, score, 1, mode, inp.player_mode]);
            } else {
                tagged(seam, player, 16, &[inp.source_token, 1]);
            }
            st.records.push((inp.player_token, score, alarm, calculated));
            if score > 0 && detected {
                st.player_detect_flag = 1;
            }
            if score > 0 {
                tagged(seam, source, 20, &[inp.now.to_bits() as i64]);
            }
        }
    }
    // candidate pass
    let mut range = inp.base_range;
    match inp.source_cell_flags {
        Some(f) if f & 1 != 0 => {}
        _ => { range += range; }
    }
    for cand in candidates {
        if cand.null || cand.flag1 || !cand.is_actor || cand.token == inp.source_token {
            continue;
        }
        let distance = cand.dist_to_source;
        if source_mode == 0 || inp.source_token == inp.player_token || inp.vis_pred {
            if distance <= range && cand.dist_to_player <= inp.dist_threshold {
                let candidate_mode: i64 = if cand.token == inp.player_token { inp.player_mode } else { tagged(seam, source, 21, &[1]) };
                let mut mode = source_mode;
                let mut calculated: i64 = -100;
                let (mut score, mut alarm) = if distance <= inp.near_threshold {
                    (100, 1)
                } else {
                    (cand.score_call, cand.alarm)
                };
                if distance <= inp.near_threshold {
                    mode = 1;
                }
                if (score as f32) <= inp.score_threshold && cand.has_crime && cand.detected && (source_mode == 0 || inp.crime_gate) {
                    let relation = seam_call(seam, 0x007060d0, source, &[1, 1]) != 0;
                    let close = relation && seam_call(seam, 0x006f6220, source, &[inp.close_threshold.to_bits() as i64]) != 0;
                    calculated = calc_score(seam, source, player, inp, score, relation, close, cell_flag(&cand.crime_cell_flags), cand.crime_key, source_mode, false);
                    if calculated > score && (calculated as f32) > inp.calc_threshold {
                        score = trunc_i64(inp.calc_threshold) + 1;
                    }
                }
                let level: i64 = if (score as f32) > inp.score_threshold { 3 } else { 0 };
                tagged(seam, source, 19, &[cand.token, level, alarm, score, 0, mode, source_mode]);
                if score > 0 {
                    tagged(seam, source, 19, &[inp.source_token, level, alarm, score, 1, mode, candidate_mode]);
                } else {
                    tagged(seam, source, 16, &[inp.source_token, 1]);
                }
                let _ = &mut alarm;
                st.records.push((cand.token, score, cand.alarm, calculated));
            } else {
                if !cand.has_record {
                    tagged(seam, source, 19, &[cand.token, 0, 0, inp.default_severity, 0, 0, source_mode]);
                }
                tagged(seam, source, 16, &[inp.source_token, 1]);
            }
        }
    }
    seam_call(seam, 0x006c8220, obj, &[]);
    st.next_time = if source_mode == 0 { inp.now + inp.delta } else { inp.now };
    st.cycle = (st.cycle + 1) % 12;
    st.updated = 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process_model::Obj;

    fn base() -> DetectInputs {
        DetectInputs {
            source_token: 10, player_token: 99, gate_value: 0, gate_threshold: 5,
            source_kind: 0, source_mode: 0, player_mode: 0, player_dist: 10.0,
            dist_threshold: 500.0, global_flag: true, player_state_ok: true,
            player_process_controlled: false, self_controlled: false,
            vis_pred: true, crime_gate: true, base_range: 100.0,
            source_cell_flags: Some(1), close_threshold: 30.0,
            score_threshold: 50.0, calc_threshold: 50.0, near_threshold: 20.0,
            default_severity: 7, now: 100.0, delta: 0.25,
            player_score: 10, player_alarm: 0, player_has_crime: false,
            player_crime_key: 0, player_crime_cell_flags: None,
            player_detected: false, rounded: 3.9,
        }
    }

    fn run(inp: &DetectInputs, cands: &[Candidate], cycle: i64) -> DetectState {
        let mut obj = Obj::new(None);
        let mut src = Obj::new(None);
        let mut pl = Obj::new(None);
        let mut st = DetectState { cycle, next_time: 0.0, updated: 0, player_detect_flag: 0, records: Vec::new() };
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        detection_scan(&mut seam, &mut obj, &mut src, &mut pl, inp, cands, &mut st);
        st
    }

    #[test]
    fn range_doubling_and_cycle() {
        let mut i = base();
        let st = run(&i, &[], 11);
        assert_eq!(st.cycle, 0); // (11+1)%12
        assert_eq!(st.next_time, 100.25); // source_mode 0: now+delta
        // cell without flag1: range doubles (observable only via candidate
        // inclusion): candidate at 150 is inside 200 but outside 100
        let cand = Candidate { token: 5, null: false, flag1: false, is_actor: true, dist_to_source: 150.0, dist_to_player: 10.0, has_crime: false, crime_key: 0, crime_cell_flags: None, detected: false, score_call: 10, alarm: 0, has_record: true };
        i.source_cell_flags = Some(0);
        let st = run(&i, &[cand], 5);
        assert_eq!(st.cycle, 6);
        assert!(st.records.iter().any(|r| r.0 == 5));
        let cand2 = Candidate { dist_to_source: 150.0, ..Candidate { token: 6, null: false, flag1: false, is_actor: true, dist_to_source: 0.0, dist_to_player: 10.0, has_crime: false, crime_key: 0, crime_cell_flags: None, detected: false, score_call: 10, alarm: 0, has_record: true } };
        i.source_cell_flags = Some(1);
        let st = run(&i, &[cand2], 5);
        assert!(!st.records.iter().any(|r| r.0 == 6));
    }

    #[test]
    fn gate_equal_passes() {
        let mut i = base();
        i.gate_value = 5; i.gate_threshold = 5; // > is false at equality
        let st = run(&i, &[], 0);
        assert_eq!(st.updated, 1);
        i.gate_value = 6;
        let st = run(&i, &[], 0);
        assert_eq!(st.updated, 0);
        // player distance >= threshold returns at equality
        let mut i = base();
        i.player_dist = 500.0;
        let st = run(&i, &[], 0);
        assert_eq!(st.updated, 0);
    }

    #[test]
    fn level_boundary() {
        // score == score_threshold -> level 0; score above -> level 3,
        // visible through the CreateRecord tag args recorded by the seam
        let mut logs: Vec<Vec<i64>> = Vec::new();
        let cand = Candidate { token: 5, null: false, flag1: false, is_actor: true, dist_to_source: 50.0, dist_to_player: 10.0, has_crime: false, crime_key: 0, crime_cell_flags: None, detected: false, score_call: 50, alarm: 0, has_record: true };
        let mut obj = Obj::new(None);
        let mut src = Obj::new(None);
        let mut pl = Obj::new(None);
        let mut st = DetectState { cycle: 0, next_time: 0.0, updated: 0, player_detect_flag: 0, records: Vec::new() };
        {
            let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 { if c == 0 { logs.push(a.to_vec()); } 0 };
            detection_scan(&mut seam, &mut obj, &mut src, &mut pl, &base(), &[cand], &mut st);
        }
        // first CreateRecord for the candidate carries level at args[2]
        let rec = logs.iter().find(|a| a[0] == 19 && a[1] == 5).unwrap();
        assert_eq!(rec[2], 0);
    }
}
