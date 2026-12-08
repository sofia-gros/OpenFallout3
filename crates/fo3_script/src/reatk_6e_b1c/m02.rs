// Queue maintenance. Evidence: bodies 006e3520 and 006e3640.

/// State for 0x006e3520 (enqueue-or-release).
pub struct EnqueueState {
    pub items: Vec<u32>,
    pub capacity: u16,
    pub grow_by: u16,
    /// The global enable flag.
    pub enabled: bool,
    /// True when the checker object exists and its field bit 1 is set.
    pub checker_bit1: bool,
    pub log: Vec<String>,
}

/// 0x006e3520: acquire the recursive lock (modelled, not logged); scan the
/// first `size` entries and return (releasing the lock) on a pointer match.
/// Otherwise, when enabled and the checker bit is clear, grow if
/// size >= capacity (new capacity argument = grow_by + size) and insert at
/// index size. Else, for a non-null target, call its release hook then free
/// it on the heap. Release the lock at the end.
pub fn enqueue_or_release(state: &mut EnqueueState, target: Option<u32>) {
    state.log.push("lock_acquire".to_string());
    let count = state.items.len();
    for i in 0..count {
        if target == Some(state.items[i]) {
            state.log.push("lock_release".to_string());
            return;
        }
    }
    if state.enabled && !state.checker_bit1 {
        if count >= state.capacity as usize {
            state.capacity = state.grow_by + count as u16;
        }
        state.items.push(target.unwrap_or(0));
    } else if let Some(t) = target {
        state.log.push(format!("release_fn:{t}"));
        state.log.push(format!("heap_free:{t}"));
    }
    state.log.push("lock_release".to_string());
}

/// Queues for 0x006e3640 (per-frame package cleanup). Items are ids;
/// reference counts live in `refs`.
pub struct CleanupQueues {
    pub first: Vec<Option<u32>>,
    pub second: Vec<Option<u32>>,
    pub ref_queue: Vec<Option<u32>>,
    pub pending: Vec<Option<u32>>,
    pub ref_list: Vec<u32>,
    pub refs: std::collections::HashMap<u32, i32>,
    /// Pending items: (is_done, aux_check) per id.
    pub pending_flags: std::collections::HashMap<u32, (bool, bool)>,
    pub log: Vec<String>,
}

fn remove_at(items: &mut Vec<Option<u32>>, index: usize) {
    // Original helper: null the slot, decrement used when non-null, and
    // shrink size by one only when removing the last slot.
    if index < items.len() {
        let item = items[index];
        items[index] = None;
        if item.is_some() {
            // used count is implicit in this model
        }
        if index == items.len() - 1 {
            items.pop();
        }
    }
}

/// 0x006e3640: acquire lock with the source-name seam (logged); budget = 1,
/// or 2 when the frame-budget seam passes. Then exactly one branch runs,
/// chosen by the first non-empty queue in order first/second/ref/pending/
/// ref-list, each with its own per-frame limit (1, budget*10, budget*10,
/// budget*20 with a slow counter, budget*5). Queues that empty out get
/// their reset call. The lock is released unconditionally at the end.
pub fn package_cleanup(q: &mut CleanupQueues, budget_doubled: bool) {
    q.log.push("lock_acquire".to_string());
    let budget: i32 = if budget_doubled { 2 } else { 1 };
    if !q.first.is_empty() {
        let mut i = q.first.len() as i32;
        let mut left = 1;
        while i != 0 && left != 0 {
            i -= 1;
            left -= 1;
            let item = q.first[i as usize];
            remove_at(&mut q.first, i as usize);
            if let Some(id) = item {
                q.log.push(format!("first_release:{id}"));
                q.log.push(format!("heap_free:{id}"));
            }
        }
        if i == 0 {
            q.log.push("first_reset:0".to_string());
            q.first.clear();
        }
    } else if !q.second.is_empty() {
        let mut i = q.second.len() as i32;
        let mut left = budget * 10;
        while i != 0 && left != 0 {
            i -= 1;
            left -= 1;
            let item = q.second[i as usize];
            remove_at(&mut q.second, i as usize);
            if let Some(id) = item {
                q.log.push(format!("second_release:{id}"));
                q.log.push(format!("heap_free:{id}"));
            }
        }
        if i == 0 {
            q.log.push("second_reset:0".to_string());
            q.second.clear();
        }
    } else if !q.ref_queue.is_empty() {
        let mut i = q.ref_queue.len() as i32;
        let mut left = budget * 10;
        while i != 0 && left != 0 {
            let object = q.ref_queue[(i - 1) as usize];
            i -= 1;
            left -= 1;
            if let Some(id) = object {
                let entry = q.refs.entry(id).or_insert(0);
                *entry -= 1;
                if *entry == 0 {
                    q.log.push(format!("ref_release:{id}"));
                }
            }
        }
        if i == 0 {
            q.log.push("ref_queue_reset:0".to_string());
            q.ref_queue.clear();
        }
    } else if !q.pending.is_empty() {
        let mut i = q.pending.len() as i32;
        let mut left = budget * 20;
        let mut slow = 1;
        while i != 0 && left != 0 && slow != 0 {
            let item = q.pending[0];
            i -= 1;
            left -= 1;
            if let Some(id) = item {
                let (done, aux) = q.pending_flags.get(&id).copied().unwrap_or((false, false));
                if done || aux {
                    slow -= 1;
                }
                q.log.push(format!("pending_remove:{id}:1"));
                q.pending.remove(0);
            }
        }
        if i == 0 {
            q.log.push("pending_reset:0".to_string());
            q.pending.clear();
        }
    } else if !q.ref_list.is_empty() {
        let mut i = q.ref_list.len() as i32;
        let mut left = budget * 5;
        while i != 0 && left != 0 {
            let id = q.ref_list[0];
            i -= 1;
            left -= 1;
            let entry = q.refs.entry(id).or_insert(0);
            *entry -= 1;
            if *entry == 0 {
                q.log.push(format!("ref_release:{id}"));
            }
            q.ref_list.remove(0);
            q.log.push("reflist_remove:0:1".to_string());
        }
    }
    q.log.push("lock_release".to_string());
}