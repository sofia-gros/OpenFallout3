//! Sixteenth group: collision sample collection, graph tag
//! flooding and validation, edge distance collection, vertex
//! pairing and the recursive hull build.

/// A sample of 00a5de20.
#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub index: u16,
    pub param: f32,
}

/// 00a5de20: collects the samples within the threshold window
/// from the first sample's parameter and processes them; the
/// samples array then holds just the first collected sample with
/// its parameter reset to the base.
pub fn collect_samples(
    threshold: f32,
    samples: &mut Vec<Sample>,
    capacity_and_flags: i32,
    process: &dyn Fn(&[Sample], &mut Vec<&'static str>),
    events: &mut Vec<&'static str>,
) {
    if samples.len() <= 1 {
        return;
    }
    if !((samples[1].param - samples[0].param) < threshold) {
        return;
    }
    let base_t = samples[0].param;
    let mut collected: Vec<Sample> = Vec::new();
    for sample in samples.iter() {
        if (sample.param - base_t) > threshold {
            break;
        }
        collected.push(*sample);
    }
    process(&collected, events);
    samples[0] = collected[0];
    samples[0].param = base_t;
    let capacity = capacity_and_flags & 0x3fff_ffff;
    if capacity < 1 {
        events.push("grow_samples");
    }
    samples.truncate(1);
    events.push("release_collected");
}

/// A graph node of 00a5e110 / 00a5e290: ref link, next link, tag.
#[derive(Clone, Copy, Default)]
pub struct GraphNode {
    pub ref_link: u16,
    pub next_link: u16,
    pub tag: u16,
}

/// 00a5e110: floods a tag over the graph: starting from the first
/// node, each popped cycle is walked — nodes tagged 1 or 3 must
/// already carry the flood tag (else failure), tag 2 with flood
/// tag 3 skips the write — then unmarked ref-linked nodes are
/// pushed. Returns the success flag.
pub fn flood_tag(nodes: &mut [GraphNode], first: usize, tag: u16) -> bool {
    let mut list: Vec<usize> = vec![first];
    let mut success = true;
    'outer: while !list.is_empty() {
        let start = list.remove(list.len() - 1);
        let mut cur = start;
        loop {
            cur = nodes[cur].next_link as usize;
            let t = nodes[cur].tag;
            let mut write = true;
            match t {
                1 | 3 => {
                    if t != tag {
                        success = false;
                        break 'outer;
                    }
                }
                2 => {
                    if tag == 3 {
                        write = false;
                    }
                }
                _ => {}
            }
            if write {
                nodes[cur].tag = tag;
            }
            if cur == start {
                break;
            }
        }
        let mut walker = start;
        loop {
            walker = nodes[walker].next_link as usize;
            let ref_node = nodes[walker].ref_link as usize;
            if nodes[ref_node].tag == 0 {
                list.push(ref_node);
            }
            if walker == start {
                break;
            }
        }
    }
    success
}

/// 00a5e290: validates the pair list in four passes (mark 3,
/// promote, flood-validate, complete) over the distinct pair
/// sides in reverse order; any failed check fails the whole
/// validation, and every node must end marked.
pub fn validate_pairs(
    nodes: &mut [GraphNode],
    pairs: &[(usize, usize)],
    forward: bool,
    flood: &dyn Fn(&mut [GraphNode], usize, u16) -> bool,
) -> bool {
    for node in nodes.iter_mut() {
        node.tag = 0;
    }
    let side = |pair: &(usize, usize), forward: bool| if forward { pair.0 } else { pair.1 };
    let mut marked = 0;
    {
        let mut previous = side(&pairs[0], forward);
        for i in (0..pairs.len()).rev() {
            let current = side(&pairs[i], forward);
            if current == previous {
                continue;
            }
            marked += 1;
            previous = current;
            let entry = if forward { nodes[current].ref_link as usize } else { current };
            if nodes[entry].tag == 3 {
                return false;
            }
            nodes[entry].tag = 3;
        }
    }
    if marked == 0 {
        return true;
    }
    {
        let mut previous = side(&pairs[0], forward);
        for i in (0..pairs.len()).rev() {
            let current = side(&pairs[i], forward);
            if current == previous {
                continue;
            }
            previous = current;
            let entry = if forward { current } else { nodes[current].ref_link as usize };
            match nodes[entry].tag {
                0 => nodes[entry].tag = 1,
                1 => return false,
                3 => nodes[entry].tag = 2,
                _ => {}
            }
        }
    }
    let mut valid = true;
    {
        let mut previous = side(&pairs[0], forward);
        for i in (0..pairs.len()).rev() {
            let current = side(&pairs[i], forward);
            if current == previous {
                continue;
            }
            previous = current;
            let entry = if forward { current } else { nodes[current].ref_link as usize };
            if nodes[entry].tag == 1 {
                valid = valid && flood(nodes, entry, 1);
            }
            let linked = nodes[entry].ref_link as usize;
            if nodes[linked].tag == 3 {
                valid = valid && flood(nodes, linked, 3);
            }
        }
    }
    {
        let mut previous = side(&pairs[0], forward);
        for i in (0..pairs.len()).rev() {
            let current = side(&pairs[i], forward);
            if current == previous {
                continue;
            }
            previous = current;
            let entry = if forward { current } else { nodes[current].ref_link as usize };
            if nodes[entry].tag != 2 {
                continue;
            }
            let mut all_two = true;
            let mut scan_previous = side(&pairs[0], forward);
            for j in (0..pairs.len()).rev() {
                let scan = side(&pairs[j], forward);
                if scan == scan_previous {
                    continue;
                }
                scan_previous = scan;
                if nodes[scan].tag != 2 {
                    all_two = false;
                    break;
                }
            }
            let any_unmarked = nodes.iter().any(|node| node.tag == 0);
            if all_two && any_unmarked {
                valid = valid && flood(nodes, entry, 3);
            }
        }
    }
    for node in nodes.iter() {
        valid = valid && node.tag != 0;
    }
    valid
}

/// 00a5e610: collects edge distances around the ring from the
/// seed edge: the target edge gets the global constant, others
/// the distance seam; the collection is sorted when it holds more
/// than one entry and passed to the sample collection.
pub fn collect_edge_distances(
    skip: bool,
    edges: &[(u16, u16, u16)],
    seed_index: usize,
    target: u16,
    distance: &dyn Fn(u16) -> f32,
    constant: f32,
    out: &mut Vec<(usize, f32)>,
    events: &mut Vec<&'static str>,
) {
    if skip {
        return;
    }
    let first = seed_index;
    let mut it = first;
    loop {
        let (idx, _alt, _link) = edges[it];
        let d = if idx == target { constant } else { distance(idx) };
        out.push((it, d));
        it = edges[edges[it].2 as usize].1 as usize;
        if it == first {
            break;
        }
    }
    if out.len() > 1 {
        events.push("sort_entries");
    }
    events.push("collect_samples");
}

/// 00a5e720: searches vertex chains for a key match: each chain
/// node that matches the head's key and c field triggers both
/// validations; success returns immediately; otherwise the output
/// accumulates the chain keys and is cleared at the end.
pub fn vertex_pair_search(
    chains: &[Vec<((i32, i32), i32)>],
    validate: &dyn Fn(bool) -> bool,
    out_sizes: &mut Vec<usize>,
) {
    let mut out: Vec<(i32, i32)> = Vec::new();
    for chain in chains {
        out.clear();
        let head = chain[0];
        out.push(head.0);
        for node in chain.iter().skip(1) {
            if node.0 == head.0 && node.1 == head.1 {
                let r1 = validate(true);
                let r2 = validate(false);
                if r1 && r2 {
                    out_sizes.push(out.len());
                    return;
                }
            }
            out.push(node.0);
        }
        out_sizes.push(out.len());
    }
    out.clear();
}

/// 00a5f4b0: recursive hull build: ranges with more than three
/// live points split at the middle and iterate the half-hulls
/// until stable, then merge (or copy the non-empty side, or fall
/// back to the left edges); small ranges build directly from
/// their live indices.
pub fn hull_build(
    live: &[bool],
    first: usize,
    last: usize,
    process: &mut dyn FnMut(&str) -> bool,
    events: &mut Vec<String>,
) -> Vec<i32> {
    let end = last + 1;
    let mut count = 0;
    for i in first..end {
        if live[i] {
            count += 1;
        }
    }
    if count > 3 {
        let middle = (first + last) / 2;
        let mut again = true;
        let mut left_edges: Vec<i32> = Vec::new();
        let mut right_edges: Vec<i32> = Vec::new();
        while again {
            while again {
                left_edges = hull_build(live, first, middle, process, events);
                again = process("left_half");
            }
            again = true;
            loop {
                right_edges = hull_build(live, middle + 1, last, process, events);
                again = process("right_half");
                if !again {
                    break;
                }
            }
            again = true;
            let left_again = process("left_full");
            let other = process("right_full");
            again = left_again || other;
        }
        let mut out;
        if left_edges.is_empty() {
            out = right_edges.clone();
        } else if right_edges.is_empty() {
            out = left_edges.clone();
        } else {
            events.push("merge".to_string());
            out = left_edges.clone();
            out.extend_from_slice(&right_edges);
        }
        if out.is_empty() {
            out = left_edges.clone();
        }
        events.push("release".to_string());
        out
    } else {
        let indices: Vec<i32> = (first..end)
            .filter(|i| live[*i])
            .map(|i| i as i32)
            .collect();
        events.push(format!("build_{}", count.min(3)));
        indices
    }
}
