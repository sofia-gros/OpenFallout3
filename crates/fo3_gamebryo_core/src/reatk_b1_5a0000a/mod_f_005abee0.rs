//! Group F drafts: 0x005abee0, 0x005b46b0, 0x005a6440, 0x005af870.

// ---------- 0x005abee0 ----------
pub struct EventAction {
    pub item: u32,
    pub topic: u32,
    pub has_next_script: bool,
    pub next_quest_flag: bool,
}

pub fn init_event_action(
    ev: &mut EventAction,
    owner_has_name: bool,
    remap: impl Fn(u32) -> u32,
    resolve_idle: impl Fn(u32) -> Option<u32>,
    resolve_topic: impl Fn(u32) -> Option<u32>,
    warning_count: &mut i32,
    global_counter: &mut i32,
    events: &mut Vec<String>,
    reports: &mut Vec<String>,
) {
    let id = remap(ev.item);
    match resolve_idle(id) {
        Some(h) => ev.item = h,
        None => {
            if id != 0 {
                reports.push(if owner_has_name {
                    format!("idle_named:{id:08X}")
                } else {
                    format!("idle_id:{id:08X}")
                });
                ev.item = 0;
            }
        }
    }
    let id = remap(ev.topic);
    match resolve_topic(id) {
        Some(h) => ev.topic = h,
        None => {
            if id != 0 {
                reports.push(if owner_has_name {
                    format!("topic_named:{id:08X}")
                } else {
                    format!("topic_id:{id:08X}")
                });
                ev.topic = 0;
            }
        }
    }
    if ev.has_next_script {
        let old_warning = *warning_count;
        events.push("lock_a".into());
        if *global_counter < 0 {
            *global_counter = 0;
        }
        *warning_count = 0;
        events.push("script_notify".into());
        events.push("script_init".into());
        ev.next_quest_flag = false;
        events.push("lock_b".into());
        if *global_counter < 0 {
            *global_counter = 0;
        }
        let errors = *warning_count;
        *warning_count = old_warning;
        if errors != 0 {
            reports.push("init_errors".into());
        }
    }
}

