//! Module m10: relocate check (007e4e10), tether spline update (007e4690).
use super::Pt;

pub fn xy_dist(a: Pt, b: Pt) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

pub struct E4e10In {
    pub request_limit: Option<f32>,
    pub origin: Pt, pub actor_pos: Pt,
    pub incomplete: bool, pub reach: f32,
    pub solution_count: i32, pub last_point: Pt,
    pub door_flag: bool, pub result_flags: (bool, bool), // b8, b9 (ba = door_flag)
    pub actor_pos_after: Pt, // position re-measured after the push seam
}

// ---- v007e4e10: relocation feasibility. Request limit > 100 -> false.
// fMin = reach*0.6 when the solution is incomplete. With a non-empty
// solution: distance < 128 pushes the actor (seam) and re-measures; then
// distance < 64 or last-point distance < fMin -> false. The walk query
// seam fills result flags (door flag at slot 12 included); any flag ->
// false. Otherwise the move seam fires and the result is true.
pub fn v007e4e10(input: &E4e10In, log: &mut Vec<String>) -> bool {
    if let Some(limit) = input.request_limit {
        if limit > 100.0 { return false; }
    }
    let mut f_dist = xy_dist(input.origin, input.actor_pos);
    let mut f_min = 0.0f32;
    if input.incomplete { f_min = (input.reach as f64 * 0.6f32 as f64) as f32; }
    if input.solution_count > 0 {
        if f_dist < 128.0 {
            log.push(format!("push:{}", (128.0f64 - f_dist as f64) as f32));
            f_dist = xy_dist(input.origin, input.actor_pos_after);
        }
        let f_cell = xy_dist(input.last_point, input.origin);
        if f_dist < 64.0 || f_cell < f_min { return false; }
        log.push("walk_query".into());
        if input.result_flags.0 || input.result_flags.1 || input.door_flag { return false; }
        log.push("move_actor".into());
        return true;
    }
    false
}

// ---- v007e4690: tether update along the spline. Always recompute length
// and spline parameter via seams. Reset branch: zero length adopts the
// last point and returns. Otherwise four probe samples at
// percent + 5/len + i*(20/len) are scored by XY distance to the actor,
// preferring samples on the far side of the old direction (dot sign rule
// flips once past the goal); the best sample becomes tether/index/param.
// Non-reset branch: tether from the current parameter, and when
// percent > 0 the snap-and-place seams fire; the push seam runs with 0.
pub struct E4690 {
    pub path_length: f32, pub spline_parameter: f32, pub point_index: u32,
    pub tether: Pt, pub prior: Pt, pub reset_tether: bool,
}
pub fn v007e4690(st: &mut E4690, percent: f32, path_length: f32, solution_count: u32,
                 last_pos: Pt, actor_pos: Pt,
                 spline_at: &dyn Fn(f32, f32) -> (f32, u32),
                 point_at: &dyn Fn(f32) -> Pt, actor_heading: f32,
                 log: &mut Vec<String>) {
    // path_length is the length seam result; spline_at(percent, length)
    // is the parameter seam returning (parameter, node index).
    st.path_length = path_length;
    let (p, i) = spline_at(percent, path_length);
    st.spline_parameter = p;
    st.point_index = i;
    if st.reset_tether {
        st.reset_tether = false;
        if path_length == 0.0 {
            st.point_index = solution_count - 1;
            st.spline_parameter = st.point_index as f32;
            st.tether = last_pos;
            st.prior = actor_pos;
            st.reset_tether = false;
            return;
        }
        let mut old_dir = st.tether.sub(st.prior);
        old_dir.z = 0.0;
        let actor_dir = st.tether.sub(actor_pos);
        let past_goal = actor_dir.dot(old_dir) < 0.0;
        let check5 = 5.0 / path_length;
        let check20 = check5 * 4.0;
        let mut best_sqr = 3.402823466e+38f32;
        let mut best_t = 0.0f32;
        let mut best_node = 0u32;
        let mut other_side = false;
        for i in 0..4 {
            let (t, node) = spline_at(percent + check5 + i as f32 * check20, path_length);
            let new_loc = point_at(t);
            let mut to_tether = new_loc.sub(actor_pos);
            to_tether.z = 0.0;
            let dot = to_tether.dot(old_dir);
            let sqr = to_tether.x * to_tether.x + to_tether.y * to_tether.y;
            if (!past_goal && dot < 0.0) || (past_goal && dot > 0.0) {
                if other_side {
                    if sqr < best_sqr { best_sqr = sqr; best_node = node; best_t = t; }
                } else {
                    other_side = true;
                    best_node = node; best_t = t; best_sqr = sqr;
                }
            } else if sqr < best_sqr {
                best_node = node; best_t = t; best_sqr = sqr;
            }
        }
        st.tether = point_at(best_t);
        st.point_index = best_node;
        st.spline_parameter = best_t;
        st.prior = actor_pos;
    } else {
        st.tether = point_at(st.spline_parameter);
        st.prior = st.tether;
        if percent > 0.0 {
            log.push(format!("snap_place:{actor_heading}"));
        }
        log.push("push:0".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e4() -> E4e10In {
        E4e10In { request_limit: None, origin: Pt::default(), actor_pos: Pt::new(10.0, 0.0, 0.0),
                  incomplete: false, reach: 0.0, solution_count: 1, last_point: Pt::new(500.0, 0.0, 0.0),
                  door_flag: false, result_flags: (false, false), actor_pos_after: Pt::new(200.0, 0.0, 0.0) }
    }
    #[test]
    fn t_e4e10_limit() {
        let mut inp = e4(); inp.request_limit = Some(101.0);
        let mut log = Vec::new();
        assert!(!v007e4e10(&inp, &mut log));
    }
    #[test]
    fn t_e4e10_close() {
        // dist 10 < 128 -> push seam; re-measured 50 < 64 -> false
        let mut inp = e4(); inp.actor_pos_after = Pt::new(50.0, 0.0, 0.0);
        let mut log = Vec::new();
        assert!(!v007e4e10(&inp, &mut log));
        assert!(log.iter().any(|l| l.starts_with("push:")));
    }
    #[test]
    fn t_e4e10_ok() {
        let mut log = Vec::new();
        assert!(v007e4e10(&e4(), &mut log));
        assert!(log.contains(&"move_actor".to_string()));
    }
    #[test]
    fn t_e4690_zero_len() {
        let mut st = E4690 { path_length: 0.0, spline_parameter: 0.0, point_index: 0,
                             tether: Pt::default(), prior: Pt::default(), reset_tether: true };
        let mut log = Vec::new();
        v007e4690(&mut st, 0.0, 0.0, 5, Pt::new(9.0, 0.0, 0.0), Pt::new(1.0, 0.0, 0.0),
                  &|_, _| (0.0, 0), &|_| Pt::default(), 0.0, &mut log);
        assert_eq!(st.point_index, 4);
        assert_eq!(st.tether.x, 9.0);
    }
}
