//! Group C drafts: 0x005ac810, 0x005ba8d0, 0x005a7860, 0x005a4390.

// ---------- 0x005ac810 ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Schedule {
    pub month: i8,
    pub weekday: i8,
    pub day: i8,
    pub hour: i8,
}

pub fn fits_schedule(s: Option<&Schedule>, month: i32, day: i32, hour: f32, weekday_now: i32) -> bool {
    let s = match s {
        None => return false,
        Some(v) => v,
    };
    if s.month != -1 && (s.month as i32) > month {
        return false;
    }
    if s.day != 0 && (s.day as i32) > day {
        return false;
    }
    if s.weekday != -1 && (s.weekday as i32) > weekday_now {
        return false;
    }
    s.hour == -1 || (s.hour as f32) < hour
}

#[derive(Clone)]
pub struct SearchCandidate {
    pub id: usize,
    pub available: bool,
    pub usable: bool,
    pub location: i32,
    pub schedule: Schedule,
}

/// Modelled on index lists (canon walks linked lists; same visit/compare order).
pub struct CollectSeams {
    pub weekday_now: i32,
    pub today: i32,
    pub current_month: i32,
    pub current_hour: f32,
    pub excluded: Option<usize>,
    pub actor_context: i32,
    pub days_in_month: Box<dyn Fn(i8) -> u16>,
    pub compare: Box<dyn Fn(&Schedule, &Schedule) -> i32>,
}

pub fn collect_packages(
    list: &[Option<SearchCandidate>],
    has_next_after_head: bool,
    mut day: i32,
    mut month: i32,
    hour: f32,
    seams: &CollectSeams,
    events: &mut Vec<String>,
) -> Vec<Option<SearchCandidate>> {
    let mut output: Vec<Option<SearchCandidate>> = Vec::new();
    let mut time = hour;
    if day != 0 {
        loop {
            let excluded = seams.excluded;
            if !has_next_after_head && list.first().map(|p| p.is_none()).unwrap_or(true) {
                // canon: !packages->next && !packages->package -> break (head only model)
                if list.len() <= 1 {
                    break;
                }
            }
            for cand in list.iter().flatten() {
                if cand.available
                    && cand.usable
                    && fits_schedule(Some(&cand.schedule), month, day, time, seams.weekday_now)
                    && Some(cand.id) != excluded
                {
                    if !output.iter().flatten().any(|o| o.id == cand.id) {
                        let mut entry = cand.clone();
                        if entry.location == -1 {
                            events.push(format!("set_location:{}:{}", entry.id, seams.actor_context));
                            entry.location = seams.actor_context;
                        }
                        output.push(Some(entry));
                    }
                }
            }
            time += 1.0;
            if time > 23.0 {
                time = 0.0;
                day += 1;
                let days = (seams.days_in_month)(month as i8) as i32;
                if day > days {
                    day -= days;
                    month += 1;
                    if month >= 12 {
                        month -= 12;
                    }
                }
            }
            if day == seams.today && month == seams.current_month && (time as i32) >= (seams.current_hour as i32) {
                break;
            }
            if day == 0 {
                break;
            }
        }
    }
    // sort phase
    let remaining = output.iter().filter(|p| p.is_some()).count() as i32;
    let mut passes = remaining;
    let mut changed = true;
    let mut current_idx = 0usize;
    while passes != 0 {
        if !changed {
            break;
        }
        changed = false;
        for other_idx in 0..output.len() {
            if current_idx >= output.len() {
                break;
            }
            let left = output[current_idx].clone();
            let right = output[other_idx].clone();
            if let (Some(l), Some(r)) = (&left, &right) {
                if (seams.compare)(&l.schedule, &r.schedule) == 1 {
                    output[current_idx] = Some(r.clone());
                    output[other_idx] = Some(l.clone());
                    changed = true;
                }
            }
        }
        current_idx += 1;
        passes -= 1;
    }
    output
}

