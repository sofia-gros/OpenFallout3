// ---------- 0x005af870 ----------
pub struct InteractList {
    pub items: Vec<Option<u32>>,
}

pub struct InteractSeams {
    pub self_object: Option<u32>,
    pub lookup_list: Option<InteractList>,
    pub object_list: Option<InteractList>,
    pub parent_test: Option<bool>, // None = no parent
    pub predicate: Box<dyn Fn(u32) -> bool>,
    pub holder_flags: Option<u8>,
    pub embedded_mgr: Option<u32>,
    pub default_mgr: Option<u32>,
    pub param_special: Option<Vec<u16>>,
}

pub fn dispatch_interaction(s: &InteractSeams, events: &mut Vec<String>) {
    let obj = match s.self_object {
        None => return,
        Some(o) => o,
    };
    let mut selected: Option<u32> = Some(obj);
    match &s.lookup_list {
        Some(list) => {
            if list.items.is_empty() {
                return;
            }
            selected = list.items[0];
        }
        None => {
            let parent_blocked = matches!(s.parent_test, Some(true));
            if !parent_blocked {
                if let Some(list) = &s.object_list {
                    if !list.items.is_empty() {
                        if let Some(first) = list.items[0] {
                            selected = Some(first);
                            if !(s.predicate)(first) && list.items.len() > 1 {
                                if let Some(second) = list.items[1] {
                                    selected = Some(second);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let selected = match selected {
        None => return,
        Some(v) => v,
    };
    let flags = match s.holder_flags {
        None => return,
        Some(f) => f,
    };
    let mgr = if flags & 1 != 0 { s.embedded_mgr } else { s.default_mgr };
    let mgr = match mgr {
        None => return,
        Some(m) => m,
    };
    if let Some(info) = &s.param_special {
        events.push(format!("action:{}:{}:1:1", selected, info[1]));
    }
    events.push(format!("dispatch:{}:{}:{}", mgr, selected, obj));
}
