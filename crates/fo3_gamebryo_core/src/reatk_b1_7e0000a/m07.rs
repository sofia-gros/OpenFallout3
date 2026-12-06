//! Module m07: path action start (007e5a50).
use crate::Pt;

#[derive(Default)]
pub struct A5a50 {
    pub turn_time: f32, pub interrupted: bool, pub active: i32,
    pub heading_offset: f32, pub previous_heading: f32, pub travel_time: f32,
    pub finished: bool, pub phase: i32, pub previous_phase: i32,
}
pub struct WpData { pub position: Pt, pub heading_vector: Pt }
pub struct A5a50In {
    pub cancel_path: Option<bool>,       // override present + cancel flag
    pub use_final_heading: Option<f32>,  // override present + final heading
    pub mode: i32,                       // process mode (see note)
    pub is_last: bool,
    pub has_position: bool,
    pub current_pos: Pt,
    pub waypoint: WpData,
    pub path_positions: Vec<Pt>,         // waypoint record positions
    pub process_heading: f32,
}

// ---- v007e5a50: start a path action. Resets the timers/flags, phase=2,
// previousPhase=3; a cancelling override calls the CancelPath seam and
// returns 0. Heading selection (the canon guard `mode != 4 || mode != 9`
// is always true and is preserved as written): final-heading override when
// last, else current-direction heading (z-based seam), else the
// last-two-points direction angle, else the process heading. Then the
// move-start seam fires, the tail seam runs, phase=5, and the result is 6
// when not last else 5. Heading helpers are seams.
pub fn v007e5a50(st: &mut A5a50, input: &A5a50In,
                 angle_of: &dyn Fn(Pt) -> f32, angle_from_z: &dyn Fn(f32) -> f32,
                 log: &mut Vec<String>) -> i32 {
    st.turn_time = 0.0;
    st.interrupted = false;
    st.active = 1;
    log.push("path_state_reset".into());
    st.heading_offset = 0.0;
    st.previous_heading = 0.0;
    st.travel_time = 0.0;
    st.finished = false;
    st.phase = 2;
    st.previous_phase = 3;
    if let Some(true) = input.cancel_path {
        log.push("cancel_path".into());
        return 0;
    }
    log.push("prepare".into());
    let mut heading = angle_of(input.waypoint.heading_vector);
    log.push("clock_touch".into());
    log.push("process_prep".into());
    // Canon: `if (GetMode() != 4 || GetMode() != 9)` — always true.
    if input.mode != 4 || input.mode != 9 {
        if let (Some(final_heading), true) = (input.use_final_heading, input.is_last) {
            heading = final_heading;
        } else if input.has_position {
            let direction = input.current_pos; // direction seam output holder
            log.push(format!("dir_query:{},{}", direction.x, direction.y));
            heading = angle_from_z(direction.z);
        } else if input.path_positions.len() > 1 {
            let n = input.path_positions.len();
            let direction = input.path_positions[n - 1].sub(input.path_positions[n - 2]);
            heading = angle_of(direction);
        } else {
            heading = input.process_heading;
        }
    }
    log.push(format!("move_start:{}", heading));
    let mut result = 5;
    log.push("tail".into());
    st.phase = result;
    if !input.is_last { result = 6; }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> A5a50In {
        A5a50In { cancel_path: None, use_final_heading: None, mode: 0, is_last: false,
                  has_position: false, current_pos: Pt::default(),
                  waypoint: WpData { position: Pt::default(), heading_vector: Pt::new(1.0, 0.0, 0.0) },
                  path_positions: vec![Pt::default()], process_heading: 7.0 }
    }
    #[test]
    fn t_e5a50_cancel() {
        let mut st = A5a50::default();
        let mut inp = input(); inp.cancel_path = Some(true);
        let mut log = Vec::new();
        assert_eq!(v007e5a50(&mut st, &inp, &|_| 0.0, &|_| 0.0, &mut log), 0);
        assert!(log.contains(&"cancel_path".to_string()));
    }
    #[test]
    fn t_e5a50_last() {
        let mut st = A5a50::default();
        let mut inp = input(); inp.is_last = true;
        let mut log = Vec::new();
        assert_eq!(v007e5a50(&mut st, &inp, &|_| 0.0, &|_| 0.0, &mut log), 5);
        let mut inp2 = input();
        assert_eq!(v007e5a50(&mut st, &inp2, &|_| 0.0, &|_| 0.0, &mut log), 6);
        assert_eq!(st.phase, 5);
    }
    #[test]
    fn t_e5a50_two_points() {
        // two record positions: heading = angle of (last - previous)
        let mut st = A5a50::default();
        let mut inp = input();
        inp.path_positions = vec![Pt::new(0.0, 0.0, 0.0), Pt::new(0.0, 3.0, 0.0)];
        let mut log = Vec::new();
        v007e5a50(&mut st, &inp, &|p| p.y, &|_| 0.0, &mut log);
        assert!(log.contains(&"move_start:3".to_string()));
    }
}
