// ---------- 0x005b5ea0 ----------
pub fn ensure_global_object(present: &mut bool, events: &mut Vec<String>) {
    if !*present {
        events.push("push_context:7".into());
        events.push("create_object:5".into());
        events.push("pop_context".into());
        *present = true;
    }
}

