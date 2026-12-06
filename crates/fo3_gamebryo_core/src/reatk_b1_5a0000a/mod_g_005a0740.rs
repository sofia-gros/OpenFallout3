// ---------- 0x005a0740 / 0x005a0840 (twin slot assignment) ----------
pub fn assign_slot(
    container_present: bool,
    array: Option<&mut [Option<u32>]>,
    count: u16,
    index: u16,
    arg: Option<u32>,
    getter: impl Fn() -> Option<u32>,
    events: &mut Vec<String>,
) -> bool {
    let array = match (container_present, array, arg) {
        (true, Some(a), Some(_)) => a,
        _ => return false,
    };
    if index >= count {
        return false;
    }
    let object = match getter() {
        None => return false,
        Some(o) => o,
    };
    let current = array[index as usize];
    if let Some(cur) = current {
        events.push(format!("attach:{object}:{cur}"));
    }
    events.push(format!("assign:{object}:{}:1", arg.unwrap()));
    array[index as usize] = arg;
    true
}

