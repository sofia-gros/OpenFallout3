// 0x00564650 (partial model): dialogue candidate selection core.
pub struct CandidateEntry {
    pub flags25: u32,
    pub flags26: u32,
    pub skip_pair: bool,
    pub evaluate: Option<bool>, // entryResult when evaluated
    pub filter_ok: bool,
    pub excluded: bool,
}
pub fn select_candidate(
    holder: Option<bool>, // Some(hidden)
    groups: &[Vec<CandidateEntry>],
    force: bool,
    filter_blocks: bool,
    actor_pred: bool,
    result: &mut bool,
    fallback: &mut Option<usize>,
) -> Option<usize> {
    *result = false;
    let hidden = match holder {
        None => return None,
        Some(h) => h,
    };
    if hidden {
        return None;
    }
    let mut candidates: Vec<usize> = Vec::new();
    let mut stop = false;
    let mut flat = 0usize;
    for group in groups {
        if stop {
            break;
        }
        for entry in group {
            let idx = flat;
            flat += 1;
            let mut entry_result = false;
            let mut advance = true;
            if (entry.flags26 & 1) != 0 && actor_pred && entry.skip_pair {
                advance = false;
            }
            if advance {
                match entry.evaluate {
                    None => advance = false,
                    Some(r) => entry_result = r,
                }
            }
            if advance {
                *result = false;
                if force || filter_blocks {
                    if !entry.filter_ok {
                        advance = false;
                    } else {
                        if entry.flags25 & (1 << 5) != 0 {
                            stop = true;
                        }
                        if entry.excluded {
                            advance = false;
                        }
                    }
                }
            }
            if advance {
                let flags = entry.flags25;
                if flags & (1 << 5) != 0 {
                    stop = true;
                }
                if !candidates.is_empty() && (flags & 1) == 0 {
                    return Some(idx);
                }
                if (flags & 1) != 0 {
                    candidates.push(idx);
                } else {
                    stop = true;
                }
            }
            if !force && entry_result {
                *fallback = Some(idx);
                *result = true;
            }
            if stop {
                break;
            }
        }
    }
    None
}
