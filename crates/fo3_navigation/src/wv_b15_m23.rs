//! Twenty-third group of the 005e0000 block: the worker gather
//! and the graph reachability check.

/// 0x005e7d90: gathers worker results: for each pool slot, the
/// thread-local worker is dequeued through the seam (the
/// 0x005e6cd0 body, yielding a key); a map hit whose value is not
/// already in the result list is stored into the list head when
/// the head is empty (the insert body only fills an empty head).
/// The found reference is released each round (event).
pub fn gather_worker_results(
    pool_count: usize,
    next_key: &dyn Fn() -> i32,
    map_find: &dyn Fn(i32) -> Option<u64>,
    list_contains: &dyn Fn(u64) -> bool,
    head: &mut Option<u64>,
    events: &mut Vec<(&'static str, u64)>,
) {
    for _ in 0..pool_count {
        let key = next_key();
        if let Some(value) = map_find(key) {
            if !list_contains(value) && head.is_none() {
                *head = Some(value);
                events.push(("store_head", value));
            }
            events.push(("release_ref", value));
        }
    }
}

/// One graph node for the reachability check.
pub struct GraphNode {
    pub token: u64,
    pub first: Vec<u64>,
    pub second: Vec<u64>,
}

/// 0x005fd770: the graph reachability check: an already-done
/// graph returns true; an empty node list returns false. The
/// found set starts with the first node; its neighbours (first
/// list then second list) that are graph nodes are added without
/// deduplication. Matching sizes finish true. Otherwise the found
/// set expands repeatedly: for each found node past the first,
/// its first-list neighbours (the canon loop bound is the first
/// list's size, so the second-list arm of its index expression
/// never fires) that are graph nodes and not yet found are
/// appended, until a pass changes nothing. Returns whether the
/// found size equals the node count.
pub fn graph_reachable(done: bool, nodes: &[GraphNode]) -> bool {
    if done {
        return true;
    }
    if nodes.is_empty() {
        return false;
    }
    let contains_node = |t: u64| nodes.iter().any(|n| n.token == t);
    let mut found: Vec<u64> = vec![nodes[0].token];
    let split = nodes[0].first.len();
    let total = split + nodes[0].second.len();
    for i in 0..total {
        let item = if i < split {
            nodes[0].first[i]
        } else {
            nodes[0].second[i - split]
        };
        if contains_node(item) {
            found.push(item);
        }
    }
    if found.len() == nodes.len() {
        return true;
    }
    loop {
        let mut changed = false;
        let mut j = 1;
        while j < found.len() {
            let node_token = found[j];
            let node = nodes.iter().find(|n| n.token == node_token).expect("found token is a node");
            let count = node.first.len();
            for k in 0..node.first.len() {
                let item = if k < count {
                    node.first[k]
                } else {
                    node.second[k - count]
                };
                if contains_node(item) && !found.contains(&item) {
                    found.push(item);
                    changed = true;
                }
            }
            j += 1;
        }
        if !changed {
            break;
        }
    }
    found.len() == nodes.len()
}
