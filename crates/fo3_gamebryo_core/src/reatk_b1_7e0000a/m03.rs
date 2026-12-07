//! Module m03: blocked / stuck update (007e6340).
use super::Pt;

pub struct E6340 {
    pub avoid_state: i32,
    pub state: i32,
    pub last: Pt,
    pub tether: Pt,
    pub last_delta: Pt,
    pub last_min_delta: f32,
    pub block_time: f32,
    pub movement_blocked: bool,
}

// ---- v007e6340: stuck detection. avoidState 3/4 returns true at once.
// blockedNow when the tether is farther than (moved + c_add)^2 (XY only, or
// XYZ when special) or when progress along lastDelta falls below the
// threshold fraction (seam constants c_add / c_prog). On blocked: blockTime
// accumulates; state 3 flips to 4 and returns false. After 0.5s with a live
// target seam, movementBlocked latches; then the avoid-item pass runs
// (items too close grow radius x2 when <128 else weight *= c_add) and a
// reinsert happens only when nothing grew. Returns !stuck.
#[allow(clippy::too_many_arguments)]
pub fn v007e6340(st: &mut E6340, dt: f32, actor_pos: Pt, special: bool,
                 c_add: f32, c_prog: f32, has_target: bool, selection_ok: bool,
                 items: &mut [(f32, f32, f32)], // (radius, weight, distance)
                 log: &mut Vec<&'static str>) -> bool {
    if st.avoid_state == 3 || st.avoid_state == 4 { return true; }
    let pos = actor_pos;
    let point = st.tether;
    let moved = point.sub(st.last);
    let to_tether = point.sub(pos);
    let step = pos.sub(st.last);
    let mut blocked_now = false;
    if !special {
        let limit0 = ((moved.x * moved.x + moved.y * moved.y) as f64).sqrt() as f32 + c_add;
        let limit = limit0 * limit0;
        if limit < to_tether.x * to_tether.x + to_tether.y * to_tether.y { blocked_now = true; }
        if st.last_delta.dot(step) < st.last_min_delta * st.last_min_delta * c_prog { blocked_now = true; }
    } else {
        let limit0 = ((moved.x * moved.x + moved.y * moved.y + moved.z * moved.z) as f64).sqrt() as f32 + c_add;
        let limit = limit0 * limit0;
        if limit < to_tether.dot(to_tether) { blocked_now = true; }
        let progress = st.last_delta.dot(step);
        if progress < st.last_delta.dot(st.last_delta) * c_prog { blocked_now = true; }
    }
    st.last = pos;
    if blocked_now {
        st.block_time += dt;
        if st.state == 3 { st.state = 4; return false; }
    } else if !st.movement_blocked {
        st.block_time = 0.0;
        return true;
    }
    if st.block_time > 0.5 && has_target { st.movement_blocked = true; }
    let mut stuck = false;
    if st.movement_blocked {
        stuck = true;
        if st.avoid_state == 0 || st.avoid_state == 1 || st.avoid_state == 5 {
            if selection_ok {
                let mut clear = true;
                for item in items.iter_mut() {
                    let (r, w, d) = *item;
                    if d < r * r {
                        if r < 128.0 { item.0 = r * 2.0; } else { item.1 = w * c_add; }
                        clear = false;
                    }
                }
                if clear { log.push("reinsert"); }
            }
        }
        log.push("mover_notify");
    }
    !stuck
}

#[cfg(test)]
mod tests {
    use super::*;
    fn st() -> E6340 {
        E6340 { avoid_state: 0, state: 0, last: Pt::default(), tether: Pt::new(100.0, 0.0, 0.0),
                last_delta: Pt::new(1.0, 0.0, 0.0), last_min_delta: 0.0, block_time: 0.0,
                movement_blocked: false }
    }
    #[test]
    fn t_e6340_early() {
        let mut s = st(); s.avoid_state = 3;
        let mut log = Vec::new();
        assert!(v007e6340(&mut s, 0.1, Pt::default(), false, 0.0, 0.0, false, false, &mut [], &mut log));
    }
    #[test]
    fn t_e6340_blocked() {
        let mut s = st(); s.state = 3;
        let mut log = Vec::new();
        // moved = tether-last = 100 in x; limit=(100+0)^2=10000; dist2 = 100^2=10000
        // not <, so use tether farther than actor: actor at origin, last at
        // tether -> moved 0, limit 0 < dist2 10000 -> blocked.
        s.last = s.tether;
        let r = v007e6340(&mut s, 0.1, Pt::default(), false, 0.0, 0.0, false, false, &mut [], &mut log);
        assert!(!r);
        assert_eq!(s.state, 4);
    }
    #[test]
    fn t_e6340_grow() {
        let mut s = st(); s.movement_blocked = true; s.last = s.tether;
        let mut log = Vec::new();
        let mut items = [(10.0f32, 1.0f32, 50.0f32)]; // d=50 < r*r=100, r<128 -> radius x2
        let r = v007e6340(&mut s, 0.1, Pt::default(), false, 2.0, 0.0, false, true, &mut items, &mut log);
        assert!(!r);
        assert_eq!(items[0].0, 20.0);
        assert!(log.contains(&"mover_notify"));
        assert!(!log.contains(&"reinsert"));
    }
}
