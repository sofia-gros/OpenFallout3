//! Module m06: path controller advance (007e0600).

#[derive(Default)]
pub struct C0600 {
    pub state: i32,
    pub first: u16,
    pub last: u16,
    pub has_handler: bool,
    pub active: bool,
}
pub struct C0600In {
    pub has_path: bool, pub has_config: bool, pub actor_moving: bool,
    pub handler_ready: bool, pub handler_index_count: i32,
    pub interpolation: f32, pub path_count: u32, pub path_start: u32,
    pub path_end: u32, pub path_special: bool,
    pub switch1: i32, pub switch2: i32, pub use_manager: bool,
    pub handler_speed: f32, pub path_length: f32, pub update_event: i32,
}

// ---- v007e0600: advance the path controller. Missing path/config clears
// the handler, sets state 6 and deactivates. Moving branch: index from the
// interpolation floor seam (or last+1 when first==last), clamped to
// count-1; switch seam 1 adopts (index, count-1), -1/0 sets state 7 and
// returns; otherwise the handler is rebuilt and updated at (first, 0).
// Idle branch: index from readiness; at path end the destination is sent
// (manager seam or actor seam) and the finish event fires. Second switch:
// 2 adopts (start, end); -1/0 falls back to (start, end) only when the
// path-special seam holds, else state 8. first==last finishes. Otherwise a
// new handler is built with duration = speed/length when not ready, and
// update events 5/6 fire the event handler plus finish. All callees are
// seams recorded in the event log.
pub fn v007e0600(st: &mut C0600, input: &C0600In, floor_seam: &dyn Fn(f32) -> f32,
                 log: &mut Vec<String>) {
    if !input.has_path || !input.has_config {
        if st.has_handler { log.push("delete_handler".into()); st.has_handler = false; }
        st.state = 6;
        st.active = false;
        log.push("set_active:false".into());
        return;
    }
    let count = input.path_count;
    if input.actor_moving {
        if !input.handler_ready { return; }
        let mut index: i32 = if st.last == st.first {
            st.last as i32 + 1
        } else {
            let span = st.last as i32 - st.first as i32;
            floor_seam(input.interpolation * span as f32) as i32 + st.first as i32
        };
        let last_index = (count - 1) as i32;
        if index > last_index { index = last_index; }
        log.push("config_refresh".into());
        match input.switch1 {
            1 => { st.first = index as u16; st.last = (count - 1) as u16; }
            -1 | 0 => { st.state = 7; log.push("state_event:1".into()); return; }
            _ => {}
        }
        if st.has_handler { log.push("delete_handler".into()); }
        st.has_handler = true;
        log.push("new_handler_a".into());
        log.push(format!("handler_update:{}", st.first));
        return;
    }
    let index: i32 = if input.handler_ready {
        st.first as i32 + 1
    } else if input.handler_index_count > 0 {
        input.handler_index_count - 1
    } else { 0 };
    if index >= (count - 1) as i32 {
        log.push(if input.use_manager { "manager_dest".into() } else { "actor_dest".into() });
        log.push("finish_event:1".into());
        return;
    }
    log.push("config_refresh".into());
    match input.switch2 {
        2 => { st.first = input.path_start as u16; st.last = input.path_end as u16; }
        -1 | 0 => {
            if input.path_special {
                st.first = input.path_start as u16; st.last = input.path_end as u16;
            } else {
                log.push("actor_flag:1".into());
                st.state = 8;
                log.push("state_event:1".into());
                return;
            }
        }
        _ => {}
    }
    if st.first == st.last {
        log.push("finish_event:1".into());
        return;
    }
    let mut duration = 0.0f32;
    if !input.handler_ready {
        duration = input.handler_speed / input.path_length;
    }
    if st.has_handler { log.push("delete_handler".into()); }
    st.has_handler = true;
    log.push("new_handler_b".into());
    let event = input.update_event;
    log.push(format!("handler_update_event:{event}"));
    if event == 5 || event == 6 {
        log.push(format!("event_handler:{event}"));
        log.push("finish_event:1".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> C0600In {
        C0600In { has_path: true, has_config: true, actor_moving: false,
                  handler_ready: true, handler_index_count: 0, interpolation: 0.0,
                  path_count: 5, path_start: 0, path_end: 4, path_special: false,
                  switch1: 0, switch2: 2, use_manager: false, handler_speed: 10.0,
                  path_length: 5.0, update_event: 0 }
    }
    #[test]
    fn t_e0600_missing() {
        let mut st = C0600 { has_handler: true, active: true, ..Default::default() };
        let mut inp = input(); inp.has_path = false;
        let mut log = Vec::new();
        v007e0600(&mut st, &inp, &|v| v.floor(), &mut log);
        assert_eq!(st.state, 6);
        assert!(!st.has_handler);
        assert!(!st.active);
    }
    #[test]
    fn t_e0600_end() {
        // ready handler, first=3 -> index 4 >= count-1=4 -> destination+finish
        let mut st = C0600 { first: 3, last: 4, ..Default::default() };
        let mut log = Vec::new();
        v007e0600(&mut st, &input(), &|v| v.floor(), &mut log);
        assert!(log.contains(&"actor_dest".to_string()));
        assert!(log.contains(&"finish_event:1".to_string()));
    }
    #[test]
    fn t_e0600_switch2_adopt() {
        let mut st = C0600 { first: 0, last: 0, ..Default::default() };
        let mut inp = input(); inp.handler_ready = false; inp.handler_index_count = 2;
        inp.path_start = 1; inp.path_end = 3;
        let mut log = Vec::new();
        v007e0600(&mut st, &inp, &|v| v.floor(), &mut log);
        assert_eq!((st.first, st.last), (1, 3));
        assert!(log.contains(&"new_handler_b".to_string()));
    }
}
