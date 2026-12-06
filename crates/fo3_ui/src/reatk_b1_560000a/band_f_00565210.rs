// 0x00565210: insert a topic info into the quest info array.
// Returns the insertion index chosen, or None when nothing was inserted.
pub fn insert_topic_info(
    quest_present: bool,
    info_present: bool,
    previous_id: u32,
    info_index: u16,
    array: &[Option<u32>], // slot -> info id occupying it
    previous: Option<(u16, Option<usize>)>, // (prev index, prev scan position)
    report: &mut dyn FnMut(u32),
) -> Option<usize> {
    if !quest_present || !info_present {
        return None;
    }
    if previous_id == 0 {
        return Some(0);
    }
    if previous_id == 0xffffffff {
        if info_index == 0xffff {
            let mut last = array.len() as i64 - 1;
            while last > 0 && array[last as usize].is_none() {
                last -= 1;
            }
            return Some((last + 1) as usize);
        }
        return None;
    }
    match previous {
        Some((prev_index, scan_pos)) => {
            if prev_index == 0xffff {
                scan_pos.map(|p| p + 1)
            } else {
                Some(prev_index as usize + 1)
            }
        }
        None => {
            report(previous_id);
            Some(0)
        }
    }
}
