//! Thirteenth group of the 005e0000 block: the entry comparator,
//! the avoid-node centroid, the lock-free dequeue, the tracker
//! scan, and the target transfer.

/// An entry for the comparator.
#[derive(Clone, Copy)]
pub struct OrderEntry {
    pub kind: i32,
    pub order: i32,
}

/// 0x005e9df0: entry comparator: kind 0x40 sorts before everything
/// except its own kind (0). Kind 0x30 returns whether the other is
/// not 0x30. Kinds 0x10/0x11 sort after 0x20/0x21/0x40 (1), before
/// 0x30 (-1), and by order difference within their kind. Kinds
/// 0x20/0x21 sort before 0x10/0x11/0x30 (-1), after 0x40 (1), and
/// within their kind by the ordering seam: the context is acquired
/// (events) and the result is the second index minus the first;
/// without an ordering context the result is 0. All other
/// combinations return 0.
pub fn entry_compare(
    first: &OrderEntry,
    second: &OrderEntry,
    ordering_index: &dyn Fn(&OrderEntry) -> i32,
    has_context: bool,
    events: &mut Vec<&'static str>,
) -> i32 {
    match first.kind {
        0x40 => {
            if second.kind == 0x40 {
                0
            } else {
                -1
            }
        }
        0x30 => {
            if second.kind != 0x30 {
                1
            } else {
                0
            }
        }
        0x10 | 0x11 => match second.kind {
            0x20 | 0x21 | 0x40 => 1,
            0x10 | 0x11 => first.order.wrapping_sub(second.order),
            0x30 => -1,
            _ => 0,
        },
        0x20 | 0x21 => match second.kind {
            0x10 | 0x11 | 0x30 => -1,
            0x40 => 1,
            0x20 | 0x21 => {
                events.push("context_acquire");
                let result = if has_context {
                    let first_index = ordering_index(first);
                    let second_index = ordering_index(second);
                    second_index.wrapping_sub(first_index)
                } else {
                    0
                };
                events.push("context_release");
                result
            }
            _ => 0,
        },
        _ => 0,
    }
}

/// An avoid node.
#[derive(Clone, Copy)]
pub struct AvoidNode {
    pub point: [f32; 3],
    pub point2: [f32; 3],
    pub radius: f32,
    pub cost: f32,
    pub kind: i32,
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// 0x005fc160: computes the weighted avoid center and the total
/// radius: the center starts at the global origin seam; for each
/// node, cylinder nodes (kind 1) first project the query point onto
/// their segment (clamped to the ends; the interior projection
/// normalizes the direction, scales by the dot, divides by the
/// length, and offsets by the start); the center accumulates
/// point * cost, the radius and cost totals accumulate. With any
/// nodes, the center is divided by the total cost (through the
/// reciprocal). Returns the total radius.
pub fn avoid_center(
    nodes: &[AvoidNode],
    query: [f32; 3],
    origin: [f32; 3],
) -> ([f32; 3], f32) {
    let mut total_radius = 0.0f32;
    let mut center = origin;
    let mut total_cost = 0.0f32;
    if !nodes.is_empty() {
        for node in nodes {
            let cost = node.cost;
            let mut point = node.point;
            if node.kind == 1 {
                let dir = sub(node.point2, node.point);
                let delta = sub(query, node.point);
                let d = dot(delta, dir);
                if d < 0.0 {
                    point = node.point;
                } else {
                    let length_sqr = dot(dir, dir);
                    if length_sqr < d {
                        point = node.point2;
                    } else {
                        let length = length_sqr.sqrt();
                        let inv = 1.0f32 / length;
                        let unit = [dir[0] * inv, dir[1] * inv, dir[2] * inv];
                        let scaled = [unit[0] * d, unit[1] * d, unit[2] * d];
                        let inv_len = 1.0f32 / length;
                        point = [
                            scaled[0] * inv_len + node.point[0],
                            scaled[1] * inv_len + node.point[1],
                            scaled[2] * inv_len + node.point[2],
                        ];
                    }
                }
            }
            center[0] += point[0] * cost;
            center[1] += point[1] * cost;
            center[2] += point[2] * cost;
            total_radius += node.radius;
            total_cost += cost;
        }
        let inv = 1.0f32 / total_cost;
        center[0] *= inv;
        center[1] *= inv;
        center[2] *= inv;
    }
    (center, total_radius)
}

/// A dequeue queue node.
#[derive(Clone, Copy, Default)]
pub struct DequeueNode {
    pub next: Option<usize>,
    pub data: u64,
}

/// Queue state for the dequeue body.
pub struct DequeueState {
    pub nodes: Vec<DequeueNode>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub threshold: u32,
    pub retired: Vec<usize>,
    pub retired_head: Option<usize>,
}

/// The compare-exchange seam type (as in m9).
pub type CasFn<'a> = dyn Fn(&mut Option<usize>, Option<usize>, Option<usize>) -> Option<usize> + 'a;

/// 0x005e6cd0: lock-free dequeue: the loop publishes the head and
/// the next node as hazards, re-checking the head each time; an
/// empty next clears the first hazard and returns false with a null
/// output; a lagging tail is helped forward; the output takes the
/// next node's data and the head swings through the
/// compare-exchange seam (a mismatch retries). On success the
/// dequeue hook runs (event), the new head's data clears, both
/// hazards clear, and the old head is retired: its data field takes
/// the retired link, it becomes the retired head, the retired count
/// grows, and at the threshold the prune seam runs (event).
pub fn dequeue(
    queue: &mut DequeueState,
    hazard0: &mut Option<usize>,
    hazard1: &mut Option<usize>,
    cas: &CasFn,
    events: &mut Vec<&'static str>,
) -> Option<u64> {
    loop {
        let head = queue.head;
        *hazard0 = head;
        if head != queue.head {
            continue;
        }
        let tail = queue.tail;
        let next = queue.nodes[head.unwrap()].next;
        *hazard1 = next;
        if head != queue.head {
            continue;
        }
        if next.is_none() {
            *hazard0 = None;
            return None;
        }
        if head == tail {
            cas(&mut queue.tail, next, tail);
            continue;
        }
        let out = queue.nodes[next.unwrap()].data;
        let expected = head;
        if cas(&mut queue.head, next, expected) == expected {
            events.push("on_dequeue");
            queue.nodes[next.unwrap()].data = 0;
            *hazard0 = None;
            *hazard1 = None;
            // retire the old head
            let old = expected.unwrap();
            queue.nodes[old].data = queue.retired_head.map(|h| h as u64).unwrap_or(0);
            queue.retired_head = Some(old);
            queue.retired.push(old);
            if queue.retired.len() as u32 == queue.threshold {
                events.push("prune_retired");
            }
            return Some(out);
        }
    }
}

/// One tracked entry for the tracker scan.
#[derive(Clone, Copy)]
pub struct TrackEntry {
    pub model_position: [f32; 3],
    pub position: [f32; 3],
    pub updated_at: u32,
}

/// 0x005e81f0: scans the tracker chain: the delay is the global
/// interval seam times 1000 (through double, truncated). Each link
/// (the walk stops at a link with neither next nor item) leases its
/// item (retain/release events, destroy at zero through the counts),
/// scales the model position by the game-units constant (through
/// double per component), and when the squared distance — summed in
/// y, x, z order — exceeds 25 and the item is at least the delay
/// old, the process seam runs. A link with an item missing while a
/// next exists dereferences null in the original; that crashing
/// path is not reproduced and simply ends the walk here.
pub fn scan_tracker(
    links: &[(Option<TrackEntry>, bool)],
    interval: f32,
    now: u32,
    counts: &mut [i32],
    item_index: &dyn Fn(usize) -> usize,
    events: &mut Vec<(&'static str, usize)>,
) {
    let delay = (interval as f64 * 1000.0) as u32;
    let game_units = 6.999040126800537f64;
    for (i, (item, has_next)) in links.iter().enumerate() {
        if !has_next && item.is_none() {
            break;
        }
        let entry = match item {
            Some(e) => e,
            None => break,
        };
        let idx = item_index(i);
        counts[idx] += 1;
        events.push(("retain", idx));
        let scaled = [
            (entry.model_position[0] as f64 * game_units) as f32,
            (entry.model_position[1] as f64 * game_units) as f32,
            (entry.model_position[2] as f64 * game_units) as f32,
        ];
        let dx = scaled[0] - entry.position[0];
        let dy = scaled[1] - entry.position[1];
        let dz = scaled[2] - entry.position[2];
        let squared = dy * dy + dx * dx + dz * dz;
        if squared > 25.0 && now.wrapping_sub(entry.updated_at) >= delay {
            events.push(("process", idx));
        }
        counts[idx] -= 1;
        if counts[idx] == 0 {
            events.push(("destroy", idx));
        }
    }
}

/// 0x005ea710: transfers the target: both targets must exist. With
/// the flag clear, some entry must have a zero field (otherwise
/// false). The first target's saved field is kept; its group, when
/// present, lists the second target then the first (the list seam
/// is fetched twice, as in the original). The first target's two
/// setters run with 0; the second's run with the saved field and
/// the node; the node is notified with the second target.
pub fn transfer_target(
    first: Option<u64>,
    second: Option<u64>,
    flag: bool,
    entry_fields: &[i32],
    saved_field: u64,
    node: u64,
    group_of: &dyn Fn(u64) -> Option<u64>,
    events: &mut Vec<(&'static str, u64)>,
) -> bool {
    let first = match first {
        Some(f) => f,
        None => return false,
    };
    let second = match second {
        Some(s) => s,
        None => return false,
    };
    if !flag {
        let mut found = false;
        for field in entry_fields {
            if *field == 0 {
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    if let Some(_group) = group_of(first) {
        events.push(("get_list", 0));
        events.push(("list_add", second));
        events.push(("get_list", 0));
        events.push(("list_add", first));
    }
    events.push(("set_a", first));
    events.push(("set_b", first));
    events.push(("set_a_saved", second));
    events.push(("set_b_node", second));
    events.push(("notify", node));
    true
}
