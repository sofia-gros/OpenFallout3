//! Destruction wrapper and best-first search step (addresses in MAPPING.md).
//! Globals and callees are named seam parameters; no values are invented.

/// 005cc4f0: a scoped cleanup guard first sets the object table seam to the
/// derived-class table id, the member map is destroyed, then (guard scope end,
/// after the map call) the base destructor runs: it sets the table seam to the
/// base table id and destroys the lock member. Event order is exactly that.
pub fn v005cc4f0(derived_table: i32, base_table: i32, events: &mut Vec<String>) {
    events.push(format!("set_table:{derived_table}"));
    events.push("destroy_map".to_string());
    events.push(format!("set_table:{base_table}"));
    events.push("destroy_lock".to_string());
}

/// One node of the 005cc9d0 search graph. Links are arena indices.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchNode {
    pub score: f32,
    pub parent: Option<usize>,
    pub prev: Option<usize>,
    pub next: Option<usize>,
}

#[derive(Debug, PartialEq)]
pub struct StepOutcome {
    /// Some(node) when the goal test succeeded (returned immediately).
    pub found: Option<usize>,
    /// Lowest-score node seen: starts as the first popped node, replaced only
    /// by a strictly lower candidate score.
    pub best: Option<usize>,
    /// After a non-goal exhaustion the current slot is restored to the last
    /// processed node; this is that value.
    pub restored_current: Option<usize>,
}

/// 005cc9d0: pop the first node from the bucket hash seam; if none, return 0.
/// Otherwise loop: goal test first (on success store best and return the node
/// at once); clear the neighbour array, fill it through the neighbour seam,
/// then for each neighbour in order: unlink it from its list (prev link first,
/// then next link), zero its links, return 0 at once if the current node's
/// parent is that neighbour, otherwise set its parent to current, insert it
/// into the hash seam, and track the strictly-lowest score as best. Every 50
/// iterations (only counted when the yield flag seam is set) call the sleep
/// seam with 0 and reset the counter. Pop the next node; when the pop is
/// empty, restore current to the previous node and return 0 (None here).
#[allow(clippy::too_many_arguments)]
pub fn v005cc9d0(
    nodes: &mut [SearchNode],
    yield_enabled: bool,
    mut first_pop: impl FnMut() -> Option<usize>,
    mut pop: impl FnMut() -> Option<usize>,
    mut goal: impl FnMut(usize) -> bool,
    mut neighbors: impl FnMut(usize, &mut Vec<usize>),
    mut insert: impl FnMut(usize),
    mut sleep0: impl FnMut(),
) -> StepOutcome {
    let mut current = first_pop();
    let mut best: Option<usize> = None;
    let mut restored: Option<usize> = None;
    if let Some(first) = current {
        best = Some(first);
        let mut iterations: i32 = 0;
        let mut previous: Option<usize> = None;
        while let Some(cur) = current {
            if goal(cur) {
                best = Some(cur);
                return StepOutcome { found: Some(cur), best, restored_current: None };
            }
            let mut list: Vec<usize> = Vec::new();
            neighbors(cur, &mut list);
            for node in list {
                if let Some(p) = nodes[node].prev {
                    let n = nodes[node].next;
                    nodes[p].next = n;
                }
                if let Some(n) = nodes[node].next {
                    let p = nodes[node].prev;
                    nodes[n].prev = p;
                }
                nodes[node].prev = None;
                nodes[node].next = None;
                if nodes[cur].parent == Some(node) {
                    return StepOutcome { found: None, best, restored_current: None };
                }
                nodes[node].parent = Some(cur);
                insert(node);
                let candidate = nodes[node].score;
                let previous_best = nodes[best.unwrap()].score;
                if candidate < previous_best {
                    best = Some(node);
                }
            }
            if yield_enabled {
                iterations += 1;
                if iterations == 50 {
                    iterations = 0;
                    sleep0();
                }
            }
            previous = current;
            current = pop();
        }
        restored = previous;
    }
    StepOutcome { found: None, best, restored_current: restored }
}
